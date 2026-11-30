//! The system tray: show the window, or quit; and whether closing the window hides it.

use std::sync::atomic::Ordering;

use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

use homedeck_core::config;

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

/// What closing the main window does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseAction {
    /// The window is hidden; the process and its tray icon keep running.
    HideToTray,
    /// The window is destroyed and, being the last one, the application exits.
    Exit,
}

/// The one place that decides what closing the window means.
///
/// Hiding is only safe while something on screen can bring the window back, and that is
/// the tray icon alone. Where the tray failed to build — a headless container, GNOME
/// without the AppIndicator extension, `ssh -X`, hosts [`install_tray`] already treats as
/// normal — a hidden window would be unreachable, so the answer there is the old one:
/// close means exit.
pub(crate) fn close_action(tray_active: bool) -> CloseAction {
    if tray_active {
        CloseAction::HideToTray
    } else {
        CloseAction::Exit
    }
}

/// Reacts to the main window's close request, hiding it instead when the tray can restore it.
pub(crate) fn on_close_requested(window: &tauri::Window, api: &tauri::CloseRequestApi) {
    if window.label() != "main" {
        return;
    }
    let tray_active = window
        .state::<AppState>()
        .tray_active
        .load(Ordering::SeqCst);
    if close_action(tray_active) == CloseAction::HideToTray {
        api.prevent_close();
        // A failed hide leaves the window up, which is the harmless outcome; the close
        // request stays refused so the process does not vanish from under its tray icon.
        let _ = window.hide();
    }
}

/// Really quits: undoes what homedeck did to other processes, then exits.
///
/// Shared by the tray's Quit and the consent screen's Quit. Before asking to exit:
/// `app.exit` does not unwind the background threads, an export killed mid-archive would
/// leave its staging directory behind, and a paused process would stay paused. With the
/// window merely hidden nothing else would run this, so it is not left to the window's
/// destruction.
pub(crate) fn quit(app: &tauri::AppHandle) {
    crate::shutdown::release(&app.state::<AppState>());
    app.exit(0);
}

/// The two menu captions, in the interface language the settings file holds.
fn menu_labels(language: &str) -> (&'static str, &'static str) {
    match language {
        "ru" => ("Показать homedeck", "Выйти"),
        _ => ("Show homedeck", "Quit"),
    }
}

/// Builds the tray icon and its menu, and records that the window may now hide into it.
///
/// Deliberately minimal. Legacy's tray offered a "quick export" that ran with whatever
/// settings happened to be saved — a one-click way to write a bundle without seeing the
/// preview, from a product whose entire purpose is looking before you share. Showing the
/// window is the honest version of that shortcut.
///
/// Closing the window hides it while this succeeded ([`close_action`]); the tray's
/// "Show homedeck" (or launching the application again, which the single-instance handler
/// answers with [`raise_existing_window`]) brings it back, and "Quit" ends the process.
/// Building can fail — see the `eprintln!` around the call in [`crate::run`] (audit
/// 2026-09-07, L-5) — and then `tray_active` stays false, so a close still exits instead
/// of stranding a hidden window.
///
/// The captions follow `language` in the settings file as it is at startup; switching the
/// language in the interface later does not rebuild the menu until the next launch.
/// No first-hide notice is shown: the application has no notification mechanism usable
/// without its window.
pub(crate) fn install_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let language = homedeck_core::AppPaths::resolve()
        .map(|paths| config::load(&paths).normalized_language().to_string())
        .unwrap_or_default();
    let (show_label, quit_label) = menu_labels(&language);
    let show = MenuItem::with_id(app, "show", show_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?;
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
            "quit" => self::quit(app),
            _ => {}
        })
        .build(app)?;
    app.state::<AppState>()
        .tray_active
        .store(true, Ordering::SeqCst);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_hides_the_window_only_while_a_tray_icon_can_bring_it_back() {
        assert_eq!(close_action(true), CloseAction::HideToTray);
        assert_eq!(close_action(false), CloseAction::Exit);
    }

    #[test]
    fn the_menu_follows_the_interface_language_and_defaults_to_english() {
        assert_eq!(menu_labels("ru"), ("Показать homedeck", "Выйти"));
        assert_eq!(menu_labels("en"), ("Show homedeck", "Quit"));
        assert_eq!(menu_labels(""), ("Show homedeck", "Quit"));
    }
}
