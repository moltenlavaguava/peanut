use iced::{
    Alignment, Pixels,
    widget::{Text, text},
};

use crate::service::gui::{
    icons::ICON_FONT,
    styler::styles::{Stylesheet, TextStyle},
};

/// Configuration for `Text` widget that allows for the builder pattern. Requires a build function to convert to actual text.
pub struct AbstractText<'a> {
    text: text::Fragment<'a>,
    wrap: bool,
    center_y: bool,
    style: TextStyle,
}
impl<'a> AbstractText<'a> {
    /// Creates a new `AbstractText`.
    pub fn new(text: impl text::IntoFragment<'a>, style: TextStyle) -> Self {
        Self {
            text: text.into_fragment(),
            wrap: true,
            center_y: true,
            style,
        }
    }
    /// Allows the wrap property to be modified. Dictates if text will overflow onto more than one line if it cannot fit in one.
    /// Default is true.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
    /// Allows the center_y property to be modified. Dictates if text will be vertically centered within its bounds.
    /// Default is true.
    pub fn center_y(mut self, center_y: bool) -> Self {
        self.center_y = center_y;
        self
    }
    /// Marks this text as needing the icon font. Irreversible.
    pub fn icon(mut self) -> Self {
        self.style.font = ICON_FONT;
        self
    }
    /// Converts the `AbstractText` into an actual `Text` widget.
    pub fn build(self) -> Text<'a> {
        let mut t = text(self.text)
            .size(Pixels(self.style.text_size))
            .font(self.style.font);

        // apply other styling
        if !self.wrap {
            t = t
                .height(self.style.text_size)
                .wrapping(text::Wrapping::Glyph);
        }
        if self.center_y {
            t = t.align_y(Alignment::Center);
        }

        // apply main style
        t.style(self.style.style())
    }
}

/// Provides helper methods for all text styling needs. Creates text widgets with an implicit theme.
pub struct TextStyler {
    stylesheet: &'static Stylesheet,
}
impl TextStyler {
    /// Creates a new TextStyler.
    pub fn new(stylesheet: &'static Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Default text.
    pub fn default<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.default_text();
        AbstractText::new(text, style)
    }
    /// Secondary text. Implied to be smaller and a less standout color than primary text.
    pub fn secondary<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.secondary_text();
        AbstractText::new(text, style)
    }
    /// Error text. Implied to stand out.
    pub fn error<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.error_text();
        AbstractText::new(text, style)
    }
    /// Secondary text that is the same size as primary text.
    /// TODO: remove or use this at some point
    #[allow(unused)]
    pub fn same_size_secondary<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.same_size_secondary_text();
        AbstractText::new(text, style)
    }
    /// Title text. Implied to be larger than primary text.
    pub fn title<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.title_text();
        AbstractText::new(text, style)
    }
    /// "Left Menu Bold" text. For use on the left side of the GUI.
    pub fn left_menu_bold<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.left_menu_bold_text();
        AbstractText::new(text, style)
    }
    /// "Left Menu Sub" text. For use on the left side of the GUI.
    pub fn left_menu_sub<'a>(&self, text: impl text::IntoFragment<'a>) -> AbstractText<'a> {
        let style = self.stylesheet.left_menu_sub_text();
        AbstractText::new(text, style)
    }
}
