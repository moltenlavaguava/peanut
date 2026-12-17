use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Shell, mouse};
use iced::{Element, Event, Length, Point, Rectangle, Size, Transformation};

pub struct Scale<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    scale: f32,
}

pub fn scale<'a, Message>(
    scale: f32,
    content: impl Into<Element<'a, Message>>,
) -> Scale<'a, Message> {
    Scale::new(scale, content)
}

impl<'a, Message, Theme, Renderer> Scale<'a, Message, Theme, Renderer> {
    pub fn new(scale: f32, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            scale,
        }
    }

    // Helper to transform the real screen cursor into the scaled virtual coordinate space
    fn transform_cursor(&self, cursor: mouse::Cursor, layout: Layout<'_>) -> mouse::Cursor {
        // If the scale is 1.0 or the scale is near zero, bypass transformation to avoid division by zero
        if self.scale == 1.0 || self.scale.abs() < f32::EPSILON {
            return cursor;
        }

        if let Some(position) = cursor.position() {
            let center = layout.bounds().center();

            // Map the mouse coordinate relative to the widget's scaled center
            let virtual_pos = Point::new(
                center.x + (position.x - center.x) / self.scale,
                center.y + (position.y - center.y) / self.scale,
            );

            mouse::Cursor::Available(virtual_pos)
        } else {
            cursor
        }
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Scale<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let center = bounds.center();

        let transform = Transformation::translate(center.x, center.y)
            * Transformation::scale(self.scale)
            * Transformation::translate(-center.x, -center.y);

        // Render the visually transformed widget
        renderer.with_transformation(transform, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        // Transform the cursor position so hover styling changes exactly on the visual boundary
        let virtual_cursor = self.transform_cursor(cursor, layout);

        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            virtual_cursor,
            viewport,
            renderer,
        )
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // Transform the cursor position so click logic triggers exactly on the visual boundary
        let virtual_cursor = self.transform_cursor(cursor, layout);

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            virtual_cursor,
            renderer,
            shell,
            viewport,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Scale<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Message: 'a,
    Theme: 'a,
{
    fn from(scale: Scale<'a, Message, Theme, Renderer>) -> Self {
        Element::new(scale)
    }
}
