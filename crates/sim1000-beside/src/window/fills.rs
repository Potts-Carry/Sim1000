// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A window that fills a screen.

use winit::error::OsError;
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowAttributes};

/// Makes a window that fills the `screen`, and an ordinary one without a screen.
pub(super) fn window(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
    screen: Option<MonitorHandle>,
) -> Result<Window, OsError> {
    let Some(screen) = screen else {
        return event_loop.create_window(attributes);
    };
    #[cfg(target_os = "macos")]
    if event_loop.primary_monitor().as_ref() != Some(&screen) {
        return above_the_menu(event_loop, attributes, &screen);
    }
    let fills = Fullscreen::Borderless(Some(screen));
    event_loop.create_window(attributes.with_fullscreen(Some(fills)))
}

/// On every screen but the main one a Mac keeps the menu bar, and sometimes the strip with the title too, in front of
/// a window that fills the screen in the usual way. So the window is as large as the screen, and above them.
#[cfg(target_os = "macos")]
fn above_the_menu(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
    screen: &MonitorHandle,
) -> Result<Window, OsError> {
    use objc2_app_kit::{NSApplication, NSStatusWindowLevel};
    use objc2_foundation::MainThreadMarker;

    let scale = screen.scale_factor();
    let attributes = attributes
        .with_decorations(false)
        .with_position(screen.position().to_logical::<f64>(scale))
        .with_inner_size(screen.size().to_logical::<f64>(scale));
    let window = event_loop.create_window(attributes)?;
    let title = window.title();
    if let Some(on_main) = MainThreadMarker::new() {
        let windows = NSApplication::sharedApplication(on_main).windows();
        let mine = windows
            .iter()
            .filter(|each| each.title().to_string() == title);
        mine.for_each(|mine| mine.setLevel(NSStatusWindowLevel));
    }
    Ok(window)
}
