use iced::{
    Element, Event, Length, Point, Rectangle, Size,
    advanced::{
        Layout, Widget,
        layout::{self, Limits},
        renderer,
        widget::{
            Operation, Tree,
            tree::{State, Tag},
        },
    },
    mouse,
    widget::scrollable::{Status, Style, StyleFn},
};

/// Contains data needed to render a virtualized scrollable.
pub struct VirtualScrollableData<'a, Message> {
    pub line_height: f32,
    pub item_count: usize,
    pub widget_fn: Box<dyn Fn(usize) -> Element<'a, Message> + 'a>,
}
impl<'a, Message> VirtualScrollableData<'a, Message> {
    pub fn new<T>(line_height: f32, item_count: usize, widget_fn: T) -> Self
    where
        T: Fn(usize) -> Element<'a, Message> + 'a,
    {
        Self {
            line_height,
            item_count,
            widget_fn: Box::new(widget_fn),
        }
    }
}

pub struct VirtualizedScrollable<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer>
where
    Theme: iced::widget::scrollable::Catalog,
    Renderer: iced::advanced::Renderer,
{
    width: Length,
    height: Length,
    item_height: f32,
    item_count: usize,
    class: Theme::Class<'a>,
    widget_fn: Box<dyn Fn(usize) -> Element<'a, Message, Theme, Renderer> + 'a>,
    id: Option<iced::widget::Id>,
    on_scroll: Option<Box<dyn Fn(VirtualViewport) -> Message + 'a>>,
    anchor: iced::widget::scrollable::Anchor,
    spacing: f32,
    auto_scroll: bool,
    scrollbar: Scrollbar,
    visible_elements: Vec<Element<'a, Message, Theme, Renderer>>,
}

