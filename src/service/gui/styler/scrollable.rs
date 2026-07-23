use iced::{
    Element,
    widget::{Scrollable, scrollable},
};

use crate::service::gui::{
    custom_widgets::virtualized_scrollable::VirtualizedScrollable,
    styler::{
        AbstractWidget,
        styles::{ContainerStyle, ScrollableStyle, Stylesheet},
    },
    widget_utils::scrollable::VirtualScrollableData,
};

/// Simple marker trait for categorizing scrollables.
/// Currently, the only 2 types that implement this are the [`Scrollable`] and [`VirtualizedScrollable`].
pub trait ScrollableLike {}

impl<'a, Message> ScrollableLike for Scrollable<'a, Message> where Message: Clone + 'a {}
impl<'a, Message> ScrollableLike for VirtualizedScrollable<'a, Message> where Message: Clone + 'a {}

/// Configuration for [`Scrollable`] widgets that allows for the builder pattern. Requires a build method to convert to an actual scrollable.
/// Supports both normal scrollables and virtualized scrollables using generics.
pub struct AbstractScrollable<'a, T, S>
where
    S: ScrollableLike,
{
    scrollable_data: T,
    style: ScrollableStyle,
    container_style: ContainerStyle,
    map: Option<Box<dyn FnOnce(S) -> S + 'a>>,
}

/// Implementation for standard scrollable. Requires an element to populate the scrollable.
impl<'a, Message> AbstractScrollable<'a, Element<'a, Message>, Scrollable<'a, Message>>
where
    Message: Clone + 'a,
{
    pub fn new(
        content: Element<'a, Message>,
        style: ScrollableStyle,
        container_style: ContainerStyle,
    ) -> Self {
        Self {
            scrollable_data: content,
            style,
            container_style,
            map: None,
        }
    }
}
impl<'a, Message> AbstractWidget<'a, Scrollable<'a, Message>>
    for AbstractScrollable<'a, Element<'a, Message>, Scrollable<'a, Message>>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let s = scrollable(self.scrollable_data).style(self.style.style(self.container_style));
        if let Some(map) = self.map {
            map(s).into()
        } else {
            s.into()
        }
    }

    fn map(
        mut self,
        map: impl FnOnce(Scrollable<'a, Message>) -> Scrollable<'a, Message> + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}

impl<'a, Message>
    AbstractScrollable<'a, VirtualScrollableData<'a, Message>, VirtualizedScrollable<'a, Message>>
where
    Message: Clone + 'a,
{
    pub fn new(
        scrollable_data: VirtualScrollableData<'a, Message>,
        style: ScrollableStyle,
        container_style: ContainerStyle,
    ) -> Self {
        Self {
            scrollable_data,
            style,
            container_style,
            map: None,
        }
    }
}
impl<'a, Message> AbstractWidget<'a, VirtualizedScrollable<'a, Message>>
    for AbstractScrollable<
        'a,
        VirtualScrollableData<'a, Message>,
        VirtualizedScrollable<'a, Message>,
    >
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let s = VirtualizedScrollable::new(
            self.scrollable_data.item_count,
            self.scrollable_data.line_height,
            self.scrollable_data.widget_fn,
        )
        .style(self.style.style(self.container_style));
        if let Some(map) = self.map {
            map(s).into()
        } else {
            s.into()
        }
    }
    fn map(
        mut self,
        map: impl FnOnce(VirtualizedScrollable<'a, Message>) -> VirtualizedScrollable<'a, Message> + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractScrollable<'a, Element<'a, Message>, Scrollable<'a, Message>>>
    for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractScrollable<'a, Element<'a, Message>, Scrollable<'a, Message>>) -> Self {
        value.build()
    }
}
impl<'a, Message>
    From<
        AbstractScrollable<
            'a,
            VirtualScrollableData<'a, Message>,
            VirtualizedScrollable<'a, Message>,
        >,
    > for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(
        value: AbstractScrollable<
            'a,
            VirtualScrollableData<'a, Message>,
            VirtualizedScrollable<'a, Message>,
        >,
    ) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`Scrollable`]s using an implicit theme.
#[derive(Debug, Clone)]
pub struct ScrollableStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> ScrollableStyler<'s> {
    /// Create a new [`ScrollableStyler`].
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Create a default scrollable.
    pub fn default<'a, Message>(
        &self,
        content: Element<'a, Message>,
    ) -> AbstractScrollable<'a, Element<'a, Message>, Scrollable<'a, Message>>
    where
        Message: Clone + 'a,
    {
        let style = self.stylesheet.default_scrollable();
        let container_style = self.stylesheet.blank_container();
        AbstractScrollable::<'a, Element<'a, _>, Scrollable<'a, _>>::new(
            content,
            style,
            container_style,
        )
    }
    // Create a virtualized scrollable.
    pub fn default_virtualized<'a, Message>(
        &self,
        data: VirtualScrollableData<'a, Message>,
    ) -> AbstractScrollable<
        'a,
        VirtualScrollableData<'a, Message>,
        VirtualizedScrollable<'a, Message>,
    >
    where
        Message: Clone + 'a,
    {
        let style = self.stylesheet.default_scrollable();
        let container_style = self.stylesheet.blank_container();
        AbstractScrollable::<
            'a,
            VirtualScrollableData<'a, Message>,
            VirtualizedScrollable<'a, Message>,
        >::new(data, style, container_style)
    }
}
