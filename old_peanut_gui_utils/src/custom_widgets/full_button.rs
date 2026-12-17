use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Shell, mouse};
use iced::widget::button;
use iced::{Alignment, Element, Event, Length, Padding, Rectangle, Size};

// Internal persistent state tracked automatically by Iced
#[derive(Debug, Clone, Copy, Default)]
pub struct State {
    pub is_hovered: bool,
    pub is_pressed: bool,
}

pub struct FullButton<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer>
where
    Theme: button::Catalog,
{
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Option<Message>, // Standard click (press inside + release inside)
    on_press_down: Option<Message>, // Immediate mouse-down inside
    on_release: Option<Message>, // Mouse-up regardless of inside/outside
    on_release_inside: Option<Message>, // Mouse-up inside bounds
    on_release_outside: Option<Message>, // Mouse-up outside bounds (click cancelled)
    on_hover: Option<Message>, // Mouse enter
    on_unhover: Option<Message>, // Mouse leave
    width: Length,
    height: Length,
    padding: Padding,
    style: Theme::Class<'a>,
}

/// Helper function to construct a new FullButton
pub fn full_button<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> FullButton<'a, Message, Theme, Renderer>
where
    Theme: button::Catalog + 'a,
{
    FullButton::new(content)
}

impl<'a, Message, Theme, Renderer> FullButton<'a, Message, Theme, Renderer>
where
    Theme: button::Catalog,
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            on_press: None,
            on_press_down: None,
            on_release: None,
            on_release_inside: None,
            on_release_outside: None,
            on_hover: None,
            on_unhover: None,
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Padding::new(5.0),
            style: <Theme as button::Catalog>::default(),
        }
    }

    /// Sets the standard click message (fired when pressed and released inside).
    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(on_press);
        self
    }

    /// Optionally sets the standard click message.
    pub fn on_press_maybe(mut self, on_press: Option<Message>) -> Self {
        self.on_press = on_press;
        self
    }

    /// Sets the message fired immediately on mouse-down inside.
    pub fn on_press_down(mut self, on_press_down: Message) -> Self {
        self.on_press_down = Some(on_press_down);
        self
    }

    /// Sets the message fired on mouse-up regardless of whether the mouse is inside or outside the button.
    pub fn on_release(mut self, on_release: Message) -> Self {
        self.on_release = Some(on_release);
        self
    }

    /// Sets the message fired on mouse-up inside bounds.
    pub fn on_release_inside(mut self, on_release_inside: Message) -> Self {
        self.on_release_inside = Some(on_release_inside);
        self
    }

    /// Sets the message fired on mouse-up outside bounds (cancelling a click).
    pub fn on_release_outside(mut self, on_release_outside: Message) -> Self {
        self.on_release_outside = Some(on_release_outside);
        self
    }

    /// Sets the message fired when the cursor enters the button.
    pub fn on_hover(mut self, on_hover: Message) -> Self {
        self.on_hover = Some(on_hover);
        self
    }

    /// Sets the message fired when the cursor leaves the button.
    pub fn on_unhover(mut self, on_unhover: Message) -> Self {
        self.on_unhover = Some(on_unhover);
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    pub fn padding<P>(mut self, padding: P) -> Self
    where
        P: Into<Padding>,
    {
        self.padding = padding.into();
        self
    }

    /// Sets the style of the [`FullButton`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, button::Status) -> button::Style + 'a) -> Self
    where
        Theme::Class<'a>: From<button::StyleFn<'a, Theme>>,
    {
        self.style = (Box::new(style) as button::StyleFn<'a, Theme>).into();
        self
    }

    /// Internal helper to check if any interactivity handler is attached
    fn is_interactive(&self) -> bool {
        self.on_press.is_some()
            || self.on_press_down.is_some()
            || self.on_release.is_some()
            || self.on_release_inside.is_some()
            || self.on_release_outside.is_some()
            || self.on_hover.is_some()
            || self.on_unhover.is_some()
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for FullButton<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
    Theme: button::Catalog,
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let padding_size = Size::new(self.padding.x(), self.padding.y());
        let limits = limits
            .width(self.width)
            .height(self.height)
            .shrink(padding_size);

        let child_node =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limits);

        let size = limits.resolve(
            self.width,
            self.height,
            child_node.size().expand(self.padding),
        );

        let aligned_child = child_node.align(Alignment::Center, Alignment::Center, size);

        layout::Node::with_children(size, vec![aligned_child])
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();

        // 1. Calculate the active visual status based on interactivity
        let status = if !self.is_interactive() {
            button::Status::Disabled
        } else if state.is_pressed && state.is_hovered {
            button::Status::Pressed
        } else if state.is_hovered {
            button::Status::Hovered
        } else {
            button::Status::Active
        };

        let button_style = theme.style(&self.style, status);

        if let Some(background) = button_style.background {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: button_style.border,
                    shadow: button_style.shadow,
                    snap: false,
                },
                background,
            );
        }

        let child_style = renderer::Style {
            text_color: button_style.text_color,
        };

        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &child_style,
            layout.children().next().unwrap(),
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.is_interactive() {
            mouse::Interaction::default()
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !self.is_interactive() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout.children().next().unwrap(),
                cursor,
                renderer,
                shell,
                viewport,
            );
            return;
        }

        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let is_mouse_over = cursor.is_over(bounds);

        let old_hovered = state.is_hovered;
        let old_pressed = state.is_pressed;

        state.is_hovered = is_mouse_over;

        // 1. Detect Hover / Unhover boundaries (Mouse Enter / Leave)
        if old_hovered != state.is_hovered {
            if state.is_hovered {
                if let Some(msg) = &self.on_hover {
                    shell.publish(msg.clone());
                }
            } else {
                if let Some(msg) = &self.on_unhover {
                    shell.publish(msg.clone());
                }
            }
        }

        // 2. Detect Mouse Clicks (Press, Release, Click, and Release Outside)
        match event {
            // Mouse Down (Press Down)
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if is_mouse_over {
                    state.is_pressed = true;
                    if let Some(msg) = &self.on_press_down {
                        shell.publish(msg.clone());
                    }
                }
            }
            // Mouse Up (Release)
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.is_pressed {
                    // Universal Release: fires regardless of location
                    if let Some(msg) = &self.on_release {
                        shell.publish(msg.clone());
                    }

                    if is_mouse_over {
                        // Standard Click (Press inside + Release inside)
                        if let Some(msg) = &self.on_press {
                            shell.publish(msg.clone());
                        }
                        // Release Inside only
                        if let Some(msg) = &self.on_release_inside {
                            shell.publish(msg.clone());
                        }
                    } else {
                        // Release Outside only
                        if let Some(msg) = &self.on_release_outside {
                            shell.publish(msg.clone());
                        }
                    }
                    state.is_pressed = false;
                }
            }
            _ => {}
        }

        if old_hovered != state.is_hovered || old_pressed != state.is_pressed {
            shell.request_redraw();
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            shell,
            viewport,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<FullButton<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Theme: button::Catalog + 'a,
    Message: Clone + 'a,
{
    fn from(btn: FullButton<'a, Message, Theme, Renderer>) -> Self {
        Element::new(btn)
    }
}
