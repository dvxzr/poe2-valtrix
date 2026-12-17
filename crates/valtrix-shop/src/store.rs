//! Persistent trade history (`<data dir>/shop/history.json`), written atomically.
//!
//! Entries are keyed by their stable id, so reading the same log lines again (a
//! re-import, or a restart that re-reads a few seconds) never doubles anything. Ids of
//! deleted entries are remembered so a re-import does not bring them back.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use valtrix_clientlog::TailState;

use crate::model::TradeEntry;

pub const STORE_VERSION: u32 = 1;

/// What the user chose about the history already in the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backfill {
    /// Not asked yet: reading waits for the user's choice.
    #[default]
    Ask,
    /// Past history was imported (or is being imported).
    Imported,
    /// Started from the end of the log.
    Skipped,
}

/// Where reading stopped, per log file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cursor {
    pub path: PathBuf,
    pub state: TailState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub version: u32,
    pub backfill: Backfill,
    pub cursor: Option<Cursor>,
    pub entries: Vec<TradeEntry>,
    pub deleted: BTreeSet<String>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            backfill: Backfill::Ask,
            cursor: None,
            entries: Vec::new(),
            deleted: BTreeSet::new(),
        }
    }
}

impl Store {
    /// Loads the store; a missing or unreadable file gives an empty one (a damaged file
    /// is kept next to it as `.bad` instead of being overwritten).
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<Store>(&text) {
                Ok(mut s) => {
                    s.sort();
                    s
                }
                Err(e) => {
                    tracing::warn!("trade history unreadable ({e}); starting a new one");
                    let _ = std::fs::rename(path, path.with_extension("json.bad"));
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }

    /// Oldest first.
    pub fn sort(&mut self) {
        self.entries
            .sort_by(|a, b| a.time.cmp(&b.time).then_with(|| a.id.cmp(&b.id)));
    }

    pub fn get(&self, id: &str) -> Option<&TradeEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut TradeEntry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    /// Adds `entry` unless an entry with its id exists or was deleted. Returns whether
    /// it was added.
    pub fn insert(&mut self, entry: TradeEntry) -> bool {
        if self.deleted.contains(&entry.id) || self.get(&entry.id).is_some() {
            return false;
        }
        // Log order is time order: appending keeps the list sorted in the common case.
        let sorted = self.entries.last().is_none_or(|l| l.time <= entry.time);
        self.entries.push(entry);
        if !sorted {
            self.sort();
        }
        true
    }

    pub fn delete(&mut self, id: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.deleted.insert(id.to_owned());
        before != self.entries.len()
    }

    /// Forgets every entry (and the deleted ids); the read position is kept.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.deleted.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Direction, Kind, Status};
    use valtrix_clientlog::LogTime;

    fn entry(id: &str, t: i64) -> TradeEntry {
        TradeEntry {
            id: id.into(),
            time: LogTime(t),
            direction: Direction::Sold,
            kind: Kind::Item,
            counterparty: "Buyer_One".into(),
            guild: None,
            item: "Ornate Belt".into(),
            quantity: None,
            price: None,
            league: None,
            stash: None,
            note: None,
            status: Status::Requested,
            status_at: None,
            edited: false,
        }
    }

    #[test]
    fn dedupes_and_remembers_deletions() {
        let mut s = Store::default();
        assert!(s.insert(entry("a", 10)));
        assert!(!s.insert(entry("a", 10)));
        assert!(s.insert(entry("b", 5)));
        assert_eq!(s.entries[0].id, "b", "kept in time order");
        assert!(s.delete("a"));
        assert!(!s.insert(entry("a", 10)), "deleted entries stay deleted");
        s.clear();
        assert!(s.insert(entry("a", 10)));
    }

    #[test]
    fn save_load_round_trip_and_damaged_file() {
        let dir = std::env::temp_dir().join(format!("valtrix-shop-store-{}", std::process::id()));
        let path = dir.join("history.json");
        let mut s = Store::default();
        s.insert(entry("a", 10));
        s.backfill = Backfill::Skipped;
        s.cursor = Some(Cursor {
            path: "C:\\x\\Client.txt".into(),
            state: TailState {
                offset: 42,
                created_ms: Some(7),
            },
        });
        s.save(&path).unwrap();
        assert_eq!(Store::load(&path), s);

        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Store::load(&path), Store::default());
        assert!(path.with_extension("json.bad").exists());
        std::fs::remove_dir_all(dir).ok();
    }
}
