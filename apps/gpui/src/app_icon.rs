use objc2::AnyThread;
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::{MainThreadMarker, NSData};

const ICON: &[u8] = include_bytes!("../../../assets/app-icon.png");

pub fn init() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };

    let data = NSData::with_bytes(ICON);
    if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
    }
}
