//! Log message → trade-relevant event.
//!
//! Message formats (the part after `[INFO Client N] `), English client:
//!
//! - `@From <GUILD> Name: text` / `@To Name: text`: whispers. Verified on a real PoE 2
//!   log (4.x client). Prefixes per language from Exiled Exchange 2's game-derived
//!   strings (<https://github.com/Kvan7/Exiled-Exchange-2/blob/master/renderer/public/data/en/client_strings.js>,
//!   `CHAT_WHISPER_FROM` / `CHAT_WHISPER_TO`; Russian `@От кого ` / `@Кому ` from
//!   `data/ru/client_strings.js`).
//! - `: Trade accepted.` / `: Trade cancelled.`: verified on a real PoE 2 log. PoE 2
//!   writes them for trades with NPC vendors too, so they are only linked to a
//!   whisper together with other evidence (see `tracker`).
//! - `: Name has joined the area.` / `: Name has left the area.`: verified on a real
//!   PoE 2 log.
//! - `Generating level 65 area "HideoutFelled" with seed 1`: written on every area
//!   change (PoE 2 has no `You have entered` line); verified.
//! - `Ange: Sold it!`: the hideout merchant announcing a sale made while the player
//!   was away; verified as a recurring line on a real PoE 2 log. It names neither the
//!   item nor the price.
//!
//! Russian system lines are from PoE 1-era tools (POE-Trades-Companion's `Game.ahk`,
//! SlimTrade's `LangRegex.java`) and unverified for PoE 2; the Russian
//! `Trade accepted.` / `Trade cancelled.` texts below are a best guess.

/// One event the trade tracker cares about.
#[derive(Debug, Clone, PartialEq)]
pub enum Event<'a> {
    Whisper {
        incoming: bool,
        guild: Option<&'a str>,
        name: &'a str,
        body: &'a str,
    },
    TradeAccepted,
    TradeCancelled,
    Joined(&'a str),
    Left(&'a str),
    /// The player changed area (`hideout`: the new area is a hideout).
    Area {
        hideout: bool,
    },
    /// Merchant NPC reports a sale (`npc`: its name).
    MerchantSold {
        npc: &'a str,
    },
    /// Someone said something in local chat or an NPC spoke (`Name: text`).
    Speech {
        speaker: &'a str,
    },
}

const FROM: [&str; 2] = ["@From ", "@От кого "];
const TO: [&str; 2] = ["@To ", "@Кому "];
const ACCEPTED: [&str; 2] = ["Trade accepted.", "Обмен принят."];
const CANCELLED: [&str; 3] = ["Trade cancelled.", "Обмен отменён.", "Обмен отменен."];
/// `(npc, line)` said when an item listed with the merchant has sold.
const MERCHANT_SOLD: [(&str, &str); 2] = [("Ange", "Sold it!"), ("Fleabag Finnegan", "I got it sold for you.")];

/// Classifies a log message (see [`valtrix_clientlog::LogLine::message`]).
pub fn classify(message: &str) -> Option<Event<'_>> {
    if message.starts_with('@') {
        return whisper(message);
    }
    if let Some(sys) = message.strip_prefix(": ") {
        let sys = sys.trim_end();
        if ACCEPTED.contains(&sys) {
            return Some(Event::TradeAccepted);
        }
        if CANCELLED.contains(&sys) {
            return Some(Event::TradeCancelled);
        }
        if let Some(name) = sys.strip_suffix(" has joined the area.") {
            return name_ok(name).map(Event::Joined);
        }
        if let Some(name) = sys.strip_suffix(" has left the area.") {
            return name_ok(name).map(Event::Left);
        }
        if let Some((name, _)) = sys.split_once(" присоединил") {
            return name_ok(name).map(Event::Joined);
        }
        if let Some((name, _)) = sys.split_once(" покинул") {
            return name_ok(name).map(Event::Left);
        }
        return None;
    }
    if let Some(rest) = message.strip_prefix("Generating level ")
        && let Some(i) = rest.find(" area \"")
    {
        let area = &rest[i + 7..];
        let area = &area[..area.find('"').unwrap_or(area.len())];
        return Some(Event::Area {
            hideout: area.starts_with("Hideout"),
        });
    }
    // `Name: text` (local chat or NPC). Channel prefixes and bracketed tags excluded.
    let first = message.chars().next()?;
    if matches!(first, '#' | '$' | '%' | '&' | '[' | '<' | ':') {
        return None;
    }
    let (speaker, text) = message.split_once(": ")?;
    if speaker.is_empty() || speaker.len() > 40 {
        return None;
    }
    if let Some((npc, _)) = MERCHANT_SOLD
        .iter()
        .find(|(n, l)| *n == speaker && *l == text.trim_end())
    {
        return Some(Event::MerchantSold { npc });
    }
    Some(Event::Speech { speaker })
}

