//! Root pass-through widget. After the view was rebuilt (or the window was
//! resized) it walks its child with an operation, collects the keys of all
//! `tracked` markers, and publishes them if the set changed.

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Meta, Operation, Tree, tree};
use iced::advanced::{Shell, Widget};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse, window};

use crate::tracking::key::RawKey;
use crate::tracking::tracked::TrackedKey;

/// Wraps `content` in a [`Probe`]. The content is stored by value (no
/// `Element`, no `Box`), so the whole tree stays statically typed.
pub fn probe<W, F>(content: W, on_change: F) -> Probe<W, F> {
    Probe { content, on_change }
}

pub struct Probe<W, F> {
    content: W,
    on_change: F,
}

struct State {
    reported: Option<u64>,
    dirty: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            reported: None,
            dirty: true,
        }
    }
}

/// Collects the key of every `tracked` marker in the child tree.
struct Collect {
    keys: Vec<RawKey>,
    #[cfg(debug_assertions)]
    seen: std::collections::HashSet<RawKey>,
}

impl Collect {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            #[cfg(debug_assertions)]
            seen: std::collections::HashSet::new(),
        }
    }
}

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle, _viewport: &Rectangle) {}

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(TrackedKey(key)) = state.downcast_ref::<TrackedKey>() {
            #[cfg(debug_assertions)]
            assert!(
                self.seen.insert(*key),
                "duplicate tracked key {key:?}: two widgets use the same scope and state type"
            );

            self.keys.push(*key);
        }
    }
}

impl<W, F> Meta for Probe<W, F> {}

impl<W, F, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Probe<W, F>
where
    Renderer: renderer::Renderer,
    W: Widget<Message, Theme, Renderer>,
    F: Fn(Vec<RawKey>) -> Message,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        // The view was rebuilt: the next redraw must collect again.
        tree.state.downcast_mut::<State>().dirty = true;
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
        // `tree.state` and `tree.children` are disjoint fields, so the child
        // borrow below can live alongside the state accesses.
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        match event {
            // `responsive` content can change on resize without a rebuild.
            Event::Window(window::Event::Resized(_)) => {
                tree.state.downcast_mut::<State>().dirty = true;
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                if tree.state.downcast_ref::<State>().dirty {
                    let mut collect = Collect::new();

                    self.content.operate(
                        child_tree,
                        child_layout,
                        viewport,
                        renderer,
                        &mut collect,
                    );

                    let mut hasher = DefaultHasher::new();
                    collect.keys.hash(&mut hasher);
                    let hash = hasher.finish();

                    let state = tree.state.downcast_mut::<State>();
                    state.dirty = false;

                    if state.reported != Some(hash) {
                        state.reported = Some(hash);
                        shell.publish((self.on_change)(collect.keys));
                    }
                }
            }
            _ => {}
        }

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
impl<'a, W, F, Message, Theme, Renderer> From<Probe<W, F>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
    W: Widget<Message, Theme, Renderer> + 'a,
    F: Fn(Vec<RawKey>) -> Message + 'a,
{
    fn from(probe: Probe<W, F>) -> Self {
        Widget::_boxed(probe)
    }
}
