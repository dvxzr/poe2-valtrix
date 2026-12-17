//! Shop module logic: trade history read from Path of Exile 2's `Client.txt`.
//!
//! Reusable `Client.txt` access (path detection, incremental tailing with offset /
//! rotation handling, line splitting, log time) lives in the `valtrix-clientlog`
//! crate; this crate adds the trade-specific parts on top of it:
//!
//! - [`whisper`]: trade-site whisper templates (English, Russian) → request;
//! - [`events`]: log message → trade-relevant event (whispers, trade window, area);
//! - [`tracker`]: links requests to accepted / cancelled trades;
//! - [`store`]: the history on disk (deduplicated, user edits kept);
//! - [`service`]: the background reader the app talks to;
//! - [`currency`]: currency text → trade / poe.ninja id;
//! - [`demo`]: synthetic history for screenshots.
//!
//! Nothing here touches the network, game memory or any other game file; the log is
//! opened read-only and only when the user turned reading on.

pub mod currency;
pub mod demo;
pub mod events;
pub mod model;
pub mod service;
pub mod store;
pub mod tracker;
pub mod whisper;

pub use model::{Direction, Kind, Price, Stash, Status, TradeEntry};
pub use service::{ShopService, SourceStatus};
pub use store::Backfill;
