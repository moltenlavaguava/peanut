//! `tracked(key, content)`: a pass-through widget that tells the probe
//! "this key is on screen" while it is in the tree. It adds no layout node.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Meta, Operation, Tree};
use iced::advanced::{Shell, Widget};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

use crate::tracking::key::{Key, RawKey};

/// What a marker hands to operations. The probe's collector looks for this.
pub struct TrackedKey(pub RawKey);

/// Wraps `content` in a [`Marker`]. The content is stored by value (no
/// `Element`, no `Box`), so the tree stays statically typed.
pub fn tracked<T, W>(key: Key<T>, content: W) -> Marker<W> {
    Marker {
        key: key.raw(),
        content,
    }
}

pub struct Marker<W> {
    key: RawKey,
    content: W,
}

impl<W> Meta for Marker<W> {}

impl<W, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Marker<W>
where
    Renderer: renderer::Renderer,
    W: Widget<Message, Theme, Renderer>,
{
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        // Layout results live in the tree now: the child writes its own size
        // into `tree.children[0]`, and this widget takes the same size.
        self.content.layout(&mut tree.children[0], renderer, limits);
        tree.size = tree.children[0].size;
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (child_layout, child_tree) = layout.iter(&tree.children).next().unwrap();

        self.content.draw(
            child_tree,
            renderer,
            theme,
            style,
            child_layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(None, layout.bounds(), &mut TrackedKey(self.key));

        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .operate(child_tree, child_layout, viewport, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.update(
            child_tree,
            event,
            child_layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (child_layout, child_tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .mouse_interaction(child_tree, child_layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.overlay(
            child_tree,
            child_layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

/// Only needed where a type-erased `Element` is genuinely required (e.g. a
/// heterogeneous `Vec`); the normal path never boxes.
impl<'a, W, Message, Theme, Renderer> From<Marker<W>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
    W: Widget<Message, Theme, Renderer> + 'a,
{
    fn from(marker: Marker<W>) -> Self {
        Widget::_boxed(marker)
    }
}
