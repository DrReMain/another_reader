use gpui::{Context, Render, Window, div, prelude::*};

use crate::{fonts, theme};

pub struct Root;

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx);

        #[cfg(not(target_family = "wasm"))]
        let title_bar = Some(crate::title_bar::render(_window, cx));
        #[cfg(target_family = "wasm")]
        let title_bar: Option<gpui::AnyElement> = None;

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.paper)
            .text_color(theme.ink)
            .font_family(fonts::FAMILY)
            .children(title_bar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_2xl()
                    .child(reader_core::hello()),
            )
    }
}
