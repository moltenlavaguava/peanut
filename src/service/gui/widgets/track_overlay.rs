use iced::{
    Element, Length, Padding, Theme,
    widget::{self, opaque, row, space},
};

use crate::service::gui::{message::Message, widgets::container};

/// Helper module for overlaying information on track buttons

/// Builds overlay element for use on top of track button
pub fn track_overlay<'a>(
    buttons: impl IntoIterator<Item = Element<'a, Message>>,
    theme: &Theme,
) -> Element<'a, Message> {
    let c = container::overlay(row(buttons).spacing(5), theme)
        .height(Length::Shrink)
        .padding(Padding::new(2.0));
    widget::container(row![space().width(Length::Fill), opaque(c)])
        .padding(Padding::ZERO.horizontal(40).vertical(2))
        .center(Length::Fill)
        .into()
}
