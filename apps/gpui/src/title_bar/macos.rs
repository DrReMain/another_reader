use gpui::{AnyElement, App, ClickEvent, MouseButton, MouseMoveEvent, Window, div, prelude::*, px};

use super::{HEIGHT, brand};
use crate::theme;

pub fn render(window: &mut Window, cx: &mut App) -> AnyElement {
    let drag = window.use_state(cx, |_, _| Drag { armed: false });
    let theme = theme::current(cx);

    div()
        .id("title-bar")
        .h(px(HEIGHT))
        .w_full()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .bg(theme.chrome)
        .border_b_1()
        .border_color(theme.line)
        .on_mouse_down(
            MouseButton::Left,
            window.listener_for(&drag, |drag, _, _, _| drag.armed = true),
        )
        .on_mouse_move(
            window.listener_for(&drag, |drag, event: &MouseMoveEvent, window, _| {
                if drag.armed && event.pressed_button == Some(MouseButton::Left) {
                    drag.armed = false;
                    window.start_window_move();
                }
            }),
        )
        .on_click(
            window.listener_for(&drag, |_, event: &ClickEvent, window, _| {
                if event.click_count() == 2 {
                    window.titlebar_double_click();
                }
            }),
        )
        .child(brand(20.))
        .into_any_element()
}

struct Drag {
    armed: bool,
}
