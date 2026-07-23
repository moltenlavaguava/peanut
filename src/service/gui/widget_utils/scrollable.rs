use iced::Element;

/// Contains data needed to render a virtualized scrollable.
pub struct VirtualScrollableData<'a, Message> {
    pub line_height: f32,
    pub item_count: usize,
    pub widget_fn: Box<dyn Fn(usize) -> Element<'a, Message> + 'a>,
}
impl<'a, Message> VirtualScrollableData<'a, Message> {
    pub fn new<T>(line_height: f32, item_count: usize, widget_fn: T) -> Self
    where
        T: Fn(usize) -> Element<'a, Message> + 'a,
    {
        Self {
            line_height,
            item_count,
            widget_fn: Box::new(widget_fn),
        }
    }
}
