use iced::{
    Element, Padding, Theme,
    widget::{Container, container},
};

use crate::service::gui::styling::{AppTheme, ContainerStyle};

fn build_container<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    style: ContainerStyle,
) -> Container<'a, Message> {
    container(content).style(style.style())
}
pub fn menu_content<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().menu_content();
    build_container(content, ss)
}
pub fn main_content<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().main_content();
    build_container(content, ss)
}
pub fn home_menu_widget_container<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().home_widget_container();
    build_container(content, ss).padding(Padding::new(8.0))
}
pub fn notification_container<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    home_menu_widget_container(content, theme)
}
pub fn default_modal_container<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().default_modal();
    build_container(content, ss)
}
pub fn default_modal_background_container<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().default_modal_background();
    build_container(content, ss)
}
pub fn overlay<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    theme: &Theme,
) -> Container<'a, Message> {
    let ss = theme.stylesheet().overlay_content();
    build_container(content, ss)
}
