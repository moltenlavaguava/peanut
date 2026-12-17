use iced::event::{self, Status};
use iced::{Element, Subscription, Task, Theme, widget};
use indexmap::IndexMap;
use peanut_gui_utils::styler::Styler;
use peanut_gui_utils::util::animating::{Animatible, ButtonMouseData};
use std::collections::{HashMap, HashSet, VecDeque};
use tokio::sync::{mpsc, oneshot};
use url::Url;

use crate::service::gui::message::Message;
use crate::service::gui::structs::{
    GeneralCache, GuiCommunication, GuiManagement, GuiSettings, HomeAlbumsWidgetData,
    HomePlaylistsWidgetData, HomeTracksWidgetData, IdCounter, PlaylistInitData, PlaylistInitId,
    PlaylistInitIdCounter, PlaylistRenderData, TaskId,
};
use crate::service::id::structs::Id;
use crate::service::playlist::PlaylistSender;
use crate::service::playlist::enums::PlaylistMessage;
use crate::util::sync::ReceiverHandle;
use builders::{home, player};
use enums::{EventMessage, Page};

mod builders;
pub mod enums;
pub mod logging;
mod manage;
pub mod message;
mod modal;
pub mod structs;
mod util;
mod widget_utils;

const RECENT_PLAYLIST_SIZE: usize = 3;
const ALBUM_DISPLAY_SIZE: usize = 3;

pub struct App {
    communication: GuiCommunication,
    management: GuiManagement,
    settings: GuiSettings,
    home_playlists_widget_data: HomePlaylistsWidgetData,
    home_tracks_widget_data: HomeTracksWidgetData,
    home_albums_widget_data: HomeAlbumsWidgetData,
    general_cache: GeneralCache,
    playlist_render_data: IndexMap<Id, PlaylistRenderData>,
    playlist_init_data: IndexMap<PlaylistInitId, PlaylistInitData>,

    styler: Styler,

    // Animation data
    button_anim_data: HashMap<widget::Id, ButtonMouseData>,
}

#[derive(Clone)]
struct GuiFlags {
    id_counter: IdCounter,
    event_receiver: ReceiverHandle<EventMessage>,
    playlist_sender: PlaylistSender,
    log_rx: ReceiverHandle<Message>,
}

impl App {
    fn new(flags: GuiFlags) -> (Self, Task<Message>) {
        let playlist_sender_clone = flags.playlist_sender.clone();

        // setup active tasks for logging
        let mut active_tasks = HashMap::new();
        active_tasks.insert(flags.log_rx.id(), flags.log_rx);

        let communication = GuiCommunication {
            playlist_sender: flags.playlist_sender,
            active_tasks,
            event_bus: flags.event_receiver,
        };
        let management = GuiManagement {
            id_counter: flags.id_counter,
            playlist_init_id_counter: PlaylistInitIdCounter::new(),
            current_page: Page::Home,
        };
        let home_playlists_widget_data = HomePlaylistsWidgetData::default();
        let home_tracks_widget_data = HomeTracksWidgetData::default();
        let home_albums_widget_data = HomeAlbumsWidgetData::default();
        let general_cache = GeneralCache {
            all_albums: Vec::new(),
            all_tracks: Vec::new(),
            downloaded_tracks: HashSet::new(),
            downloading_track_data: IndexMap::new(),
            all_playlist_metadata: Vec::new(),
            recent_playlists: VecDeque::with_capacity(RECENT_PLAYLIST_SIZE),
            active_modal: None,
        };
        let settings = GuiSettings { volume: 1.0 };
        let playlist_render_data = IndexMap::new();
        let playlist_init_data = IndexMap::new();

        let theme = Theme::Dark;
        let styler = Styler::new(theme);

        // create font
        let icon_font_data = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fonts/peanuticons.ttf"
        ));

        iced::font::load(icon_font_data).map(Message::IconFontLoaded);

        (
            Self {
                communication,
                management,
                home_playlists_widget_data,
                home_tracks_widget_data,
                home_albums_widget_data,
                general_cache,
                settings,
                playlist_render_data,
                playlist_init_data,
                styler,
                button_anim_data: HashMap::new(),
            },
            Task::perform(
                util::request_downloaded_tracks(playlist_sender_clone),
                |maybe_tracks| {
                    if let Ok(tracks) = maybe_tracks {
                        Message::DownloadedTracklistReceived(tracks)
                    } else {
                        Message::DownloadedTracklistReceived(HashSet::new())
                    }
                },
            ),
        )
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        manage::update::update(self, message)
    }

    fn view(&self) -> Element<'_, Message> {
        let context = self.animation_context(&self.styler);

        match self.management.current_page {
            Page::Home => home(&self, &self.styler, &context),
            Page::Player { playlist_id: _ } => player(&self, &self.styler, &context),
        }
    }
    fn subscription(&self) -> Subscription<Message> {
        let bus = self.communication.event_bus.watch(
            |_id, msg| Message::EventRecieved(msg),
            |_id| Message::EventBusClosed,
        );
        let tasks = Subscription::batch(
            self.communication
                .active_tasks
                .values()
                .map(|handle| handle.watch(|_id, msg| msg, |id| Message::TaskFinished(id))),
        );
        let event = event::listen_with(|event, status, _id| {
            if let Status::Ignored = status {
                Some(Message::SystemEvent(event))
            } else {
                None
            }
        });
        Subscription::batch(vec![bus, tasks, event])
    }
    fn theme(&self) -> Theme {
        self.styler.theme().clone()
    }
}

