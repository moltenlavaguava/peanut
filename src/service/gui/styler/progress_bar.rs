use std::{marker::PhantomData, ops::RangeInclusive};

use iced::{
    Element,
    widget::{ProgressBar, progress_bar},
};

use crate::service::gui::styler::{
    AbstractWidget,
    styles::{ProgressBarStyle, Stylesheet},
};

/// Configuration for [`ProgressBar`] widgets that allows for the builder pattern. Requires a build method to convert to an actual progress bar.
pub struct AbstractProgressBar<'a, Message> {
    range: RangeInclusive<f32>,
    value: f32,
    style: ProgressBarStyle,
    map: Option<Box<dyn FnOnce(ProgressBar<'a>) -> ProgressBar<'a> + 'a>>,
    _d: PhantomData<Message>,
}
impl<'a, Message> AbstractProgressBar<'a, Message> {
    pub fn new(range: RangeInclusive<f32>, value: f32, style: ProgressBarStyle) -> Self {
        Self {
            range,
            value,
            style,
            map: None,
            _d: PhantomData,
        }
    }
}
impl<'a, Message> AbstractWidget<'a, ProgressBar<'a>> for AbstractProgressBar<'a, Message>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let bar = progress_bar(self.range, self.value).style(self.style.style());
        if let Some(map) = self.map {
            map(bar).into()
        } else {
            bar.into()
        }
    }

    fn map(mut self, map: impl FnOnce(ProgressBar<'a>) -> ProgressBar<'a> + 'a) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractProgressBar<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractProgressBar<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`ProgressBar`]s using an implicit theme.
#[derive(Debug, Clone)]
pub struct ProgressBarStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> ProgressBarStyler<'s> {
    /// Create a new [`ProgressBarStyler`].
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Default progress bar widget.
    pub fn default<'a, Message>(
        &self,
        range: RangeInclusive<f32>,
        value: f32,
    ) -> AbstractProgressBar<'a, Message> {
        let style = self.stylesheet.default_progress_bar();
        AbstractProgressBar::new(range, value, style)
    }
}
