use iced::{
    Element, Padding,
    widget::{Button, button, text},
};

use crate::{
    custom_widgets::full_button::{FullButton, full_button},
    styler::{
        AbstractWidget,
        styles::{ButtonStyle, Stylesheet},
        text::TextStyler,
    },
    util::traits::ButtonLike,
};

/// Configuration for [`Button`] widget that allows for the builder pattern. Requires a build method to convert to an actual button.
pub struct AbstractButton<'a, Message, Btn>
where
    Message: Clone + 'a,
    Btn: ButtonLike,
{
    content: Element<'a, Message>,
    // multiple maps are allowed
    map: Vec<Box<dyn FnOnce(Btn) -> Btn + 'a>>,
    pub style: ButtonStyle,
}
impl<'a, Message, Btn> AbstractButton<'a, Message, Btn>
where
    Message: Clone + 'a,
    Btn: ButtonLike,
{
    /// Create a new [`AbstractButton`].
    pub fn new(content: impl Into<Element<'a, Message>>, style: ButtonStyle) -> Self {
        Self {
            content: content.into(),
            style,
            map: Vec::new(),
        }
    }
    /// Get the height of the button part of this widget. More specifically,
    /// get the height this button contributes to this element
    /// in terms of padding.
    pub fn height(&self) -> f32 {
        let padding = self.style.padding;
        padding.y()
    }
    /// Make this [`AbstractButton`] produce a [`FullButton`] instead of a
    /// regular [`Button`] when using [`build()`](`AbstractWidget::build`).
    /// Note: any mapping closure from [`map`](`AbstractWidget::map`) is cleared
    /// due to the type change. To prevent this, convert this [`AbstractButton`]
    /// into the full version before any mapping is done.
    pub fn full(self) -> AbstractButton<'a, Message, FullButton<'a, Message>> {
        AbstractButton::new(self.content, self.style)
    }
    /// Clear all maps on this [`AbstractButton`].
    pub fn clear_maps(mut self) -> Self {
        self.map = Vec::new();
        self
    }
}
// implementation for normal button
impl<'a, Message> AbstractWidget<'a, Button<'a, Message>>
    for AbstractButton<'a, Message, Button<'a, Message>>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let mut b = button(self.content)
            .style(self.style.style())
            .padding(self.style.padding);
        // apply maps
        for map in self.map {
            b = map(b)
        }
        b.into()
    }
    /// Add a map onto this [`AbstractButton`]. Maps are evaluated first-come-first-serve.
    fn map(mut self, map: impl FnOnce(Button<'a, Message>) -> Button<'a, Message> + 'a) -> Self {
        self.map.push(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractButton<'a, Message, Button<'a, Message>>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractButton<'a, Message, Button<'a, Message>>) -> Self {
        value.build()
    }
}

// implementation for full button
impl<'a, Message> AbstractWidget<'a, FullButton<'a, Message>>
    for AbstractButton<'a, Message, FullButton<'a, Message>>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Self::Message> {
        let mut b = full_button(self.content)
            .style(self.style.style())
            .padding(self.style.padding);
        // apply maps
        for map in self.map {
            b = map(b)
        }
        b.into()
    }

    fn map(
        mut self,
        map: impl FnOnce(FullButton<'a, Message>) -> FullButton<'a, Message> + 'a,
    ) -> Self {
        self.map.push(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractButton<'a, Message, FullButton<'a, Message>>>
    for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractButton<'a, Message, FullButton<'a, Message>>) -> Self {
        value.build()
    }
}

/// Provides helper methods for all button styling needs. Creates button widgets with an implicit theme.
#[derive(Debug, Clone)]
pub struct ButtonStyler<'s> {
    stylesheet: &'s Stylesheet,
    /// Needs text styler for any text button helpers
    text_styler: TextStyler<'s>,
}
impl<'s> ButtonStyler<'s> {
    /// Creates a new [`ButtonStyler`].
    pub fn new(stylesheet: &'s Stylesheet, text_styler: TextStyler<'s>) -> Self {
        Self {
            stylesheet,
            text_styler,
        }
    }
    /// Default button.
    pub fn default<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let style = self.stylesheet.default_button();
        AbstractButton::new(content, style)
    }
    /// Secondary button.
    pub fn secondary<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let style = self.stylesheet.secondary_button();
        AbstractButton::new(content, style)
    }
    /// Secondary button with default text. Preferred over a normal button with a text-like object provided,
    /// as this applies the current theme to the text as well. For icons and/or custom fonts, use the
    /// [`TextStyler`] first.
    /// If customization on the inner text widget is desired then use the other button methods and provide your own
    /// [`Text`] widget.
    pub fn secondary_text<'a, Message: Clone + 'a>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let tw = self.text_styler.default(text).build();
        self.secondary(tw)
    }
    /// Default button with default text. Preferred over a normal button with a text-like object provided,
    /// as this applies the current theme to the text as well. For icons and/or custom fonts, use the
    /// `TextStyler` first.
    /// If customization on the inner text widget is desired then use the other button methods and provide your own
    /// [`Text`] widget.
    pub fn default_text<'a, Message: Clone + 'a>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let tw = self.text_styler.default(text).build();
        self.default(tw)
    }
    /// Track button. Intended for use in a playlist tracklist for each entry.
    pub fn track<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let style = self.stylesheet.track_button();
        AbstractButton::new(content, style)
    }
    /// Invisible button. Has no background or padding.
    pub fn invisible<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let style = self.stylesheet.invisible_button();
        AbstractButton::new(content, style)
    }
    /// Invisible padded button. Has no background but does have padding.
    pub fn invisible_padded<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractButton<'a, Message, Button<'a, Message>> {
        let mut style = self.stylesheet.invisible_button();
        style.padding = Padding::new(8.0);
        AbstractButton::new(content, style)
    }
}
