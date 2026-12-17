use std::any::Any;
use std::collections::{HashMap, HashSet};

use iced::{Element, Subscription, Task, Widget};

use crate::custom_widgets::probe::probe;
use crate::key::RawKey;

pub use crate::key::{Cursor, Key, Part, Scope, Slot};
pub use crate::marker::tracked;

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

/// Wraps your `view` for `iced::application`.
pub fn view<S, M>(
    view: impl for<'a> Fn(&'a S) -> Element<'a, M> + 'static,
) -> impl for<'a> Fn(&'a S) -> Element<'a, Wrapped<M>>
where
    M: 'static,
{
    move |state| probe(view(state).map(Wrapped::App), Wrapped::Live)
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
