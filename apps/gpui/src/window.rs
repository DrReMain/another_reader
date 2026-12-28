use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

pub const TITLE: &str = "又一个阅读器";

pub fn options(cx: &mut App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(960.), px(640.))),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            ..Default::default()
        }),
        ..Default::default()
    };

    #[cfg(not(target_family = "wasm"))]
    let options = decorate(options);
    options
}

#[cfg(not(target_family = "wasm"))]
fn decorate(mut options: WindowOptions) -> WindowOptions {
    let titlebar = options.titlebar.get_or_insert_with(Default::default);
    titlebar.appears_transparent = true;

    if cfg!(target_os = "macos") {
        options.app_owns_titlebar_drag = true;
        titlebar.traffic_light_position = Some(gpui::point(px(16.), px(14.)));
    }

    options
}
