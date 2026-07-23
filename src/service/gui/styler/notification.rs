use std::ops::RangeInclusive;

use iced::{
    Element,
    widget::{hover, text},
};

use crate::service::gui::styler::{
    AbstractWidget,
    container::{AbstractContainer, ContainerStyler},
    progress_bar::ProgressBarStyler,
    styles::{NotificationStyle, Stylesheet},
    text::TextStyler,
};

use iced::widget::column;

/// Configuration for [`Notification`] *composite* widgets that allows for the builder pattern. Requires a build method to convert to an actual notification.
pub struct AbstractNotification<'a, Message>
where
    Message: Clone + 'a,
{
    /// Contains the notification content
    notification_container: AbstractContainer<'a, Message>,
    hover_content: Option<Element<'a, Message>>,
    style: NotificationStyle,
    map: Option<Box<dyn FnOnce(Element<'a, Message>) -> Element<'a, Message> + 'a>>,
}

impl<'a, Message> AbstractNotification<'a, Message>
where
    Message: Clone + 'a,
{
    pub fn new(container: AbstractContainer<'a, Message>, style: NotificationStyle) -> Self {
        Self {
            notification_container: container,
            hover_content: None,
            style,
            map: None,
        }
    }
    /// Add hover content onto the notification for when it is being hovered over.
    pub fn hover_content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.hover_content = Some(content.into());
        self
    }
}
impl<'a, Message> AbstractWidget<'a, Element<'a, Message>> for AbstractNotification<'a, Message>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let base = self
            .notification_container
            .map(move |n| n.width(self.style.notification_width))
            .build();
        let e = if let Some(hover_content) = self.hover_content {
            hover(base, hover_content)
        } else {
            base
        };
        if let Some(map) = self.map { map(e) } else { e }
    }

    fn map(mut self, map: impl FnOnce(Element<'a, Message>) -> Element<'a, Message> + 'a) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractNotification<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractNotification<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`Notification`]s using an implicit theme.
#[derive(Debug, Clone)]
pub struct NotificationStyler<'s> {
    stylesheet: &'s Stylesheet,
    container_styler: ContainerStyler<'s>,
    text_styler: TextStyler<'s>,
    progress_bar_styler: ProgressBarStyler<'s>,
}
impl<'s> NotificationStyler<'s> {
    /// Create a new [`NotificationStyler`].
    pub fn new(
        stylesheet: &'s Stylesheet,
        container_styler: ContainerStyler<'s>,
        text_styler: TextStyler<'s>,
        progress_bar_styler: ProgressBarStyler<'s>,
    ) -> Self {
        Self {
            stylesheet,
            container_styler,
            text_styler,
            progress_bar_styler,
        }
    }
    /// Build a [`Notification`] manually.
    pub fn custom<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractNotification<'a, Message> {
        let style = self.stylesheet.default_notification();
        let container = self.container_styler.notification(content);
        AbstractNotification::new(container, style)
    }
    /// Build a [`Notification`] with text placed above a progress bar.
    pub fn text_with_progress<'a, Message: Clone + 'a>(
        &self,
        text: impl text::IntoFragment<'a>,
        range: RangeInclusive<f32>,
        value: f32,
    ) -> AbstractNotification<'a, Message> {
        let text = self.text_styler.default(text);
        let bar = self.progress_bar_styler.default(range, value);
        let content = column![text, bar];
        self.custom(content)
    }
    pub fn text_progress_buttons<'a, Message: Clone + 'a>(
        &self,
        text: impl text::IntoFragment<'a>,
        range: RangeInclusive<f32>,
        value: f32,
        buttons: impl Into<Element<'a, Message>>,
    ) -> AbstractNotification<'a, Message> {
        let text = self.text_styler.default(text);
        let bar = self.progress_bar_styler.default(range, value);
        let content = column![text, bar, buttons.into()];
        self.custom(content)
    }
}
