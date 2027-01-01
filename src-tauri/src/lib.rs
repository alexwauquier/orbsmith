mod commands;
mod notify;
mod queue;
mod state;
mod tray;
mod update;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use orbsmith_core::{Ended, History, Layout, Os, Queue, Settings, SuspendDetector, cleanup};
use tauri::utils::config::{AppDirectoriesOverride, AppDirectoryOverrides};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};

use crate::state::AppState;

/// Emitted, without payload, whenever simulations start or stop, including
/// from the tray or on their own. Listeners reload the list.
const SIMULATIONS_CHANGED_EVENT: &str = "simulations-changed";

/// Emitted, without payload, whenever the queue changes.
const QUEUE_CHANGED_EVENT: &str = "queue-changed";

/// Emitted, without payload, whenever runs are added to the history.
const HISTORY_CHANGED_EVENT: &str = "history-changed";

/// Size at which the log file is rotated; only the previous one is kept.
const LOG_FILE_MAX_BYTES: u128 = 1_000_000;

/// Whether the "still running in the tray" notification was already shown, so
/// that it appears once per run.
static TOLD_HIDDEN: AtomicBool = AtomicBool::new(false);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    let mut context = tauri::generate_context!();
    context.config_mut().app.app_directories_override = Some(app_directories());

    tauri::Builder::default()
        // Registered first, so that a second launch exits before its setup
        // runs: the startup cleanup would kill the games of the running
        // instance. The running instance shows its window instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::PendingUpdate::default())
        .setup(|app| {
            // `logs/orbsmith.log` in the data dir, to attach to bug reports.
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log::LevelFilter::Info)
                    .max_file_size(LOG_FILE_MAX_BYTES)
                    // The default file is named after productName, "Orbsmith".
                    .clear_targets()
                    .target(Target::new(TargetKind::Stdout))
                    .target(Target::new(TargetKind::LogDir {
                        file_name: Some("orbsmith".into()),
                    }))
                    .build(),
            )?;

            let layout = Layout::new(app.path().app_data_dir()?);
            let killed = cleanup::kill_orphans(&layout.executables_dir());
            if killed > 0 {
                log::info!("cleaned up {killed} orphan dummies");
            }

            let settings = Settings::load(&layout.settings_file()).unwrap_or_else(|err| {
                log::warn!("using default settings: {err}");
                Settings::default()
            });
            let queue = Queue::load(&layout.queue_file()).unwrap_or_else(|err| {
                log::warn!("starting with an empty queue: {err}");
                Queue::new()
            });
            let history = History::load(&layout.history_file()).unwrap_or_else(|err| {
                log::warn!("starting with an empty history: {err}");
                History::default()
            });
            app.manage(AppState::new(
                layout,
                dummy_path()?,
                settings,
                queue,
                history,
            ));
            tray::create(app.handle())?;
            tauri::async_runtime::spawn(watch_simulations(app.handle().clone()));
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window while games or the queue run keeps them
            // running in the tray, including during a wait between queued
            // games; otherwise the app quits as usual.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let Some(state) = app.try_state::<AppState>() else {
                    return;
                };
                let running = state.simulations().list().len();
                let queue_running = state.queue().is_running();
                if running > 0 || queue_running {
                    api.prevent_close();
                    if let Err(err) = window.hide() {
                        log::warn!("failed to hide the window: {err}");
                    }
                    if !TOLD_HIDDEN.swap(true, Ordering::Relaxed) {
                        notify::hidden_to_tray(app, running);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_apps,
            commands::list_simulations,
            commands::start_simulation,
            commands::stop_simulation,
            commands::set_simulation_timer,
            commands::list_history,
            commands::clear_history,
            commands::get_library,
            commands::set_library,
            commands::get_settings,
            commands::set_settings,
            commands::list_queue,
            commands::add_to_queue,
            commands::remove_from_queue,
            commands::move_in_queue,
            commands::clear_queue,
            commands::start_queue,
            commands::pause_queue,
            update::check_for_update,
            update::install_update,
        ])
        .build(context)?
        .run(|app, event| {
            if let RunEvent::Exit = event {
                // Saves the queue with the time its games had left.
                queue::pause(app);
                stop_all(app);
            }
        });
    Ok(())
}

