//! Games that ran and how each run ended, saved as `history.json`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::simulation::Ended;

/// Runs kept; the oldest are dropped first.
pub const HISTORY_LIMIT: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    /// Newest first.
    entries: Vec<Ended>,
}

impl History {
    pub fn entries(&self) -> &[Ended] {
        &self.entries
    }

    /// Adds runs that just ended, in the order they ended.
    pub fn record(&mut self, ended: impl IntoIterator<Item = Ended>) {
        for run in ended {
            self.entries.insert(0, run);
        }
        self.entries.truncate(HISTORY_LIMIT);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// The saved history, or an empty one if none was saved yet.
    pub fn load(file: &Path) -> Result<Self, Error> {
        let mut history: Self = match fs::read(file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(Error::InvalidHistoryFile)?,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => return Err(err.into()),
        };
        history.entries.truncate(HISTORY_LIMIT);
        Ok(history)
    }

    /// Writes through a temporary file, so a crash never leaves a truncated
    /// file behind.
    pub fn save(&self, file: &Path) -> Result<(), Error> {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(Error::InvalidHistoryFile)?;
        let tmp = file.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, file)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::EndReason;

    fn run(id: usize) -> Ended {
        Ended {
            app_id: id.to_string(),
            app_name: format!("Game {id}"),
            reason: EndReason::Timer,
            started_at: 1_000,
            ended_at: 61_000,
            ran_secs: 60,
        }
    }

    #[test]
    fn keeps_the_newest_runs_first_within_the_limit() {
        let mut history = History::default();
        history.record((0..HISTORY_LIMIT).map(run));
        history.record([run(1_000), run(1_001)]);

        assert_eq!(history.entries().len(), HISTORY_LIMIT);
        assert_eq!(history.entries()[0].app_id, "1001");
        assert_eq!(history.entries()[1].app_id, "1000");
        assert_eq!(history.entries()[HISTORY_LIMIT - 1].app_id, "2");
    }

    #[test]
    fn saves_and_loads() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("data").join("history.json");
        assert_eq!(History::load(&file).unwrap(), History::default());

        let mut history = History::default();
        history.record([run(1), run(2)]);
        history.save(&file).unwrap();
        assert_eq!(History::load(&file).unwrap(), history);

        history.clear();
        history.save(&file).unwrap();
        assert!(History::load(&file).unwrap().entries().is_empty());
    }

    #[test]
    fn rejects_an_invalid_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("history.json");
        fs::write(&file, "not json").unwrap();
        assert!(matches!(
            History::load(&file),
            Err(Error::InvalidHistoryFile(_))
        ));
    }
}
