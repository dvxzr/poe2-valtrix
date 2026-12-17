//! Getting item text from the game: send one copy combination, then read the
//! clipboard once when its sequence number changes.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyKeys {
    /// Advanced description (tiers, ranges).
    CtrlAltC,
    CtrlC,
    /// Send nothing: read what the user copied manually.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureOutcome {
    pub text: String,
    /// True when keys were sent to the game for this capture.
    pub sent_keys: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CaptureError {
    #[error("the game did not put anything into the clipboard in time")]
    Timeout,
    #[error("clipboard contains no text")]
    NoText,
    #[error("clipboard error: {0}")]
    Clipboard(String),
    #[error("keyboard input was blocked (is the game running as administrator?)")]
    InputBlocked,
    #[error("not supported on this platform")]
    Unsupported,
}

/// Captures item text.
///
/// Keys are sent only if `keys != None` **and** the game window is in the foreground;
/// otherwise the current clipboard is read as-is.
pub fn capture_item_text(
    keys: CopyKeys,
    timeout: Duration,
    restore_clipboard: bool,
) -> Result<CaptureOutcome, CaptureError> {
    if keys == CopyKeys::None || !crate::window::game_is_foreground() {
        let text = imp::read_text()?;
        return Ok(CaptureOutcome { text, sent_keys: false });
    }

    let previous = if restore_clipboard { imp::read_text().ok() } else { None };
    let seq_before = imp::sequence_number();
    imp::send_copy(keys)?;

    let deadline = Instant::now() + timeout;
    loop {
        std::thread::sleep(Duration::from_millis(15));
        if imp::sequence_number() != seq_before {
            break;
        }
        if Instant::now() >= deadline {
            return Err(CaptureError::Timeout);
        }
    }
    // The game may still hold the clipboard open for a moment.
    let text = retry(imp::read_text, 10)?;
    if let Some(prev) = previous
        && let Err(e) = imp::write_text(&prev)
    {
        tracing::warn!("could not restore clipboard: {e}");
    }
    Ok(CaptureOutcome { text, sent_keys: true })
}

fn retry<T>(mut f: impl FnMut() -> Result<T, CaptureError>, attempts: u32) -> Result<T, CaptureError> {
    let mut last = CaptureError::NoText;
    for _ in 0..attempts {
        match f() {
            Ok(v) => return Ok(v),
            Err(e @ CaptureError::NoText) => return Err(e),
            Err(e) => last = e,
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(last)
}

/// Current clipboard text, for an explicit "Paste" button in the UI (never polled).
pub fn read_clipboard_text() -> Option<String> {
    imp::read_text().ok().filter(|s| !s.trim().is_empty())
}

#[cfg(windows)]
mod imp {
    use super::{CaptureError, CopyKeys};
    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
        VIRTUAL_KEY, VK_C, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };

    pub fn sequence_number() -> u32 {
        // SAFETY: no arguments, no preconditions.
        unsafe { GetClipboardSequenceNumber() }
    }

    pub fn read_text() -> Result<String, CaptureError> {
        match clipboard_win::get_clipboard_string() {
            Ok(s) if !s.trim().is_empty() => Ok(s),
            Ok(_) => Err(CaptureError::NoText),
            Err(e) => {
                let msg = e.to_string();
                // ERROR_CLIPBOARD_NOT_OPEN / format unavailable → there is no text.
                if e.raw_code() == 0 || msg.contains("format") {
                    Err(CaptureError::NoText)
                } else {
                    Err(CaptureError::Clipboard(msg))
                }
            }
        }
    }

    pub fn write_text(text: &str) -> Result<(), CaptureError> {
        clipboard_win::set_clipboard_string(text).map_err(|e| CaptureError::Clipboard(e.to_string()))
    }

    fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn is_down(vk: VIRTUAL_KEY) -> bool {
        // SAFETY: plain query.
        unsafe { (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0 }
    }

    /// Sends exactly one copy combination in a single `SendInput` call.
    /// Modifiers the user still holds from the hotkey are reused or released as needed.
    pub fn send_copy(keys: CopyKeys) -> Result<(), CaptureError> {
        let want_alt = keys == CopyKeys::CtrlAltC;
        let mut inputs = Vec::with_capacity(12);
        let mut pressed_by_us = Vec::new();

        for vk in [VK_SHIFT, VK_LWIN, VK_RWIN] {
            if is_down(vk) {
                inputs.push(key(vk, true));
            }
        }
        let alt_down = is_down(VK_MENU);
        if alt_down && !want_alt {
            inputs.push(key(VK_MENU, true));
        } else if !alt_down && want_alt {
            inputs.push(key(VK_MENU, false));
            pressed_by_us.push(VK_MENU);
        }
        if !is_down(VK_CONTROL) {
            inputs.push(key(VK_CONTROL, false));
            pressed_by_us.push(VK_CONTROL);
        }
        inputs.push(key(VK_C, false));
        inputs.push(key(VK_C, true));
        for vk in pressed_by_us.into_iter().rev() {
            inputs.push(key(vk, true));
        }

        // SAFETY: `inputs` is a valid slice of INPUT structs and cbsize matches.
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err(CaptureError::InputBlocked);
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{CaptureError, CopyKeys};
    pub fn sequence_number() -> u32 {
        0
    }
    pub fn read_text() -> Result<String, CaptureError> {
        Err(CaptureError::Unsupported)
    }
    pub fn write_text(_: &str) -> Result<(), CaptureError> {
        Err(CaptureError::Unsupported)
    }
    pub fn send_copy(_: CopyKeys) -> Result<(), CaptureError> {
        Err(CaptureError::Unsupported)
    }
}