impl<'a> Animatible<'a, widget::Id> for App {
    fn button_data(&self) -> &HashMap<widget::Id, ButtonMouseData> {
        &self.button_anim_data
    }

    fn button_data_mut(&mut self) -> &mut HashMap<widget::Id, ButtonMouseData> {
        &mut self.button_anim_data
    }
}

/// Handles GUI processing.
pub struct GuiService {
    // shutdown_token: Option<CancellationToken>,
}

impl GuiService {
    /// Creates the GuiService.
    pub fn new() -> Self {
        GuiService {
            // shutdown_token: Some(shutdown_token),
        }
    }
    pub fn start_loop(
        &self,
        playlist_sender: PlaylistSender,
        event_bus_rx: mpsc::Receiver<EventMessage>,
        log_rx: mpsc::UnboundedReceiver<String>,
    ) -> iced::Result {
        let mut id_counter = IdCounter::new();
        let event_recv_id = id_counter.next();
        let log_rx = ReceiverHandle::new_unbounded(id_counter.next(), log_rx).map(Message::Log);

        let flags = GuiFlags {
            playlist_sender,
            id_counter,
            event_receiver: ReceiverHandle::new(event_recv_id, event_bus_rx),
            log_rx,
        };

        let application =
            iced::application(move || App::new(flags.clone()), App::update, App::view)
                .subscription(App::subscription)
                .theme(App::theme)
                .title("peanut")
                .exit_on_close_request(true);

        application.run()
    }
}

// helper methods
async fn submit_playlist_url(
    task_id: TaskId,
    playlist_init_id: PlaylistInitId,
    url: Url,
    sender: PlaylistSender,
) -> Message {
    log::info!("submitting playlist url..");
    // create oneshot channel to get progress update from
    let (tx, rx) = oneshot::channel();

    let _ = sender
        .send(PlaylistMessage::InitializePlaylist {
            url,
            playlist_init_id,
            reply_stream: tx,
        })
        .await;

    match rx.await {
        Ok(raw_recv) => {
            log::info!("Sending playlist init task started msg");
            let handle = ReceiverHandle::new(task_id, raw_recv);
            Message::PlaylistInitTaskStarted(task_id, playlist_init_id, handle)
        }
        Err(e) => {
            log::error!("error occured when submitting playlist url: {e}");
            Message::None
        }
    }
}
