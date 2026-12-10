//! Root pass-through widget. After the view was rebuilt (or the window was
//! resized) it walks its child with an operation, collects the keys of all
//! `tracked` markers, and publishes them if the set changed.

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Shell, Widget};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse, window};

use crate::key::RawKey;
use crate::marker::TrackedKey;

pub fn probe<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    on_change: impl Fn(Vec<RawKey>) -> Message + 'a,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    Element::new(Probe {
        content: content.into(),
        on_change: Box::new(on_change),
    })
}

struct Probe<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    on_change: Box<dyn Fn(Vec<RawKey>) -> Message + 'a>,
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

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle) {}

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

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Probe<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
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
        self.content.as_widget().size()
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        match event {
            // `responsive` content can change on resize without a rebuild.
            Event::Window(window::Event::Resized(_)) => {
                tree.state.downcast_mut::<State>().dirty = true;
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                if tree.state.downcast_ref::<State>().dirty {
                    let mut collect = Collect::new();

                    self.content.as_widget_mut().operate(
                        &mut tree.children[0],
                        layout,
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

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
