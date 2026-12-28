#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(target_family = "wasm", no_main)]

use std::borrow::Cow;

use gpui::{
    App, Bounds, Context, Render, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;

const APP_TITLE: &str = "又一个阅读器";

const FONT: &[u8] = include_bytes!("../../../assets/fonts/LXGWWenKaiLite-Regular.ttf");
const FONT_FAMILY: &str = "霞鹜文楷 轻便版";

struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0xFDF3E5))
            .font_family(FONT_FAMILY)
            .text_2xl()
            .text_color(rgb(0x173740))
            .child(reader_core::hello())
    }
}

fn run() {
    application().run(|cx: &mut App| {
        if let Err(error) = cx.text_system().add_fonts(vec![Cow::Borrowed(FONT)]) {
            log::error!("内置字体加载失败：{error:#}");
            cx.quit();
            return;
        }

        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(APP_TITLE.into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| HelloWorld),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run();
}
