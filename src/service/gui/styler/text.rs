use std::marker::PhantomData;

use iced::{
    Alignment, Element, Pixels,
    widget::{Text, text},
};

use crate::service::gui::{
    icons::ICON_FONT,
    styler::{
        AbstractWidget,
        styles::{Stylesheet, TextStyle},
    },
};

/// Configuration for [`Text`] widget that allows for the builder pattern. Requires a build method to convert to actual text.
pub struct AbstractText<'a, Message> {
    text: text::Fragment<'a>,
    wrap: bool,
    center_y: bool,
    style: TextStyle,
    map: Option<Box<dyn FnOnce(Text<'a>) -> Text<'a> + 'a>>,
    _d: PhantomData<Message>,
}
impl<'a, Message> AbstractText<'a, Message> {
    /// Creates a new [`AbstractText`].
    pub fn new(text: impl text::IntoFragment<'a>, style: TextStyle) -> Self {
        Self {
            text: text.into_fragment(),
            wrap: true,
            center_y: true,
            style,
            map: None,
            _d: PhantomData,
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
    /// Calculate the height of this [`Text`] widget. Currently
    /// only factors in text size. **Important:** only
    /// accurate when text occupies one line and the widget height
    /// is not manually changed.
    pub fn height(&self) -> f32 {
        self.style.text_size
    }
}
impl<'a, Message> AbstractWidget<'a, Text<'a>> for AbstractText<'a, Message>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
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
        t = t.style(self.style.style());
        if let Some(map) = self.map {
            map(t).into()
        } else {
            t.into()
        }
    }

    fn map(mut self, map: impl FnOnce(Text<'a>) -> Text<'a> + 'a) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}

impl<'a, Message> From<AbstractText<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractText<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for all text styling needs. Creates text widgets with an implicit theme.
#[derive(Debug, Clone)]
pub struct TextStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> TextStyler<'s> {
    /// Creates a new TextStyler.
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Manually create an [`AbstractText`] instance using a provided style.
    pub fn manual<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
        style: TextStyle,
    ) -> AbstractText<'a, Message> {
        AbstractText::new(text, style)
    }
    /// Default text.
    pub fn default<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.default_text();
        self.manual(text, style)
    }
    /// Secondary text. Implied to be smaller and a less standout color than primary text.
    pub fn secondary<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.secondary_text();
        self.manual(text, style)
    }
    /// Error text. Implied to stand out.
    pub fn error<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.error_text();
        self.manual(text, style)
    }
    /// Secondary text that is the same size as primary text.
    /// TODO: remove or use this at some point
    #[allow(unused)]
    pub fn same_size_secondary<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.same_size_secondary_text();
        self.manual(text, style)
    }
    /// Title text. Implied to be larger than primary text.
    pub fn title<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.title_text();
        self.manual(text, style)
    }
    /// "Left Menu Bold" text. For use on the left side of the GUI.
    pub fn left_menu_bold<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.left_menu_bold_text();
        self.manual(text, style)
    }
    /// "Left Menu Sub" text. For use on the left side of the GUI.
    pub fn left_menu_sub<'a, Message>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractText<'a, Message> {
        let style = self.stylesheet.left_menu_sub_text();
        self.manual(text, style)
    }
}
