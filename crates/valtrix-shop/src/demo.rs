//! Synthetic demo history for developer screenshots. Every player name is made up
//! (`Buyer_One`, `Seller_Two`, …); nothing comes from a real log.

use valtrix_clientlog::LogTime;

use crate::model::{Direction, Kind, Price, Stash, Status, TradeEntry, stable_id};

/// (minutes ago, direction, kind, player, item, qty, amount, currency, status)
type Row = (
    i64,
    Direction,
    Kind,
    &'static str,
    &'static str,
    Option<f64>,
    f64,
    &'static str,
    Status,
);

/// A demo history ending shortly before `now`, newest last.
pub fn entries(now: LogTime, league: &str) -> Vec<TradeEntry> {
    #[rustfmt::skip]
    let rows: &[Row] = &[
        (3, Direction::Sold, Kind::Item, "Buyer_One", "Gloom Spiral Sapphire Ring", None, 2.5, "divine", Status::Requested),
        (14, Direction::Sold, Kind::Item, "Buyer_Two", "Ghoul Grip Vaal Mitts", None, 1.5, "divine", Status::Completed),
        (52, Direction::Bought, Kind::Bulk, "Seller_One", "Divine Orb", Some(3.0), 640.0, "Exalted Orb", Status::Completed),
        (95, Direction::Sold, Kind::Item, "Buyer_Three", "Morior Invictus", None, 1.0, "divine", Status::Cancelled),
        (130, Direction::Sold, Kind::Merchant, "", "", None, 0.0, "", Status::Completed),
        (60 * 5, Direction::Bought, Kind::Item, "Seller_Two", "Atziri's Disdain", None, 3.0, "divine", Status::Completed),
        (60 * 7, Direction::Sold, Kind::Item, "Buyer_Four", "Storm Loop Prismatic Ring", None, 80.0, "exalted", Status::Unknown),
        (60 * 26, Direction::Sold, Kind::Bulk, "Buyer_Five", "Greater Exalted Orb", Some(20.0), 1.4, "Divine Orb", Status::Completed),
        (60 * 30, Direction::Bought, Kind::Item, "Seller_Three", "Rune Fletch Rattling Sceptre", None, 120.0, "exalted", Status::Completed),
        (60 * 50, Direction::Sold, Kind::Item, "Buyer_Six", "Corpse Spiral Ornate Belt", None, 8.0, "divine", Status::Completed),
        (60 * 24 * 4, Direction::Sold, Kind::Item, "Buyer_Seven", "Viper Weave Expert Hooded Mask", None, 15.0, "chaos", Status::Completed),
        (60 * 24 * 9, Direction::Bought, Kind::Item, "Seller_Four", "Sapphire Ring", None, 2.0, "exalted", Status::Completed),
    ];
    rows.iter()
        .enumerate()
        .map(|(i, &(ago, direction, kind, who, item, qty, amount, cur, status))| {
            let time = LogTime(now.0 - ago * 60 - 17);
            let merchant = kind == Kind::Merchant;
            TradeEntry {
                id: stable_id(&["demo", &i.to_string()]),
                time,
                direction,
                kind,
                counterparty: who.to_owned(),
                guild: (i % 3 == 1).then(|| "DEMO".to_owned()),
                item: item.to_owned(),
                quantity: qty,
                price: (!merchant).then(|| Price {
                    amount,
                    currency: cur.to_owned(),
                }),
                league: (!merchant).then(|| league.to_owned()),
                stash: (kind == Kind::Item && direction == Direction::Sold).then(|| Stash {
                    tab: "Sale".to_owned(),
                    left: (i as u32 * 3) % 12 + 1,
                    top: (i as u32 * 5) % 12 + 1,
                }),
                note: merchant.then(|| "Ange".to_owned()),
                status,
                status_at: matches!(status, Status::Completed | Status::Cancelled).then_some(LogTime(time.0 + 70)),
                edited: false,
            }
        })
        .collect()
}
