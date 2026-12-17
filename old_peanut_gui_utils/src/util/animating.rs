use std::{
    collections::HashMap,
    hash::Hash,
    time::{Duration, Instant},
};

use iced::{Animation, Element, animation::Easing, widget::transition::Transition};

use crate::{
    custom_widgets::full_button::FullButton,
    styler::{AbstractButton, AbstractWidget, Styler},
};

/// Utility struct for defining how long a button has been
/// being hovered or pressed down for. Both values are
/// meant to be passed in as floats from 0.0 to 1.0.
#[derive(Debug, Clone)]
pub struct ButtonProgress {
    hover: f32,
    press: f32,
}
impl ButtonProgress {
    /// Create a new [`ButtonProgress`].
    pub fn new(hover: f32, press: f32) -> Self {
        Self { hover, press }
    }
    /// Report the amount of progress the button
    /// has from transitioning to "unhovered"
    /// to "hovered."
    pub fn hover_progress(&self) -> f32 {
        self.hover
    }
    /// Report the amount of progress the button
    /// has from transitioning to "unpressed"
    /// to "pressed."
    pub fn press_progress(&self) -> f32 {
        self.press
    }
    /// Whether or not the button is being
    /// hovered.
    pub fn hovering(&self) -> bool {
        self.hover_progress() > 0.0
    }
    /// Whether or not the button is being
    /// pressed.
    pub fn pressed(&self) -> bool {
        self.press_progress() > 0.0
    }
}

/// General function for animating widgets. Mostly just a wrapper around
/// iced's [`Transition`](iced::widget::transition::Transition) widget.
pub fn animate<'a, P, E, Message>(
    init: impl Fn() -> P + 'a,
    current_state: P::Value,
    view: impl Fn(&P, Instant) -> E + 'a,
) -> Transition<'a, Message, iced::Theme, iced::Renderer, P>
where
    P: iced::widget::transition::Program,
    E: Into<Element<'a, Message>>,
{
    Transition::new(init, current_state, view)
}

/// Modification of [`animate`] that allows for a [`Styler`] to be used
/// in the build closure.
pub fn animate_with_styler<'a, P, E, Message>(
    init: impl Fn() -> P + 'a,
    current_state: P::Value,
    styler: &Styler,
    view: impl Fn(&P, Instant, &Styler) -> E + 'a,
) -> Transition<'a, Message, iced::Theme, iced::Renderer, P>
where
    P: iced::widget::transition::Program,
    E: Into<Element<'a, Message>>,
{
    // clone styler so closure is ok with it
    let styler = styler.clone();
    let view = move |p: &P, now| view(p, now, &styler);
    animate(init, current_state, view)
}

/// Basic struct storing information about a button's state.
/// Used for animating.
#[derive(Debug, Clone, Default)]
pub struct ButtonMouseData {
    pub hover: bool,
    pub press: bool,
}
impl ButtonMouseData {
    /// Create a new [`ButtonMouseData`].
    pub fn new(hover: bool, press: bool) -> Self {
        Self { hover, press }
    }
    /// Modify this data with a [`ButtonMouseChange`].
    pub fn change(&mut self, change: ButtonMouseChange) {
        match change {
            ButtonMouseChange::Hover(state) => self.hover = state,
            ButtonMouseChange::Press(state) => self.press = state,
        }
    }
}

/// Stores one action done on a button. Used for modifying
/// [`ButtonMouseData`] and animating.
#[derive(Debug, Clone)]
pub enum ButtonMouseChange {
    /// The button's hover state changed.
    /// Self explanatory.
    Hover(bool),
    /// The button's press state changed.
    /// Note that "Press" relates to
    /// mouse down and mouse up actions.
    Press(bool),
}

/// Stores an action of a button along with it's "id".
#[derive(Debug, Clone)]
pub struct ButtonChangeID<T> {
    pub id: T,
    pub change: ButtonMouseChange,
}
impl<T> ButtonChangeID<T> {
    pub fn new(id: T, change: ButtonMouseChange) -> Self {
        Self { id, change }
    }
}

