use iced::{
    Alignment, Element, Length,
    widget::{Stack, column, container},
};
use peanut_gui_utils::{
    styler::{AbstractNotification, Styler},
    util::animating::AnimationContext,
};

use crate::service::gui::{
    App, message::Message, modal::Modal, widget_utils::notification::NotificationRenderData,
};

pub fn build_page<'a>(
    content: impl Into<Element<'a, Message>>,
    notifications: Option<Vec<AbstractNotification<'a, Message>>>,
    notification_render_data: NotificationRenderData,
    modal: Option<&'a Modal<App, Message>>,
    app: &'a App,
    styler: &Styler,
    context: &AnimationContext<'a, iced::widget::Id>,
) -> Element<'a, Message> {
    let mut stack = Stack::new().push(content);
    if let Some(notifications) = notifications {
        // build the notification list
        let n_list = notifications.into_iter().map(|n| n.into());
        let n_col = column(n_list)
            .spacing(notification_render_data.spacing)
            .align_x(Alignment::End);
        let c = container(n_col)
            .align_right(Length::Fill)
            .align_bottom(Length::Fill)
            .padding(notification_render_data.side_padding);
        stack = stack.push(c);
    }
    if let Some(modal) = modal {
        // add the modal on top of everything else
        let content = modal.view(app, styler, context);
        stack = stack.push(content);
    }
    stack.into()
}
