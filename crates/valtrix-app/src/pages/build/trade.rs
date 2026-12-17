//! "Search on trade" for a build's item: the item is written in the game's copy
//! format and goes through the price checker's own parser and search builder, so
//! the link matches what a price check of that item would search.
//!
//! Only a link is built; it opens in the user's browser (no request from the app).

use valtrix_build::Item;
use valtrix_poe_data::trade_data::Lang;
use valtrix_poe_data::{ModKind, Rarity, parse_item};
use valtrix_pricecheck::filters::{FilterDefaults, SearchFilters, key_stats};

/// What a clickable item needs to open its trade search.
pub(super) struct TradeCtx {
    /// League id (Price Checker → Search; resolved, never empty).
    pub league: String,
    /// League name in the interface language, for the tooltip hint.
    pub league_name: String,
    /// The price checker's filter defaults (Settings → Price Checker).
    pub defaults: FilterDefaults,
}

impl TradeCtx {
    /// Opens the trade search for `item` in the browser.
    pub(super) fn open(&self, item: &Item) {
        match search_url(item, &self.league, &self.defaults) {
            Some(url) => {
                tracing::info!("opening trade search for {:?}", item.title());
                if let Err(e) = launch(&url) {
                    tracing::warn!("opening trade search failed: {e}");
                }
            }
            None => tracing::warn!("no trade search for item {:?}", item.title()),
        }
    }
}

/// Opens `url` in the user's browser.
#[cfg(not(test))]
fn launch(url: &str) -> std::io::Result<()> {
    open::that(url)
}

/// Tests: records the link instead of opening a browser.
#[cfg(test)]
fn launch(url: &str) -> std::io::Result<()> {
    OPENED.with_borrow_mut(|o| o.push(url.to_owned()));
    Ok(())
}

