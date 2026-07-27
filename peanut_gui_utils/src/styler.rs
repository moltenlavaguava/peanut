use iced::Element;

mod styles;
mod stylesheets;

// Child stylers
mod button;
mod container;
mod notification;
mod progress_bar;
mod rule;
mod scrollable;
mod slider;
mod text;
mod text_input;
mod track_overlay;

// re-exports

use crate::styler::styles::Stylesheet;

pub use {
    button::{AbstractButton, ButtonStyler},
    container::{AbstractContainer, ContainerStyler},
    notification::{AbstractNotification, NotificationStyler},
    progress_bar::{AbstractProgressBar, ProgressBarStyler},
    rule::{AbstractRule, RuleStyler},
    scrollable::{AbstractScrollable, ScrollableStyler},
    slider::{AbstractSlider, SliderStyler},
    text::{AbstractText, TextStyler},
    text_input::{AbstractTextInput, TextInputStyler},
    track_overlay::{AbstractTrackOverlay, TrackOverlayStyler},
};

/// Marks a struct as having the characteristic of containing widget data but not a constructed widget itself.
pub trait AbstractWidget<'a, T>
where
    T: Into<Element<'a, Self::Message>>,
{
    type Message;
    /// Converts this [`AbstractWidget`] into an opaque [`Element`]. If access to the interior element is desired,
    /// consider using [`map`](`Self::map`) to modify the inner widget first.
    fn build(self) -> Element<'a, Self::Message>;
    fn map(self, map: impl FnOnce(T) -> T + 'a) -> Self;
}

pub trait Stylable<T>
where
    T: styles::AppTheme,
{
    fn theme(&self) -> &T;
    fn styler<'s>(&'s self) -> Styler<'s>
    where
        T: 's,
    {
        Styler::new(self.theme())
    }
}

/// Helper struct meant to ease the creation of widgets.
#[derive(Clone)]
pub struct Styler<'s> {
    stylesheet: &'s Stylesheet,
    // stylers
    button: ButtonStyler<'s>,
    container: ContainerStyler<'s>,
    notification: NotificationStyler<'s>,
    progress_bar: ProgressBarStyler<'s>,
    rule: RuleStyler<'s>,
    scrollable: ScrollableStyler<'s>,
    slider: SliderStyler<'s>,
    text_input: TextInputStyler<'s>,
    text: TextStyler<'s>,
    track_overlay: TrackOverlayStyler<'s>,
}
impl<'s> Styler<'s> {
    /// Creates a new [`Styler`].
    pub fn new<T>(theme: &'s T) -> Self
    where
        T: styles::AppTheme,
    {
        Self::from_stylesheet(theme.stylesheet())
    }
    /// Create a new [`Styler`] from a stylesheet.
    pub fn from_stylesheet(stylesheet: &'s Stylesheet) -> Self {
        let text = TextStyler::new(stylesheet);
        let track_overlay = TrackOverlayStyler::new(stylesheet);
        let text_input = TextInputStyler::new(stylesheet);
        let slider = SliderStyler::new(stylesheet);
        let scrollable = ScrollableStyler::new(stylesheet);
        let rule = RuleStyler::new(stylesheet);
        let progress_bar = ProgressBarStyler::new(stylesheet);
        let button = ButtonStyler::new(stylesheet, text.clone());
        let container = ContainerStyler::new(stylesheet);
        let notification = NotificationStyler::new(
            stylesheet,
            container.clone(),
            text.clone(),
            progress_bar.clone(),
        );

        Self {
            stylesheet,
            button,
            container,
            notification,
            progress_bar,
            rule,
            scrollable,
            slider,
            text_input,
            text,
            track_overlay,
        }
    }
    /// Access the in-use [`Stylesheet`].
    pub fn stylesheet(&self) -> &'s Stylesheet {
        &self.stylesheet
    }

    /// Access the [`ButtonStyler`].
    pub fn button(&self) -> &ButtonStyler<'s> {
        &self.button
    }
    /// Access the [`ContainerStyler`].
    pub fn container(&self) -> &ContainerStyler<'s> {
        &self.container
    }
    /// Access the [`NotificationStyler`].
    pub fn notification(&self) -> &NotificationStyler<'s> {
        &self.notification
    }
    /// Access the [`ProgressBarStyler`].
    pub fn progress_bar(&self) -> &ProgressBarStyler<'s> {
        &self.progress_bar
    }
    /// Access the [`RuleStyler`].
    pub fn rule(&self) -> &RuleStyler<'s> {
        &self.rule
    }
    /// Access the [`ScrollableStyler`].
    pub fn scrollable(&self) -> &ScrollableStyler<'s> {
        &self.scrollable
    }
    /// Access the [`SliderStyler`].
    pub fn slider(&self) -> &SliderStyler<'s> {
        &self.slider
    }
    /// Access the [`TextInputStyler`].
    pub fn text_input(&self) -> &TextInputStyler<'s> {
        &self.text_input
    }
    /// Access the [`TextStyler`].
    pub fn text(&self) -> &TextStyler<'s> {
        &self.text
    }
    /// Access the [`TrackOverlayStyler`].
    pub fn track_overlay(&self) -> &TrackOverlayStyler<'s> {
        &self.track_overlay
    }
}
