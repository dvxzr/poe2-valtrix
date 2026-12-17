//! Trade history entries.

use serde::{Deserialize, Serialize};
use valtrix_clientlog::LogTime;

/// From the user's side: an incoming request sells their item, an outgoing one buys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Sold,
    Bought,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Whisper seen, no trade yet.
    Requested,
    /// A trade with this player was accepted (or the user marked it done).
    Completed,
    /// The trade window was cancelled (or the user marked it as not happened).
    Cancelled,
    /// No trade seen within the matching window.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Single item from a trade-site listing (`… listed for 5 divine in …`).
    Item,
    /// Bulk / currency exchange (`your 10 X for my 3 Y`).
    Bulk,
    /// Sold by the hideout merchant NPC while away: the log names neither item nor price.
    Merchant,
}

/// A price as written in the whisper: amount + currency text (`divine`, `Exalted Orb`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub amount: f64,
    pub currency: String,
}

/// Stash position from a listing whisper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stash {
    pub tab: String,
    pub left: u32,
    pub top: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeEntry {
    /// Stable id (hash of time, direction, player and message): re-imports dedupe on it.
    pub id: String,
    pub time: LogTime,
    pub direction: Direction,
    pub kind: Kind,
    /// Character name of the other player (empty for merchant sales).
    #[serde(default)]
    pub counterparty: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<String>,
    /// Item as the listing names it (`Gloom Spiral Sapphire Ring`, `Exalted Orb`).
    #[serde(default)]
    pub item: String,
    /// Bulk trades: how many of `item`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Price>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stash: Option<Stash>,
    /// Text the player added after the template.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub status: Status,
    /// When the status last changed from the log (trade accepted / cancelled).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_at: Option<LogTime>,
    /// Changed by the user: the log matcher leaves it alone from then on.
    #[serde(default)]
    pub edited: bool,
}

impl TradeEntry {
    /// Free-text search over item, player, guild, league and note (case-insensitive;
    /// `needle` must already be lowercase).
    pub fn matches(&self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        [
            Some(self.item.as_str()),
            Some(self.counterparty.as_str()),
            self.guild.as_deref(),
            self.league.as_deref(),
            self.note.as_deref(),
            self.price.as_ref().map(|p| p.currency.as_str()),
        ]
        .into_iter()
        .flatten()
        .any(|s| s.to_lowercase().contains(needle))
    }
}

/// FNV-1a 64-bit, as hex: stable across versions and platforms (unlike `DefaultHasher`).
pub fn stable_id(parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            h ^= 0x1f;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        for b in p.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_ids() {
        assert_eq!(stable_id(&["a", "b"]), stable_id(&["a", "b"]));
        assert_ne!(stable_id(&["ab", ""]), stable_id(&["a", "b"]));
        // Pinned: stored histories rely on it never changing.
        assert_eq!(stable_id(&[""]), "cbf29ce484222325");
    }
}
