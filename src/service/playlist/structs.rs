use anyhow::anyhow;
use atomic_float::AtomicF64;
use futures::FutureExt;
use musicbrainz_rs::MusicBrainzClient;
use parking_lot::Mutex;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::service::{
    audio::{
        AudioSender,
        enums::{AlbumKind, AudioMessage},
        structs::AudioConfig,
    },
    file::{
        self,
        structs::{BinApps, DataSize},
    },
    gui::message::Message,
    id::{enums::Platform, structs::Id},
    playlist::{
        PlaylistSender, download,
        enums::{
            Artist, DownloadEndType, ExtractorLineOut, MediaType, PlaylistMessage,
            PlaylistUpdatePolicy,
        },
        util,
    },
    process::ProcessSender,
};

// --- PLAYLIST STRUCTS --- //

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrackVec(pub Vec<Track>);
impl TrackVec {
    pub fn to_id_vec(&self) -> TrackIdVec {
        TrackIdVec(self.0.iter().map(|t| t.id().clone()).collect())
    }
    pub fn track_count(&self) -> usize {
        self.0.len()
    }
    pub fn total_time(&self) -> Duration {
        let mut total = Duration::from_secs(0);
        for t in &self.0 {
            total += t.length
        }
        total
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrackIdVec(pub Vec<Id>);
impl TrackIdVec {
    pub fn track_length(&self) -> usize {
        self.0.len()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct PlaylistMetadata {
    pub title: String,
    pub track_count: u64,
    pub length: Duration,
    // for both playlists and tracks: source_id is the id for where this originated,
    // and dyn_id is the id for this 'true' playlist or track, and can change. generally, dyn_id is preferred.
    source_id: Id,
    dyn_id: Id,
}
impl PlaylistMetadata {
    pub fn new(
        title: String,
        track_count: u64,
        length: Duration,
        source_id: Id,
        dyn_id: Id,
    ) -> Self {
        Self {
            title,
            source_id,
            dyn_id,
            length,
            track_count,
        }
    }
    pub fn id(&self) -> &Id {
        &self.dyn_id
    }
}

/// Standard `Playlist` struct. Does NOT own its tracks.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Playlist {
    pub metadata: PlaylistMetadata,
    pub tracks: TrackIdVec,
}

impl Playlist {
    pub fn new(metadata: PlaylistMetadata, tracks: TrackIdVec) -> Self {
        Self { metadata, tracks }
    }
    pub fn id(&self) -> &Id {
        self.metadata.id()
    }
    pub fn length(&self) -> usize {
        self.tracks.track_length()
    }
}

/// `Playlist` that owns all of its tracks. Does NOT change when global
/// tracklist is modified.
#[derive(Debug, Clone)]
pub struct OwnedPlaylist {
    pub metadata: PlaylistMetadata,
    pub tracks: TrackVec,
}
impl OwnedPlaylist {
    pub fn new(metadata: PlaylistMetadata, tracks: TrackVec) -> OwnedPlaylist {
        Self { metadata, tracks }
    }
    pub fn with_cache(
        metadata: PlaylistMetadata,
        track_ids: TrackIdVec,
        track_cache: &HashMap<Id, Track>,
    ) -> Self {
        let tracks = util::clone_tracks_from_cache(track_ids, &track_cache);
        Self { metadata, tracks }
    }
    pub fn unpack_to_playlist(self) -> (Playlist, TrackVec) {
        let track_ids = self.tracks.0.iter().map(|t| t.id().clone()).collect();
        let playlist = Playlist::new(self.metadata, TrackIdVec(track_ids));
        (playlist, self.tracks)
    }
    pub fn track_count(&self) -> usize {
        self.tracks.track_count()
    }
    pub fn total_time(&self) -> Duration {
        self.tracks.total_time()
    }
    pub fn contains_track(&self, track_id: &Id) -> bool {
        self.tracks
            .0
            .iter()
            .find(|track| track.id() == track_id)
            .is_some()
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Hash)]
pub struct Track {
    pub title: String,
    pub length: Duration,
    pub artist: Artist,
    pub album_kind: AlbumKind,
    pub source_id: Id,
    pub dyn_id: Id,
    pub download_url: Url,
    // default to not being unavailable
    #[serde(default)]
    pub unavailable: bool,
}

impl Track {
    pub fn from_playlist_track_json(ptj: PlaylistTrackJson) -> Self {
        let id = Id::new(Platform::Youtube, MediaType::Track, ptj.id);
        Self {
            title: ptj.title,
            length: Duration::from_secs(ptj.duration),
            artist: Artist::Community(ptj.channel),
            album_kind: AlbumKind::Unknown,
            source_id: id.clone(),
            dyn_id: id,
            download_url: ptj.url,
            unavailable: false,
        }
    }
    pub fn id(&self) -> &Id {
        &self.dyn_id
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Hash)]
pub struct Album {
    pub name: String,
    pub source_id: Id,
    pub dyn_id: Id,
    pub artists: Vec<String>,
    pub img_url: Url,
}
impl Album {
    pub fn id(&self) -> &Id {
        &self.dyn_id
    }
}

#[derive(Debug, Deserialize)]
// created on playlist initialization
pub struct PlaylistTrackJson {
    url: Url,
    title: String,
    duration: u64,
    channel: String,
    pub playlist_id: String,
    id: String,
}

#[derive(Debug, Deserialize)]
// created on track download
pub struct TrackDownloadJson {}

#[derive(Debug)]
pub struct DownloadTrackJson {}

// Stores a `Track`'s 'metadata.' mostly just used for gui buttons to only redraw the button when important information changes.
#[derive(Debug, Hash, Clone)]
pub struct TrackDisplayMetadata {
    pub downloaded: bool,
    pub downloading: bool,
    // needed to prevent unnecessary copying
    pub title: Arc<str>,
}

#[derive(Debug, Clone)]
pub struct TrackDownloadData {
    pub track: Track,
    pub progress: Option<f32>,
    pub download_size: Option<DataSize>,
    pub download_speed: Option<DataSize>,
    pub eta: Option<Duration>,
}
impl TrackDownloadData {
    pub fn only_track(track: Track) -> Self {
        Self {
            track,
            progress: None,
            download_size: None,
            download_speed: None,
            eta: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrackOrder {
    index_order: Vec<u64>,
}
impl TrackOrder {
    pub fn from_owned_playlist(playlist: &OwnedPlaylist) -> Self {
        Self::from_length(playlist.track_count() as u64)
    }
    pub fn from_length(length: u64) -> Self {
        TrackOrder {
            index_order: (0..=length - 1).collect(),
        }
    }
    pub fn length(&self) -> usize {
        self.index_order.len()
    }
    pub fn randomize(&mut self) {
        // get mut reference to the internal vec
        let slice = &mut self.index_order;
        // get some rng
        let mut rng = rand::rng();
        slice.shuffle(&mut rng);
    }
    pub fn order(&self) -> &Vec<u64> {
        &self.index_order
    }
    pub fn sort(&mut self) {
        self.index_order.sort_unstable();
    }
}

#[derive(Debug, Clone)]
pub struct Tracklist {
    order: TrackOrder,
    tracks: Arc<TrackVec>,
}
impl Tracklist {
    pub fn new(order: TrackOrder, tracks: TrackVec) -> anyhow::Result<Self> {
        // verify the length is the same between the track order and the tracks provided
        if order.length() != tracks.track_count() {
            return Err(anyhow!("Length of TrackOrder and tracks vec are not equal"));
        }
        Ok(Self {
            order,
            tracks: Arc::new(tracks),
        })
    }
    pub fn from_owned_playlist_ref(playlist: &OwnedPlaylist) -> Self {
        Self::new(
            TrackOrder::from_owned_playlist(&playlist),
            playlist.tracks.clone(),
        )
        .expect("Track order from playlist should have same length as playlist itself")
    }
    pub fn from_tracks_vec(tracks: TrackVec) -> Self {
        Self::new(TrackOrder::from_length(tracks.track_count() as u64), tracks)
            .expect("Track order from playlist should have same length as playlist itself")
    }
    pub fn iter(&self) -> impl Iterator<Item = &Track> {
        self.order
            .order()
            .iter()
            .map(|index| &self.tracks.0[*index as usize])
    }
    pub fn replace_tracks(&mut self, new_tracks: TrackVec) {
        self.tracks = Arc::new(new_tracks);
    }
    pub fn randomize_order(&mut self) {
        self.order.randomize();
    }
    pub fn sort(&mut self) {
        self.order.sort();
    }
    pub fn get_track_from_index(&self, index: usize) -> Option<&Track> {
        if index >= self.order.length() {
            None
        } else {
            Some(&self.tracks.0[index])
        }
    }
    /// Keep `Track` order and entries. Update all track entries from the master cache.
    pub fn refresh_tracks(&mut self, master_cache: &HashMap<Id, Track>) {
        let new_tracks = self
            .tracks
            .0
            .iter()
            .map(|t| {
                if let Some(mt) = master_cache.get(&t.id()) {
                    mt.clone()
                } else {
                    log::warn!("Track {t:?} not found in master cache");
                    t.clone()
                }
            })
            .collect();
        let track_vec = TrackVec(new_tracks);
        self.replace_tracks(track_vec);
    }
}

#[derive(Debug)]
pub struct PlaylistDownloadManager {
    tracklist: Tracklist,
    playlist_id: Id,
    cancel_token: CancellationToken,
    stop_flag: Arc<AtomicBool>,
    start_pos_flag: Arc<AtomicU64>,
    restart_flag: Arc<AtomicBool>,
    internal_t: watch::Sender<Option<Tracklist>>,
    internal_r: watch::Receiver<Option<Tracklist>>,
    dead: bool,
    running: bool,
}
impl PlaylistDownloadManager {
    pub fn new(tracklist: Tracklist, playlist_id: Id) -> Self {
        // create internal pair
        let (internal_t, internal_r) = watch::channel(None);
        // send first value
        internal_t.send(Some(tracklist.clone())).unwrap();

        Self {
            tracklist,
            playlist_id,
            cancel_token: CancellationToken::new(),
            stop_flag: Arc::new(AtomicBool::new(false)),
            start_pos_flag: Arc::new(AtomicU64::new(0)),
            restart_flag: Arc::new(AtomicBool::new(false)),
            internal_t,
            internal_r,
            dead: false,
            running: false,
        }
    }
    pub fn run(
        &mut self,
        // gui reply stream: directly gets track download start + progress
        gui_reply_stream: mpsc::Sender<Message>,
        // playlist sender: directly gets track download finish + playlist download finish
        playlist_sender: mpsc::Sender<PlaylistMessage>,
        process_sender: ProcessSender,
        bin_apps: BinApps,
        musicbrainz_client: MusicBrainzClient,
    ) {
        if self.dead() {
            return;
        }
        if self.running {
            log::warn!("cannot run same playlist manager twice");
        }
        self.running = true;

        // create mini task to map extractor lines to gui messages
        let (map_t, mut map_r) = mpsc::channel(100);
        let gui_reply_stream_clone = gui_reply_stream.clone();
        tokio::spawn(async move {
            while let Some((id, line)) = map_r.recv().await {
                match line {
                    ExtractorLineOut::DownloadProgress(data) => {
                        gui_reply_stream_clone
                            .send(Message::TrackDownloadStatus { id, data })
                            .await
                            .unwrap();
                    }
                    _ => {}
                }
            }
        });

        let playlist_id = self.playlist_id.clone();
        let stop_flag = self.stop_flag.clone();
        let stop_flag_clone = stop_flag.clone();
        let playlist_sender_clone = playlist_sender.clone();
        let gui_reply_stream_clone = gui_reply_stream.clone();
        let process_sender = process_sender.clone();
        let map_t = map_t.clone();
        let bin_apps = bin_apps.clone();
        let start_pos_flag = Arc::clone(&self.start_pos_flag);
        let restart_flag = Arc::clone(&self.restart_flag);

        // copy over internal receiver
        let mut internal_r = self.internal_r.clone();

        let async_block = async move {
            while internal_r.has_changed().unwrap_or(false) || restart_flag.load(Ordering::Relaxed)
            {
                log::info!("starting new loop in download");
                // pull the tracklist from the watch channel
                let tracklist = {
                    let t = internal_r.borrow_and_update().clone();
                    if let Some(t) = t {
                        t
                    } else {
                        log::info!("tracklist was None, breaking");
                        break;
                    }
                };

                // restart stop + restart flags
                stop_flag_clone.store(false, Ordering::Relaxed);
                restart_flag.store(false, Ordering::Relaxed);

                // run the playlist downloading logic
                log::info!("running playlist downloading logic lol");

                // if there's a custom start pos then use that
                let mut tracklist_iter = tracklist.iter();
                let start_pos = start_pos_flag.load(Ordering::Relaxed);
                if start_pos > 0 {
                    log::info!("Downloading playlist with custom index {start_pos}");
                    tracklist_iter.nth(start_pos as usize - 1);
                }

                for track in tracklist_iter {
                    // check to see if a stop was requested
                    if stop_flag_clone.load(Ordering::Relaxed) {
                        log::info!("breaking playlist download");
                        break;
                    }

                    // If this track is unavailable, don't try downloading it
                    if track.unavailable {
                        continue;
                    }

                    // check to see if this current track was already downloaded
                    let (downloaded_t, downloaded_r) = oneshot::channel();
                    // send the request
                    playlist_sender_clone
                        .send(PlaylistMessage::CheckTrackDownloaded {
                            id: track.id().clone(),
                            result_sender: downloaded_t,
                        })
                        .await
                        .unwrap();
                    if let Ok(result) = downloaded_r.await {
                        // check the result
                        if result {
                            // track was downloaded; skip it
                            continue;
                        }
                    }

                    // Track Download Start message
                    gui_reply_stream_clone
                        .send(Message::TrackDownloadStarted {
                            id: track.id().clone(),
                            data: TrackDownloadData::only_track(track.clone()),
                        })
                        .await
                        .unwrap();

                    log::info!("Downloading track {}..", track.title);
                    let response = download::download_track(
                        &track,
                        file::util::track_dir_path().unwrap(),
                        &musicbrainz_client,
                        track.id().to_string(),
                        bin_apps.clone(),
                        &process_sender,
                        &map_t,
                        &playlist_sender_clone,
                    )
                    .await;

                    // First, check if a updated track was provided
                    if let Some(track) = response.new_track {
                        log::info!("Found new match for track: {track:?}");
                        let _ = playlist_sender_clone
                            .send(PlaylistMessage::UpdateTrack {
                                playlist_id: None,
                                track,
                                audio_update_policy: PlaylistUpdatePolicy::None,
                                download_update_policy: response.download_update_policy,
                            })
                            .await;
                    }

                    // Then, check if there was an error downloading the track

                    if let Err(e) = &response.result {
                        log::info!("Track download failed: {e}");
                        // Track Download End message
                        // let _ = playlist_sender_clone
                        //     .send(PlaylistMessage::TrackDownloadDone {
                        //         id: track.id().clone(),
                        //         result: Err(e),
                        //     })
                        //     .await;
                        // continue;
                    }

                    // Track Download End message
                    playlist_sender_clone
                        .send(PlaylistMessage::TrackDownloadDone {
                            id: track.id().clone(),
                            result: response.result,
                        })
                        .await
                        .unwrap();
                }
            }
        };

        let cancel_token_clone = self.cancel_token.clone();
        let _ = tokio::spawn(async move {
            let stop_kind = tokio::select! {
                _ = cancel_token_clone.cancelled() => {DownloadEndType::Cancelled},
                _ = async_block => {if stop_flag.load(Ordering::Relaxed) {DownloadEndType::Stopped} else {DownloadEndType::Finished}},
            };

            log::info!("finished downloading");

            // Playlist Download End Message
            playlist_sender
                .send(PlaylistMessage::PlaylistDownloadDone {
                    success: if let DownloadEndType::Finished = stop_kind {
                        true
                    } else {
                        false
                    },
                    id: playlist_id,
                })
                .await
                .unwrap();
        });
    }
    pub fn stop(&mut self) {
        if self.dead() {
            return;
        }
        // send signal that no more tracks are coming
        self.internal_t.send(None).unwrap();
        // stop the current track download
        self.stop_flag.store(true, Ordering::Relaxed);
        self.dead = true;
    }
    pub fn cancel(&mut self) {
        if self.dead() {
            return;
        }
        self.dead = true;

        log::info!("Cancelling manager..");
        self.cancel_token.cancel();
    }
    pub fn get_playlist_id(&self) -> &Id {
        &self.playlist_id
    }
    pub fn restart(&mut self) {
        if self.dead() {
            return;
        }

        self.restart_flag.store(true, Ordering::Relaxed);
        // stop the current track download to prepare for the next
        self.stop_flag.store(true, Ordering::Relaxed);
    }
    pub fn restart_with_tracklist(&mut self, tracklist: Tracklist) {
        if self.dead() {
            return;
        }
        self.set_tracklist(tracklist);
        self.restart();
    }
    pub fn skip_to_index(&mut self, pos: u64) {
        if self.dead() {
            return;
        }
        if pos >= self.tracklist.order.length() as u64 {
            log::info!("failed to restart with start pos; greater than tracklist length");
            return;
        }

        self.start_pos_flag.store(pos, Ordering::Relaxed);
        self.restart();
    }
    fn dead(&self) -> bool {
        if self.dead {
            log::warn!("cannot run methods on dead playlist manager");
        }
        self.dead
    }
    fn current_pos(&self) -> u64 {
        self.start_pos_flag.load(Ordering::Relaxed)
    }
    fn set_tracklist(&mut self, tracklist: Tracklist) {
        self.tracklist = tracklist.clone();
        self.internal_t.send(Some(tracklist)).unwrap();
    }
    /// Replace tracklist while maintaining position. Triggers a restart.
    pub fn in_place_refresh(&mut self, master_cache: &HashMap<Id, Track>) {
        // 1. create new tracklist that is refreshed
        let mut new_tracklist = self.tracklist.clone();
        new_tracklist.refresh_tracks(master_cache);
        self.set_tracklist(new_tracklist);

        // 2. 'restart' at the same position to signal usage of new tracklist
        let current_pos = self.current_pos();
        self.skip_to_index(current_pos);
    }
}

pub struct PlaylistAudioManager {
    tracklist: Tracklist,
    playlist_id: Id,
    cancel_token: CancellationToken,
    restart_flag: Arc<AtomicBool>,
    internal_t: watch::Sender<Option<Tracklist>>,
    internal_r: watch::Receiver<Option<Tracklist>>,
    current_track_id: Arc<Mutex<Option<Id>>>,
    current_pos_arc: Arc<AtomicU64>,
    dead: bool,
    running: bool,
    start_index: Option<Arc<watch::Sender<Option<u64>>>>,
    audio_sender: Option<AudioSender>,
    playlist_sender: Option<PlaylistSender>,
    previous_until_valid_flag: Arc<AtomicBool>,
    stop_waiting_on_track_notify: Arc<Notify>,
    playing_flag: Arc<AtomicBool>,
    start_audio_looped: Arc<AtomicBool>,
    volume: Arc<AtomicF64>,
}
impl PlaylistAudioManager {
    pub fn new(playlist_id: Id, volume: f64, tracklist: Tracklist) -> Self {
        // create internal tracklist watch channel
        let (internal_t, internal_r) = watch::channel(None);
        // send first value
        internal_t.send(Some(tracklist.clone())).unwrap();

        Self {
            tracklist,
            playlist_id,
            cancel_token: CancellationToken::new(),
            restart_flag: Arc::new(AtomicBool::new(false)),
            previous_until_valid_flag: Arc::new(AtomicBool::new(false)),
            internal_t,
            internal_r,
            dead: false,
            running: false,
            current_track_id: Arc::new(Mutex::new(None)),
            current_pos_arc: Arc::new(AtomicU64::new(0)),
            audio_sender: None,
            start_index: None,
            playlist_sender: None,
            stop_waiting_on_track_notify: Arc::new(Notify::new()),
            playing_flag: Arc::new(AtomicBool::new(false)),
            start_audio_looped: Arc::new(AtomicBool::new(false)),
            volume: Arc::new(AtomicF64::new(volume)),
        }
    }
    pub fn run(
        &mut self,
        // gui reply stream: directly audio progress updates, audio starts, and audio ends
        gui_progress_sender: mpsc::Sender<Message>,
        // playlist sender: directly gets playlist playing finish
        playlist_sender: mpsc::Sender<PlaylistMessage>,
        audio_sender: mpsc::Sender<AudioMessage>,
        autoplay_first_track: bool,
    ) {
        if self.dead() {
            return;
        }
        if self.running {
            log::warn!("cannot run same playlist manager twice");
        }
        self.running = true;

        self.audio_sender = Some(audio_sender);
        self.playlist_sender = Some(playlist_sender.clone());

        // create the start index watch channel
        let (start_index_t, mut start_index_r) = watch::channel(None);
        let arc_start_index = Arc::new(start_index_t);
        self.start_index = Some(Arc::clone(&arc_start_index));

        // create mini task to map extractor lines to gui messages
        let (map_t, mut map_r) = mpsc::channel(100);
        let playlist_id = self.playlist_id.clone();
        let gui_progress_sender_clone = gui_progress_sender.clone();
        tokio::spawn({
            let playlist_id = playlist_id.clone();
            async move {
                while let Some((id, progress)) = map_r.recv().await {
                    let _ = gui_progress_sender_clone
                        .send(Message::TrackAudioProgress {
                            id,
                            progress,
                            maybe_playlist_id: Some(playlist_id.clone()),
                        })
                        .await;
                }
            }
        });

        let mut internal_r = self.internal_r.clone();

        // all the cloning
        let playlist_sender_clone = playlist_sender.clone();
        let gui_reply_stream_clone = gui_progress_sender.clone();
        let cancel_token = self.cancel_token.clone();
        let current_track_id = Arc::clone(&self.current_track_id);
        let audio_sender = self.audio_sender.clone().unwrap();
        let restart_flag = Arc::clone(&self.restart_flag);
        let current_pos_arc = Arc::clone(&self.current_pos_arc);
        let previous_until_valid_arc = Arc::clone(&self.previous_until_valid_flag);
        let stop_waiting_on_track_notify = Arc::clone(&self.stop_waiting_on_track_notify);
        let playing_flag = self.playing_flag.clone();
        let volume_arc = Arc::clone(&self.volume);

        // spawn async process
        tokio::spawn(async move {
            let mut first_pass = true;
            while internal_r.has_changed().unwrap_or(false) || restart_flag.load(Ordering::Relaxed)
            {
                log::info!("starting new loop in audio player");
                let tracklist = {
                    let t = internal_r.borrow_and_update().clone();
                    if let Some(t) = t {
                        t
                    } else {
                        log::info!("tracklist was None, breaking");
                        break;
                    }
                };

                // reset restart flag
                restart_flag.store(false, Ordering::Relaxed);

                // run the playlist downloading logic
                log::info!("running playlist playing logic lol");
                let mut current_pos: i64 = -1;
                let playlist_length = tracklist.order.length() as u64;

                // check if a specific position was requested
                if start_index_r.has_changed().unwrap_or(false) {
                    log::info!("start index has changed");
                    // get value and skip to that point in the tracklist
                    let start_pos = start_index_r.borrow_and_update();
                    if let Some(pos) = *start_pos
                        && pos > 0
                    {
                        log::info!("start index changed; index: {pos}");
                        current_pos = pos as i64 - 1;
                    }
                }
                while current_pos < playlist_length as i64 - 1 {
                    // advance the pos
                    current_pos += 1;
                    current_pos_arc.store(current_pos as u64, Ordering::Relaxed);
                    // get the current track
                    let playlist_loc = tracklist.order.index_order[current_pos as usize];
                    let track = &tracklist.tracks.0[playlist_loc as usize];

                    log::info!("[Track] On track {}", track.title);

                    // check to see if a stop was requested
                    if restart_flag.load(Ordering::Relaxed) {
                        log::info!("breaking playlist playing");
                        break;
                    }
                    // check to see if this current track was already downloaded
                    let (downloaded_t, downloaded_r) = oneshot::channel();
                    // send the request
                    if let Err(_) = playlist_sender_clone
                        .send(PlaylistMessage::CheckTrackDownloaded {
                            id: track.id().clone(),
                            result_sender: downloaded_t,
                        })
                        .await
                    {
                        break;
                    }

                    if let Ok(result) = downloaded_r.await {
                        // check the result
                        let search_previous = previous_until_valid_arc.load(Ordering::Relaxed);
                        if !result {
                            if search_previous && current_pos == 0 {
                                // couldn't find downloaded track before; giving up
                                log::info!("Failed to find previous track that was downloaded");
                                previous_until_valid_arc.store(false, Ordering::Relaxed);
                            } else if search_previous {
                                // go up the tree and hope something is found (skipping 2 b/c on track start
                                // pos increments by one)
                                current_pos -= 2;
                                continue;
                            } else {
                                // check if this playlist is being downloaded
                                let (tx, rx) = oneshot::channel();
                                let _ = playlist_sender
                                    .send(PlaylistMessage::IfPlaylistDownloadingWait {
                                        playlist_id: playlist_id.clone(),
                                        track_id_to_wait: track.id().clone(),
                                        result_sender: tx,
                                    })
                                    .await;
                                let result = rx.await;
                                match result {
                                    Err(_) => {
                                        log::error!(
                                            "an error occured while checking playlist downloading status"
                                        );
                                        continue;
                                    }
                                    Ok(result) => match result {
                                        None => {
                                            // track is not downloaded; skip it
                                            // (and downloader is not active)
                                            log::info!(
                                                "Track {} skipped: not downloaded",
                                                track.title
                                            );
                                            continue;
                                        }
                                        Some(rx) => {
                                            // send request to playlist for this track to download next
                                            let (rt, rr) = oneshot::channel();

                                            let _ = playlist_sender
                                                .send(PlaylistMessage::SelectDownloadIndex {
                                                    playlist_id: playlist_id.clone(),
                                                    index: current_pos as u64,
                                                    result_sender: rt,
                                                })
                                                .await;
                                            let req_r = rr.await;
                                            if let Err(_) = req_r {
                                                log::info!(
                                                    "An error occured while waiting for track download request"
                                                );
                                            }

                                            log::info!(
                                                "Waiting for track: {} to download",
                                                track.title
                                            );
                                            // reset the notify
                                            stop_waiting_on_track_notify.notified().now_or_never();

                                            let result = tokio::select! {
                                                recv_result = rx => {
                                                    // do gross error mapping
                                                    recv_result.map_err(anyhow::Error::from).and_then(|inner| inner.map_err(anyhow::Error::from))
                                                },
                                                _ = stop_waiting_on_track_notify.notified() => {
                                                    Err(anyhow!("Download wait skipped"))
                                                }
                                            };
                                            match result {
                                                Ok(_) => {
                                                    // everything was ok; continue as normal
                                                }
                                                Err(_) => {
                                                    // something went wrong (ie. cancelled)
                                                    // continue
                                                    continue;
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        } else if search_previous {
                            log::info!("Found previous track that was downloaded");
                            previous_until_valid_arc.store(false, Ordering::Relaxed);
                        }
                    }

                    log::info!("Playing track {}..", track.title);
                    // audio playing logic
                    let start_paused = first_pass && !autoplay_first_track;
                    // immediately change first pass
                    first_pass = false;
                    let audio_config =
                        AudioConfig::new(start_paused, volume_arc.load(Ordering::Relaxed));
                    let (end_t, end_r) = oneshot::channel();

                    // Track Audio Start message
                    let _ = gui_reply_stream_clone
                        .send(Message::TrackAudioStart {
                            id: track.id().clone(),
                            maybe_playlist_id: Some(playlist_id.clone()),
                            start_paused,
                        })
                        .await;

                    let audio_message = AudioMessage::PlayAudio {
                        id: track.id().clone(),
                        audio_config,
                        progress_sender: map_t.clone(),
                        on_end: end_t,
                        on_loop: playlist_sender.clone(),
                        maybe_playlist_id: Some(playlist_id.clone()),
                    };

                    playing_flag.store(true, Ordering::Relaxed);

                    // send the request
                    let _ = audio_sender.send(audio_message).await;

                    // update the current track id so it can be controlled from the outside
                    {
                        let mut guard = current_track_id.lock();
                        *guard = Some(track.id().clone());
                    }

                    // play audio unless cancelled (audio mgr shut down)
                    tokio::select! {
                        _ = cancel_token.cancelled() => {
                            log::info!("Playlist audio manager cancelled");
                            break;
                        }
                        _ = end_r => {
                            log::info!("Track finished in mgr.");
                            // reset current track
                            let mut guard = current_track_id.lock();
                            *guard = None;
                        }
                    }

                    // this track ended
                    let _ = gui_reply_stream_clone
                        .send(Message::TrackAudioEnd {
                            id: track.id().clone(),
                            maybe_playlist_id: Some(playlist_id.clone()),
                        })
                        .await;

                    playing_flag.store(false, Ordering::Relaxed);
                }
            }
            // end of while loop; management finished
            let _ = playlist_sender
                .send(PlaylistMessage::PlaylistAudioManagementDone { id: playlist_id })
                .await;
        });
    }
    // Only cancel exists here, as there's no point in waiting for the audio to stop playing
    pub fn cancel(&mut self) {
        if self.dead() {
            return;
        }
        log::info!("Cancelling manager..");
        self.stop_waiting_on_track_notify.notify_one();
        self.cancel_token.cancel();
        // stop current track
        self.stop_current_track();
        self.dead = true;
    }
    pub fn get_playlist_id(&self) -> &Id {
        &self.playlist_id
    }
    pub fn restart(&mut self) {
        if self.dead() {
            return;
        }
        self.restart_flag.store(true, Ordering::Relaxed);
        self.stop_waiting_on_track_notify.notify_one();
        self.stop_current_track();
    }
    pub fn stop_current_track(&mut self) {
        if self.dead() {
            return;
        }

        if let Some(sender) = &self.audio_sender {
            let track_id = {
                let guard = self.current_track_id.lock();
                guard.clone()
            };
            if let Some(track_id) = track_id {
                let sender_clone = sender.clone();
                tokio::spawn(async move {
                    let (tx, _) = oneshot::channel();
                    let _ = sender_clone
                        .clone()
                        .send(AudioMessage::StopAudio {
                            id: track_id,
                            result: tx,
                        })
                        .await;
                });
            }
        }
    }
    pub fn restart_with_tracklist(&mut self, tracklist: Tracklist) {
        if self.dead() {
            return;
        }

        self.set_tracklist(tracklist);
        self.restart();
    }
    pub fn pause_current_track(&mut self) {
        if self.dead() {
            return;
        }

        if let Some(sender) = &self.audio_sender {
            // get the current track id if it exists
            let track_id: Option<Id> = {
                let guard = self.current_track_id.lock();
                guard.clone()
            };
            if let Some(track_id) = track_id {
                let sender_clone = sender.clone();
                tokio::spawn(async move {
                    let (tx, _) = oneshot::channel();
                    let _ = sender_clone
                        .clone()
                        .send(AudioMessage::PauseAudio {
                            id: track_id,
                            result: tx,
                        })
                        .await;
                });
            }
        }
    }
    pub fn resume_current_track(&mut self) {
        if self.dead() {
            return;
        }

        if let Some(sender) = &self.audio_sender {
            // get the current track id if it exists
            let track_id: Option<Id> = {
                let guard = self.current_track_id.lock();
                guard.clone()
            };
            if let Some(track_id) = track_id {
                let sender_clone = sender.clone();
                tokio::spawn(async move {
                    let (tx, _) = oneshot::channel();
                    let _ = sender_clone
                        .clone()
                        .send(AudioMessage::ResumeAudio {
                            id: track_id,
                            result: tx,
                        })
                        .await;
                });
            }
        }
    }
    pub fn skip_to_index(&mut self, index: u64) {
        if self.dead() {
            return;
        }

        // change the start index and 'restart' the playlist
        // check to make sure its in the bounds though
        let length = self.tracklist.order.length() as u64;
        if index < length
            && let Some(start_pos) = &self.start_index
        {
            let _ = start_pos.send(Some(index));
            self.restart();
        } else if index >= length {
            // just end the playlist
            self.cancel();
        }
    }
    pub fn skip_current_track(&mut self) {
        // just end this track
        self.stop_current_track();
    }
    pub fn previous_current_track(&mut self) {
        // get the current index and skip to the previous one
        let mut current_pos = self.current_pos();
        if current_pos == 0 {
            current_pos = 1
        }
        log::info!("going to pos: {}", current_pos - 1);
        // set the flag to not stop until a downloaded track is found (or the start)
        self.previous_until_valid_flag
            .store(true, Ordering::Relaxed);
        self.skip_to_index(current_pos - 1);
    }
    pub fn get_current_track(&self) -> Option<Track> {
        // try to find the current track being played
        let current_pos = self.current_pos();
        self.tracklist
            .tracks
            .0
            .get(self.tracklist.order.index_order[current_pos as usize] as usize)
            .cloned()
    }
    pub fn loaded_track(&self) -> bool {
        self.playing_flag.load(Ordering::Relaxed)
    }
    pub fn set_audio_loop(&self, loop_audio: bool) {
        // set the flag for future tracks
        self.start_audio_looped.store(loop_audio, Ordering::Relaxed);
    }
    /// updates the manager's internal volume. Note: it does not update
    /// any current track's volume.
    pub fn update_volume(&mut self, volume: f64) {
        self.volume.store(volume, Ordering::Relaxed);
    }
    fn dead(&self) -> bool {
        if self.dead {
            log::warn!("cannot run methods on dead playlist manager");
        }
        self.dead
    }
    fn current_pos(&self) -> u64 {
        self.current_pos_arc.load(Ordering::Relaxed)
    }
    fn set_tracklist(&mut self, tracklist: Tracklist) {
        self.tracklist = tracklist.clone();
        self.internal_t.send(Some(tracklist)).unwrap();
    }
    /// Replace tracklist while maintaining position. Triggers a restart.
    pub fn in_place_refresh(&mut self, master_cache: &HashMap<Id, Track>) {
        // 1. create new tracklist that is refreshed
        let mut new_tracklist = self.tracklist.clone();
        new_tracklist.refresh_tracks(master_cache);
        self.set_tracklist(new_tracklist);

        // 2. 'restart' at the same position to signal usage of new tracklist
        let current_pos = self.current_pos();
        self.skip_to_index(current_pos);
    }
}
