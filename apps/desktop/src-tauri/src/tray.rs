//! The system tray: show the window, or quit.

use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

use crate::state::AppState;

/// Brings the already-running instance's window back to the user.
///
/// Shared by the single-instance callback and the tray's "Show" item, because "the user
/// asked for this application" has exactly one correct answer regardless of how they
/// asked. All three calls are needed and in this order: a window can be hidden, minimised,
/// *and* behind another window at the same time, and skipping any one of them produces the
/// bug where clicking the shortcut appears to do nothing.
///
/// Every result is discarded on purpose — each of these fails only if the window has
/// already been destroyed, in which case there is nothing left to raise and nothing
/// useful to report.
pub(crate) fn raise_existing_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Builds the tray icon and its menu.
///
/// Deliberately minimal. Legacy's tray offered a "quick export" that ran with whatever
/// settings happened to be saved — a one-click way to write a bundle without seeing the
/// preview, from a product whose entire purpose is looking before you share. Showing the
/// window is the honest version of that shortcut.
///
/// Building this can fail — see the `eprintln!` around its call in [`crate::run`] (audit
/// 2026-09-07, L-5) — and that has one consequence worth stating rather than
/// rediscovering later: **do not** make the tray the only way to bring the window back
/// (a "minimize to tray" `CloseRequested` handler that hides instead of closing). On a
/// platform where the tray failed to build, that would make a minimized window
/// permanently unreachable, with no menu item and no dock icon to recover it from.
/// Today there is no trap: closing the window destroys it outright
/// (`WindowEvent::Destroyed` still runs [`crate::shutdown::release`]), tray or no tray.
/// If "minimize to tray" is ever added, it needs its own fallback for exactly the hosts
/// this function already treats as normal — a headless container, GNOME without the
/// AppIndicator extension, `ssh -X`.
pub(crate) fn install_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show homedeck", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().ok_or_else(|| {
            tauri::Error::AssetNotFound("the bundled window icon is missing".to_string())
        })?)
        .tooltip("homedeck")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => raise_existing_window(app),
            "quit" => {
                // Before asking to exit: `app.exit` does not unwind the background
                // threads, an export killed mid-archive would leave its staging
                // directory behind, and a paused process would stay paused.
                crate::shutdown::release(&app.state::<AppState>());
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}
