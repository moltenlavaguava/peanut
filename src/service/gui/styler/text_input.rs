use iced::{
    Element,
    widget::{TextInput, text_input},
};

use crate::service::gui::styler::{
    AbstractWidget,
    styles::{Stylesheet, TextInputStyle},
};

/// Configuration for [`TextInput`] widgets that allows for the builder pattern. Requires a build method to convert to an actual text input.
pub struct AbstractTextInput<'a, Message> {
    placeholder: &'a str,
    value: &'a str,
    style: TextInputStyle,
    map: Option<Box<dyn FnOnce(TextInput<'a, Message>) -> TextInput<'a, Message> + 'a>>,
}
impl<'a, Message> AbstractTextInput<'a, Message> {
    pub fn new(placeholder: &'a str, value: &'a str, style: TextInputStyle) -> Self {
        Self {
            placeholder,
            value,
            style,
            map: None,
        }
    }
}
impl<'a, Message> AbstractWidget<'a, TextInput<'a, Message>> for AbstractTextInput<'a, Message>
where
    Message: 'a + Clone,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let t = text_input(self.placeholder, self.value).style(self.style.style());
        if let Some(map) = self.map {
            map(t).into()
        } else {
            t.into()
        }
    }

    fn map(
        mut self,
        map: impl FnOnce(TextInput<'a, Message>) -> TextInput<'a, Message> + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractTextInput<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractTextInput<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for all text input styling needs. Creates text input widgets with an implicit theme.
#[derive(Debug, Clone)]
pub struct TextInputStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> TextInputStyler<'s> {
    /// Create a new `TextInputStyler`.
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Default text input widget.
    pub fn default<'a, Message>(
        &self,
        placeholder: &'a str,
        value: &'a str,
    ) -> AbstractTextInput<'a, Message> {
        let style = self.stylesheet.default_text_input();
        AbstractTextInput::new(placeholder, value, style)
    }
}
