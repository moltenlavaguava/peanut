use std::{any::Any, fmt::Debug, hash::Hash, sync::Arc};

use iced::{
    Element, Length, Padding, Task,
    widget::{column, container, opaque, space},
};
use peanut_gui_utils::{
    styler::{AbstractWidget, Styler},
    util::animating::{AnimationContext, ButtonChangeID},
};

pub mod edit_playlist;
pub mod new_playlist;

#[derive(Debug, Clone)]
enum AbstractModalMessage<Local, Global> {
    Local(Local),
    Global(Global),
}

impl<I, Local, Global> From<ButtonChangeID<I>> for AbstractModalMessage<Local, Global>
where
    I: Eq + Hash,
    Global: From<ButtonChangeID<I>>,
{
    fn from(value: ButtonChangeID<I>) -> Self {
        AbstractModalMessage::Global(Global::from(value))
    }
}
#[derive(Debug, Clone)]
pub struct ModalMessage {
    pub msg: Arc<dyn Any + Send + Sync>,
}
impl ModalMessage {
    pub fn new(msg: impl Any + Send + Sync) -> Self {
        Self { msg: Arc::new(msg) }
    }
}

#[derive(Debug, Clone)]
// TODO: remove this if needed
#[allow(unused)]
enum ModalFillAmount {
    Shrink,
    Fill,
    /// Percentage of total width, out of 100
    FillPercentage(u16),
    Offset(u32),
}

pub trait ModalWrapper<App, Message>
where
    Message: Clone,
{
    fn view<'a>(
        &'a self,
        app: &'a App,
        styler: &Styler,
        context: &AnimationContext<'a, iced::widget::Id>,
    ) -> Element<'a, Message>;
    fn update(&mut self, app: &mut App, message: Arc<dyn Any + Send + Sync>) -> Task<Message>;
}

trait Modalable<App, Message>
where
    Message: Clone + From<ModalMessage> + Send + Sync + 'static,
{
    type Msg: Send + Sync + 'static;

    fn view<'a>(
        &'a self,
        app: &'a App,
        styler: &Styler,
        context: &AnimationContext<'a, iced::widget::Id>,
    ) -> Element<'a, AbstractModalMessage<Self::Msg, Message>>;
    fn update(
        &mut self,
        app: &mut App,
        message: Self::Msg,
    ) -> Task<AbstractModalMessage<Self::Msg, Message>>;

    fn fill_height(&self) -> ModalFillAmount {
        ModalFillAmount::Shrink
    }
    fn local(&self, msg: Self::Msg) -> AbstractModalMessage<Self::Msg, Message> {
        AbstractModalMessage::Local(msg)
    }
    fn global(&self, msg: Message) -> AbstractModalMessage<Self::Msg, Message> {
        AbstractModalMessage::Global(msg)
    }
}

impl<App, Message, T> ModalWrapper<App, Message> for T
where
    T: Modalable<App, Message> + 'static,
    T::Msg: Clone + Send + Sync + 'static,
    Message: Clone + From<ModalMessage> + Send + Sync + 'static,
{
    fn view<'a>(
        &'a self,
        app: &'a App,
        styler: &Styler,
        context: &AnimationContext<'a, iced::widget::Id>,
    ) -> Element<'a, Message> {
        // stylers
        let cs = styler.container();

        let content = self
            .view(app, styler, context)
            .map(|modal_msg| match modal_msg {
                AbstractModalMessage::Local(l) => Message::from(ModalMessage::new(l)),
                AbstractModalMessage::Global(g) => g,
            });
        let modal = container(opaque(cs.default_modal(content)));

        // center modal in middle of the screen
        let sized_modal: Element<_> = match self.fill_height() {
            ModalFillAmount::Shrink => modal.height(Length::Shrink).into(),
            ModalFillAmount::FillPercentage(p) => {
                // create spacers on top and bottom
                let sh = (200 - 2 * p) / 2;
                column![
                    space().height(Length::FillPortion(sh)),
                    modal.height(Length::FillPortion(2 * p)),
                    space().height(Length::FillPortion(sh))
                ]
                .into()
            }
            ModalFillAmount::Offset(o) => {
                // add padding to top and bottom
                container(modal).padding(Padding::ZERO.vertical(o)).into()
            }
            ModalFillAmount::Fill => modal.height(Length::Fill).into(),
        };

        opaque(
            cs.default_modal_background(sized_modal)
                .map(|c| c.center(Length::Fill)),
        ).into()
    }

    fn update(&mut self, app: &mut App, message: Arc<dyn Any + Send + Sync>) -> Task<Message> {
        let local_msg: Result<Arc<T::Msg>, _> = message.downcast();
        if let Ok(local_msg) = local_msg {
            let lm: T::Msg = Arc::unwrap_or_clone(local_msg);
            let task = self.update(app, lm);
            task.map(|m| match m {
                AbstractModalMessage::Local(l) => Message::from(ModalMessage::new(l)),
                AbstractModalMessage::Global(g) => g,
            })
        } else {
            Task::none()
        }
    }
}

pub struct Modal<App, Message>
where
    Message: Clone,
{
    inner: Box<dyn ModalWrapper<App, Message>>,
}
impl<App, Message> Modal<App, Message>
where
    Message: Clone,
{
    pub fn new(modal: impl ModalWrapper<App, Message> + 'static) -> Self {
        Self {
            inner: Box::new(modal),
        }
    }
    pub fn view<'a>(
        &'a self,
        app: &'a App,
        styler: &Styler,
        context: &AnimationContext<'a, iced::widget::Id>,
    ) -> Element<'a, Message> {
        self.inner.view(app, styler, context)
    }
    pub fn update(&mut self, app: &mut App, message: Arc<dyn Any + Send + Sync>) -> Task<Message> {
        self.inner.update(app, message)
    }
}
