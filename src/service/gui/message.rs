use std::collections::HashSet;

use iced::{
    Event,
    widget::{self, scrollable::Viewport},
};
use peanut_gui_utils::util::animating::ButtonChangeID;

use crate::{
    service::{
        audio::structs::AudioProgress,
        gui::{
            enums::{Action, EventMessage},
            modal::ModalMessage,
            structs::{PlaylistInitId, TaskId},
        },
        id::structs::Id,
        playlist::{
            enums::PlaylistInitStatus,
            structs::{OwnedPlaylist, PlaylistMetadata, TrackDownloadData, Tracklist},
        },
    },
    util::sync::ReceiverHandle,
};

#[derive(Debug, Clone)]
pub enum Message {
    // Events piped from iced's generic event receiver. handles stuff like keyboard actions.
    SystemEvent(Event),
    // Playlist url button submitted (in modal).
    PlaylistURLSubmit(String),
    NewPlaylist,
    // General event received. Provides message.
    EventRecieved(EventMessage),
    // Event bus closed.
    EventBusClosed,
    // Task finished. Provides id.
    TaskFinished(TaskId),
    TrackSearchTextEdit {
        playlist_id: Id,
        search_text: String,
    },
    // A playlist init task started. Provides the id and the receiver handle relevant to the task.
    PlaylistInitTaskStarted(TaskId, PlaylistInitId, ReceiverHandle<Message>),
    // A playlist was selected to be loaded. Provides the selected playlist's metadata.
    PlaylistSelect(PlaylistMetadata),
    // A playlist that was selected received `OwnedPlaylist` data to render.
    PlaylistSelectAccepted(OwnedPlaylist),
    // The list of tracks that was downloaded before the program started. Given: the list of track ids
    DownloadedTracklistReceived(HashSet<Id>),
    // A playlist download request succeeded and caused a playlist to start downloading. Provided: the playlist Id and its ReceiverHandle for information.
    DownloadPlaylistStarted {
        id: Id,
        receiver_handle: ReceiverHandle<Message>,
    },
    // A playlist download request was received and started, but it hasn't actually stopped yet. Provided: the playlist id.
    PlaylistDownloadCancelStarted {
        id: Id,
    },
    // fired when new track info is received for a playlist init
    PlaylistInitStatus {
        status: PlaylistInitStatus,
        id: PlaylistInitId,
    },
    // A single track download started. Given: the id of the track.
    TrackDownloadStarted {
        id: Id,
        data: TrackDownloadData,
    },
    // The status for a single track download updated. Provided: the id of the track and the download data.
    TrackDownloadStatus {
        id: Id,
        data: TrackDownloadData,
    },
    // A playlist download ended. Provided: the playlist Id.
    DownloadPlaylistEnded {
        id: Id,
    },
    // A playlist tracklist updated. Provided: the playlist id and the list.
    PlaylistOrderUpdated {
        id: Id,
        tracklist: Tracklist,
    },
    // A track's audio progressed. Provided: the track id and the progress.
    TrackAudioProgress {
        id: Id,
        maybe_playlist_id: Option<Id>,
        progress: AudioProgress,
    },
    // A track started playing its audio.
    TrackAudioStart {
        id: Id,
        maybe_playlist_id: Option<Id>,
        start_paused: bool,
    },
    // A track finished playing its audio.
    TrackAudioEnd {
        id: Id,
        maybe_playlist_id: Option<Id>,
    },
    TrackAudioResumeResult {
        playlist_id: Id,
    },
    TrackAudioPauseResult {
        playlist_id: Id,
    },
    TrackAudioSkipResult {
        playlist_id: Id,
    },
    TrackAudioPreviousResult {
        playlist_id: Id,
    },
    // A generic message for when a task starts. Provided: the handle for the task.
    TaskStarted {
        handle: ReceiverHandle<Message>,
    },
    PlayPlaylistEnded {
        playlist_id: Id,
    },
    PlayTrackResult {
        playlist_id: Option<Id>,
    },
    SetPlaylistLoopPolicyResult {
        playlist_id: Id,
    },
    TrackLooped {
        maybe_playlist_id: Option<Id>,
        track_id: Id,
    },
    TracklistScrolled {
        playlist_id: Id,
        scrollable_viewport: Viewport,
    },
    HomeTracksScrolled {
        scrollable_viewport: Viewport,
    },
    HomeAlbumsScrolled {
        scrollable_viewport: Viewport,
    },
    HomePlaylistsScrolled {
        scrollable_viewport: Viewport,
    },
    SetGlobalVolumeResult,
    // An action was performed. Usually occurs when the user triggers something.
    Action(Action),
    // A special message for when nothing should happen
    None,
    RemovePlaylistInitData {
        init_id: PlaylistInitId,
    },
    StopPlaylist {
        playlist_id: Id,
    },
    ManualPlaylistEnded {
        playlist_id: Id,
    },
    ModalMessage(ModalMessage),
    HideModal,
    Test,
    // The icon font loaded at the start.
    IconFontLoaded(Result<(), iced::font::Error>),
    /// Message for providing log messages to the gui.
    Log(String),
    ButtonMouseData(ButtonChangeID<widget::Id>),
}

impl From<ModalMessage> for Message {
    fn from(value: ModalMessage) -> Self {
        Message::ModalMessage(value)
    }
}
impl From<ButtonChangeID<widget::Id>> for Message {
    fn from(value: ButtonChangeID<widget::Id>) -> Self {
        Message::ButtonMouseData(value)
    }
}
