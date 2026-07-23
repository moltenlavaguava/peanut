use iced::Padding;

pub mod download;
pub mod init;
pub mod playing;

#[derive(Debug, Clone, Copy)]
pub struct NotificationRenderData {
    pub side_padding: Padding,
    pub spacing: f32,
}
