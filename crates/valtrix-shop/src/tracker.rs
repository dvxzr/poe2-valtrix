//! Turns the log's event stream into trade history: a trade whisper creates an entry
//! (status `Requested`); a later `Trade accepted.` / `Trade cancelled.` settles it.
//!
//! The trade-window lines do not say who the trade was with, and PoE 2 writes them for
//! NPC vendor trades as well. So a trade-window line settles a request only when:
//!
//! 1. the request's player is in the area (`… has joined the area.` seen since the last
//!    area change, not left yet): a buyer who came to the user's hideout, or
//! 2. for purchases with no such player: the user entered a hideout after whispering
//!    the seller (they went to the seller's hideout) and no NPC spoke in the
//!    [`NPC_GAP`] seconds before (NPC trades are preceded by the vendor's line, e.g.
//!    `Doryani: A useful trade.`).
//!
//! Only requests from the last [`MATCH_WINDOW`] count; requests with nothing matched
//! after that become `Unknown`. All requests to the same player in the window are
//! settled together (one trade window often covers several items). Entries the user
//! edited are never touched.

use std::collections::HashMap;

use valtrix_clientlog::{LogTime, parse_line};

use crate::events::{Event, classify};
use crate::model::{Direction, Kind, Status, TradeEntry, stable_id};
use crate::store::Store;
use crate::whisper::parse_request;

/// How long after a whisper a trade can still be linked to it (seconds).
pub const MATCH_WINDOW: i64 = 30 * 60;
/// An NPC line this close before a trade-window line marks it as an NPC trade.
pub const NPC_GAP: i64 = 3;

#[derive(Debug, Default)]
pub struct Tracker {
    /// Players in the current area, with the time they joined.
    present: HashMap<String, LogTime>,
    /// Last area change: (time, is a hideout).
    entered: Option<(LogTime, bool)>,
    /// Last local-chat / NPC line: (time, speaker).
    last_speech: Option<(LogTime, String)>,
    /// Same-second merchant sales get a sequence number for their ids.
    merchant_seq: (LogTime, u32),
    /// Time of the last line with a timestamp.
    last_time: Option<LogTime>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one raw log line. Returns whether the history changed.
    pub fn feed_line(&mut self, line: &str, store: &mut Store) -> bool {
        // Cheap pre-filter: most lines are engine noise.
        if !line.contains(": ") && !line.contains("Generating level") {
            return false;
        }
        let Some(l) = parse_line(line) else {
            return false;
        };
        self.last_time = Some(l.time);
        let Some(ev) = classify(l.message) else {
            return false;
        };
        if matches!(ev, Event::Speech { .. } | Event::MerchantSold { .. }) && l.level != Some("INFO") {
            return false;
        }
        self.handle(l.time, ev, store)
    }

    pub fn handle(&mut self, t: LogTime, ev: Event<'_>, store: &mut Store) -> bool {
        match ev {
            Event::Whisper {
                incoming,
                guild,
                name,
                body,
            } => {
                let Some(req) = parse_request(body) else {
                    return false;
                };
                let direction = if incoming { Direction::Sold } else { Direction::Bought };
                let dir = if incoming { "from" } else { "to" };
                store.insert(TradeEntry {
                    id: stable_id(&[&t.to_string(), dir, name, body]),
                    time: t,
                    direction,
                    kind: req.kind,
                    counterparty: name.to_owned(),
                    guild: guild.map(str::to_owned),
                    item: req.item,
                    quantity: req.quantity,
                    price: req.price,
                    league: Some(req.league),
                    stash: req.stash,
                    note: req.note,
                    status: Status::Requested,
                    status_at: None,
                    edited: false,
                })
            }
            Event::TradeAccepted => self.settle(t, Status::Completed, store),
            Event::TradeCancelled => self.settle(t, Status::Cancelled, store),
            Event::Joined(name) => {
                self.present.insert(name.to_owned(), t);
                false
            }
            Event::Left(name) => {
                self.present.remove(name);
                false
            }
            Event::Area { hideout } => {
                self.present.clear();
                self.entered = Some((t, hideout));
                self.last_speech = None;
                false
            }
            Event::Speech { speaker } => {
                self.last_speech = Some((t, speaker.to_owned()));
                false
            }
            Event::MerchantSold { npc } => {
                let seq = if self.merchant_seq.0 == t {
                    self.merchant_seq.1 + 1
                } else {
                    0
                };
                self.merchant_seq = (t, seq);
                store.insert(TradeEntry {
                    id: stable_id(&[&t.to_string(), "merchant", npc, &seq.to_string()]),
                    time: t,
                    direction: Direction::Sold,
                    kind: Kind::Merchant,
                    counterparty: String::new(),
                    guild: None,
                    item: String::new(),
                    quantity: None,
                    price: None,
                    league: None,
                    stash: None,
                    note: Some(npc.to_owned()),
                    status: Status::Completed,
                    status_at: Some(t),
                    edited: false,
                })
            }
        }
    }

