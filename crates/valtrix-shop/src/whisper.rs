//! Trade-site whisper templates → structured request.
//!
//! The whisper text is what the official trade site (pathofexile.com/trade2) puts on
//! the clipboard; the buyer pastes it, so it arrives verbatim in both players' logs.
//!
//! English (PoE 2, checked against live trade2 listings by woke-poe-trade,
//! <https://github.com/guybnd/woke-poe-trade/blob/master/renderer/src/web/woke/trade/poe2/trade-lines.ts>,
//! same text as PoE 1's, see Awakened PoE Trade
//! <https://github.com/SnosMe/awakened-poe-trade/blob/master/renderer/src/web/client-log/client-log.ts>):
//!
//! ```text
//! Hi, I would like to buy your <item> listed for <n> <tag> in <league> (stash tab "<tab>"; position: left <x>, top <y>)[ <message>]
//! Hi, I would like to buy your <item> in <league> (stash tab "<tab>"; position: left <x>, top <y>)   (no price)
//! Hi, I'd like to buy your <n> <item name> for my <m> <currency name> in <league>                    (bulk, PoE 2: no final '.')
//! ```
//!
//! Listings price in trade2 tags (`divine`, `exalted`, `greater-exalted-orb`), bulk
//! offers use full names (`Exalted Orb`).
//!
//! Russian (ru.pathofexile.com; PoE 1 templates from Awakened PoE Trade's
//! `client-log.ts` and SlimTrade's
//! <https://github.com/zmilla93/SlimTrade/blob/master/src/main/java/github/zmilla93/core/trading/LangRegex.java>;
//! not yet confirmed on a PoE 2 Russian log):
//!
//! ```text
//! Здравствуйте, хочу купить у вас <item> за <n> <tag> в лиге <league> (секция "<tab>"; позиция: <x> столбец, <y> ряд)[ <message>]
//! Здравствуйте, хочу купить у вас <n> <item> за <m> <currency> в лиге <league>[.]
//! ```

use crate::model::{Kind, Price, Stash};

/// What a trade whisper asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct TradeRequest {
    pub kind: Kind,
    pub item: String,
    pub quantity: Option<f64>,
    pub price: Option<Price>,
    pub league: String,
    pub stash: Option<Stash>,
    pub note: Option<String>,
}

struct Lang {
    /// Listing template prefix.
    item_prefix: &'static str,
    /// Bulk template prefix (may equal `item_prefix`).
    bulk_prefix: &'static str,
    /// Between item and price in listings.
    listed_for: &'static str,
    /// Between bulk item and bulk price.
    for_my: &'static str,
    /// Before the league.
    in_league: &'static str,
    stash: fn(&str) -> Option<(Stash, &str)>,
    stash_open: &'static str,
}

const EN: Lang = Lang {
    item_prefix: "Hi, I would like to buy your ",
    bulk_prefix: "Hi, I'd like to buy your ",
    listed_for: " listed for ",
    for_my: " for my ",
    in_league: " in ",
    stash: stash_en,
    stash_open: " (stash tab \"",
};

const RU: Lang = Lang {
    item_prefix: "Здравствуйте, хочу купить у вас ",
    bulk_prefix: "Здравствуйте, хочу купить у вас ",
    listed_for: " за ",
    for_my: " за ",
    in_league: " в лиге ",
    stash: stash_ru,
    stash_open: " (секция \"",
};

/// Parses a whisper body; `None` when it is not a trade-site template.
pub fn parse_request(body: &str) -> Option<TradeRequest> {
    let body = body.trim();
    for lang in [&EN, &RU] {
        let with_stash = body.contains(lang.stash_open);
        if let Some(rest) = body.strip_prefix(lang.item_prefix)
            && (with_stash || lang.item_prefix != lang.bulk_prefix || !starts_with_number(rest))
            && let Some(r) = listing(lang, rest)
        {
            return Some(r);
        }
        if let Some(rest) = body.strip_prefix(lang.bulk_prefix)
            && !with_stash
            && let Some(r) = bulk(lang, rest)
        {
            return Some(r);
        }
    }
    None
}

