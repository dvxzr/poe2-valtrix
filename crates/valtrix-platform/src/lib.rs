//! Windows integration. The only crate in the workspace that calls WinAPI.
//!
//! Account safety rules (GGG third-party policy) are enforced here:
//! * one hotkey press → at most one copy key combination sent to the game;
//! * keys are only sent when the Path of Exile 2 window is in the foreground;
//! * the clipboard is read once per press; it is never monitored in the background.

pub mod capture;
pub mod hotkey;
pub mod instance;
pub mod window;

/// Window title of the game client (same default EE2 uses).
pub const GAME_WINDOW_TITLE: &str = "Path of Exile 2";
