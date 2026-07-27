use crate::service::gui::enums::{Action, PlayingState};
use crate::service::gui::message::Message;
use crate::service::{gui::structs::PlaylistRenderData, id::structs::Id};
use iced::widget::{Button, container, row};
use iced::{Alignment, Length};
use indexmap::IndexMap;
use peanut_gui_utils::icons::{self, IconChar};
use peanut_gui_utils::styler::{AbstractButton, AbstractNotification, AbstractWidget, Styler};

pub fn playing_notification<'a>(
    playlist_render_data: &'a PlaylistRenderData,
    styler: &Styler<'a>,
) -> AbstractNotification<'a, Message> {
    let current_track_text = match &playlist_render_data.current_track {
        Some(t) => &t.title,
        None => "",
    }; // build content for notification
    let title = if let PlayingState::Unloaded = playlist_render_data.playing_state {
        format!(
            "{} (unloaded, press X)",
            &playlist_render_data.owned_playlist.metadata.title
        )
    } else {
        format!(
            "{} ({})",
            current_track_text, &playlist_render_data.owned_playlist.metadata.title
        )
    };
    let progress = playlist_render_data.playing_track_progress.progress() * 100.0;

    fn build_button<'a>(
        icon: IconChar,
        styler: &Styler<'a>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let bs = styler.button();
        let ts = styler.text();
        bs.invisible(ts.default(icon).icon().map(|t| t.size(20.0)))
    }

    let mut previous = build_button(icons::PREVIOUS, styler);
    let mut next = build_button(icons::SKIP, styler);

    if !matches!(playlist_render_data.playing_state, PlayingState::Unloaded) {
        previous = previous.map(|b| {
            b.on_press(Message::Action(Action::PreviousTrack {
                playlist_id: playlist_render_data.owned_playlist.metadata.id().clone(),
            }))
        });
        next = next.map(|b| {
            b.on_press(Message::Action(Action::NextTrack {
                playlist_id: playlist_render_data.owned_playlist.metadata.id().clone(),
            }))
        });
    }

    let (play_icon, play_msg) = if let PlayingState::Playing = playlist_render_data.playing_state {
        (
            icons::PAUSE,
            Some(Message::Action(Action::PauseTrack {
                playlist_id: playlist_render_data.owned_playlist.metadata.id().clone(),
            })),
        )
    } else if matches!(playlist_render_data.playing_state, PlayingState::Paused)
        || matches!(playlist_render_data.playing_state, PlayingState::Seeking)
    {
        (
            icons::PLAY,
            Some(Message::Action(Action::ResumeTrack {
                playlist_id: playlist_render_data.owned_playlist.metadata.id().clone(),
            })),
        )
    } else {
        (icons::PLAY, None)
    };

    let mut play = build_button(play_icon, styler);
    if let Some(m) = play_msg {
        play = play.map(|b| b.on_press(m))
    }

    let actions = container(row![previous, play, next])
        .width(Length::Fill)
        .align_x(Alignment::Center);

    // add on hover functionality for stopping
    let stop = container(build_button(icons::CROSS, styler).map(|b| {
        b.on_press(Message::StopPlaylist {
            playlist_id: playlist_render_data.playlist_id.clone(),
        })
    }))
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::End)
    .align_y(Alignment::Start);

    styler
        .notification()
        .text_progress_buttons(title, 0.0..=100.0, progress, actions)
        .hover_content(stop)
}

pub fn playing_notification_list<'a>(
    playlist_render_data: &'a IndexMap<Id, PlaylistRenderData>,
    styler: &Styler<'a>,
) -> Vec<AbstractNotification<'a, Message>> {
    playlist_render_data
        .iter()
        .map(|(_, rdata)| playing_notification(rdata, styler))
        .collect()
}