fn listing(lang: &Lang, rest: &str) -> Option<TradeRequest> {
    let (head, stash, note) = match rest.rfind(lang.stash_open) {
        Some(i) => {
            let (stash, note) = (lang.stash)(&rest[i + lang.stash_open.len()..])?;
            (&rest[..i], Some(stash), note_of(note))
        }
        None => (rest.trim_end_matches('.'), None, None),
    };
    let li = head.rfind(lang.in_league)?;
    let league = head[li + lang.in_league.len()..].trim();
    let what = &head[..li];
    let (item, price) = match what.rfind(lang.listed_for) {
        Some(pi) => (&what[..pi], parse_amount(&what[pi + lang.listed_for.len()..])),
        None => (what, None),
    };
    let item = item.trim();
    if item.is_empty() || league.is_empty() {
        return None;
    }
    Some(TradeRequest {
        kind: Kind::Item,
        item: item.to_owned(),
        quantity: None,
        price: price.map(|(amount, currency)| Price { amount, currency }),
        league: league.to_owned(),
        stash,
        note,
    })
}

fn bulk(lang: &Lang, rest: &str) -> Option<TradeRequest> {
    let li = rest.rfind(lang.in_league)?;
    let tail = &rest[li + lang.in_league.len()..];
    // `in <league>[.][ <message>]`: league names have no '.', the message follows it.
    let (league, note) = match tail.find('.') {
        Some(d) => (&tail[..d], note_of(&tail[d + 1..])),
        None => (tail, None),
    };
    let what = &rest[..li];
    let fi = what.find(lang.for_my)?;
    let (qty, item) = parse_amount(&what[..fi])?;
    let (amount, currency) = parse_amount(&what[fi + lang.for_my.len()..])?;
    let league = league.trim();
    if league.is_empty() {
        return None;
    }
    Some(TradeRequest {
        kind: Kind::Bulk,
        item,
        quantity: Some(qty),
        price: Some(Price { amount, currency }),
        league: league.to_owned(),
        stash: None,
        note,
    })
}

/// `<tab>"; position: left <x>, top <y>)<rest>`
fn stash_en(s: &str) -> Option<(Stash, &str)> {
    let q = s.find("\"; position: left ")?;
    let tab = &s[..q];
    let s = &s[q + "\"; position: left ".len()..];
    let c = s.find(", top ")?;
    let left = s[..c].trim().parse().ok()?;
    let s = &s[c + ", top ".len()..];
    let p = s.find(')')?;
    let top = s[..p].trim().parse().ok()?;
    Some((
        Stash {
            tab: tab.to_owned(),
            left,
            top,
        },
        &s[p + 1..],
    ))
}

/// `<tab>"; позиция: <x> столбец, <y> ряд)<rest>`
fn stash_ru(s: &str) -> Option<(Stash, &str)> {
    let q = s.find("\"; позиция: ")?;
    let tab = &s[..q];
    let s = &s[q + "\"; позиция: ".len()..];
    let c = s.find(" столбец, ")?;
    let left = s[..c].trim().parse().ok()?;
    let s = &s[c + " столбец, ".len()..];
    let r = s.find(" ряд)")?;
    let top = s[..r].trim().parse().ok()?;
    Some((
        Stash {
            tab: tab.to_owned(),
            left,
            top,
        },
        &s[r + " ряд)".len()..],
    ))
}

fn note_of(s: &str) -> Option<String> {
    let s = s.trim().trim_start_matches(['.', ',']).trim();
    (!s.is_empty()).then(|| s.to_owned())
}

fn starts_with_number(s: &str) -> bool {
    s.split(' ').next().is_some_and(|w| parse_number(w).is_some())
}

/// `"12.5 divine"` → `(12.5, "divine")`.
fn parse_amount(s: &str) -> Option<(f64, String)> {
    let s = s.trim();
    let (n, rest) = s.split_once(' ')?;
    let n = parse_number(n)?;
    let rest = rest.trim();
    (!rest.is_empty()).then(|| (n, rest.to_owned()))
}

