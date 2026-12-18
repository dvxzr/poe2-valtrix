//! Foreground window and cursor queries.

/// Title of the foreground window, if any.
#[cfg(windows)]
pub fn foreground_title() -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};
    // SAFETY: plain Win32 queries with a stack buffer of the declared length.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len <= 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

#[cfg(not(windows))]
pub fn foreground_title() -> Option<String> {
    None
}

/// A foreground window: its handle, process and title at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    pub(crate) hwnd: isize,
    pub(crate) process: u32,
    pub(crate) title: String,
}

#[cfg(windows)]
pub(crate) fn process_of(hwnd: windows::Win32::Foundation::HWND) -> Option<u32> {
    let mut pid = 0;
    // SAFETY: `pid` is a valid, writable u32.
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

#[cfg(windows)]
pub fn foreground() -> Option<Foreground> {
    // SAFETY: plain query.
    let hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
    Some(Foreground {
        hwnd: hwnd.0 as isize,
        process: process_of(hwnd)?,
        title: foreground_title()?,
    })
}

#[cfg(not(windows))]
pub fn foreground() -> Option<Foreground> {
    None
}

/// Web browsers by exe name (Ctrl+W closes a tab in all of them).
const BROWSERS: [&str; 18] = [
    "arc",
    "brave",
    "browser",
    "chrome",
    "chromium",
    "firefox",
    "floorp",
    "helium",
    "librewolf",
    "msedge",
    "opera",
    "palemoon",
    "thorium",
    "tor",
    "vivaldi",
    "waterfox",
    "zen",
    "zen-browser",
];

/// True when process `pid` is a known web browser.
pub(crate) fn is_browser(pid: u32) -> bool {
    exe_name(pid).is_some_and(|n| BROWSERS.contains(&n.as_str()))
}

/// Lower-case exe name of a process, without the extension.
#[cfg(windows)]
fn exe_name(pid: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` holds `len` characters; the handle is closed once.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        r.ok()?;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    let stem = std::path::Path::new(&path).file_stem()?;
    Some(stem.to_string_lossy().to_lowercase())
}

#[cfg(not(windows))]
fn exe_name(_pid: u32) -> Option<String> {
    None
}

/// True when the Path of Exile 2 client window is in the foreground.
pub fn game_is_foreground() -> bool {
    foreground_title().is_some_and(|t| t.trim() == crate::GAME_WINDOW_TITLE)
}

/// Cursor position in physical screen pixels.
#[cfg(windows)]
pub fn cursor_pos() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT::default();
    // SAFETY: `p` is a valid, writable POINT.
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}

#[cfg(not(windows))]
pub fn cursor_pos() -> Option<(i32, i32)> {
    None
}

/// True while the left or right mouse button is physically held (global state; a
/// read-only query, no hooks).
#[cfg(windows)]
pub fn mouse_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    // SAFETY: GetAsyncKeyState only reads the key state.
    let down = |vk: i32| unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
    down(VK_LBUTTON.0 as i32) || down(VK_RBUTTON.0 as i32)
}

#[cfg(not(windows))]
pub fn mouse_button_down() -> bool {
    false
}

/// True while Esc is physically held (a read-only query; keeping Esc from the game
/// is [`crate::hotkey::HotkeyService::set_escape`]).
#[cfg(windows)]
pub fn escape_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
    // SAFETY: GetAsyncKeyState only reads the key state.
    unsafe { (GetAsyncKeyState(i32::from(VK_ESCAPE.0)) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
pub fn escape_down() -> bool {
    false
}

/// Work area (screen minus taskbar) of the monitor containing the point, in physical
/// pixels: `(left, top, right, bottom)`.
#[cfg(windows)]
pub fn work_area_at(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
    // SAFETY: plain Win32 queries; `info.cbSize` is set as the API requires.
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let r = info.rcWork;
        Some((r.left, r.top, r.right, r.bottom))
    }
}

#[cfg(not(windows))]
pub fn work_area_at(_x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
    None
}
