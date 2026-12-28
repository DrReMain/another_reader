use gpui::{App, KeyBinding, Menu, MenuItem, actions};

use crate::window;

actions!(menus, [Hide, HideOthers, Quit]);

pub fn init(cx: &mut App) {
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-alt-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
    cx.set_menus([Menu::new(window::TITLE).items([
        MenuItem::action("隐藏", Hide),
        MenuItem::action("隐藏其他", HideOthers),
        MenuItem::separator(),
        MenuItem::action("退出", Quit),
    ])]);
}
