//! Desktop notifications, sent from Rust so they show while the window is
//! hidden. The webview has no notification permission.

use orbsmith_core::{EndReason, Ended};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Says that a game stopped on its own. Silent if the user stopped it.
pub fn simulation_ended(app: &AppHandle, ended: &Ended) {
    let body = match ended.reason {
        EndReason::Timer => "The auto-stop timer ran out.",
        EndReason::Exited => "The simulated game exited unexpectedly.",
        EndReason::Stopped | EndReason::Paused => return,
    };
    show(app, &format!("{} stopped", ended.app_name), body);
}

pub fn queue_item_failed(app: &AppHandle, app_name: &str, reason: &str) {
    show(
        app,
        &format!("Could not start {app_name}"),
        &format!("{reason}. Moving on to the next game in the queue."),
    );
}

pub fn start_failed(app: &AppHandle, app_name: &str, reason: &str) {
    show(app, &format!("Could not start {app_name}"), reason);
}

pub fn queue_finished(app: &AppHandle) {
    show(
        app,
        "Queue finished",
        "Every game in the queue has run for its full duration.",
    );
}

/// `running` games are running, or none while the queue waits between two.
pub fn hidden_to_tray(app: &AppHandle, running: usize) {
    let body = match running {
        0 => "The queue keeps running. Open Orbsmith from the tray icon to pause it.".to_owned(),
        1 => "1 game keeps running. Open Orbsmith from the tray icon to stop it.".to_owned(),
        n => format!("{n} games keep running. Open Orbsmith from the tray icon to stop them."),
    };
    show(app, "Orbsmith is still running", &body);
}

fn show(app: &AppHandle, title: &str, body: &str) {
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        log::warn!("failed to show a notification: {err}");
    }
}
