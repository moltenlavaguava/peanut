/// Contains the functions that read from a stylesheet and create a Style. Does not contain any stylehseets.
/// Also contains the stylesheet definition.
use iced::{
    Background, Border, Color, Font, Padding, Pixels, Shadow, Theme, Vector, border::Radius, color,
    font::Weight, padding, widget,
};

use crate::{styler::stylesheets, util::animating::ButtonProgress};

/// Helper fn for creating styles.
pub(crate) const fn radius(value: f32) -> Radius {
    Radius {
        top_left: value,
        top_right: value,
        bottom_left: value,
        bottom_right: value,
    }
}

/// No border at all. :D
pub(crate) const NO_BORDER: Border = Border {
    color: Color::TRANSPARENT,
    radius: Radius {
        bottom_left: 0.0,
        bottom_right: 0.0,
        top_left: 0.0,
        top_right: 0.0,
    },
    width: 0.0,
};

pub(crate) const NO_SHADOW: Shadow = Shadow {
    color: Color::TRANSPARENT,
    offset: Vector::new(0.0, 0.0),
    blur_radius: 0.0,
};

/// Border that only has a border radius. Nearly guarantees that
/// it will always make the button a pill shape.
/// TODO: remove this if needed
#[allow(unused)]
pub(crate) const FULL_ROUND_BORDER: Border = Border {
    color: Color::TRANSPARENT,
    radius: Radius {
        bottom_left: 10000.0,
        bottom_right: 10000.0,
        top_left: 10000.0,
        top_right: 10000.0,
    },
    width: 0.0,
};

pub(crate) const BUTTON_IDLE_SHADOW: Shadow = Shadow {
    color: color!(0, 0, 0, 0.4),
    blur_radius: 6.0,
    offset: Vector::new(0.0, 2.0),
};
pub(crate) const BUTTON_HOVERED_SHADOW: Shadow = Shadow {
    color: color!(0, 0, 0, 0.4),
    blur_radius: 12.0,
    offset: Vector::new(0.0, 4.0),
};
pub(crate) const BUTTON_PRESSED_SHADOW: Shadow = Shadow {
    color: color!(0, 0, 0, 0.4),
    blur_radius: 3.0,
    offset: Vector::new(0.0, 1.0),
};

