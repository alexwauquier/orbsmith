//! Platform-independent core of Orbsmith: the detectable-apps catalog, safe
//! executable paths, the lifecycle of dummy processes, the queue, the
//! settings, the library of favorite and recent games and the history of
//! past runs.

pub mod catalog;
pub mod cleanup;
pub mod error;
pub mod exe_path;
pub mod history;
pub mod layout;
pub mod library;
pub mod os;
pub mod queue;
pub mod settings;
pub mod simulation;
pub mod suspend;

pub use catalog::{AppSummary, Catalog, DetectableApp};
pub use error::Error;
pub use history::History;
pub use layout::Layout;
pub use library::Library;
pub use os::Os;
pub use queue::{Queue, QueueItem, QueueState};
pub use settings::Settings;
pub use simulation::{EndReason, Ended, SimulationInfo, Simulations};
pub use suspend::SuspendDetector;

#[cfg(test)]
pub(crate) mod test_support;