    fn settle(&mut self, t: LogTime, status: Status, store: &mut Store) -> bool {
        let open = |e: &TradeEntry| {
            e.kind != Kind::Merchant
                && !e.edited
                && e.status != Status::Completed
                && e.time <= t
                && t.0 - e.time.0 <= MATCH_WINDOW
        };
        // 1. A requesting player is here.
        let mut pick: Option<(LogTime, String, Option<Direction>)> = None;
        for e in store.entries.iter().filter(|e| open(e)) {
            if self.present.contains_key(&e.counterparty) && pick.as_ref().is_none_or(|p| e.time >= p.0) {
                pick = Some((e.time, e.counterparty.clone(), None));
            }
        }
        // 2. A purchase: the user went to a hideout after whispering, and this is not an
        //    NPC trade.
        if pick.is_none() {
            let npc = self
                .last_speech
                .as_ref()
                .is_some_and(|(st, _)| t.0 - st.0 <= NPC_GAP && t >= *st);
            if !npc && let Some((entered, true)) = self.entered {
                for e in store.entries.iter().filter(|e| open(e)) {
                    if e.direction == Direction::Bought
                        && e.time <= entered
                        && pick.as_ref().is_none_or(|p| e.time >= p.0)
                    {
                        pick = Some((e.time, e.counterparty.clone(), Some(Direction::Bought)));
                    }
                }
            }
        }
        let Some((_, name, only)) = pick else {
            return false;
        };
        let mut changed = false;
        for e in store.entries.iter_mut() {
            if open(e) && e.counterparty == name && only.is_none_or(|d| d == e.direction) && e.status != status {
                e.status = status;
                e.status_at = Some(t);
                changed = true;
            }
        }
        changed
    }

    /// Time of the last timestamped line fed (pre-filtered lines excluded).
    pub fn last_time(&self) -> Option<LogTime> {
        self.last_time
    }

