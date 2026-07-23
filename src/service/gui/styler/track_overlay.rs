use iced::{
    Element, Length, Padding,
    widget::{self, opaque, row, space},
};

use crate::service::gui::styler::{
    AbstractWidget,
    styles::{ContainerStyle, Stylesheet},
};

/// Configuration for [`TrackOverlay`] composite widgets that allows for the builder pattern. Requires a build method to convert to an actual track overlay 'widget'.
pub struct AbstractTrackOverlay<'a, T, Message>
where
    T: IntoIterator<Item = Element<'a, Message>>,
    Message: Clone + 'a,
{
    children: T,
    child_spacing: f32,
    overlay_style: ContainerStyle,
    map: Option<Box<dyn FnOnce(Element<'a, Message>) -> Element<'a, Message> + 'a>>,
}
impl<'a, T, Message> AbstractTrackOverlay<'a, T, Message>
where
    T: IntoIterator<Item = Element<'a, Message>>,
    Message: Clone + 'a,
{
    pub fn new(children: T, overlay_style: ContainerStyle) -> Self {
        AbstractTrackOverlay {
            children,
            child_spacing: 5.0,
            overlay_style,
            map: None,
        }
    }
}
impl<'a, T, Message> AbstractWidget<'a, Element<'a, Message>>
    for AbstractTrackOverlay<'a, T, Message>
where
    T: IntoIterator<Item = Element<'a, Message>>,
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let c = widget::container(row(self.children).spacing(self.child_spacing))
            .style(self.overlay_style.style())
            .height(Length::Shrink)
            .padding(Padding::new(2.0));
        let w = widget::container(row![space().width(Length::Fill), opaque(c)])
            .padding(Padding::ZERO.horizontal(40).vertical(2))
            .center(Length::Fill);
        if let Some(map) = self.map {
            map(w.into()).into()
        } else {
            w.into()
        }
    }

    fn map(mut self, map: impl FnOnce(Element<'a, Message>) -> Element<'a, Message> + 'a) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message, T> From<AbstractTrackOverlay<'a, T, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
    T: IntoIterator<Item = Element<'a, Message>>,
{
    fn from(value: AbstractTrackOverlay<'a, T, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`TrackOverlay`]s using an implicit theme.
/// Note: this only creates composite widgets.
#[derive(Debug, Clone)]
pub struct TrackOverlayStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> TrackOverlayStyler<'s> {
    /// Create a new [`TrackOverlayStyler`].
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Default [`TrackOverlay`].
    pub fn default<'a, T, Message>(&self, children: T) -> AbstractTrackOverlay<'a, T, Message>
    where
        Message: Clone + 'a,
        T: IntoIterator<Item = Element<'a, Message>>,
    {
        let overlay_style = self.stylesheet.overlay_content();
        AbstractTrackOverlay::new(children, overlay_style)
    }
}
