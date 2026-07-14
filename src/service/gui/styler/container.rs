use iced::{
    Element, Padding,
    widget::{Container, container},
};

use crate::service::gui::styler::styles::{ContainerStyle, Stylesheet};

/// Provides helper methods for all button styling needs. Creates button widgets with an implicit theme.
pub struct ContainerStyler {
    stylesheet: &'static Stylesheet,
}
impl ContainerStyler {
    /// Creates a new `ContainerStyler`.
    pub fn new(stylesheet: &'static Stylesheet) -> Self {
        Self { stylesheet }
    }
    /// Helper function for creating `Container`s.
    fn build<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
        style: ContainerStyle,
    ) -> Container<'a, Message> {
        container(content).style(style.style())
    }
    /// Menu container. Implied to be less standout than main content.
    pub fn menu<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.menu_content();
        self.build(content, style)
    }
    /// Menu container. Implied to be more standout than menu content.
    pub fn main<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.main_content();
        self.build(content, style)
    }
    /// Home menu widget container. Intended for main menu mini 'pages' of content.
    pub fn home_menu_widget<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.home_widget_container();
        self.build(content, style).padding(Padding::new(8.0))
    }
    /// Notification container. Intended to house notifications in the lower right corner of the GUI.
    pub fn notification<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        self.home_menu_widget(content)
    }
    /// Default modal container.
    pub fn default_modal<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.default_modal();
        self.build(content, style)
    }
    /// Default modal background container. Provides the darker background for modals.
    pub fn default_modal_background<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.default_modal_background();
        self.build(content, style)
    }
    /// Overlay content.
    pub fn overlay<'a, Message>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Container<'a, Message> {
        let style = self.stylesheet.overlay_content();
        self.build(content, style)
    }
}
