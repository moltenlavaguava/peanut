use std::marker::PhantomData;

use iced::{
    Element, Pixels,
    widget::{self, Rule},
};

use crate::service::gui::styler::{
    AbstractWidget,
    styles::{RuleStyle, Stylesheet},
};

/// Configuration for [`Rule`] widgets that allows for the builder pattern. Requires a build method to convert to an actual rule.
pub struct AbstractRule<'a, Message> {
    /// True for horizontal; false for vertical.
    horizontal: bool,
    width: Pixels,
    style: RuleStyle,
    map: Option<Box<dyn FnOnce(Rule<'a>) -> Rule<'a> + 'a>>,
    _d: PhantomData<Message>,
}
impl<'a, Message> AbstractRule<'a, Message> {
    pub fn new(horizontal: bool, width: impl Into<Pixels>, style: RuleStyle) -> Self {
        Self {
            horizontal,
            width: width.into(),
            style,
            map: None,
            _d: PhantomData,
        }
    }
}
impl<'a, Message> AbstractWidget<'a, Rule<'a>> for AbstractRule<'a, Message>
where
    Message: Clone + 'a,
{
    type Message = Message;

    fn build(self) -> Element<'a, Message> {
        let mut r = if self.horizontal {
            widget::rule::horizontal(self.width)
        } else {
            widget::rule::vertical(self.width)
        };
        r = r.style(self.style.style());
        if let Some(map) = self.map {
            map(r).into()
        } else {
            r.into()
        }
    }

    fn map(mut self, map: impl FnOnce(Rule<'a>) -> Rule<'a> + 'a) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractRule<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractRule<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for creating [`Rule`]s using an implicit theme.
#[derive(Debug, Clone)]
pub struct RuleStyler<'s> {
    stylesheet: &'s Stylesheet,
}
impl<'s> RuleStyler<'s> {
    /// Create a new [`RuleStyler`].
    pub fn new(stylesheet: &'s Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Create a default [`Rule`]. Horizontal parameter: true for horizontal rule, false for vertical rule. Border radius is currently hard coded in this method.
    pub fn default<'a, Message>(
        &self,
        width: impl Into<Pixels>,
        horizontal: bool,
    ) -> AbstractRule<'a, Message> {
        let style = self.stylesheet.default_rule(2.0);
        AbstractRule::new(horizontal, width, style)
    }
    /// Create a secondary [`Rule`]. Horizontal parameter: true for horizontal rule, false for vertical rule. Border radius is currently hard coded in this method.
    pub fn secondary<'a, Message>(
        &self,
        width: impl Into<Pixels>,
        horizontal: bool,
    ) -> AbstractRule<'a, Message> {
        let style = self.stylesheet.secondary_rule(5.0);
        AbstractRule::new(horizontal, width, style)
    }
}

// pub fn in_between_rule<'a, Message>(
//     content: impl Into<Element<'a, Message>>,
//     height: impl Into<Pixels>,
//     style: RuleStyle,
//     horizontal_padding: f32,
//     // used for determining if this specific element needs a rule at the end
//     current: usize,
//     total: usize,
// ) -> Element<'a, Message>
// where
//     Message: 'a,
// {
//     if current + 1 < total {
//         // add a rule to separate
//         let r = rule::horizontal(height).style(style.style());
//         column![
//             container(content).width(Length::Fill),
//             container(r).padding(Padding::ZERO.horizontal(horizontal_padding))
//         ]
//         .into()
//     } else {
//         content.into()
//     }
// }
