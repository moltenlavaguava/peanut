use iced::{
    Element,
    widget::{Button, button, text},
};

use crate::service::gui::styler::{
    styles::{ButtonStyle, Stylesheet},
    text::TextStyler,
};

/// Provides helper methods for all button styling needs. Creates button widgets with an implicit theme.
pub struct ButtonStyler {
    stylesheet: &'static Stylesheet,
    /// Needs text styler for any text button helpers
    text_styler: TextStyler,
}
impl ButtonStyler {
    /// Creates a new `ButtonStyler`.
    pub fn new(stylesheet: &'static Stylesheet, text_styler: TextStyler) -> Self {
        Self {
            stylesheet,
            text_styler,
        }
    }
    /// Helper function to more fully style a button from a provided `ButtonStyle`.
    fn style<'a, Message>(
        &self,
        btn: Button<'a, Message>,
        style: ButtonStyle,
    ) -> Button<'a, Message> {
        let btn = btn.padding(style.padding);
        btn.style(style.style())
    }

    /// Default button.
    pub fn default<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        let style = self.stylesheet.default_button();
        self.style(button(content), style)
    }
    /// Secondary button.
    pub fn secondary<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        let ss = self.stylesheet.secondary_button();
        self.style(button(content), ss)
    }
    /// Secondary button with default text. Preferred over a normal button with a text-like object provided,
    /// as this applies the current theme to the text as well. For icons and/or custom fonts, use the
    /// `TextStyler` first.
    /// If customization on the inner text widget is desired then use the other button methods and provide your own
    /// `Text` widget.
    pub fn secondary_text<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> Button<'a, Message> {
        let tw = self.text_styler.default(text).build();
        self.secondary(tw)
    }
    /// Default button with default text. Preferred over a normal button with a text-like object provided,
    /// as this applies the current theme to the text as well. For icons and/or custom fonts, use the
    /// `TextStyler` first.
    /// If customization on the inner text widget is desired then use the other button methods and provide your own
    /// `Text` widget.
    pub fn default_text<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> Button<'a, Message> {
        let tw = self.text_styler.default(text).build();
        self.default(tw)
    }
    /// Track button. Intended for use in a playlist tracklist for each entry.
    pub fn track<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        let ss = self.stylesheet.track_button();
        self.style(button(content), ss)
    }
    /// Invisible button. Has no background or padding.
    pub fn invisible<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        let style = self.stylesheet.invisible_button();
        self.style(button(content), style)
    }
    /// Invisible padded button. Has no background but does have padding.
    pub fn invisible_padded<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        self.invisible(content)
            .padding(self.stylesheet.default_button().padding)
    }
}