#[derive(Default)]
struct ScrollableState {
    pub scroll_offset: f32,
    pub dragging: bool,
    pub drag_start_y: f32,
    pub drag_start_offset: f32,
    pub is_initialized: bool,
    pub last_start_index: usize,
    pub last_end_index: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct VirtualViewport {
    pub offset: f32,
    pub bounds: Rectangle,
    pub content_height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrollbar {
    pub width: f32,
    pub margin: f32,
    pub scroller_width: f32,
    pub spacing: Option<f32>,
}

impl Default for Scrollbar {
    fn default() -> Self {
        Self {
            width: 10.0,
            margin: 0.0,
            scroller_width: 10.0,
            spacing: None,
        }
    }
}

impl Scrollbar {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn width(mut self, width: impl Into<iced::Pixels>) -> Self {
        self.width = width.into().0;
        self
    }
    pub fn margin(mut self, margin: impl Into<iced::Pixels>) -> Self {
        self.margin = margin.into().0;
        self
    }
    pub fn scroller_width(mut self, scroller_width: impl Into<iced::Pixels>) -> Self {
        self.scroller_width = scroller_width.into().0;
        self
    }
    pub fn spacing(mut self, spacing: impl Into<iced::Pixels>) -> Self {
        self.spacing = Some(spacing.into().0);
        self
    }
}

impl<'a, Message, Theme, Renderer> VirtualizedScrollable<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::scrollable::Catalog,
    Renderer: iced::advanced::Renderer,
{
    pub fn new<F>(item_count: usize, item_height: f32, widget_fn: F) -> Self
    where
        F: Fn(usize) -> Element<'a, Message, Theme, Renderer> + 'a,
    {
        Self {
            width: Length::Fill,
            height: Length::Fill,
            item_height,
            item_count,
            class: Theme::default(),
            widget_fn: Box::new(widget_fn),
            id: None,
            on_scroll: None,
            anchor: iced::widget::scrollable::Anchor::Start,
            spacing: 0.0,
            auto_scroll: false,
            scrollbar: Scrollbar::default(),
            visible_elements: Vec::new(),
        }
    }
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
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
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn on_scroll(mut self, f: impl Fn(VirtualViewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(f));
        self
    }
    pub fn anchor_top(mut self) -> Self {
        self.anchor = iced::widget::scrollable::Anchor::Start;
        self
    }
    pub fn anchor_bottom(mut self) -> Self {
        self.anchor = iced::widget::scrollable::Anchor::End;
        self
    }
    pub fn spacing(mut self, spacing: impl Into<iced::Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }
    pub fn auto_scroll(mut self, enabled: bool) -> Self {
        self.auto_scroll = enabled;
        self
    }
    pub fn scrollbar(mut self, scrollbar: Scrollbar) -> Self {
        self.scrollbar = scrollbar;
        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for VirtualizedScrollable<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::scrollable::Catalog,
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        Tag::of::<ScrollableState>()
    }
    fn state(&self) -> iced::advanced::widget::tree::State {
        State::new(ScrollableState::default())
    }
    fn size(&self) -> iced::Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state: &mut ScrollableState = tree.state.downcast_mut();

        // Defensively clamp cached indices to the new smaller bounds
        let start_index = state.last_start_index.min(self.item_count);
        let end_index = state.last_end_index.min(self.item_count);
        let start_index = start_index.min(end_index);

        state.last_start_index = start_index;
        state.last_end_index = end_index;

        // Build and store the elements directly inside self to extend their lifetime safely
        self.visible_elements = (start_index..end_index)
            .map(|i| (self.widget_fn)(i))
            .collect();

        // Diff visible children directly inside standard tree.children
        tree.diff_children(&mut self.visible_elements);
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        // Get viewport size
        let viewport_size = limits.resolve(self.width, self.height, Size::ZERO);

        // Calculate boundaries and clamp scroll offset
        let total_content_height = self.item_height * self.item_count as f32;
        let max_scroll = (total_content_height - viewport_size.height).max(0.0);

        // Access and adjust scroll state within a temporary scope
        let scroll_offset = {
            let state: &mut ScrollableState = tree.state.downcast_mut();
            state.scroll_offset = state.scroll_offset.clamp(0.0, max_scroll);

            if self.anchor == iced::widget::scrollable::Anchor::End && !state.is_initialized {
                state.scroll_offset = max_scroll;
                state.is_initialized = true;
            }
            state.scroll_offset
        };

        // Determine visible range
        let start_index = (scroll_offset / self.item_height).floor() as usize;
        let end_index = ((scroll_offset + viewport_size.height) / self.item_height).ceil() as usize;
        let end_index = end_index.min(self.item_count);

        // Update cached indices in state
        {
            let state: &mut ScrollableState = tree.state.downcast_mut();
            state.last_start_index = start_index;
            state.last_end_index = end_index;
        }

        // Populate visible_elements cache to guarantee references live as long as self
        self.visible_elements = (start_index..end_index)
            .map(|i| (self.widget_fn)(i))
            .collect();

        // Update active visible children inside tree structure when scrolling
        tree.diff_children(&mut self.visible_elements);

        let mut child_nodes = Vec::new();

        let scrollbar_width = self.scrollbar.width;
        let scrollbar_margin = self.scrollbar.margin;
        let spacing = self.scrollbar.spacing.unwrap_or(0.0);
        let scrollbar_total_width = scrollbar_width + scrollbar_margin * 2.0 + spacing;

        let child_width = if total_content_height > viewport_size.height {
            (viewport_size.width - scrollbar_total_width).max(0.0)
        } else {
            viewport_size.width
        };

        for (idx, i) in (start_index..end_index).enumerate() {
            let child_limits = Limits::new(Size::ZERO, Size::new(child_width, self.item_height))
                .width(Length::Fill)
                .height(Length::Fixed(self.item_height));

            // Run standard layout against the managed tree indices
            let mut child_node = self.visible_elements[idx].as_widget_mut().layout(
                &mut tree.children[idx],
                renderer,
                &child_limits,
            );

            child_node =
                child_node.move_to(Point::new(0.0, i as f32 * self.item_height - scroll_offset));
            child_nodes.push(child_node);
        }

        layout::Node::with_children(viewport_size, child_nodes)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        let state: &ScrollableState = tree.state.downcast_ref();
        let bounds = layout.bounds();

        // Defensive clamping against shrinking datasets
        let start_index = state.last_start_index.min(self.item_count);
        let end_index = state.last_end_index.min(self.item_count);
        let start_index = start_index.min(end_index);

        let total_content_height = self.item_height * self.item_count as f32;
        let mut is_scrollbar_hovered = false;

        // Determine if scrollbar is visible and currently hovered
        if total_content_height > bounds.height {
            let scrollbar_width = self.scrollbar.width;
            let scrollbar_margin = self.scrollbar.margin;
            let spacing = self.scrollbar.spacing.unwrap_or(0.0);

            let track_height = bounds.height - 2.0 * scrollbar_margin;
            let scrollbar_ratio = bounds.height / total_content_height;
            let handle_height = (track_height * scrollbar_ratio).max(20.0);
            let handle_y_relative = (state.scroll_offset / (total_content_height - bounds.height))
                * (track_height - handle_height);

            let track_bounds = Rectangle {
                x: bounds.x + bounds.width - scrollbar_width - scrollbar_margin - spacing,
                y: bounds.y + scrollbar_margin,
                width: scrollbar_width,
                height: track_height,
            };

            let handle_bounds = Rectangle {
                x: track_bounds.x + (scrollbar_width - self.scrollbar.scroller_width) / 2.0,
                y: track_bounds.y + handle_y_relative,
                width: self.scrollbar.scroller_width,
                height: handle_height,
            };

            if let Some(cursor_pos) = cursor.position_over(bounds) {
                is_scrollbar_hovered =
                    track_bounds.contains(cursor_pos) || handle_bounds.contains(cursor_pos);
            }
        }

        // Clip hover events from getting to buttons behind the scrollbar
        let child_cursor = if cursor.is_over(bounds) && !is_scrollbar_hovered {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };

        renderer.with_layer(bounds, |renderer| {
            // Only draw visible children
            for (idx, (_, child_layout)) in
                (start_index..end_index).zip(layout.children()).enumerate()
            {
                if idx < self.visible_elements.len() {
                    self.visible_elements[idx].as_widget().draw(
                        &tree.children[idx],
                        renderer,
                        theme,
                        style,
                        child_layout,
                        child_cursor,
                        viewport,
                    );
                }
            }
        });

        // draw the scrollable and its scrollbar
        if total_content_height > bounds.height {
            let scrollbar_width = self.scrollbar.width;
            let scrollbar_margin = self.scrollbar.margin;
            let scroller_width = self.scrollbar.scroller_width;
            let spacing = self.scrollbar.spacing.unwrap_or(0.0);

            let track_height = bounds.height - 2.0 * scrollbar_margin;
            let scrollbar_ratio = bounds.height / total_content_height;
            let handle_height = (track_height * scrollbar_ratio).max(20.0);

            let handle_y_relative = (state.scroll_offset / (total_content_height - bounds.height))
                * (track_height - handle_height);

            let track_bounds = Rectangle {
                x: bounds.x + bounds.width - scrollbar_width - scrollbar_margin - spacing,
                y: bounds.y + scrollbar_margin,
                width: scrollbar_width,
                height: track_height,
            };

            let handle_bounds = Rectangle {
                x: track_bounds.x + (scrollbar_width - scroller_width) / 2.0,
                y: track_bounds.y + handle_y_relative,
                width: scroller_width,
                height: handle_height,
            };

            let status = if state.dragging {
                iced::widget::scrollable::Status::Dragged {
                    is_horizontal_scrollbar_dragged: false,
                    is_vertical_scrollbar_dragged: true,
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                }
            } else if cursor.is_over(bounds) {
                iced::widget::scrollable::Status::Hovered {
                    is_horizontal_scrollbar_hovered: false,
                    is_vertical_scrollbar_hovered: is_scrollbar_hovered,
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                }
            } else {
                iced::widget::scrollable::Status::Active {
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                }
            };

            let scrollable_style = theme.style(&self.class, status);
            let vertical_rail = scrollable_style.vertical_rail;

            if let Some(rail_bg) = vertical_rail.background {
                renderer.fill_quad(
                    renderer::Quad {
                        snap: false,
                        bounds: track_bounds,
                        border: vertical_rail.border,
                        shadow: iced::Shadow::default(),
                    },
                    rail_bg,
                );
            }

            renderer.fill_quad(
                renderer::Quad {
                    snap: false,
                    bounds: handle_bounds,
                    border: vertical_rail.scroller.border,
                    shadow: iced::Shadow::default(),
                },
                vertical_rail.scroller.background,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &Renderer,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        let bounds = layout.bounds();
        let total_content_height = self.item_height * self.item_count as f32;
        let max_scroll = (total_content_height - bounds.height).max(0.0);

        let scrollbar_width = self.scrollbar.width;
        let scrollbar_margin = self.scrollbar.margin;
        let scroller_width = self.scrollbar.scroller_width;
        let spacing = self.scrollbar.spacing.unwrap_or(0.0);

        let track_height = bounds.height - 2.0 * scrollbar_margin;
        let scrollbar_ratio = bounds.height / total_content_height;
        let handle_height = (track_height * scrollbar_ratio).max(20.0);

        // Scoped access to state keeps borrows separate, avoids E0499, and safely clamps shrinking datasets
        let (_scroll_offset, start_index, end_index, is_scrollbar_hovered) = {
            let state: &mut ScrollableState = tree.state.downcast_mut();

            // Guard against shrinking item counts
            state.scroll_offset = state.scroll_offset.clamp(0.0, max_scroll);
            let start_index = state.last_start_index.min(self.item_count);
            let end_index = state.last_end_index.min(self.item_count);
            let start_index = start_index.min(end_index);

            state.last_start_index = start_index;
            state.last_end_index = end_index;

            let handle_y_relative = if total_content_height > bounds.height {
                (state.scroll_offset / (total_content_height - bounds.height))
                    * (track_height - handle_height)
            } else {
                0.0
            };
            let track_bounds = Rectangle {
                x: bounds.x + bounds.width - scrollbar_width - scrollbar_margin - spacing,
                y: bounds.y + scrollbar_margin,
                width: scrollbar_width,
                height: track_height,
            };

            let handle_bounds = Rectangle {
                x: track_bounds.x + (scrollbar_width - scroller_width) / 2.0,
                y: track_bounds.y + handle_y_relative,
                width: scroller_width,
                height: handle_height,
            };

            let mut is_scrollbar_hovered = false;
            if let Some(cursor_pos) = cursor.position_over(bounds) {
                is_scrollbar_hovered =
                    track_bounds.contains(cursor_pos) || handle_bounds.contains(cursor_pos);
            }

            // Handle scrollbar dragging / mouse wheel
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    if let Some(cursor_pos) = cursor.position_over(bounds) {
                        if handle_bounds.contains(cursor_pos) {
                            state.dragging = true;
                            state.drag_start_y = cursor_pos.y;
                            state.drag_start_offset = state.scroll_offset;
                            shell.capture_event();
                        } else if track_bounds.contains(cursor_pos) {
                            let click_y_relative = cursor_pos.y - track_bounds.y;
                            let target_ratio = (click_y_relative - handle_height / 2.0)
                                / (track_height - handle_height);
                            state.scroll_offset =
                                (target_ratio * max_scroll).clamp(0.0, max_scroll);
                            shell.invalidate_layout();
                            shell.request_redraw();
                            shell.capture_event();
                        }
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if state.dragging {
                        state.dragging = false;
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    if state.dragging {
                        let delta_y = position.y - state.drag_start_y;
                        let scroll_range = track_height - handle_height;
                        if scroll_range > 0.0 {
                            let offset_delta = (delta_y / scroll_range) * max_scroll;
                            state.scroll_offset =
                                (state.drag_start_offset + offset_delta).clamp(0.0, max_scroll);
                            shell.invalidate_layout();
                            shell.request_redraw();
                        }
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                    if cursor.is_over(bounds) {
                        let scroll_amount = match delta {
                            mouse::ScrollDelta::Lines { y, .. } => y * 30.0,
                            mouse::ScrollDelta::Pixels { y, .. } => *y,
                        };

                        let previous_offset = state.scroll_offset;
                        state.scroll_offset =
                            (state.scroll_offset - scroll_amount).clamp(0.0, max_scroll);

                        if (state.scroll_offset - previous_offset).abs() > 0.001 {
                            shell.invalidate_layout();
                            shell.request_redraw();
                        }
                        shell.capture_event();
                    }
                }
                _ => {}
            }

            if let Some(on_scroll) = &self.on_scroll {
                shell.publish(on_scroll(VirtualViewport {
                    offset: state.scroll_offset,
                    bounds,
                    content_height: total_content_height,
                }));
            }

            (
                state.scroll_offset,
                state.last_start_index,
                state.last_end_index,
                is_scrollbar_hovered,
            )
        };

        let child_cursor = if cursor.is_over(bounds) && !is_scrollbar_hovered {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };

        // Populate visible_elements if empty (e.g., in edge-case update runs prior to layout)
        if self.visible_elements.is_empty() && start_index < end_index {
            self.visible_elements = (start_index..end_index)
                .map(|i| (self.widget_fn)(i))
                .collect();
            tree.diff_children(&mut self.visible_elements);
        }

        let mut children_layouts = layout.children();
        for (idx, _i) in (start_index..end_index).enumerate() {
            if let Some(child_layout) = children_layouts.next() {
                if idx < self.visible_elements.len() {
                    self.visible_elements[idx].as_widget_mut().update(
                        &mut tree.children[idx],
                        event,
                        child_layout,
                        child_cursor,
                        renderer,
                        shell,
                        viewport,
                    );
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state: &ScrollableState = tree.state.downcast_ref();
        let bounds = layout.bounds();

        // Defensive clamping against shrinking datasets
        let start_index = state.last_start_index.min(self.item_count);
        let end_index = state.last_end_index.min(self.item_count);
        let start_index = start_index.min(end_index);

        let total_content_height = self.item_height * self.item_count as f32;
        let mut is_scrollbar_hovered = false;

        if total_content_height > bounds.height {
            let scrollbar_width = self.scrollbar.width;
            let scrollbar_margin = self.scrollbar.margin;
            let scroller_width = self.scrollbar.scroller_width;
            let spacing = self.scrollbar.spacing.unwrap_or(0.0);

            let track_height = bounds.height - 2.0 * scrollbar_margin;
            let scrollbar_ratio = bounds.height / total_content_height;
            let handle_height = (track_height * scrollbar_ratio).max(20.0);

            let handle_y_relative = (state.scroll_offset / (total_content_height - bounds.height))
                * (track_height - handle_height);

            let track_bounds = Rectangle {
                x: bounds.x + bounds.width - scrollbar_width - scrollbar_margin - spacing,
                y: bounds.y + scrollbar_margin,
                width: scrollbar_width,
                height: track_height,
            };

            let handle_bounds = Rectangle {
                x: track_bounds.x + (scrollbar_width - scroller_width) / 2.0,
                y: track_bounds.y + handle_y_relative,
                width: scroller_width,
                height: handle_height,
            };

            if let Some(cursor_pos) = cursor.position_over(bounds) {
                is_scrollbar_hovered =
                    track_bounds.contains(cursor_pos) || handle_bounds.contains(cursor_pos);
            }
        }

        if is_scrollbar_hovered {
            return mouse::Interaction::Pointer;
        }

        let child_cursor = if cursor.is_over(bounds) {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };

        let mut interaction = mouse::Interaction::None;
        let mut children_layouts = layout.children();

        for (idx, _i) in (start_index..end_index).enumerate() {
            if let Some(child_layout) = children_layouts.next() {
                if idx < self.visible_elements.len() {
                    let child_interaction =
                        self.visible_elements[idx].as_widget().mouse_interaction(
                            &tree.children[idx],
                            child_layout,
                            child_cursor,
                            viewport,
                            renderer,
                        );

                    if child_interaction > interaction {
                        interaction = child_interaction;
                    }
                }
            }
        }

        interaction
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        let visible_elements = &mut self.visible_elements;

        // Iterating over disjoint mutable values allows early returns of borrows
        for (child_element, (child_tree, child_layout)) in visible_elements
            .iter_mut()
            .zip(tree.children.iter_mut().zip(layout.children()))
        {
            if let Some(overlay) = child_element.as_widget_mut().overlay(
                child_tree,
                child_layout,
                renderer,
                viewport,
                translation,
            ) {
                return Some(overlay);
            }
        }

        None
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state: &mut ScrollableState = tree.state.downcast_mut();
        let bounds = layout.bounds();

        let total_content_height = self.item_height * self.item_count as f32;
        let max_scroll = (total_content_height - bounds.height).max(0.0);

        struct OperationState<'a> {
            scroll_offset: &'a mut f32,
            max_scroll: f32,
        }

        impl<'a> iced::advanced::widget::operation::Scrollable for OperationState<'a> {
            fn snap_to(&mut self, offset: iced::widget::scrollable::RelativeOffset<Option<f32>>) {
                if let Some(y) = offset.y {
                    *self.scroll_offset = (y * self.max_scroll).clamp(0.0, self.max_scroll);
                }
            }

            fn scroll_to(&mut self, offset: iced::widget::scrollable::AbsoluteOffset<Option<f32>>) {
                if let Some(y) = offset.y {
                    *self.scroll_offset = y.clamp(0.0, self.max_scroll);
                }
            }

            fn scroll_by(
                &mut self,
                offset: iced::widget::scrollable::AbsoluteOffset,
                _bounds: Rectangle,
                _content_bounds: Rectangle,
            ) {
                *self.scroll_offset = (*self.scroll_offset + offset.y).clamp(0.0, self.max_scroll);
            }
        }

        operation.scrollable(
            self.id.as_ref(),
            bounds,
            Rectangle {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: total_content_height,
            },
            iced::Vector::new(0.0, state.scroll_offset),
            &mut OperationState {
                scroll_offset: &mut state.scroll_offset,
                max_scroll,
            },
        );
    }
}

impl<'a, Message> From<VirtualizedScrollable<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(value: VirtualizedScrollable<'a, Message>) -> Self {
        Self::new(value)
    }
}
