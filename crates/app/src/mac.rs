//! The buttons of a macOS window in the middle of our bar.
//!
//! The system puts them where its own title bar has them, and that is lower than ours. An empty
//! toolbar makes the title bar taller, and the system itself moves the buttons to its middle.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSToolbar, NSWindowStyleMask, NSWindowToolbarStyle};

/// To be called when the window is there and each time its size changes: a full screen shows a
/// toolbar as an empty strip, so there it goes away.
pub fn center_buttons() {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    for window in NSApplication::sharedApplication(main).windows() {
        let mask = window.styleMask();
        // Only our own window, and not the small ones without a title that the system keeps.
        if !mask.contains(NSWindowStyleMask::FullSizeContentView | NSWindowStyleMask::Titled) {
            continue;
        }
        let full = mask.contains(NSWindowStyleMask::FullScreen);
        match window.toolbar() {
            None if !full => {
                window.setToolbar(Some(&NSToolbar::new(main)));
                window.setToolbarStyle(NSWindowToolbarStyle::Unified);
            }
            Some(_) if full => window.setToolbar(None),
            _ => {}
        }
    }
}
