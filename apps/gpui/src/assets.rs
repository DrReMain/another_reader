use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub mod icons {
    pub const MINIMIZE: &str = "icons/window-minimize.svg";
    pub const MAXIMIZE: &str = "icons/window-maximize.svg";
    pub const RESTORE: &str = "icons/window-restore.svg";
    pub const CLOSE: &str = "icons/window-close.svg";
}

pub const LOGO: &str = "logo.png";

const FILES: &[(&str, &[u8])] = &[
    (
        icons::MINIMIZE,
        include_bytes!("../assets/icons/window-minimize.svg"),
    ),
    (
        icons::MAXIMIZE,
        include_bytes!("../assets/icons/window-maximize.svg"),
    ),
    (
        icons::RESTORE,
        include_bytes!("../assets/icons/window-restore.svg"),
    ),
    (
        icons::CLOSE,
        include_bytes!("../assets/icons/window-close.svg"),
    ),
    (LOGO, include_bytes!("../assets/logo.png")),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(FILES
            .iter()
            .filter(|(name, _)| path.is_empty() || name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