fn parse_number(s: &str) -> Option<f64> {
    let v: f64 = s.replace(',', ".").parse().ok()?;
    (v.is_finite() && v >= 0.0).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_listing() {
        let r = parse_request(
            "Hi, I would like to buy your Gloom Spiral Sapphire Ring listed for 2.5 divine in Fate of the Vaal (stash tab \"~price 2.5 divine\"; position: left 5, top 7)",
        )
        .unwrap();
        assert_eq!(r.kind, Kind::Item);
        assert_eq!(r.item, "Gloom Spiral Sapphire Ring");
        assert_eq!(
            r.price,
            Some(Price {
                amount: 2.5,
                currency: "divine".into()
            })
        );
        assert_eq!(r.league, "Fate of the Vaal");
        assert_eq!(
            r.stash,
            Some(Stash {
                tab: "~price 2.5 divine".into(),
                left: 5,
                top: 7
            })
        );
        assert_eq!(r.note, None);
    }

    #[test]
    fn english_listing_with_message_and_without_price() {
        let r = parse_request(
            "Hi, I would like to buy your Ornate Belt in Standard (stash tab \"Sale\"; position: left 1, top 12) would you take 3 ex?",
        )
        .unwrap();
        assert_eq!(r.item, "Ornate Belt");
        assert_eq!(r.price, None);
        assert_eq!(r.league, "Standard");
        assert_eq!(r.note.as_deref(), Some("would you take 3 ex?"));

        let r = parse_request(
            "Hi, I would like to buy your Prismatic Ring listed for 40 greater-exalted-orb in Hardcore Fate of the Vaal",
        )
        .unwrap();
        assert_eq!(r.stash, None);
        assert_eq!(r.league, "Hardcore Fate of the Vaal");
        assert_eq!(r.price.unwrap().currency, "greater-exalted-orb");
    }

    #[test]
    fn english_bulk() {
        let r = parse_request("Hi, I'd like to buy your 49 Exalted Orb for my 1 Chaos Orb in Runes of Aldur").unwrap();
        assert_eq!(r.kind, Kind::Bulk);
        assert_eq!((r.quantity, r.item.as_str()), (Some(49.0), "Exalted Orb"));
        assert_eq!(
            r.price,
            Some(Price {
                amount: 1.0,
                currency: "Chaos Orb".into()
            })
        );
        assert_eq!(r.league, "Runes of Aldur");
        // PoE 1 style full stop and a trailing message.
        let r =
            parse_request("Hi, I'd like to buy your 10 Divine Orb for my 3200 Exalted Orb in Standard. ty").unwrap();
        assert_eq!((r.league.as_str(), r.note.as_deref()), ("Standard", Some("ty")));
    }

    #[test]
    fn russian_templates() {
        let r = parse_request(
            "Здравствуйте, хочу купить у вас Кольцо с сапфиром за 3 divine в лиге Standard (секция \"Продажа\"; позиция: 4 столбец, 9 ряд)",
        )
        .unwrap();
        assert_eq!(r.item, "Кольцо с сапфиром");
        assert_eq!(r.price.as_ref().unwrap().amount, 3.0);
        assert_eq!(r.league, "Standard");
        assert_eq!(r.stash.as_ref().map(|s| (s.left, s.top)), Some((4, 9)));

        let r =
            parse_request("Здравствуйте, хочу купить у вас 20 Сфера хаоса за 1 Божественная сфера в лиге Standard.")
                .unwrap();
        assert_eq!(r.kind, Kind::Bulk);
        assert_eq!((r.quantity, r.item.as_str()), (Some(20.0), "Сфера хаоса"));
        assert_eq!(r.price.unwrap().currency, "Божественная сфера");
    }

    #[test]
    fn ignores_chat() {
        for s in [
            "hi",
            "Hi, I would like to buy your soul",
            "Hi, I'd like to buy your stuff for my money",
            "Здравствуйте",
            "",
        ] {
            assert_eq!(parse_request(s), None, "{s}");
        }
    }
}