/// Helper function to fully create an animated button from
/// an abstract button and its related data.
///
/// Note that any maps made on the button before it is converted
/// into a [`FullButton`] are discarded. This is not unique to this
/// function, but this function does require [`AbstractButton`]s that
/// are built into [`FullButton`]s.
pub fn animate_button<'a, 'b, Message, T: Eq + Hash>(
    make_button: impl Fn(&Styler) -> AbstractButton<'a, Message, FullButton<'a, Message>> + Clone + 'a,
    context: ButtonContext<'a, T>,
) -> Transition<'a, Message, iced::Theme, iced::Renderer, Animation<bool>>
where
    // Message needs to be able to be created from
    // a button mouse change
    Message: Clone + 'a + From<ButtonChangeID<T>>,
    T: Clone + 'a,
{
    // unwrap data
    let data = context.data().clone();
    let styler = context.styler();
    let id = context.id().clone();
    // for 2 animations 2 transitions are needed
    // layer 1: hover
    animate_with_styler(
        || {
            Animation::new(false)
                .duration(Duration::from_millis(100))
                .easing(Easing::EaseOutCubic)
        },
        data.hover,
        &styler,
        move |anim, now, styler| {
            // interpolate progress for hover
            let hover_progress = anim.interpolate(0.0, 1.0, now);
            // copy things
            let make_button = make_button.clone();
            let id = id.clone();
            // layer 2: press
            animate_with_styler(
                || {
                    Animation::new(false)
                        .duration(Duration::from_millis(40))
                        .easing(Easing::EaseOutCubic)
                },
                data.press,
                styler,
                move |anim, now, styler| {
                    // interpolate progress for press
                    let press_progress = anim.interpolate(0.0, 1.0, now);
                    // build progress data
                    let progress = ButtonProgress::new(hover_progress, press_progress);
                    // copy.. again
                    let id = id.clone();
                    // map button
                    let mut b = make_button(styler).map(move |b| {
                        b.on_press_down(Message::from(ButtonChangeID::new(
                            id.clone(),
                            ButtonMouseChange::Press(true),
                        )))
                        .on_release(Message::from(ButtonChangeID::new(
                            id.clone(),
                            ButtonMouseChange::Press(false),
                        )))
                        .on_hover(Message::from(ButtonChangeID::new(
                            id.clone(),
                            ButtonMouseChange::Hover(true),
                        )))
                        .on_unhover(Message::from(ButtonChangeID::new(
                            id,
                            ButtonMouseChange::Hover(false),
                        )))
                    });
                    // make it able to be animated
                    b.style = b.style.full_animatible(progress);
                    b
                },
            )
        },
    )
}

/// App-wide animating context. Contains the styler for creating widget
/// closures and button animation data.
pub struct AnimationContext<'a, I: Eq + Hash> {
    pub styler: &'a Styler,
    pub button_data: &'a HashMap<I, ButtonMouseData>,
}
impl<'a, I: Eq + Hash> AnimationContext<'a, I> {
    /// Create a new [`AnimationContext`].
    pub fn new(styler: &'a Styler, button_data: &'a HashMap<I, ButtonMouseData>) -> Self {
        Self {
            styler,
            button_data,
        }
    }
    /// Create a new [`ButtonContext`] with a reference to the styler,
    /// the button's unique id, and its button data.
    pub fn button(&self, id: I) -> ButtonContext<'a, I> {
        // get the button's data or produce a default
        let data = self.button_data.get(&id).cloned().unwrap_or_default();
        ButtonContext::new(&self.styler, id, data)
    }
}

/// Animating context specific to a single button. Contains styling data
/// and an id for a specific button.
pub struct ButtonContext<'a, I: Eq + Hash> {
    styler: &'a Styler,
    id: I,
    data: ButtonMouseData,
}
impl<'a, I: Eq + Hash> ButtonContext<'a, I> {
    pub fn new(styler: &'a Styler, id: I, data: ButtonMouseData) -> Self {
        Self { styler, id, data }
    }
    pub fn id(&self) -> &I {
        &self.id
    }
    pub fn styler(&self) -> &'a Styler {
        &self.styler
    }
    pub fn data(&self) -> &ButtonMouseData {
        &self.data
    }
}

/// Trait for any app-like struct. Requires methods to access
/// animation data to provide [`AnimationContext`].
pub trait Animatible<'a, I: Eq + Hash> {
    /// Get a reference to the [`HashMap`] of [`ButtonMouseData`] in this app.
    fn button_data(&self) -> &HashMap<I, ButtonMouseData>;
    /// Get a mutable reference to the [`HashMap`] of [`ButtonMouseData`] in this app.
    fn button_data_mut(&mut self) -> &mut HashMap<I, ButtonMouseData>;
    /// Create the [`AnimationContext`] for this app.
    fn animation_context(&'a self, styler: &'a Styler) -> AnimationContext<'a, I> {
        AnimationContext::new(styler, self.button_data())
    }
}
