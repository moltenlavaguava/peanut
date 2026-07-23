use std::ops::RangeInclusive;

use iced::{
    Element,
    widget::{Slider, slider},
};

use crate::service::gui::styler::{
    AbstractWidget,
    styles::{SliderStyle, Stylesheet},
};

/// Configuration for [`Slider`] widgets that allows for the builder pattern. Requires a build method to convert to an actual slider.
pub struct AbstractSlider<'a, Message, T>
where
    T: Copy
        + From<u8>
        + std::cmp::PartialOrd
        // Not entirely sure why these are here but it makes the error go away
        + num_traits::cast::FromPrimitive
        + num_traits::cast::AsPrimitive<f64>,
    Message: Clone + 'a,
{
    range: RangeInclusive<T>,
    value: T,
    on_change: Box<dyn Fn(T) -> Message + 'a>,
    style: SliderStyle,
    map: Option<Box<dyn FnOnce(Slider<'a, T, Message>) -> Slider<'a, T, Message> + 'a>>,
}
impl<'a, Message, T> AbstractSlider<'a, Message, T>
where
    T: Copy
        + From<u8>
        + std::cmp::PartialOrd
        + num_traits::cast::FromPrimitive
        + num_traits::cast::AsPrimitive<f64>,
    Message: Clone + 'a,
{
    pub fn new(
        range: RangeInclusive<T>,
        value: T,
        on_change: Box<dyn Fn(T) -> Message + 'a>,
        style: SliderStyle,
    ) -> Self {
        Self {
            range,
            value,
            on_change,
            style,
            map: None,
        }
    }
}
impl<'a, Message, T> AbstractWidget<'a, Slider<'a, T, Message>> for AbstractSlider<'a, Message, T>
where
    T: Copy
        + From<u8>
        + std::cmp::PartialOrd
        + num_traits::cast::FromPrimitive
        + num_traits::cast::AsPrimitive<f64>,
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let s = slider(self.range, self.value, self.on_change).style(self.style.style());
        if let Some(map) = self.map {
            map(s).into()
        } else {
            s.into()
        }
    }

    fn map(
        mut self,
        map: impl FnOnce(Slider<'a, T, Message>) -> Slider<'a, T, Message> + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message, T> From<AbstractSlider<'a, Message, T>> for Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy
        + From<u8>
        + std::cmp::PartialOrd
        + num_traits::cast::FromPrimitive
        + num_traits::cast::AsPrimitive<f64>,
{
    fn from(value: AbstractSlider<'a, Message, T>) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`Slider`]s using an implicit theme.
#[derive(Debug, Clone)]
pub struct SliderStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> SliderStyler<'s> {
    /// Create a new [`SliderStyler`].
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Default slider.
    pub fn default<'a, Message, T>(
        &self,
        range: RangeInclusive<T>,
        value: T,
        on_change: impl Fn(T) -> Message + 'a,
    ) -> AbstractSlider<'a, Message, T>
    where
        T: Copy
            + From<u8>
            + std::cmp::PartialOrd
            + num_traits::cast::FromPrimitive
            + num_traits::cast::AsPrimitive<f64>,
        Message: Clone + 'a,
    {
        let style = self.stylesheet.default_slider();
        AbstractSlider::new(range, value, Box::new(on_change), style)
    }
}