fn whisper(message: &str) -> Option<Event<'_>> {
    let (incoming, rest) = if let Some(r) = FROM.iter().find_map(|p| message.strip_prefix(p)) {
        (true, r)
    } else {
        (false, TO.iter().find_map(|p| message.strip_prefix(p))?)
    };
    let (guild, rest) = match rest.strip_prefix('<').and_then(|r| r.split_once("> ")) {
        Some((g, r)) => (Some(g), r),
        None => (None, rest),
    };
    let (name, body) = rest.split_once(": ")?;
    Some(Event::Whisper {
        incoming,
        guild,
        name: name_ok(name)?,
        body,
    })
}

/// Character names have no spaces or colons.
fn name_ok(name: &str) -> Option<&str> {
    (!name.is_empty() && name.len() <= 48 && !name.contains([' ', ':'])).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whispers() {
        assert_eq!(
            classify("@From <GLD> Buyer_One: Hi, I would like to buy: x"),
            Some(Event::Whisper {
                incoming: true,
                guild: Some("GLD"),
                name: "Buyer_One",
                body: "Hi, I would like to buy: x"
            })
        );
        assert_eq!(
            classify("@To Seller_Two: hi"),
            Some(Event::Whisper {
                incoming: false,
                guild: None,
                name: "Seller_Two",
                body: "hi"
            })
        );
        assert!(matches!(
            classify("@От кого Покупатель_Один: привет"),
            Some(Event::Whisper { incoming: true, .. })
        ));
        assert!(matches!(
            classify("@Кому Продавец: привет"),
            Some(Event::Whisper { incoming: false, .. })
        ));
        assert_eq!(classify("@Name: old 0.1.0 format"), None);
    }

    #[test]
    fn system_lines() {
        assert_eq!(classify(": Trade accepted."), Some(Event::TradeAccepted));
        assert_eq!(classify(": Trade cancelled."), Some(Event::TradeCancelled));
        assert_eq!(
            classify(": Buyer_One has joined the area."),
            Some(Event::Joined("Buyer_One"))
        );
        assert_eq!(
            classify(": Buyer_One has left the area."),
            Some(Event::Left("Buyer_One"))
        );
        assert_eq!(
            classify(": Buyer_One присоединился к области."),
            Some(Event::Joined("Buyer_One"))
        );
        assert_eq!(
            classify(": AFK mode is now ON. Autoreply \"This player is AFK.\""),
            None
        );
        assert_eq!(
            classify("Generating level 65 area \"HideoutFelled\" with seed 1"),
            Some(Event::Area { hideout: true })
        );
        assert_eq!(
            classify("Generating level 72 area \"MapCrypt\" with seed 12345"),
            Some(Event::Area { hideout: false })
        );
    }

    #[test]
    fn speech_and_merchant() {
        assert_eq!(classify("Ange: Sold it!"), Some(Event::MerchantSold { npc: "Ange" }));
        assert_eq!(
            classify("Ange: Someone is bound to buy that."),
            Some(Event::Speech { speaker: "Ange" })
        );
        assert_eq!(
            classify("Doryani: A useful trade."),
            Some(Event::Speech { speaker: "Doryani" })
        );
        assert_eq!(classify("#Global_Chatter: wts stuff"), None);
        assert_eq!(classify("[JOB] Irrecoverable Exception Callback: SET"), None);
    }
}
