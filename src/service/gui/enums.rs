use std::collections::HashMap;

use tokio::sync::mpsc;

use crate::service::{
    id::structs::Id,
    playlist::{
        enums::TrackDownloadError,
        structs::{Album, PlaylistMetadata, Track},
    },
};

#[derive(Debug, Clone)]
pub enum Action {
    // In the player menu, the home button was activated.
    Home,
    DownloadPlaylist { playlist_id: Id },
    StopPlaylistDownload { playlist_id: Id },
    OrganizePlaylist { playlist_id: Id },
    ShufflePlaylist { playlist_id: Id },
    PreviousTrack { playlist_id: Id },
    ResumeTrack { playlist_id: Id },
    PauseTrack { playlist_id: Id },
    NextTrack { playlist_id: Id },
    LoopTrack { playlist_id: Id },
    PlayTrack { playlist_id: Id, track_index: u64 },
    SeekAudio { playlist_id: Id, progress: f32 },
    StopSeekingAudio { playlist_id: Id },
    SetVolume { volume: f64 },
}

// represents each possible major page the gui can be
#[derive(Debug, Clone)]
pub enum Page {
    Home,
    Player { playlist_id: Id },
}

// represents possible downloading states
#[derive(Debug, Clone)]
pub enum DownloadState {
    Idle,
    Downloding,
    StopPending,
}

#[derive(Debug, Clone)]
pub enum PlayingState {
    Playing,
    Paused,
    Seeking,
    Unloaded,
    None,
}

// for app-wide messages (usually more important)
#[derive(Debug, Clone)]
pub enum EventMessage {
    InitialPlaylistsInitalized(Vec<PlaylistMetadata>),
    DownloadedAlbumsReceived(HashMap<Id, Album>),
    // A single track has downloaded. Given: the id of the track.
    // This is an EventMessage because it is generally independent of a playlist.
    TrackDownloadFinished {
        id: Id,
        result: Result<(), TrackDownloadError>,
    },
    AlbumDataDownloaded {
        album: Album,
    },
    TrackUpdated {
        track: Track,
    },
    TrackCacheUpdated {
        tracks_added: Option<HashMap<Id, Track>>,
        tracks_removed: Option<Vec<Id>>,
    },
}

pub type EventSender = mpsc::Sender<EventMessage>;