#[derive(Debug, Clone, Copy)]
pub struct TextStyle {
    pub color: Color,
    pub text_size: f32,
    pub font: Font,
}
impl TextStyle {
    pub fn style(self) -> impl Fn(&Theme) -> widget::text::Style {
        move |_| widget::text::Style {
            color: Some(self.color),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonStatusBackgrounds {
    pub active: Option<Background>,
    pub hovered: Option<Background>,
    pub pressed: Option<Background>,
    pub disabled: Option<Background>,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonStyle {
    pub status_bgs: ButtonStatusBackgrounds,
    pub padding: Padding,
    pub border: Border,
    pub idle_shadow: Option<Shadow>,
    pub hovered_shadow: Option<Shadow>,
    pub pressed_shadow: Option<Shadow>,
    pub disabled_shadow: Option<Shadow>,
    override_bg: Option<Background>,
    override_shadow: Option<Shadow>,
}
impl ButtonStyle {
    /// Create a new [`ButtonStyle`].
    pub fn new(status_bgs: ButtonStatusBackgrounds) -> Self {
        Self {
            status_bgs,
            ..Default::default()
        }
    }
    /// Set the padding of this [`ButtonStyle`].
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }
    /// Set the border of this [`ButtonStyle`].
    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }
    /// Set the shadows of this [`ButtonStyle`].
    pub fn shadows(
        mut self,
        idle: Option<Shadow>,
        hovered: Option<Shadow>,
        pressed: Option<Shadow>,
        disabled: Option<Shadow>,
    ) -> Self {
        self.idle_shadow = idle;
        self.hovered_shadow = hovered;
        self.pressed_shadow = pressed;
        self.disabled_shadow = disabled;
        self
    }
    /// Force this [`ButtonStyle`] to render this [`Background`].
    /// Note: this is unused if the button is disabled.
    pub fn override_background(mut self, background: Background) -> Self {
        self.override_bg = Some(background);
        self
    }
    /// Force this [`ButtonStyle`] to render this [`Shadow`].
    /// Note: this is unused if the button is disabled.
    pub fn override_shadow(mut self, shadow: Shadow) -> Self {
        self.override_shadow = Some(shadow);
        self
    }
    /// Converts this [`ButtonStyle`] into a style accepted by iced.
    pub fn style(self) -> impl Fn(&Theme, widget::button::Status) -> widget::button::Style {
        move |_, s| {
            use widget::button::Status;

            // gather data
            let (mut background, mut maybe_shadow) = match s {
                Status::Active => (self.status_bgs.active, self.idle_shadow),
                Status::Disabled => (self.status_bgs.disabled, self.disabled_shadow),
                Status::Hovered => (self.status_bgs.hovered, self.hovered_shadow),
                Status::Pressed => (self.status_bgs.pressed, self.pressed_shadow),
            };

            // if there's an override and this isn't disabled, instead use that
            if !matches!(s, Status::Disabled) {
                if let Some(bg) = self.override_bg {
                    background = Some(bg);
                }
                if let Some(sh) = self.override_shadow {
                    maybe_shadow = Some(sh);
                }
            }

            let mut style = widget::button::Style {
                background,
                border: self.border,
                ..widget::button::Style::default()
            };
            // replace shadow if needed
            if let Some(shadow) = maybe_shadow {
                style.shadow = shadow
            };

            style
        }
    }
    /// Adjusts this [`ButtonStyle`] to support being animated. Takes progress of being
    /// hovered and pressed and interpolates colors and shadows how you would expect.
    /// If animating / coloring is desired past what the button's normal colors are,
    /// then use other methods or do so manually. Both progress values are expected
    /// to be betweeen 0.0 and 1.0.
    /// Note: 'disabled' values are unused here.
    pub fn full_animatible(mut self, progress: ButtonProgress) -> Self {
        // If there is both hover and press progresses, assume the button is in
        // a "pressed" state.
        let ButtonStatusBackgrounds {
            active,
            hovered,
            pressed,
            ..
        } = self.status_bgs;
        // map colors for interpolation
        let active_bg = active.unwrap_or(Background::Color(Color::TRANSPARENT));
        let hovered_bg = hovered.unwrap_or(Background::Color(Color::TRANSPARENT));
        let pressed_bg = pressed.unwrap_or(Background::Color(Color::TRANSPARENT));

        // same with shadows
        let idle_shadow = self.idle_shadow.unwrap_or(NO_SHADOW);
        let hovered_shadow = self.hovered_shadow.unwrap_or(NO_SHADOW);
        let pressed_shadow = self.pressed_shadow.unwrap_or(NO_SHADOW);

        // make the animating logic generic
        fn animate<T: crate::util::traits::Interpolable>(
            idle: T,
            hovered: T,
            pressed: T,
            progress: &ButtonProgress,
        ) -> T {
            // interpolate to hovered
            let temp_hovered = idle.interpolated(hovered, progress.hover_progress());

            // interpolate to pressed
            temp_hovered.interpolated(pressed, progress.press_progress())
        }

        // override the background and shadow
        let new_bg = animate(active_bg, hovered_bg, pressed_bg, &progress);
        let new_shadow = animate(idle_shadow, hovered_shadow, pressed_shadow, &progress);

        self.override_bg = Some(new_bg);
        self.override_shadow = Some(new_shadow);

        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContainerStyle {
    pub bg_color: Option<Background>,
    pub border: Border,
}
impl ContainerStyle {
    pub fn style(self) -> impl Fn(&Theme) -> widget::container::Style {
        move |_| widget::container::Style {
            background: self.bg_color,
            border: self.border,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollableStyle {
    pub v_scroll_rail_bg: Option<Background>,
    pub v_scroll_scroller_bg: Background,
}
impl ScrollableStyle {
    pub fn style(
        self,
        container_style: ContainerStyle,
    ) -> impl Fn(&Theme, widget::scrollable::Status) -> widget::scrollable::Style {
        move |t, s| widget::scrollable::Style {
            container: container_style.style()(t),
            vertical_rail: widget::scrollable::Rail {
                background: self.v_scroll_rail_bg,
                scroller: widget::scrollable::Scroller {
                    background: self.v_scroll_scroller_bg,
                    border: Border::default(),
                },
                border: Border::default(),
            },
            ..widget::scrollable::default(t, s)
        }
    }
}

pub struct SliderStyle {
    uncovered_bg: Background,
    covered_bg: Background,
    handle_bg: Background,
    width: f32,
}
impl SliderStyle {
    pub fn style(self) -> impl Fn(&Theme, widget::slider::Status) -> widget::slider::Style {
        move |_t, _s| widget::slider::Style {
            rail: widget::slider::Rail {
                backgrounds: (self.covered_bg, self.uncovered_bg),
                border: Border::default(),
                width: self.width,
            },
            handle: widget::slider::Handle {
                background: self.handle_bg,
                shape: widget::slider::HandleShape::Circle {
                    radius: (self.width * 1.2).round(),
                },
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }
}

pub struct TextInputStyle {
    bg: Background,
    border_color: Color,
    border_width: f32,
    corner_radius: f32,
    placeholder_text_color: Color,
    text_color: Color,
    selection_color: Color,
}
impl TextInputStyle {
    pub fn style(self) -> impl Fn(&Theme, widget::text_input::Status) -> widget::text_input::Style {
        move |_t, _s| widget::text_input::Style {
            background: self.bg,
            border: Border {
                color: self.border_color,
                width: self.border_width,
                radius: Radius::new(self.corner_radius),
            },
            icon: Color::TRANSPARENT,
            placeholder: self.placeholder_text_color,
            value: self.text_color,
            selection: self.selection_color,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RuleStyle {
    color: Color,
    radius: Radius,
}
impl RuleStyle {
    pub fn style(self) -> impl Fn(&Theme) -> widget::rule::Style {
        move |_t| widget::rule::Style {
            color: self.color,
            radius: self.radius,
            fill_mode: widget::rule::FillMode::Full,
            snap: true,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProgressBarStyle {
    fill_bg: Background,
    bg: Background,
    border: Border,
}
impl ProgressBarStyle {
    pub fn style(self) -> impl Fn(&Theme) -> widget::progress_bar::Style {
        move |_t| widget::progress_bar::Style {
            background: self.bg,
            bar: self.fill_bg,
            border: self.border,
        }
    }
}

/// Provides basic information that applies to all rendered notifications.
/// Notifications are containers that overlay the gui to provide information.
#[derive(Debug, Clone)]
pub struct NotificationStyle {
    pub notification_width: f32,
}

#[derive(Debug, Clone)]
pub struct Stylesheet {
    // Text
    pub main_text_color: Color,
    pub error_text_color: Color,
    pub default_font: Font,
    pub secondary_text_color: Color,

    pub secondary_rule_color: Color,

    // Backgrounds
    pub main_content_bg: Background,
    pub secondary_content_bg: Background,
    pub sub_content_bg: Background,
    pub accent_color_bg: Background,
    pub interactable_bg: Background,
    pub overlay_bg: Background,
    pub default_button_border: Border,

    // Shadows
    pub button_idle_shadow: Shadow,
    pub button_pressed_shadow: Shadow,
    pub button_hovered_shadow: Shadow,
    pub button_disabled_shadow: Shadow,

    pub text_input_border_color: Color,
    pub home_menu_widget_border_color: Color,
    pub interactable_color: Color,
    pub default_button_status_bgs: ButtonStatusBackgrounds,
    pub tracklist_button_status_bgs: ButtonStatusBackgrounds,
    pub secondary_button_status_bgs: ButtonStatusBackgrounds,
    pub default_modal_background_alpha: f32,
}
impl Stylesheet {
    pub fn default_text(&self) -> TextStyle {
        TextStyle {
            color: self.main_text_color,
            text_size: 16.0,
            font: self.default_font,
        }
    }
    pub fn same_size_secondary_text(&self) -> TextStyle {
        let mut s = self.secondary_text();
        s.text_size = self.default_text().text_size;
        s
    }
    pub fn secondary_text(&self) -> TextStyle {
        TextStyle {
            color: self.secondary_text_color,
            text_size: 14.0,
            font: self.default_font,
        }
    }
    pub fn title_text(&self) -> TextStyle {
        TextStyle {
            color: self.main_text_color,
            text_size: 20.0,
            font: Font {
                weight: Weight::Bold,
                ..self.default_font
            },
        }
    }
    pub fn error_text(&self) -> TextStyle {
        let mut s = self.default_text();
        s.color = self.error_text_color;
        s
    }
    pub fn left_menu_bold_text(&self) -> TextStyle {
        TextStyle {
            color: self.secondary_text_color,
            font: Font {
                weight: Weight::Bold,
                ..self.default_font
            },
            ..self.default_text()
        }
    }
    pub fn left_menu_sub_text(&self) -> TextStyle {
        TextStyle {
            color: self.secondary_text_color,
            ..self.secondary_text()
        }
    }
    pub fn default_button(&self) -> ButtonStyle {
        ButtonStyle::new(self.default_button_status_bgs)
            .padding(padding::all(8))
            .border(self.default_button_border)
            .shadows(
                Some(self.button_idle_shadow),
                Some(self.button_hovered_shadow),
                Some(self.button_pressed_shadow),
                Some(self.button_disabled_shadow),
            )
    }
    pub fn secondary_button(&self) -> ButtonStyle {
        ButtonStyle::new(self.secondary_button_status_bgs)
            .padding(padding::all(8))
            .border(self.default_button_border)
            .shadows(
                Some(self.button_idle_shadow),
                Some(self.button_hovered_shadow),
                Some(self.button_pressed_shadow),
                Some(self.button_disabled_shadow),
            )
    }
    pub fn track_button(&self) -> ButtonStyle {
        ButtonStyle::new(self.tracklist_button_status_bgs).padding(padding::all(8))
    }
    pub fn invisible_button(&self) -> ButtonStyle {
        ButtonStyle::new(ButtonStatusBackgrounds {
            active: None,
            hovered: None,
            pressed: None,
            disabled: None,
        })
    }
    pub fn main_content(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(self.main_content_bg),
            border: NO_BORDER,
        }
    }
    /// Does no styling to its interior components.
    pub fn blank_container(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: None,
            border: NO_BORDER,
        }
    }
    pub fn menu_content(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(self.secondary_content_bg),
            border: NO_BORDER,
        }
    }
    pub fn sub_content(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(self.sub_content_bg),
            border: NO_BORDER,
        }
    }
    pub fn overlay_content(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(self.overlay_bg),
            border: NO_BORDER.rounded(4),
        }
    }
    pub fn home_widget_container(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(self.main_content_bg),
            border: Border {
                color: self.home_menu_widget_border_color,
                width: 2.0,
                radius: Radius::new(4),
            },
        }
    }
    pub fn default_scrollable(&self) -> ScrollableStyle {
        ScrollableStyle {
            v_scroll_rail_bg: Some(self.accent_color_bg),
            v_scroll_scroller_bg: self.interactable_bg,
        }
    }
    pub fn default_slider(&self) -> SliderStyle {
        SliderStyle {
            uncovered_bg: self.accent_color_bg,
            covered_bg: self.interactable_bg,
            handle_bg: self.interactable_bg,
            width: 6.0,
        }
    }
    pub fn default_text_input(&self) -> TextInputStyle {
        TextInputStyle {
            bg: self.accent_color_bg,
            border_color: self.text_input_border_color,
            border_width: 1.0,
            corner_radius: 0.0,
            placeholder_text_color: self.secondary_text_color,
            text_color: self.main_text_color,
            selection_color: self.interactable_color.scale_alpha(0.5),
        }
    }
    pub fn default_rule(&self, radius: impl Into<Pixels>) -> RuleStyle {
        RuleStyle {
            color: self.main_text_color,
            radius: Radius::new(radius),
        }
    }
    pub fn secondary_rule(&self, radius: impl Into<Pixels>) -> RuleStyle {
        RuleStyle {
            color: self.secondary_rule_color,
            radius: Radius::new(radius),
        }
    }
    pub fn default_progress_bar(&self) -> ProgressBarStyle {
        ProgressBarStyle {
            fill_bg: Background::Color(self.interactable_color),
            bg: self.accent_color_bg,
            border: NO_BORDER,
        }
    }
    pub fn default_modal(&self) -> ContainerStyle {
        self.home_widget_container()
    }
    pub fn default_modal_background(&self) -> ContainerStyle {
        ContainerStyle {
            bg_color: Some(Background::Color(Color::from_rgba(
                0.0,
                0.0,
                0.0,
                self.default_modal_background_alpha,
            ))),
            border: NO_BORDER,
        }
    }
    pub fn default_notification(&self) -> NotificationStyle {
        NotificationStyle {
            notification_width: 400.0,
        }
    }
}

// Tack on app stylesheet data to any theme
pub trait AppTheme {
    fn stylesheet(&self) -> &Stylesheet;
}

impl AppTheme for Theme {
    fn stylesheet(&self) -> &Stylesheet {
        match &self {
            Theme::Dark => &stylesheets::dark::DARK_STYLESHEET,
            _ => panic!("Unsupported theme used"),
        }
    }
}