/// Puts every app directory under one readable folder in the per-user data
/// dir (`%APPDATA%\Orbsmith`, `~/.local/share/orbsmith`) instead of Tauri's
/// defaults, which are named after the bundle identifier. That includes the
/// webview data, which Tauri keeps in the local data dir. `%LOCALAPPDATA%\Orbsmith`
/// is not an option: the NSIS installer puts the program there.
fn app_directories() -> AppDirectoriesOverride {
    let root = PathBuf::from("$DATA").join(Os::CURRENT.data_dir_name());
    AppDirectoriesOverride::Directories(AppDirectoryOverrides {
        config: Some(root.clone()),
        data: Some(root.clone()),
        local_data: Some(root.join("webview")),
        cache: Some(root.join("cache")),
        log: Some(root.join("logs")),
    })
}

/// The dummy ships as a sidecar, next to the main executable.
fn dummy_path() -> std::io::Result<std::path::PathBuf> {
    Ok(std::env::current_exe()?
        .with_file_name(format!("orbsmith-dummy{}", std::env::consts::EXE_SUFFIX)))
}

/// Updates the tray and tells the frontend to reload the simulations. Must be
/// called without holding the simulations lock.
pub(crate) fn simulations_changed(app: &AppHandle) {
    tray::refresh(app);
    if let Err(err) = app.emit(SIMULATIONS_CHANGED_EVENT, ()) {
        log::warn!("failed to emit {SIMULATIONS_CHANGED_EVENT}: {err}");
    }
}

/// Stops every running game and adds them to the history.
pub(crate) fn stop_all(app: &AppHandle) {
    let ended = app.state::<AppState>().simulations().stop_all();
    record_history(app, ended);
}

/// Adds runs that ended to the history, saves it and tells the frontend to
/// reload it. Must be called without holding any state lock.
pub(crate) fn record_history(app: &AppHandle, ended: impl IntoIterator<Item = Ended>) {
    let mut ended = ended.into_iter().peekable();
    if ended.peek().is_none() {
        return;
    }
    let state = app.state::<AppState>();
    {
        let mut history = state.history();
        history.record(ended);
        // Saved under the lock, so that saves do not overlap.
        if let Err(err) = history.save(&state.layout.history_file()) {
            log::warn!("failed to save the history: {err}");
        }
    }
    if let Err(err) = app.emit(HISTORY_CHANGED_EVENT, ()) {
        log::warn!("failed to emit {HISTORY_CHANGED_EVENT}: {err}");
    }
}

/// Saves the queue, updates the tray and tells the frontend to reload it.
pub(crate) fn queue_changed(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Err(err) = state.queue().save(&state.layout.queue_file()) {
        log::warn!("failed to save the queue: {err}");
    }
    tray::refresh(app);
    if let Err(err) = app.emit(QUEUE_CHANGED_EVENT, ()) {
        log::warn!("failed to emit {QUEUE_CHANGED_EVENT}: {err}");
    }
}

/// How often timers are checked and the queue moves on.
const WATCH_PERIOD: Duration = Duration::from_secs(1);

/// Applies auto-stop timers, notices dummies that exited and moves the
/// queue on, once per second. Time the system spent asleep is added to the
/// timers first, since the games did not run meanwhile.
async fn watch_simulations(app: AppHandle) {
    let mut interval = tokio::time::interval(WATCH_PERIOD);
    // After a sleep, one late pass is enough; the default bursts them.
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut suspend = SuspendDetector::new(WATCH_PERIOD);
    loop {
        interval.tick().await;
        let now = SystemTime::now();
        if let Some(missed) = suspend.missed(now) {
            log::info!(
                "the system slept or its clock jumped for {} s; timers pushed back",
                missed.as_secs()
            );
            let state = app.state::<AppState>();
            state.simulations().postpone(missed);
            state.queue().postpone(missed);
            simulations_changed(&app);
            queue_changed(&app);
        }
        let ended = app.state::<AppState>().simulations().tick(now);
        if !ended.is_empty() {
            for end in &ended {
                notify::simulation_ended(&app, end);
            }
            record_history(&app, ended);
            simulations_changed(&app);
        }
        queue::advance(&app).await;
        suspend.pass_ended(SystemTime::now());
    }
}
