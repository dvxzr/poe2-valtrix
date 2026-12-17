//! Background reader: one worker thread tails `Client.txt`, feeds the tracker and saves
//! the history. The UI only reads snapshots and sends commands.
//!
//! Idle cost: while reading is off the thread sleeps on its command channel; while on,
//! it checks the file's length every second when the Shop page is visible and every
//! few seconds otherwise (one metadata call), and reads only what was appended.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use valtrix_clientlog::{LogTime, Tailer};

use crate::model::TradeEntry;
use crate::store::{Backfill, Cursor, Store};
use crate::tracker::Tracker;

/// Bytes read per step (a large log is imported in steps, with progress).
const STEP: u64 = 4 << 20;
const POLL_ACTIVE: Duration = Duration::from_secs(1);
const POLL_BACKGROUND: Duration = Duration::from_secs(4);
/// How often a missing log is looked for again.
const REDETECT: Duration = Duration::from_secs(15);
/// Read position alone (no new entries) is saved at most this often.
const SAVE_CURSOR_EVERY: Duration = Duration::from_secs(30);

/// What the UI shows about reading.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceStatus {
    pub enabled: bool,
    /// The log being read (`None`: not found).
    pub path: Option<PathBuf>,
    /// `path` was found automatically.
    pub detected: bool,
    pub backfill: Backfill,
    /// Bytes read / total while importing past history.
    pub import: Option<(u64, u64)>,
    pub file_len: Option<u64>,
    pub error: Option<String>,
}

enum Cmd {
    Configure { enabled: bool, path: String },
    Backfill { import: bool },
    Reimport,
    Active(bool),
    Clear,
    Save,
}

struct Inner {
    store: Store,
    status: SourceStatus,
    revision: u64,
}

type Waker = Arc<dyn Fn() + Send + Sync>;

pub struct ShopService {
    inner: Arc<Mutex<Inner>>,
    tx: Sender<Cmd>,
    /// Last `(enabled, path)` sent to the worker.
    configured: Mutex<Option<(bool, String)>>,
}

