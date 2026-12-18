//! Reads one text field of a web page the user has just opened from Valtrix, through
//! Windows UI Automation (the interface screen readers use).
//!
//! The only use is the "Import code for Path of Building" field of a poe.ninja character
//! page: Refresh opens the page, and its code is taken from there instead of asking the
//! user to copy it. Nothing is clicked or typed, no request is made. Only the browser
//! window in front is looked at, only while the caller waits, and only the page whose
//! address the caller accepts; other tabs are skipped by their address.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::window::Foreground;

/// The field's text and the browser window it was read in.
#[derive(Debug, Clone)]
pub struct PageField {
    pub text: String,
    pub window: Foreground,
}

/// What to wait for.
pub struct Wanted {
    /// Accepts the page by its address.
    pub page: Box<dyn Fn(&str) -> bool + Send>,
    /// Part of the field's accessible name.
    pub field: &'static str,
    /// Accepts the field's text (a page still loading has an empty one).
    pub text: fn(&str) -> bool,
    pub timeout: Duration,
}

/// A wait running on its own thread; dropping it stops the wait.
pub struct PageWatch {
    rx: Receiver<PageField>,
    stop: Arc<AtomicBool>,
}

impl PageWatch {
    /// Starts waiting. `wake` is called once when the text is there.
    pub fn start(wanted: Wanted, wake: impl Fn() + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let spawned = std::thread::Builder::new().name("valtrix-page".into()).spawn(move || {
            if let Some(found) = imp::wait(&wanted, &|| flag.load(Ordering::Relaxed)) {
                let _ = tx.send(found);
                wake();
            }
        });
        if let Err(e) = spawned {
            tracing::warn!("page reader not started: {e}");
        }
        Self { rx, stop }
    }

    /// The text, once.
    pub fn take(&self) -> Option<PageField> {
        self.rx.try_recv().ok()
    }
}

impl Drop for PageWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(windows)]
mod imp {
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        AccessibleObjectFromWindow, CUIAutomation, IAccessible, IUIAutomation, IUIAutomationElement,
        IUIAutomationValuePattern, TreeScope_Descendants, UIA_CONTROLTYPE_ID, UIA_ControlTypePropertyId,
        UIA_DocumentControlTypeId, UIA_EditControlTypeId, UIA_ValuePatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::OBJID_CLIENT;
    use windows::core::Interface;

    use super::{PageField, Wanted};
    use crate::window::{foreground, is_browser};

    const POLL: Duration = Duration::from_millis(400);

    /// Balances `CoInitializeEx` on the waiting thread.
    struct Com;
    impl Drop for Com {
        fn drop(&mut self) {
            // SAFETY: only built after a successful CoInitializeEx on this thread.
            unsafe { CoUninitialize() }
        }
    }

    pub fn wait(wanted: &Wanted, stopped: &dyn Fn() -> bool) -> Option<PageField> {
        // SAFETY: COM set-up of this thread; `Com` undoes it after `ui` is dropped.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().ok()?;
        let _com = Com;
        // SAFETY: documented creation of the in-process UI Automation client.
        let ui: IUIAutomation = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| tracing::warn!("UI Automation not available: {e}"))
            .ok()?;
        let started = Instant::now();
        let mut woken = None;
        // The same text twice in a row: not a tab that is just being replaced.
        let mut last: Option<PageField> = None;
        while started.elapsed() < wanted.timeout && !stopped() {
            std::thread::sleep(POLL);
            let Some(window) = foreground().filter(|w| is_browser(w.process)) else {
                last = None;
                continue;
            };
            let hwnd = HWND(window.hwnd as *mut _);
            if woken != Some(window.hwnd) {
                woken = Some(window.hwnd);
                wake_accessibility(hwnd);
            }
            let found = find(&ui, hwnd, &window.title, wanted).ok().flatten();
            match found {
                Some(text) => {
                    let field = PageField { text, window };
                    if last
                        .as_ref()
                        .is_some_and(|l| l.text == field.text && l.window == field.window)
                    {
                        return Some(field);
                    }
                    last = Some(field);
                }
                None => last = None,
            }
        }
        None
    }

    /// Firefox builds its accessibility tree only after a first question through the older
    /// interface.
    fn wake_accessibility(hwnd: HWND) {
        let mut p = std::ptr::null_mut();
        // SAFETY: on success `p` is an owned IAccessible pointer, released by the wrapper.
        unsafe {
            if AccessibleObjectFromWindow(hwnd, OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut p).is_ok()
                && !p.is_null()
            {
                let root = IAccessible::from_raw(p);
                let _ = root.accChildCount();
                let _ = root.get_accRole(&VARIANT::from(0i32));
            }
        }
    }

    fn of_type(
        ui: &IUIAutomation,
        root: &IUIAutomationElement,
        kind: UIA_CONTROLTYPE_ID,
    ) -> windows::core::Result<Vec<IUIAutomationElement>> {
        // SAFETY: plain UI Automation queries on live interfaces.
        unsafe {
            let cond = ui.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0))?;
            let all = root.FindAll(TreeScope_Descendants, &cond)?;
            (0..all.Length()?).map(|i| all.GetElement(i)).collect()
        }
    }

    fn value(e: &IUIAutomationElement) -> Option<String> {
        // SAFETY: plain UI Automation query on a live interface.
        unsafe {
            let v: IUIAutomationValuePattern = e.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
            Some(String::from_utf16_lossy(&v.CurrentValue().ok()?))
        }
    }

    fn name(e: &IUIAutomationElement) -> String {
        // SAFETY: plain UI Automation query on a live interface.
        unsafe { e.CurrentName() }.map_or_else(|_| String::new(), |s| String::from_utf16_lossy(&s))
    }

    /// The wanted field on the wanted page, when that page is the tab on screen.
    fn find(ui: &IUIAutomation, hwnd: HWND, title: &str, wanted: &Wanted) -> windows::core::Result<Option<String>> {
        // SAFETY: plain UI Automation query; a stale handle only returns an error.
        let root = unsafe { ui.ElementFromHandle(hwnd)? };
        for doc in of_type(ui, &root, UIA_DocumentControlTypeId)? {
            if !value(&doc).is_some_and(|url| (wanted.page)(&url)) {
                continue;
            }
            // Background tabs are listed too: the one on screen names the window.
            let tab = name(&doc);
            // SAFETY: plain UI Automation query on a live interface.
            let off = unsafe { doc.CurrentIsOffscreen() }.is_ok_and(|b| b.as_bool());
            if off && (tab.is_empty() || !title.starts_with(&tab)) {
                continue;
            }
            for edit in of_type(ui, &doc, UIA_EditControlTypeId)? {
                if name(&edit).contains(wanted.field)
                    && let Some(text) = value(&edit).filter(|t| (wanted.text)(t))
                {
                    return Ok(Some(text));
                }
            }
        }
        Ok(None)
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn wait(_wanted: &super::Wanted, _stopped: &dyn Fn() -> bool) -> Option<super::PageField> {
        None
    }
}
