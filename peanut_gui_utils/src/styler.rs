use std::time::Duration;

use iced::{Element, Pixels, widget::tooltip};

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
    styles::AppTheme,
    text::{AbstractText, TextStyler},
    text_input::{AbstractTextInput, TextInputStyler},
    track_overlay::{AbstractTrackOverlay, TrackOverlayStyler},
};

/// Marks a struct as having the characteristic of containing widget data but not a constructed widget itself.
pub trait AbstractWidget<'a, T>
where
    T: Into<Element<'a, Self::Message>>,
{
    type Message: 'a;
    /// Converts this [`AbstractWidget`] into an opaque [`Element`]. If access to the interior element is desired,
    /// consider using [`map`](`Self::map`) to modify the inner widget first.
    fn build(self) -> Element<'a, Self::Message>;
    fn map(self, map: impl FnOnce(T) -> T + 'a) -> Self;
}

/// Contains data needed for creating tooltips.
#[derive(Debug, Clone)]
pub struct TooltipConfig {
    position: tooltip::Position,
    delay: Duration,
    gap: Pixels,
}
impl TooltipConfig {
    pub fn new(position: tooltip::Position, delay: Duration, gap: impl Into<Pixels>) -> Self {
        Self {
            position,
            delay,
            gap: gap.into(),
        }
    }
    pub fn position(&self) -> tooltip::Position {
        self.position
    }
    pub fn delay(&self) -> Duration {
        self.delay
    }
}
impl Default for TooltipConfig {
    fn default() -> Self {
        Self {
            position: tooltip::Position::Top,
            delay: Duration::from_millis(500),
            gap: Pixels(0.0),
        }
    }
}

/// Addon trait for some [`AbstractWidget`]s that allows for a tooltip to be displayed without
/// any extra tooltip text info (meaning the contents of the tooltip is provided by the widget
/// itself).
pub trait AutoTooltip<'a, T>: AbstractWidget<'a, T>
where
    T: Into<Element<'a, Self::Message>>,
{
    fn tooltip(
        &mut self,
        config: TooltipConfig,
        tooltip: impl Into<Element<'a, Self::Message>>,
    ) -> Self;
    fn build_tooltip(
        other_content: impl Into<Element<'a, Self::Message>>,
        tooltip_content: impl Into<Element<'a, Self::Message>>,
        config: TooltipConfig,
    ) -> Element<'a, Self::Message> {
        tooltip(other_content, tooltip_content, config.position())
            .delay(config.delay)
            .gap(config.gap)
            .into()
    }
}

/// Helper struct meant to ease the creation of widgets.
/// Stores a single copy of a stylesheet.
#[derive(Clone)]
pub struct Styler<T = iced::Theme>
where
    T: styles::AppTheme,
{
    theme: T,
    stylesheet: Stylesheet,
    // stylers
    // button: ButtonStyler<'s>,
    // container: ContainerStyler<'s>,
    // notification: NotificationStyler<'s>,
    // progress_bar: ProgressBarStyler<'s>,
    // rule: RuleStyler<'s>,
    // scrollable: ScrollableStyler<'s>,
    // slider: SliderStyler<'s>,
    // text_input: TextInputStyler<'s>,
    // text: TextStyler<'s>,
    // track_overlay: TrackOverlayStyler<'s>,
}
impl<T> Styler<T>
where
    T: AppTheme,
{
    /// Creates a new [`Styler`].
    pub fn new(theme: T) -> Self
    where
        T: styles::AppTheme,
    {
        let stylesheet = theme.stylesheet();
        Self { theme, stylesheet }
    }
    /// Access the in-use [`Stylesheet`].
    pub fn stylesheet(&self) -> &Stylesheet {
        &self.stylesheet
    }
    /// Access the in-use theme.
    pub fn theme(&self) -> &T {
        &self.theme
    }
    /// Create a new [`ButtonStyler`].
    pub fn button(&self) -> ButtonStyler<'_> {
        let text = self.text();
        ButtonStyler::new(self.stylesheet(), text)
    }
    /// Create a new [`ContainerStyler`].
    pub fn container(&self) -> ContainerStyler<'_> {
        let text = self.text();
        ContainerStyler::new(self.stylesheet(), text)
    }
    /// Create a new [`NotificationStyler`].
    pub fn notification(&self) -> NotificationStyler<'_> {
        let container = self.container();
        let text = self.text();
        let progress_bar = self.progress_bar();
        NotificationStyler::new(self.stylesheet(), container, text, progress_bar)
    }
    /// Create a new [`ProgressBarStyler`].
    pub fn progress_bar(&self) -> ProgressBarStyler<'_> {
        ProgressBarStyler::new(self.stylesheet())
    }
    /// Create a new [`RuleStyler`].
    pub fn rule(&self) -> RuleStyler<'_> {
        RuleStyler::new(self.stylesheet())
    }
    /// Create a new [`ScrollableStyler`].
    pub fn scrollable(&self) -> ScrollableStyler<'_> {
        ScrollableStyler::new(&self.stylesheet())
    }
    /// Create a new [`SliderStyler`].
    pub fn slider(&self) -> SliderStyler<'_> {
        SliderStyler::new(self.stylesheet())
    }
    /// Create a new [`TextInputStyler`].
    pub fn text_input(&self) -> TextInputStyler<'_> {
        TextInputStyler::new(self.stylesheet())
    }
    /// Create a new [`TextStyler`].
    pub fn text(&self) -> TextStyler<'_> {
        TextStyler::new(self.stylesheet())
    }
    /// Create a new [`TrackOverlayStyler`].
    pub fn track_overlay(&self) -> TrackOverlayStyler<'_> {
        TrackOverlayStyler::new(self.stylesheet())
    }
}