fn lock(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl ShopService {
    /// Loads the history from `store_path` and starts the worker (reading stays off
    /// until [`ShopService::configure`] turns it on).
    pub fn new(store_path: PathBuf, waker: Waker) -> Self {
        let store = Store::load(&store_path);
        let status = SourceStatus {
            backfill: store.backfill,
            ..SourceStatus::default()
        };
        let inner = Arc::new(Mutex::new(Inner {
            store,
            status,
            revision: 1,
        }));
        let (tx, rx) = channel();
        {
            let inner = inner.clone();
            let spawned = std::thread::Builder::new()
                .name("shop-log".into())
                .spawn(move || Worker::new(inner, store_path, waker).run(&rx));
            if let Err(e) = spawned {
                tracing::error!("trade history thread not started: {e}");
            }
        }
        Self {
            inner,
            tx,
            configured: Mutex::new(None),
        }
    }

    /// A fixed history with no file and no thread (developer screenshots, tests).
    pub fn fixed(entries: Vec<TradeEntry>, status: SourceStatus) -> Self {
        let mut store = Store {
            backfill: status.backfill,
            ..Store::default()
        };
        for e in entries {
            store.insert(e);
        }
        let (tx, _) = channel();
        Self {
            inner: Arc::new(Mutex::new(Inner {
                store,
                status,
                revision: 1,
            })),
            tx,
            configured: Mutex::new(None),
        }
    }

    /// Turns reading on / off; `path` empty = auto-detect. Cheap to call every frame
    /// (the worker is only told about changes).
    pub fn configure(&self, enabled: bool, path: &str) {
        let want = (enabled, path.trim().to_owned());
        let mut last = self.configured.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref() == Some(&want) {
            return;
        }
        *last = Some(want.clone());
        drop(last);
        lock(&self.inner).status.enabled = enabled;
        let _ = self.tx.send(Cmd::Configure {
            enabled: want.0,
            path: want.1,
        });
    }

    /// The Shop page is visible: poll more often.
    pub fn set_active(&self, active: bool) {
        let _ = self.tx.send(Cmd::Active(active));
    }

    /// First run: import the history already in the log (`true`) or start from now.
    pub fn choose_backfill(&self, import: bool) {
        let _ = self.tx.send(Cmd::Backfill { import });
    }

    /// Reads the whole log again (entries are deduplicated; edits and deletions kept).
    pub fn reimport(&self) {
        let _ = self.tx.send(Cmd::Reimport);
    }

    /// Deletes every entry.
    pub fn clear(&self) {
        let _ = self.tx.send(Cmd::Clear);
    }

    /// Changes with every history update; compare to know when to re-read.
    pub fn revision(&self) -> u64 {
        lock(&self.inner).revision
    }

    pub fn entries(&self) -> Vec<TradeEntry> {
        lock(&self.inner).store.entries.clone()
    }

    pub fn status(&self) -> SourceStatus {
        lock(&self.inner).status.clone()
    }

    /// Applies a user edit; the entry is marked as edited (the log no longer changes it).
    pub fn update(&self, id: &str, edit: impl FnOnce(&mut TradeEntry)) {
        let mut inner = lock(&self.inner);
        if let Some(e) = inner.store.get_mut(id) {
            edit(e);
            e.edited = true;
            inner.revision += 1;
            drop(inner);
            let _ = self.tx.send(Cmd::Save);
        }
    }

    pub fn delete(&self, id: &str) {
        let mut inner = lock(&self.inner);
        inner.store.delete(id);
        inner.revision += 1;
        drop(inner);
        let _ = self.tx.send(Cmd::Save);
    }
}

struct Worker {
    inner: Arc<Mutex<Inner>>,
    store_path: PathBuf,
    waker: Waker,
    enabled: bool,
    path_setting: String,
    tail: Option<Tailer>,
    tracker: Tracker,
    active: bool,
    last_detect: Option<Instant>,
    last_save: Instant,
    /// Entries changed since the last save.
    dirty: bool,
    /// Read position changed since the last save.
    cursor_dirty: bool,
}

impl Worker {
    fn new(inner: Arc<Mutex<Inner>>, store_path: PathBuf, waker: Waker) -> Self {
        Self {
            inner,
            store_path,
            waker,
            enabled: false,
            path_setting: String::new(),
            tail: None,
            tracker: Tracker::new(),
            active: false,
            last_detect: None,
            last_save: Instant::now(),
            dirty: false,
            cursor_dirty: false,
        }
    }

    fn run(mut self, rx: &Receiver<Cmd>) {
        loop {
            let wait = if !self.enabled {
                Duration::from_secs(3600)
            } else if self.active {
                POLL_ACTIVE
            } else {
                POLL_BACKGROUND
            };
            match rx.recv_timeout(wait) {
                Ok(cmd) => {
                    self.command(cmd);
                    while let Ok(cmd) = rx.try_recv() {
                        self.command(cmd);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    self.save(true);
                    return;
                }
            }
            if self.enabled {
                self.step();
            }
            self.save(false);
        }
    }

    fn command(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Configure { enabled, path } => {
                if path != self.path_setting {
                    self.tail = None;
                }
                self.enabled = enabled;
                self.path_setting = path;
                self.last_detect = None;
                if !enabled {
                    self.tail = None;
                    let mut inner = lock(&self.inner);
                    inner.status.enabled = false;
                    inner.status.import = None;
                    drop(inner);
                    (self.waker)();
                }
            }
            Cmd::Backfill { import } => {
                let mut inner = lock(&self.inner);
                inner.store.backfill = if import { Backfill::Imported } else { Backfill::Skipped };
                inner.status.backfill = inner.store.backfill;
                drop(inner);
                if let Some(t) = &mut self.tail {
                    if import {
                        t.rewind();
                    } else if let Err(e) = t.seek_to_end() {
                        tracing::warn!("client log: {e}");
                    }
                }
                self.tracker = Tracker::new();
                self.dirty = true;
            }
            Cmd::Reimport => {
                let mut inner = lock(&self.inner);
                inner.store.backfill = Backfill::Imported;
                inner.status.backfill = Backfill::Imported;
                drop(inner);
                if let Some(t) = &mut self.tail {
                    t.rewind();
                }
                self.tracker = Tracker::new();
            }
            Cmd::Active(a) => self.active = a,
            Cmd::Clear => {
                let mut inner = lock(&self.inner);
                inner.store.clear();
                inner.revision += 1;
                drop(inner);
                self.dirty = true;
                (self.waker)();
            }
            Cmd::Save => self.dirty = true,
        }
    }

    /// Finds the log (setting or auto-detect) and opens a tailer at the saved position.
    fn ensure_tail(&mut self) -> bool {
        if self.tail.is_some() {
            return true;
        }
        if self.last_detect.is_some_and(|t| t.elapsed() < REDETECT) {
            return false;
        }
        self.last_detect = Some(Instant::now());
        let (path, detected) = if self.path_setting.is_empty() {
            (valtrix_clientlog::detect(), true)
        } else {
            (Some(PathBuf::from(&self.path_setting)), false)
        };
        let mut inner = lock(&self.inner);
        inner.status.enabled = true;
        inner.status.detected = detected;
        let Some(path) = path.clone().filter(|p| p.is_file()) else {
            inner.status.path = path.filter(|_| !detected);
            inner.status.error = Some("not found".into());
            inner.status.file_len = None;
            drop(inner);
            (self.waker)();
            return false;
        };
        inner.status.path = Some(path.clone());
        inner.status.error = None;
        let saved = inner.store.cursor.as_ref().filter(|c| c.path == path).map(|c| c.state);
        let backfill = inner.store.backfill;
        drop(inner);
        let mut tail = Tailer::new(&path, saved.unwrap_or_default());
        if saved.is_none() && backfill == Backfill::Skipped {
            // A different file than before and the user chose "from now".
            let _ = tail.seek_to_end();
        }
        tracing::info!("trade history: reading {}", path.display());
        self.tail = Some(tail);
        self.tracker = Tracker::new();
        (self.waker)();
        true
    }

    fn step(&mut self) {
        if !self.ensure_tail() {
            return;
        }
        let backfill = lock(&self.inner).store.backfill;
        let Some(mut tail) = self.tail.take() else {
            return;
        };
        if self.read(&mut tail, backfill) {
            self.tail = Some(tail);
        }
    }

    /// Reads what is new. Returns `false` when the file became unreadable.
    fn read(&mut self, tail: &mut Tailer, backfill: Backfill) -> bool {
        if backfill == Backfill::Ask {
            let len = tail.file_len();
            let mut inner = lock(&self.inner);
            if inner.status.file_len != len {
                inner.status.file_len = len;
                drop(inner);
                (self.waker)();
            }
            return true;
        }
        let start = tail.state().offset;
        let mut changed = false;
        let mut importing = false;
        loop {
            let mut lines: Vec<String> = Vec::new();
            let poll = match tail.poll(STEP, |l| lines.push(l.to_owned())) {
                Ok(p) => p,
                Err(e) => {
                    let mut inner = lock(&self.inner);
                    inner.status.error = Some(e.to_string());
                    drop(inner);
                    // The file may have moved: look for it again.
                    (self.waker)();
                    return false;
                }
            };
            if poll.reset {
                self.tracker = Tracker::new();
            }
            let mut inner = lock(&self.inner);
            for l in &lines {
                changed |= self.tracker.feed_line(l, &mut inner.store);
            }
            if let Some(t) = self.tracker.last_time() {
                changed |= self.tracker.expire(t, &mut inner.store);
            }
            inner.status.file_len = Some(poll.len);
            inner.status.error = None;
            // Large reads (first import) report progress.
            if !poll.at_end && (importing || poll.len - start > STEP) {
                importing = true;
                inner.status.import = Some((tail.state().offset, poll.len));
                inner.revision += u64::from(changed);
                changed = false;
                drop(inner);
                (self.waker)();
                continue;
            }
            let was_importing = inner.status.import.take().is_some();
            changed |= self.tracker.expire(LogTime::now_local(), &mut inner.store);
            if changed {
                inner.revision += 1;
            }
            let moved = tail.state().offset != start;
            if moved {
                inner.store.cursor = Some(Cursor {
                    path: tail.path().to_path_buf(),
                    state: tail.state(),
                });
            }
            drop(inner);
            self.cursor_dirty |= moved;
            self.dirty |= changed || was_importing;
            if changed || was_importing {
                (self.waker)();
            }
            return true;
        }
    }

    fn save(&mut self, force: bool) {
        let due = self.dirty || (self.cursor_dirty && (force || self.last_save.elapsed() >= SAVE_CURSOR_EVERY));
        if !due {
            return;
        }
        let inner = lock(&self.inner);
        let result = inner.store.save(&self.store_path);
        drop(inner);
        match result {
            Ok(()) => {
                self.dirty = false;
                self.cursor_dirty = false;
                self.last_save = Instant::now();
            }
            Err(e) => {
                tracing::error!("saving trade history failed: {e}");
                self.dirty = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;
    use std::io::Write;

    fn wait_until(svc: &ShopService, mut f: impl FnMut(&ShopService) -> bool) {
        let t = Instant::now();
        while !f(svc) {
            assert!(t.elapsed() < Duration::from_secs(10), "timed out: {:?}", svc.status());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn imports_tails_and_persists() {
        let dir = std::env::temp_dir().join(format!("valtrix-shop-svc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("Client.txt");
        let store = dir.join("history.json");
        let sale = "Hi, I would like to buy your Ornate Belt listed for 3 exalted in Standard (stash tab \"S\"; position: left 1, top 1)";
        std::fs::write(
            &log,
            format!("2026/12/01 10:00:00 1 ab [INFO Client 1] @From Buyer_One: {sale}\n"),
        )
        .unwrap();

        let svc = ShopService::new(store.clone(), Arc::new(|| {}));
        svc.set_active(true);
        svc.configure(true, log.to_str().unwrap());
        wait_until(&svc, |s| s.status().path.is_some() && s.status().file_len.is_some());
        assert!(svc.entries().is_empty(), "waits for the import choice");
        svc.choose_backfill(true);
        wait_until(&svc, |s| s.entries().len() == 1);

        // Live: a new line is picked up.
        let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
        writeln!(
            f,
            "2026/12/01 10:00:20 1 ab [INFO Client 1] : Buyer_One has joined the area."
        )
        .unwrap();
        writeln!(f, "2026/12/01 10:00:40 1 ab [INFO Client 1] : Trade accepted.").unwrap();
        drop(f);
        wait_until(&svc, |s| s.entries()[0].status == Status::Completed);

        // Re-import: no duplicates.
        let rev = svc.revision();
        svc.reimport();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(svc.entries().len(), 1);
        assert!(svc.revision() >= rev);

        let id = svc.entries()[0].id.clone();
        svc.update(&id, |e| e.status = Status::Cancelled);
        wait_until(&svc, |_| {
            Store::load(&store)
                .entries
                .first()
                .is_some_and(|e| e.edited && e.status == Status::Cancelled)
        });
        drop(svc);
        let saved = Store::load(&store);
        assert_eq!(saved.backfill, Backfill::Imported);
        assert!(saved.cursor.is_some());
        std::fs::remove_dir_all(dir).ok();
    }
}
