use iced::{Background, Color, Padding, Vector, widget::Button};

use crate::custom_widgets::full_button::FullButton;

/// Simple trait to make scaling [`Padding`](iced::Padding) easier.
pub trait PaddingScale {
    fn scale(&self, scale: f32) -> Self;
}
impl PaddingScale for Padding {
    fn scale(&self, scale: f32) -> Self {
        Padding {
            bottom: self.bottom * scale,
            left: self.left * scale,
            right: self.right * scale,
            top: self.top * scale,
        }
    }
}

/// Marker trait signifying what is "more or less" a button.
pub trait ButtonLike {}

impl<'a, Message> ButtonLike for Button<'a, Message> {}
impl<'a, Message> ButtonLike for FullButton<'a, Message> {}

/// Very similar to the trait [`iced::animation::Interlopable`], but implemented for traits that
/// iced does not implement.
pub trait Interpolable {
    fn interpolated(&self, other: Self, ratio: f32) -> Self;
}

// implement the blanket for Color
impl Interpolable for Color {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        iced::animation::Interpolable::interpolated(&self, other, ratio)
    }
}

impl Interpolable for iced::Shadow {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        let color = self.color.interpolated(other.color, ratio);
        let blur_radius = iced::animation::Interpolable::interpolated(
            &self.blur_radius,
            other.blur_radius,
            ratio,
        );
        let offset_x =
            iced::animation::Interpolable::interpolated(&self.offset.x, other.offset.x, ratio);
        let offset_y =
            iced::animation::Interpolable::interpolated(&self.offset.y, other.offset.y, ratio);
        let offset = Vector::new(offset_x, offset_y);
        Self {
            color,
            blur_radius,
            offset,
        }
    }
}

impl Interpolable for Background {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        match (self, other) {
            // color part
            (Background::Color(start), Background::Color(end)) => {
                Background::Color(start.interpolated(end, ratio))
            }

            // cheap background 'animation' i guess?
            // TODO: if backgrounds are actually used,
            // more fully implement this
            (_, end) => {
                if ratio >= 0.5 {
                    end
                } else {
                    self.clone()
                }
            }
        }
    }
}
