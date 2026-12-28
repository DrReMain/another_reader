#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(target_family = "wasm", no_main)]

mod app;
#[cfg(target_os = "macos")]
mod app_icon;
mod assets;
mod fonts;
#[cfg(all(debug_assertions, not(target_family = "wasm")))]
mod logging;
#[cfg(target_os = "macos")]
mod menus;
mod theme;
#[cfg(not(target_family = "wasm"))]
mod title_bar;
mod window;

use gpui::{App, prelude::*};
use gpui_platform::application;

fn run() {
    application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            if let Err(error) = fonts::register(cx) {
                log::error!("内置字体加载失败：{error:#}");
                cx.quit();
                return;
            }

            theme::init(cx);
            #[cfg(target_os = "macos")]
            menus::init(cx);
            #[cfg(target_os = "macos")]
            app_icon::init();
            let options = window::options(cx);
            cx.open_window(options, |_, cx| cx.new(|_| app::Root))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    #[cfg(debug_assertions)]
    logging::init();
    run();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run();
}
