use gpui::{App, Global, Rgba, rgb};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub paper: Rgba,
    pub paper_shadow: Rgba,
    pub ink: Rgba,
    pub ink_soft: Rgba,
    pub chrome: Rgba,
    pub line: Rgba,
    pub danger: Rgba,
    pub accent_pressed: Rgba,
    pub white: Rgba,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            paper: rgb(0xFDF3E5),
            paper_shadow: rgb(0xEEDCC2),
            ink: rgb(0x173740),
            ink_soft: rgb(0x2E4F57),
            chrome: rgb(0xF8EAD5),
            line: rgb(0xDCC9AD),
            danger: rgb(0xB3261E),
            accent_pressed: rgb(0xA5300D),
            white: rgb(0xFFFFFF),
        }
    }
}

impl Global for Theme {}

pub fn init(cx: &mut App) {
    cx.set_global(Theme::default());
}

pub fn current(cx: &App) -> Theme {
    cx.try_global::<Theme>().copied().unwrap_or_default()
}
