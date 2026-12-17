//! Background updater: check → (click) download, verify, extract → (click) install and
//! restart. Network work runs on its own thread; the UI polls [`Updater::status`].

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::install::Staging;
use crate::release::{Update, parse_checksum, select_update};
use crate::version::Version;
use crate::{UpdateError, net};

/// Automatic checks run at most this often.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

pub type Waker = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    /// The newest release is not newer than this one (`None`: nothing published yet).
    UpToDate(Option<Version>),
    Available(Box<Update>),
    Downloading {
        update: Box<Update>,
        done: u64,
        total: u64,
    },
    /// Downloaded, verified and extracted next to the exe; a click installs it.
    Ready(Box<Update>),
    /// `update` is kept when the failure came after a successful check (retry / page link).
    Failed {
        error: UpdateError,
        update: Option<Box<Update>>,
    },
}

impl Status {
    /// The release this status is about, if any.
    pub fn update(&self) -> Option<&Update> {
        match self {
            Self::Available(u) | Self::Ready(u) | Self::Downloading { update: u, .. } => Some(u),
            Self::Failed { update, .. } => update.as_deref(),
            _ => None,
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading { .. })
    }
}

/// Persisted between runs (`update.json`): when GitHub was last asked.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    last_check: u64,
}

struct Inner {
    status: Status,
    last_check: u64,
}

pub struct Updater {
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
    state_file: PathBuf,
    current: Version,
    waker: Waker,
}

