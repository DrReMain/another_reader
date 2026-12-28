use gpui::{AnyElement, App, Div, Window, div, img, prelude::*, px};

use crate::{assets, window};

pub const HEIGHT: f32 = 40.;

pub fn render(window: &mut Window, cx: &mut App) -> AnyElement {
    #[cfg(target_os = "macos")]
    {
        macos::render(window, cx)
    }
    #[cfg(not(target_os = "macos"))]
    {
        windows::render(window, cx)
    }
}

fn brand(mark: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(9.))
        .child(img(assets::LOGO).size(px(mark)))
        .child(div().text_size(px(13.)).child(window::TITLE))
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod windows;
