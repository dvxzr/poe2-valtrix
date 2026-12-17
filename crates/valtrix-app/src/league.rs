//! The current league as a time window: the dashboard and the trade history count
//! only what happened since the configured league started (a permanent league, or one
//! this build does not know, has no limit).

use valtrix_activity::LogTime;
use valtrix_core::config::AppConfig;
use valtrix_poe_data::trade_data::{league_by_id, league_start, resolve_league};
use valtrix_shop::TradeEntry;

/// The configured league's start on the log's clock.
pub fn since(cfg: &AppConfig) -> Option<LogTime> {
    league_start(&cfg.price_check.league).map(LogTime::from_unix_utc)
}

/// A trade belongs to the configured league: its whisper named that league, or it has
/// no league and happened after the league started.
pub fn has_trade(cfg: &AppConfig, since: Option<LogTime>, e: &TradeEntry) -> bool {
    match &e.league {
        Some(l) => {
            let id = resolve_league(&cfg.price_check.league);
            let l = l.trim();
            // Whispers name the league as the game client wrote it.
            l.eq_ignore_ascii_case(id) || league_by_id(id).is_some_and(|k| l == k.en || l == k.ru)
        }
        None => since.is_none_or(|s| e.time >= s),
    }
}
