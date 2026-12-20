/// AI Disclaimer: this file was largely made with Claude
use std::any::Any;
use std::collections::{HashMap, HashSet};

use iced::{Subscription, Task};

use crate::tracking::key::{Key, RawKey};
use crate::tracking::probe::probe;

// ---------- what a state type provides ----------

/// The only thing the runtime needs from your state: where the store lives.
pub trait Tracked {
    fn store(&self) -> &Store;
    fn store_mut(&mut self) -> &mut Store;
}

// ---------- the hidden runtime ----------

#[derive(Debug, Clone)]
pub enum Wrapped<M> {
    App(M),
    Live(Vec<RawKey>),
}

/// Wraps your `update` for `iced::application`.
pub fn update<S, M, T>(
    update: impl Fn(&mut S, M) -> T + 'static,
) -> impl Fn(&mut S, Wrapped<M>) -> Task<Wrapped<M>>
where
    S: Tracked,
    M: Send + 'static,
    T: Into<Task<M>>,
{
    move |state, message| match message {
        Wrapped::App(message) => update(state, message).into().map(Wrapped::App),
        Wrapped::Live(keys) => {
            state.store_mut().reconcile(keys);
            Task::none()
        }
    }
}

use std::marker::PhantomData;

use iced::advanced::{Widget, renderer};
use iced::application::ViewFn;

/// The wrapped view. It is a plain struct instead of a closure, because
/// `impl Fn(&S) -> impl Widget` can't be written, while `ViewFn` can.
pub struct Wrap<V, M>(V, PhantomData<fn() -> M>);

pub fn view<V, M>(view: V) -> Wrap<V, M> {
    Wrap(view, PhantomData)
}

impl<'a, V, S, M, Theme, Renderer> ViewFn<'a, S, Wrapped<M>, Theme, Renderer> for Wrap<V, M>
where
    V: ViewFn<'a, S, M, Theme, Renderer>,
    S: 'static,
    M: 'static,
    Theme: 'static,
    Renderer: renderer::Renderer + 'static,
{
    fn view(&self, state: &'a S) -> impl Widget<Wrapped<M>, Theme, Renderer> + 'a {
        probe(
            Widget::_map(self.0.view(state), Wrapped::App),
            Wrapped::Live,
        )
    }
}

// ---------- storage ----------

#[derive(Default)]
pub struct Store {
    entries: HashMap<RawKey, Box<dyn Any>>,
}

impl Store {
    /// No entry means "default", so view never needs a placeholder.
    pub fn get<T: 'static>(&self, key: Key<T>) -> Option<&T> {
        self.entries.get(&key.raw())?.downcast_ref()
    }

    pub fn get_mut_or_default<T: Default + 'static>(&mut self, key: Key<T>) -> &mut T {
        self.entries
            .entry(key.raw())
            .or_insert_with(|| Box::new(T::default()))
            .downcast_mut()
            .expect("the key's type is part of its identity")
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Keeps state only for keys that are on screen right now.
    fn reconcile(&mut self, live: Vec<RawKey>) {
        let live: HashSet<RawKey> = live.into_iter().collect();
        self.entries.retain(|key, _| live.contains(key));
    }
}

/// Wraps your `subscription`, if you use one.
pub fn subscription<S, M>(
    subscription: impl Fn(&S) -> Subscription<M> + 'static,
) -> impl Fn(&S) -> Subscription<Wrapped<M>>
where
    M: Send + 'static,
{
    move |state| subscription(state).map(Wrapped::App)
}
