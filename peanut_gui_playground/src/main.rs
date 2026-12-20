use std::time::Instant;

use iced::advanced::Widget;
use iced::widget::{button, column, text};
use iced::{Element, Subscription, Task, window};
use peanut_gui_utils::tracking::key::{Scope, Slot};
use peanut_gui_utils::tracking::tracked::tracked;
use peanut_gui_utils::ui::{self, Store};

fn main() -> iced::Result {
    iced::application(
        Demo::default,
        ui::update(Demo::update),
        ui::view(Demo::view),
    )
    .title("demo")
    .subscription(ui::subscription(Demo::subscription))
    .run()
}

/// One kind of per-widget state. Declared once; the type is its own name.
#[derive(Default, Clone, Copy)]
struct Clicks(u32);

impl Slot for Clicks {}

#[derive(Default)]
struct Demo {
    show_extra: bool,
    ticking: bool,
    frames: u32,
    store: Store,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleExtra,
    ToggleTicking,
    Frame(Instant),
    /// Carries the widget's address, not its state type.
    Clicked(Scope),
}

impl ui::Tracked for Demo {
    fn store(&self) -> &Store {
        &self.store
    }

    fn store_mut(&mut self) -> &mut Store {
        &mut self.store
    }
}

impl Demo {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleExtra => self.show_extra = !self.show_extra,
            Message::ToggleTicking => self.ticking = !self.ticking,
            Message::Frame(_now) => self.frames += 1,
            Message::Clicked(scope) => {
                self.store.get_mut_or_default(Clicks::key(scope)).0 += 1;
            }
        }

        Task::none()
    }

    /// Re-evaluated after every update, so the subscription follows state.
    fn subscription(&self) -> Subscription<Message> {
        if self.ticking {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let mut ids = Scope::root().cursor();

        let mut content = column![
            button("toggle extra").on_press(Message::ToggleExtra),
            button("toggle ticking").on_press(Message::ToggleTicking),
            text(format!("frames: {}", self.frames)),
            // Fixed structure: automatic numbers are fine.
            self.counter(ids.next_child()),
            self.counter(ids.next_child()),
        ]
        .spacing(10);

        // Optional part: use a name so it can't shift anything else.
        if self.show_extra {
            content = content.push(self.counter(ids.child("extra")));
        }

        // `Column` holds one child type (`Element` here), so a bare widget has
        // to be boxed before it is pushed, and `Column` has no `From` impl for
        // `Element`, so the root is boxed the same way.
        Widget::_boxed(content.push(Widget::_boxed(text(format!(
            "stored entries: {}",
            self.store.len()
        )))))
    }

    /// A reusable component: it only knows the address it was given.
    fn counter(&self, scope: Scope) -> Element<'_, Message> {
        let key = Clicks::key(scope);
        let count = self.store.get(key).map_or(0, |clicks| clicks.0);

        tracked(
            key,
            button(text(format!("clicks: {count}"))).on_press(Message::Clicked(scope)),
        )
        .into()
    }
}
