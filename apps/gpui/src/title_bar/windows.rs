use gpui::{AnyElement, App, Window, WindowControlArea, div, prelude::*, px, svg};

use super::{HEIGHT, brand};
use crate::{
    assets::icons,
    theme::{self, Theme},
};

const BUTTON_WIDTH: f32 = 44.;
const ICON_SIZE: f32 = 14.;

pub fn render(window: &Window, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let maximize_icon = if window.is_maximized() {
        icons::RESTORE
    } else {
        icons::MAXIMIZE
    };

    div()
        .h(px(HEIGHT))
        .w_full()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .pl(px(14.))
        .bg(theme.chrome)
        .border_b_1()
        .border_color(theme.line)
        .window_control_area(WindowControlArea::Drag)
        .child(brand(22.))
        .child(
            div()
                .flex()
                .flex_none()
                .h_full()
                .child(button(
                    "minimize",
                    icons::MINIMIZE,
                    WindowControlArea::Min,
                    theme,
                ))
                .child(button(
                    "maximize",
                    maximize_icon,
                    WindowControlArea::Max,
                    theme,
                ))
                .child(button(
                    "close",
                    icons::CLOSE,
                    WindowControlArea::Close,
                    theme,
                )),
        )
        .into_any_element()
}

fn button(
    id: &'static str,
    icon: &'static str,
    area: WindowControlArea,
    theme: Theme,
) -> AnyElement {
    let (hover_bg, hover_fg, pressed_bg) = if area == WindowControlArea::Close {
        (theme.danger, theme.white, theme.accent_pressed)
    } else {
        (theme.paper_shadow, theme.ink, theme.line)
    };

    div()
        .id(id)
        .group(id)
        .occlude()
        .w(px(BUTTON_WIDTH))
        .h_full()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .hover(move |style| style.bg(hover_bg))
        .active(move |style| style.bg(pressed_bg))
        .window_control_area(area)
        .child(
            svg()
                .path(icon)
                .size(px(ICON_SIZE))
                .text_color(theme.ink_soft)
                .group_hover(id, move |style| style.text_color(hover_fg)),
        )
        .into_any_element()
}