#[cfg(test)]
thread_local! {
    /// Trade links "opened" on this thread (tests).
    pub(super) static OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Templates (`valtrix_build::compare::mod_template`) of the item's key mods — the
/// stats the price checker treats as what drives the item's value.
pub(super) fn key_mod_templates(item: &Item, defaults: &FilterDefaults) -> Vec<String> {
    let Ok(parsed) = parse_item(&valtrix_build::game_text::game_text(item)) else {
        return Vec::new();
    };
    let f = SearchFilters::from_item(&parsed.item, defaults);
    f.stats
        .iter()
        .zip(key_stats(&f))
        .filter(|(_, key)| *key)
        .map(|(s, _)| valtrix_build::compare::mod_template(&s.text).0)
        .collect()
}

/// Official trade search for `item` in `league` (a league id; empty = the latest).
///
/// * Uniques: name + base type.
/// * Others: the item class (flasks, charms, jewels, normal items and unknown
///   classes: the base type), with the item's key mods (the price checker's choice)
///   at the price checker's minimums; its default-enabled mods when none stands
///   out, else all its explicit mods.
///
/// Always the English site: Path of Building items are in English, and only the
/// English site takes English names.
pub(super) fn search_url(item: &Item, league: &str, defaults: &FilterDefaults) -> Option<String> {
    let parsed = parse_item(&valtrix_build::game_text::game_text(item)).ok()?.item;
    let mut f = SearchFilters::from_item(&parsed, defaults);
    if parsed.rarity == Some(Rarity::Unique) {
        f.use_base_type = true;
        for s in &mut f.stats {
            s.enabled = false;
        }
    } else {
        // Flasks, charms and jewels are their base (a Ruby, a Thawing Charm); so is
        // an item without mods.
        let by_base = matches!(
            parsed.item_class.as_deref(),
            None | Some("Life Flasks" | "Mana Flasks" | "Charms" | "Jewels")
        ) || parsed.rarity == Some(Rarity::Normal);
        f.use_base_type = by_base;
        let keys = key_stats(&f);
        if keys.iter().any(|k| *k) {
            for (s, key) in f.stats.iter_mut().zip(keys) {
                s.enabled = key;
            }
        } else if f.enabled_stats().next().is_none() {
            // Nothing stands out (e.g. a jewel's small mods): all its explicit mods.
            for s in &mut f.stats {
                s.enabled = s.kind == ModKind::Explicit && s.item_value.is_some();
            }
        }
    }
    Some(valtrix_pricecheck::trade_url::build(&f, &parsed, Lang::En, league).url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use valtrix_build::{ModKind, Rarity as R};

    fn item(slot: &str, rarity: R, name: &str, base: &str, mods: &[(ModKind, &str)]) -> Item {
        Item {
            slot: slot.into(),
            name: name.into(),
            type_line: base.into(),
            base_type: if name.is_empty() { String::new() } else { base.into() },
            rarity,
            icon: None,
            item_level: Some(82),
            level_req: None,
            corrupted: false,
            mods: mods.iter().map(|(k, t)| (*k, (*t).to_owned())).collect(),
            properties: Vec::new(),
            socketed: Vec::new(),
        }
    }

    /// The `q=` query of a trade link, decoded.
    fn query(url: &str) -> serde_json::Value {
        let q = url.split_once("?q=").unwrap().1;
        let mut bytes = Vec::new();
        let mut it = q.bytes();
        while let Some(b) = it.next() {
            if b == b'%' {
                let h = [it.next().unwrap(), it.next().unwrap()];
                bytes.push(u8::from_str_radix(std::str::from_utf8(&h).unwrap(), 16).unwrap());
            } else {
                bytes.push(b);
            }
        }
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn unique_by_name_and_base() {
        let it = item(
            "Helm",
            R::Unique,
            "Crown of Eyes",
            "Twig Circlet",
            &[(ModKind::Explicit, "+40 to maximum Energy Shield")],
        );
        let url = search_url(&it, "Standard", &FilterDefaults::default()).unwrap();
        assert!(url.starts_with("https://www.pathofexile.com/trade2/search/poe2/Standard?q="));
        let q = query(&url);
        assert_eq!(q["query"]["name"], "Crown of Eyes");
        assert_eq!(q["query"]["type"], "Twig Circlet");
        assert!(q["query"]["stats"].is_null());
    }

    #[test]
    fn rare_by_class_and_key_mods() {
        let it = item(
            "Ring",
            R::Rare,
            "Rune Loop",
            "Sapphire Ring",
            &[
                (ModKind::Implicit, "+25% to Cold Resistance"),
                (ModKind::Explicit, "+92 to maximum Life"),
                (ModKind::Explicit, "+12 to Strength"),
                (ModKind::Explicit, "+40% to Fire Resistance"),
            ],
        );
        let url = search_url(&it, "", &FilterDefaults::default()).unwrap();
        let q = query(&url);
        assert_eq!(
            q["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
            "accessory.ring"
        );
        assert!(q["query"]["type"].is_null() && q["query"]["name"].is_null());
        assert_eq!(q["query"]["status"]["option"], "securable");
        let stats = q["query"]["stats"][0]["filters"].as_array().unwrap();
        assert!(!stats.is_empty() && stats.len() <= 3, "{stats:?}");
        // Minimums are the price checker's (a share of the item's roll).
        let mins: Vec<f64> = stats.iter().filter_map(|s| s["value"]["min"].as_f64()).collect();
        assert!(mins.iter().all(|m| *m > 0.0 && *m <= 92.0), "{mins:?}");
    }

    #[test]
    fn magic_flask_by_base_from_name() {
        let it = item(
            "Flask",
            R::Magic,
            "",
            "Ultimate Life Flask of the Opulent",
            &[(ModKind::Explicit, "25% increased Rarity of Items found during Effect")],
        );
        let q = query(&search_url(&it, "", &FilterDefaults::default()).unwrap());
        assert_eq!(q["query"]["type"], "Ultimate Life Flask");
    }
}
