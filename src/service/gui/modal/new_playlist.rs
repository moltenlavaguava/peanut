use std::time::Duration;

use iced::{
    Element, Length, Padding, Task,
    task::Handle,
    widget::{column, container, row, space},
};
use peanut_gui_utils::{
    styler::{AbstractWidget, Styler},
    util::animating::{AnimationContext, animate_button},
};
use url::Url;

use crate::{
    service::gui::{
        App,
        message::Message,
        modal::{AbstractModalMessage, Modalable},
    },
    unique_id,
};

#[derive(Debug, Clone)]
pub enum NewPlaylistModalMsg {
    UrlTextUpdate(String),
    PlaylistURLError(String),
    RemoveError,
    // Make sure the url is valid, and if it is, close the modal
    CheckSubmitURL,
}

/// Simple alias for easier typing
type LocalMessage = NewPlaylistModalMsg;

#[derive(Debug, Clone)]
pub struct NewPlaylistModal {
    url_text: String,
    url_error: Option<String>,
    error_timer_handle: Option<Handle>,
}
impl Modalable<App, Message> for NewPlaylistModal {
    type Msg = NewPlaylistModalMsg;

    fn view<'a>(
        &'a self,
        _app: &'a App,
        styler: &Styler,
        context: &AnimationContext<'a, iced::widget::Id>,
    ) -> Element<'a, AbstractModalMessage<Self::Msg, Message>> {
        // stylers
        let ts = styler.text();
        let tis = styler.text_input();

        // build new playlist modal
        let title = ts.title("New Playlist").build();
        let playlist_url_box = tis
            .default("Youtube Playlist URL", &self.url_text)
            .map(|ti| {
                ti.on_input(|s| LocalMessage::UrlTextUpdate(s))
                    .on_paste(|s| LocalMessage::UrlTextUpdate(s))
                    .on_submit(LocalMessage::CheckSubmitURL)
            })
            .build()
            .map(|m| AbstractModalMessage::Local(m));

        let mut playlist_data = column![playlist_url_box];
        if let Some(et) = &self.url_error {
            playlist_data = playlist_data.push(ts.error(format!("Error: {}", et)))
        } else {
            playlist_data = playlist_data.push(ts.error(""))
        }

        let playlist_submit = animate_button(
            |s| {
                s.button()
                    .default_text("Submit")
                    .full()
                    .map(|b| b.on_press(AbstractModalMessage::Local(LocalMessage::CheckSubmitURL)))
            },
            context.button(unique_id!()),
        );

        let cancel = animate_button(
            |s| {
                s.button()
                    .secondary_text("Cancel")
                    .full()
                    .map(|b| b.on_press(AbstractModalMessage::Global(Message::HideModal)))
            },
            context.button(unique_id!()),
        );

        let buttons_row = row![space().width(Length::Fill), cancel, playlist_submit].spacing(10);
        container(column![title, playlist_data, buttons_row].spacing(10.0))
            .width(Length::Fixed(400.0))
            .padding(Padding::new(20.0))
            .into()
    }

    fn update(
        &mut self,
        _app: &mut App,
        message: Self::Msg,
    ) -> iced::Task<AbstractModalMessage<Self::Msg, Message>> {
        match message {
            NewPlaylistModalMsg::UrlTextUpdate(s) => {
                self.url_text = s;
                Task::none()
            }
            NewPlaylistModalMsg::CheckSubmitURL => {
                // check 1: make sure this is a valid URL
                match Url::parse(&self.url_text) {
                    Ok(u) => {
                        // check 2: make sure url is valid youtube url
                        if !matches!(u.domain(), Some(d) if d == "www.youtube.com" || d == "www.youtu.be")
                        {
                            return Task::done(LocalMessage::PlaylistURLError(String::from(
                                "Input (probably) isn't a valid YT URL",
                            )))
                            .map(AbstractModalMessage::Local);
                        }
                        // check 3: make sure we're on 'playlist' and not 'watch'
                        if u.path() != "/playlist" {
                            return Task::done(LocalMessage::PlaylistURLError(String::from(
                                "Only playlist URLs are accepted currently :(",
                            )))
                            .map(AbstractModalMessage::Local);
                        }
                    }
                    Err(_) => {
                        return Task::done(LocalMessage::PlaylistURLError(String::from(
                            "Failed to parse URL",
                        )))
                        .map(AbstractModalMessage::Local);
                    }
                };
                Task::batch(vec![
                    Task::done(Message::PlaylistURLSubmit(self.url_text.clone()))
                        .map(AbstractModalMessage::Global),
                    Task::done(Message::HideModal).map(AbstractModalMessage::Global),
                ])
            }
            NewPlaylistModalMsg::PlaylistURLError(e) => {
                self.url_error = Some(e);
                // if there was previously a timer remove it
                if let Some(h) = &mut self.error_timer_handle {
                    h.abort();
                }
                // start delay to remove error
                let (t, h) = Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_secs(3)).await;
                        NewPlaylistModalMsg::RemoveError
                    },
                    AbstractModalMessage::Local,
                )
                .abortable();
                self.error_timer_handle = Some(h);
                t
            }
            NewPlaylistModalMsg::RemoveError => {
                self.url_error = None;
                self.error_timer_handle = None;
                Task::none()
            }
        }
    }
}

impl NewPlaylistModal {
    pub fn new() -> Self {
        Self {
            url_text: String::new(),
            url_error: None,
            error_timer_handle: None,
        }
    }
}
