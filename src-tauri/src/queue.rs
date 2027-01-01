//! Runs the queue: starts the games it picks, reports failures, and announces
//! when every game in it is done.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orbsmith_core::{EndReason, Ended, Os, QueueItem};
use tauri::{AppHandle, Manager};

use crate::commands;
use crate::notify;
use crate::state::AppState;

/// Lets the queue move on: called every second, and right after any change
/// to the queue or the settings.
pub async fn advance(app: &AppHandle) {
    let state = app.state::<AppState>();
    // Taken before the queue picks a game, so that picking and starting
    // happen in one turn with no wait in between. Otherwise another pass, a
    // pause or a clear, coming while the list downloads, would see the
    // picked game as active but not running, and drop it from the queue
    // while it still starts.
    let catalog = if state.queue().is_running() {
        let loaded = state.catalog.try_lock().map(|slot| slot.as_ref().cloned());
        match loaded {
            Ok(Some(catalog)) => Some(Ok(catalog)),
            Ok(None) => Some(commands::catalog(&state, false).await),
            // A download is in progress, such as a refresh. Waiting for it
            // would hold up the timers: a later pass moves the queue on.
            Err(_) => return,
        }
    } else {
        None
    };

    let mut failures = Vec::new();
    let step = {
        let _turn = state.queue_turn();
        if catalog.is_none() && state.queue().is_running() {
            // Started meanwhile: the next pass loads the list first.
            return;
        }
        let running: HashSet<String> = state
            .simulations()
            .list()
            .into_iter()
            .map(|sim| sim.app_id)
            .collect();
        let pacing = state.settings().pacing();
        let step = state.queue().next(
            &running,
            &pacing,
            SystemTime::now(),
            &mut orbsmith_core::queue::random_fraction,
        );
        for item in &step.start {
            let result = match &catalog {
                // Not reached: a queue that does not run starts nothing.
                None => Err("the game list is not loaded".to_owned()),
                Some(Err(err)) => Err(err.message().to_owned()),
                Some(Ok(catalog)) => match catalog.get(&item.app_id) {
                    None => Err(format!("{} is no longer in the game list", item.app_name)),
                    Some(detectable) => state
                        .simulations()
                        .start(
                            detectable,
                            Os::CURRENT,
                            item.executable.as_deref(),
                            Some(item.run_time()),
                        )
                        .map(|_| ())
                        .map_err(|err| err.to_string()),
                },
            };
            if let Err(message) = result {
                log::warn!(
                    "failed to start {} from the queue: {message}",
                    item.app_name
                );
                state.queue().failed(&item.app_id);
                failures.push((item.app_name.clone(), message));
            }
        }
        step
    };
    if !step.changed {
        return;
    }

    for (app_name, message) in &failures {
        notify::queue_item_failed(app, app_name, message);
    }
    if !step.start.is_empty() {
        crate::simulations_changed(app);
    }
    if step.finished {
        notify::queue_finished(app);
    }
    crate::queue_changed(app);
}

/// Stops the games of `items`, except those that ended in the meantime.
fn stop_games(state: &AppState, items: &[QueueItem]) -> Vec<Ended> {
    let mut simulations = state.simulations();
    items
        .iter()
        .filter_map(|item| simulations.stop(&item.app_id).ok())
        .collect()
}

/// Empties the queue and stops its running games.
pub fn clear(app: &AppHandle) {
    let state = app.state::<AppState>();
    let ended = {
        let _turn = state.queue_turn();
        let stopped = state.queue().clear();
        stop_games(&state, &stopped)
    };
    crate::record_history(app, ended);
    crate::simulations_changed(app);
    crate::queue_changed(app);
}

/// Pauses the queue: its running games stop and go back to the front with
/// the time their timer had left, so they resume where they stopped.
pub fn pause(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut ended = {
        let _turn = state.queue_turn();
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let left: HashMap<String, Duration> = state
            .simulations()
            .list()
            .into_iter()
            .filter_map(|sim| {
                let stop_at = u128::from(sim.stop_at?);
                let left_ms = u64::try_from(stop_at.saturating_sub(now_ms)).ok()?;
                Some((sim.app_id, Duration::from_millis(left_ms)))
            })
            .collect();
        let stopped = state.queue().pause(&left);
        stop_games(&state, &stopped)
    };
    for run in &mut ended {
        if run.reason == EndReason::Stopped {
            run.reason = EndReason::Paused;
        }
    }
    crate::record_history(app, ended);
    crate::simulations_changed(app);
    crate::queue_changed(app);
}