    /// Requests older than [`MATCH_WINDOW`] at `now` with nothing matched → `Unknown`.
    pub fn expire(&mut self, now: LogTime, store: &mut Store) -> bool {
        let mut changed = false;
        for e in &mut store.entries {
            if !e.edited && e.status == Status::Requested && now.0 - e.time.0 > MATCH_WINDOW {
                e.status = Status::Unknown;
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SALE: &str = "Hi, I would like to buy your Gloom Spiral Sapphire Ring listed for 2 divine in Standard (stash tab \"S\"; position: left 1, top 2)";
    const BUY: &str = "Hi, I would like to buy your Ornate Belt listed for 15 exalted in Standard (stash tab \"~b/o 15 exalted\"; position: left 3, top 4)";

    /// Synthetic log lines (`hh:mm:ss`, message).
    fn run(lines: &[(&str, &str)]) -> Store {
        let mut store = Store::default();
        let mut tr = Tracker::new();
        for (time, msg) in lines {
            let line = format!("2026/12/01 {time} 1000 3ef23347 [INFO Client 4242] {msg}");
            tr.feed_line(&line, &mut store);
        }
        store
    }

    #[test]
    fn sale_completes_when_the_buyer_comes_over() {
        let s = run(&[
            ("10:00:00", &format!("@From <GLD> Buyer_One: {SALE}")),
            ("10:00:30", ": Buyer_One has joined the area."),
            ("10:01:00", ": Trade accepted."),
            ("10:01:05", ": Buyer_One has left the area."),
        ]);
        assert_eq!(s.entries.len(), 1);
        let e = &s.entries[0];
        assert_eq!((e.direction, e.status), (Direction::Sold, Status::Completed));
        assert_eq!(e.guild.as_deref(), Some("GLD"));
        assert_eq!(e.status_at.unwrap().to_string(), "2026/12/01 10:01:00");
    }

    #[test]
    fn npc_trades_do_not_complete_requests() {
        let s = run(&[
            ("10:00:00", &format!("@From Buyer_One: {SALE}")),
            ("10:00:00", &format!("@To Seller_Two: {BUY}")),
            ("10:02:00", "Generating level 65 area \"HideoutFelled\" with seed 1"),
            ("10:02:10", "Doryani: A useful trade."),
            ("10:02:11", ": Trade accepted."),
        ]);
        assert!(s.entries.iter().all(|e| e.status == Status::Requested));
    }

    #[test]
    fn purchase_completes_in_the_sellers_hideout() {
        let s = run(&[
            ("10:00:00", &format!("@To Seller_Two: {BUY}")),
            ("10:00:20", "@From Seller_Two: sure, inviting"),
            ("10:01:00", "Generating level 65 area \"HideoutShoreline\" with seed 1"),
            ("10:01:40", ": Trade cancelled."),
            ("10:01:50", ": Trade accepted."),
        ]);
        assert_eq!(s.entries.len(), 1, "plain chat is not a trade");
        assert_eq!(s.entries[0].status, Status::Completed);
        assert_eq!(s.entries[0].direction, Direction::Bought);
    }

    #[test]
    fn cancel_then_expire_and_merchant() {
        let mut store = Store::default();
        let mut tr = Tracker::new();
        let line = |t: &str, m: &str| format!("2026/12/01 {t} 1 ab [INFO Client 1] {m}");
        tr.feed_line(&line("10:00:00", &format!("@From Buyer_One: {SALE}")), &mut store);
        tr.feed_line(&line("10:00:01", &format!("@From Buyer_Three: {SALE}")), &mut store);
        tr.feed_line(&line("10:00:10", ": Buyer_One has joined the area."), &mut store);
        tr.feed_line(&line("10:00:20", ": Trade cancelled."), &mut store);
        assert_eq!(store.entries[0].status, Status::Cancelled);
        assert_eq!(store.entries[1].status, Status::Requested);
        // Accepted after a cancel still completes.
        tr.feed_line(&line("10:00:40", ": Trade accepted."), &mut store);
        assert_eq!(store.entries[0].status, Status::Completed);

        let later = LogTime::parse("2026/12/01 11:00:00").unwrap();
        assert!(tr.expire(later, &mut store));
        assert_eq!(store.entries[1].status, Status::Unknown);

        tr.feed_line(&line("12:00:00", "Ange: Sold it!"), &mut store);
        tr.feed_line(&line("12:00:00", "Ange: Sold it!"), &mut store);
        let merchant: Vec<_> = store.entries.iter().filter(|e| e.kind == Kind::Merchant).collect();
        assert_eq!(merchant.len(), 2, "two sales in the same second");
        assert_eq!(merchant[0].status, Status::Completed);
    }

    #[test]
    fn edited_entries_are_left_alone_and_reimport_dedupes() {
        let lines = [
            ("10:00:00", format!("@From Buyer_One: {SALE}")),
            ("10:00:30", ": Buyer_One has joined the area.".to_owned()),
            ("10:01:00", ": Trade accepted.".to_owned()),
        ];
        let mut store = Store::default();
        let mut tr = Tracker::new();
        tr.feed_line(
            &format!("2026/12/01 {} 1 ab [INFO Client 1] {}", lines[0].0, lines[0].1),
            &mut store,
        );
        store.entries[0].edited = true;
        store.entries[0].status = Status::Cancelled;
        // A full re-read: same ids, user's choice kept.
        let mut tr = Tracker::new();
        for (t, m) in &lines {
            tr.feed_line(&format!("2026/12/01 {t} 1 ab [INFO Client 1] {m}"), &mut store);
        }
        assert_eq!(store.entries.len(), 1);
        assert_eq!(store.entries[0].status, Status::Cancelled);
    }

    #[test]
    fn warn_level_speech_is_ignored() {
        let mut store = Store::default();
        let mut tr = Tracker::new();
        tr.feed_line("2026/12/01 10:00:00 1 ab [WARN Client 1] Ange: Sold it!", &mut store);
        assert!(store.entries.is_empty());
    }
}
