use crate::styler::styles::{
    BUTTON_HOVERED_SHADOW, BUTTON_IDLE_SHADOW, BUTTON_PRESSED_SHADOW, ButtonStatusBackgrounds,
    NO_SHADOW, Stylesheet, radius,
};
use iced::{Background, Border, Color, Font, color};

pub const DARK_STYLESHEET: Stylesheet = Stylesheet {
    main_text_color: color!(255, 255, 255),
    error_text_color: color!(0xDC143C),
    default_font: Font::DEFAULT,
    secondary_text_color: color!(200, 200, 200),

    main_content_bg: Background::Color(color!(40, 40, 40)),
    secondary_content_bg: Background::Color(color!(20, 20, 20)),
    sub_content_bg: Background::Color(color![30, 30, 30]),

    accent_color_bg: Background::Color(color!(45, 45, 45)),

    secondary_rule_color: color!(0, 94, 245, 0.5),

    text_input_border_color: color!(55, 55, 55),
    home_menu_widget_border_color: color!(30, 30, 30),

    interactable_bg: Background::Color(color!(14, 96, 230)),
    interactable_color: color!(14, 96, 230),

    default_button_status_bgs: ButtonStatusBackgrounds {
        active: Some(Background::Color(color!(14, 96, 230))),
        hovered: Some(Background::Color(color!(32, 113, 245))),
        pressed: Some(Background::Color(color!(10, 86, 209))),
        // pressed: Some(Background::Color(color!(255, 0, 0))), // :p
        disabled: Some(Background::Color(color!(1, 39, 99))),
    },
    secondary_button_status_bgs: ButtonStatusBackgrounds {
        active: Some(Background::Color(color!(143, 143, 143))),
        hovered: Some(Background::Color(color!(153, 153, 153))),
        pressed: Some(Background::Color(color!(133, 133, 133))),
        disabled: Some(Background::Color(color!(123, 123, 123))),
    },
    // default_button_status_bgs: ButtonStatusBackgrounds {
    //     active: None,
    //     hovered: None,
    //     pressed: None,
    //     disabled: None,
    // },
    tracklist_button_status_bgs: ButtonStatusBackgrounds {
        active: None,
        hovered: Some(Background::Color(color!(64, 64, 64))),
        pressed: Some(Background::Color(color!(50, 50, 50))),
        disabled: None,
    },
    default_modal_background_alpha: 0.6,
    overlay_bg: Background::Color(color!(140, 140, 140, 0.5)),
    default_button_border: Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: radius(4.0),
    },

    // Shadows
    button_idle_shadow: BUTTON_IDLE_SHADOW,
    button_hovered_shadow: BUTTON_HOVERED_SHADOW,
    button_pressed_shadow: BUTTON_PRESSED_SHADOW,
    button_disabled_shadow: NO_SHADOW,
};
