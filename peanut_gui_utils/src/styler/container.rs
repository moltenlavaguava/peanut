use iced::{
    Element, Padding,
    widget::{Container, container, text},
};

use crate::styler::{
    AbstractWidget, TextStyler,
    styles::{ContainerStyle, Stylesheet},
};

/// Configuration for a [`Container`] widget that allows for the builder pattern. Requires a build method to convert to an actual container.
pub struct AbstractContainer<'a, Message>
where
    Message: Clone + 'a,
{
    content: Element<'a, Message>,
    style: ContainerStyle,
    /// Optionally provide padding to be used in the build process.
    padding: Option<Padding>,
    map: Option<Box<dyn FnOnce(Container<'a, Message>) -> Container<'a, Message> + 'a>>,
}
impl<'a, Message> AbstractContainer<'a, Message>
where
    Message: Clone + 'a,
{
    pub fn new(content: impl Into<Element<'a, Message>>, style: ContainerStyle) -> Self {
        Self {
            content: content.into(),
            style,
            padding: None,
            map: None,
        }
    }
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = Some(padding.into());
        self
    }
}
impl<'a, Message> AbstractWidget<'a, Container<'a, Message>> for AbstractContainer<'a, Message>
where
    Message: Clone + 'a,
{
    type Message = Message;
    fn build(self) -> Element<'a, Message> {
        let mut c = container(self.content).style(self.style.style());
        if let Some(p) = self.padding {
            c = c.padding(p)
        }
        if let Some(map) = self.map {
            map(c).into()
        } else {
            c.into()
        }
    }

    fn map(
        mut self,
        map: impl FnOnce(Container<'a, Message>) -> Container<'a, Message> + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }
}
impl<'a, Message> From<AbstractContainer<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(value: AbstractContainer<'a, Message>) -> Self {
        value.build()
    }
}

/// Provides helper methods for all container styling needs. Creates container widgets with an implicit theme.
#[derive(Debug, Clone)]
pub struct ContainerStyler<'s> {
    stylesheet: &'s Stylesheet,
    text_styler: TextStyler<'s>,
}
impl<'s> ContainerStyler<'s> {
    /// Creates a new [`ContainerStyler`].
    pub fn new(stylesheet: &'s Stylesheet, text_styler: TextStyler<'s>) -> Self {
        Self {
            stylesheet,
            text_styler,
        }
    }
    /// Menu container. Implied to be less standout than main content.
    pub fn menu<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.menu_content();
        AbstractContainer::new(content, style)
    }
    /// Menu container. Implied to be more standout than menu content.
    pub fn main<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.main_content();
        AbstractContainer::new(content, style)
    }
    /// Home menu widget container. Intended for main menu mini 'pages' of content.
    pub fn home_menu_widget<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.home_widget_container();
        AbstractContainer::new(content, style).padding(8.0)
    }
    /// Notification container. Intended to house notifications in the lower right corner of the GUI.
    pub fn notification<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        self.home_menu_widget(content)
    }
    /// Default modal container.
    pub fn default_modal<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.default_modal();
        AbstractContainer::new(content, style)
    }
    /// Default modal background container. Provides the darker background for modals.
    pub fn default_modal_background<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.default_modal_background();
        AbstractContainer::new(content, style)
    }
    /// Overlay content.
    pub fn overlay<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> AbstractContainer<'a, Message> {
        let style = self.stylesheet.overlay_content();
        AbstractContainer::new(content, style)
    }
    /// Blank [`Container`]. Note that this method bypasses the [`AbstractContainer`].
    pub fn blank<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        container(content)
    }
    /// Default container for a tooltip that contains text.
    pub fn tooltip_text<'a, Message: Clone + 'a>(
        &self,
        text: impl text::IntoFragment<'a>,
    ) -> AbstractContainer<'a, Message> {
        let tw = self.text_styler.default(text);
        let style = self.stylesheet.main_content();
        AbstractContainer::new(tw, style)
    }
}
