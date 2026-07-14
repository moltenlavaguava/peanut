use iced::Theme;

use crate::service::gui::styler::styles::{AppTheme, Stylesheet};

mod styles;
mod stylesheets;

// Child stylers
mod button;
mod container;
mod text;

/// Helper struct meant to ease the creation of widgets.
pub struct Styler {
    stylesheet: &'static Stylesheet,
}
impl Styler {
    /// Creates a new `Styler`.
    pub fn new(theme: &Theme) -> Self {
        Self {
            stylesheet: theme.stylesheet(),
        }
    }
}
