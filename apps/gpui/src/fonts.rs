use std::borrow::Cow;

use gpui::{App, Result};

const FONT: &[u8] = include_bytes!("../../../assets/fonts/LXGWWenKaiLite-Regular.ttf");

pub const FAMILY: &str = "霞鹜文楷 轻便版";

pub fn register(cx: &mut App) -> Result<()> {
    cx.text_system().add_fonts(vec![Cow::Borrowed(FONT)])
}