fn lock(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Updater {
    /// `current`: the running version (`CARGO_PKG_VERSION`); `state_file`: where the
    /// time of the last check is kept; `waker`: asks the UI to repaint.
    pub fn new(current: &str, state_file: PathBuf, waker: Waker) -> Self {
        let saved: Saved = std::fs::read_to_string(&state_file)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self {
            inner: Arc::new(Mutex::new(Inner {
                status: Status::Idle,
                last_check: saved.last_check,
            })),
            cancel: Arc::new(AtomicBool::new(false)),
            state_file,
            current: Version::parse(current).unwrap_or(Version::new(0, 0, 0)),
            waker,
        }
    }

    pub fn current(&self) -> &Version {
        &self.current
    }

    pub fn status(&self) -> Status {
        lock(&self.inner).status.clone()
    }

    /// Unix seconds of the last completed check (0 = never).
    pub fn last_check(&self) -> u64 {
        lock(&self.inner).last_check
    }

    /// An automatic check is due (the last one is a day old or more).
    pub fn check_due(&self) -> bool {
        let inner = lock(&self.inner);
        !inner.status.busy()
            && !matches!(inner.status, Status::Ready(_))
            && now_secs().saturating_sub(inner.last_check) >= CHECK_INTERVAL.as_secs()
    }

    /// Replaces the status (developer screenshots show a fake release this way).
    pub fn set_status(&self, status: Status) {
        lock(&self.inner).status = status;
        (self.waker)();
    }

    /// Asks GitHub for the newest release on a background thread. Ignored while a
    /// check or download runs, or when an update is ready to install.
    pub fn check(&self, user_agent: &str, beta: bool) {
        {
            let mut inner = lock(&self.inner);
            if inner.status.busy() || matches!(inner.status, Status::Ready(_)) {
                return;
            }
            inner.status = Status::Checking;
        }
        (self.waker)();
        let (inner, waker, current, ua) = (
            self.inner.clone(),
            self.waker.clone(),
            self.current.clone(),
            user_agent.to_owned(),
        );
        let state_file = self.state_file.clone();
        let spawned = std::thread::Builder::new().name("update-check".into()).spawn(move || {
            let result = net::fetch_releases(&ua, beta);
            let mut g = lock(&inner);
            g.status = match result {
                Ok(releases) => {
                    let newest = releases
                        .iter()
                        .filter(|r| !r.draft)
                        .filter_map(|r| Version::parse(&r.tag_name))
                        .max();
                    match select_update(&releases, &current, beta) {
                        Some(u) => {
                            tracing::info!("update available: {} (running {current})", u.version);
                            Status::Available(Box::new(u))
                        }
                        None => Status::UpToDate(newest),
                    }
                }
                Err(e) => {
                    tracing::warn!("update check failed: {e}");
                    Status::Failed { error: e, update: None }
                }
            };
            // A rate-limited or failed check still counts: the daily check does not retry
            // in a loop. A manual check is always possible.
            g.last_check = now_secs();
            let saved = Saved {
                last_check: g.last_check,
            };
            drop(g);
            if let Some(dir) = state_file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(text) = serde_json::to_string(&saved) {
                let _ = std::fs::write(&state_file, text);
            }
            waker();
        });
        if spawned.is_err() {
            lock(&self.inner).status = Status::Idle;
        }
    }

    /// Downloads, verifies (size, SHA-256 when published) and extracts the available
    /// update next to the running exe, on a background thread. Nothing is installed.
    pub fn download(&self, user_agent: &str) {
        let staging = match Staging::current() {
            Ok(s) => s,
            Err(e) => return self.fail(e),
        };
        self.download_to(user_agent, staging);
    }

    /// [`Updater::download`] into an explicit staging set (tests, the install demo).
    pub fn download_to(&self, user_agent: &str, staging: Staging) {
        let update = {
            let mut inner = lock(&self.inner);
            let update = match &inner.status {
                Status::Available(u) => u.clone(),
                Status::Failed { update: Some(u), .. } => u.clone(),
                _ => return,
            };
            if update.package.is_none() {
                inner.status = Status::Failed {
                    error: UpdateError::NoAsset,
                    update: Some(update),
                };
                drop(inner);
                (self.waker)();
                return;
            }
            inner.status = Status::Downloading {
                update: update.clone(),
                done: 0,
                total: update.package.as_ref().map_or(0, |p| p.size),
            };
            update
        };
        self.cancel.store(false, Ordering::Relaxed);
        (self.waker)();
        let (inner, waker, cancel, ua) = (
            self.inner.clone(),
            self.waker.clone(),
            self.cancel.clone(),
            user_agent.to_owned(),
        );
        let spawned = std::thread::Builder::new()
            .name("update-download".into())
            .spawn(move || {
                let result = fetch_and_stage(&ua, &update, &staging, &cancel, &mut |done, total| {
                    if let Status::Downloading { done: d, total: t, .. } = &mut lock(&inner).status {
                        (*d, *t) = (done, total);
                    }
                    waker();
                });
                lock(&inner).status = match result {
                    Ok(()) => {
                        tracing::info!("update {} downloaded and verified", update.version);
                        Status::Ready(update)
                    }
                    Err(UpdateError::Cancelled) => Status::Available(update),
                    Err(e) => {
                        tracing::warn!("update download failed: {e}");
                        Status::Failed {
                            error: e,
                            update: Some(update),
                        }
                    }
                };
                waker();
            });
        if spawned.is_err() {
            self.fail(UpdateError::Io("cannot start the download thread".into()));
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Replaces the running exe with the downloaded one and starts it with `args`.
    /// On success the caller must quit promptly; on failure everything is rolled back
    /// and the status shows the error.
    pub fn install_and_relaunch(&self, args: &[std::ffi::OsString]) -> Result<(), UpdateError> {
        let Status::Ready(update) = self.status() else {
            return Err(UpdateError::Install("no downloaded update".into()));
        };
        let result = Staging::current().and_then(|s| s.install_and_relaunch(args, &self.current.to_string()));
        match result {
            Ok(_child) => {
                tracing::info!("installed {}; restarting", update.version);
                Ok(())
            }
            Err(e) => {
                tracing::error!("update install failed: {e}");
                self.set_status(Status::Failed {
                    error: e.clone(),
                    update: Some(update),
                });
                Err(e)
            }
        }
    }

    fn fail(&self, error: UpdateError) {
        let mut inner = lock(&self.inner);
        let update = inner.status.update().cloned().map(Box::new);
        inner.status = Status::Failed { error, update };
        drop(inner);
        (self.waker)();
    }
}

fn fetch_and_stage(
    ua: &str,
    update: &Update,
    staging: &Staging,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), UpdateError> {
    let package = update.package.as_ref().ok_or(UpdateError::NoAsset)?;
    staging.check_writable()?;
    let expected = match &update.checksum {
        Some(asset) => Some(
            parse_checksum(&net::fetch_text(ua, asset)?)
                .ok_or_else(|| UpdateError::BadResponse(format!("{} holds no SHA-256", asset.name)))?,
        ),
        None => None,
    };
    let got = net::download(ua, package, &staging.download, cancel, progress)?;
    if let Some(expected) = expected
        && expected != got
    {
        let _ = std::fs::remove_file(&staging.download);
        return Err(UpdateError::ChecksumMismatch);
    }
    staging.stage(update.package_is_zip())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn updater(tag: &str) -> (Updater, PathBuf) {
        let dir = std::env::temp_dir().join(format!("valtrix-updater-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (Updater::new("0.1.0", dir.join("update.json"), Arc::new(|| {})), dir)
    }

    #[test]
    fn daily_check_is_remembered() {
        let (u, dir) = updater("due");
        assert_eq!(u.current(), &Version::new(0, 1, 0));
        assert!(u.check_due(), "never checked");
        std::fs::write(
            dir.join("update.json"),
            format!("{{\"last_check\":{}}}", now_secs() - 60),
        )
        .unwrap();
        let u2 = Updater::new("0.1.0", dir.join("update.json"), Arc::new(|| {}));
        assert!(!u2.check_due(), "checked a minute ago");
        std::fs::write(
            dir.join("update.json"),
            format!("{{\"last_check\":{}}}", now_secs() - 90_000),
        )
        .unwrap();
        let u3 = Updater::new("0.1.0", dir.join("update.json"), Arc::new(|| {}));
        assert!(u3.check_due(), "checked yesterday");
        // A ready update is never replaced by a new automatic check.
        u3.set_status(Status::Ready(Box::new(fake_update(None))));
        assert!(!u3.check_due());
        std::fs::remove_dir_all(&dir).ok();
    }

    fn fake_update(package: Option<crate::release::Asset>) -> Update {
        Update {
            version: Version::new(0, 2, 0),
            tag: "v0.2.0".into(),
            title: "Valtrix 0.2.0".into(),
            notes: String::new(),
            date: None,
            page_url: "https://github.com/dvxzr/poe2-valtrix/releases/tag/v0.2.0".into(),
            prerelease: false,
            package,
            checksum: None,
        }
    }

    #[test]
    fn download_without_package_fails_but_keeps_the_release() {
        let (u, dir) = updater("noasset");
        u.set_status(Status::Available(Box::new(fake_update(None))));
        u.download_to("test", Staging::for_exe(&dir.join("valtrix.exe")));
        match u.status() {
            Status::Failed {
                error: UpdateError::NoAsset,
                update: Some(up),
            } => assert_eq!(up.tag, "v0.2.0"),
            other => panic!("{other:?}"),
        }
        // Nothing to install.
        assert!(u.install_and_relaunch(&[]).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A non-GitHub download URL is refused before any connection is made.
    #[test]
    fn foreign_download_host_is_refused() {
        let (u, dir) = updater("foreign");
        let asset = crate::release::Asset {
            name: "valtrix-0.2.0-windows-x64.zip".into(),
            size: 10,
            browser_download_url: "https://example.com/valtrix.zip".into(),
        };
        u.set_status(Status::Available(Box::new(fake_update(Some(asset)))));
        u.download_to("test", Staging::for_exe(&dir.join("valtrix.exe")));
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while u.status().busy() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            matches!(
                u.status(),
                Status::Failed {
                    error: UpdateError::ForeignHost(_),
                    update: Some(_)
                }
            ),
            "{:?}",
            u.status()
        );
        assert!(!dir.join("valtrix.exe.download").exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
