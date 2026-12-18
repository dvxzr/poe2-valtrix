//! Link to the official trade site with the current filters pre-filled.
//!
//! Opening a link in the user's browser is not an automated request: the user sees
//! the official site and its real listings. The link uses `?q=<query json>`.

use serde_json::{Value, json};
use valtrix_poe_data::trade_data::{self, Lang};
use valtrix_poe_data::{ItemData, Rarity};

use crate::filters::{ListingStatus, SearchFilters};

#[derive(Debug, Clone, PartialEq)]
pub struct TradeLink {
    pub url: String,
    /// Enabled stat filters that made it into the query.
    pub mapped: usize,
    /// Enabled stat filters with no known trade stat id (left out).
    pub unmapped: usize,
}

/// Builds the search link. Item names and base types are only sent to the English
/// site (the clipboard text is English; other sites expect localized names) —
/// elsewhere the category, rarity and stat ids (language independent) scope it.
pub fn build(filters: &SearchFilters, item: &ItemData, lang: Lang, league: &str) -> TradeLink {
    build_inner(filters, item, lang, league, None, &Scope::default())
}

/// What a search is limited to beyond [`SearchFilters`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scope {
    /// Trade category instead of the item class's own (`weapon.onemelee`, `weapon`).
    pub category: Option<&'static str>,
    /// Minimums of the item's numbers: `equipment_filters` ids (`dps`, `ar`, …).
    pub equipment: Vec<(&'static str, f64)>,
}

/// [`build`] with a wider category and the item's numbers.
pub fn build_scoped(filters: &SearchFilters, item: &ItemData, lang: Lang, league: &str, scope: &Scope) -> TradeLink {
    build_inner(filters, item, lang, league, None, scope)
}

/// Link for one listing: the trade site has no per-listing URL, so this is the same
/// search narrowed to the seller's account (and without the listing-age limit), which
/// shows that seller's matching offers — the clicked one among them.
pub fn build_for_seller(filters: &SearchFilters, item: &ItemData, lang: Lang, league: &str, seller: &str) -> TradeLink {
    build_inner(filters, item, lang, league, Some(seller), &Scope::default())
}

fn build_inner(
    filters: &SearchFilters,
    item: &ItemData,
    lang: Lang,
    league: &str,
    seller: Option<&str>,
    scope: &Scope,
) -> TradeLink {
    let category = filters.item_class.as_deref().and_then(trade_data::category_for_class);
    let local = trade_data::has_local_stats(category);

    let mut stats = Vec::new();
    let mut unmapped = 0;
    for s in filters.enabled_stats() {
        match stat_filter_json(&s.template, s.kind, local, s.min, s.max) {
            Some(v) => stats.push(v),
            None => unmapped += 1,
        }
    }

    let mut type_filters = serde_json::Map::new();
    if let Some(c) = scope
        .category
        .or(category)
        .filter(|_| !filters.use_base_type || lang != Lang::En)
    {
        type_filters.insert("category".into(), json!({ "option": c }));
    }
    let rarity = match filters.rarity {
        Some(Rarity::Unique) => Some("unique"),
        Some(Rarity::Normal | Rarity::Magic | Rarity::Rare) => Some("nonunique"),
        _ => None,
    };
    if let Some(r) = rarity {
        type_filters.insert("rarity".into(), json!({ "option": r }));
    }
    if let (true, Some(ilvl)) = (filters.use_item_level, filters.item_level_min) {
        type_filters.insert("ilvl".into(), json!({ "min": ilvl }));
    }

    let mut groups = serde_json::Map::new();
    groups.insert("type_filters".into(), json!({ "filters": type_filters }));
    if !scope.equipment.is_empty() {
        let f: serde_json::Map<String, Value> = scope
            .equipment
            .iter()
            .map(|(id, min)| ((*id).to_owned(), json!({ "min": min })))
            .collect();
        groups.insert("equipment_filters".into(), json!({ "filters": f }));
    }
    if let Some(c) = filters.corrupted {
        groups.insert(
            "misc_filters".into(),
            json!({ "filters": { "corrupted": { "option": if c { "true" } else { "false" } } } }),
        );
    }
    let trade_filters = match seller {
        Some(account) => json!({ "filters": { "account": { "input": account } } }),
        None => json!({ "filters": { "indexed": { "option": indexed_option(filters.max_age_days) } } }),
    };
    groups.insert("trade_filters".into(), trade_filters);

    let status = match filters.status {
        ListingStatus::Online => "online",
        ListingStatus::InstantBuyout => "securable",
        ListingStatus::Any => "any",
    };
    let mut query = serde_json::Map::new();
    query.insert("status".into(), json!({ "option": status }));
    if lang == Lang::En {
        if filters.use_base_type
            && let Some(b) = &filters.base_type
        {
            query.insert("type".into(), json!(b));
        }
        if item.rarity == Some(Rarity::Unique)
            && let Some(n) = &item.name
        {
            query.insert("name".into(), json!(n));
        }
    }
    if !stats.is_empty() {
        query.insert("stats".into(), json!([{ "type": "and", "filters": stats }]));
    }
    query.insert("filters".into(), Value::Object(groups));

    let q = json!({ "query": query, "sort": { "price": "asc" } }).to_string();
    let url = format!(
        "https://{}/trade2/search/poe2/{}?q={}",
        lang.trade_host(),
        encode(valtrix_poe_data::trade_data::resolve_league(league)),
        encode(&q)
    );
    TradeLink {
        url,
        mapped: stats.len(),
        unmapped,
    }
}

/// One `stats[].filters[]` entry, or `None` when the stat has no known trade id.
pub(crate) fn stat_filter_json(
    template: &str,
    kind: valtrix_poe_data::ModKind,
    local: bool,
    min: Option<f64>,
    max: Option<f64>,
) -> Option<Value> {
    let ts = trade_data::trade_stat(template, kind, local)?;
    let (mut lo, mut hi) = (min, max);
    if ts.negated {
        (lo, hi) = (hi.map(|v| -v), lo.map(|v| -v));
    }
    let mut value = serde_json::Map::new();
    if let Some(v) = lo {
        value.insert("min".into(), json!(v));
    }
    if let Some(v) = hi {
        value.insert("max".into(), json!(v));
    }
    Some(json!({ "id": ts.id, "value": value, "disabled": false }))
}

/// Nearest trade "listed within" option not shorter than `days`.
pub(crate) fn indexed_option(days: u32) -> &'static str {
    match days {
        0..=1 => "1day",
        2..=3 => "3days",
        4..=7 => "1week",
        8..=14 => "2weeks",
        15..=31 => "1month",
        _ => "2months",
    }
}

/// Percent-encoding for a URL path segment / query value.
pub(crate) fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::FilterDefaults;

    fn decode(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' {
                out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        String::from_utf8(out).unwrap()
    }

    fn fixture(name: &str) -> ItemData {
        let path = format!(
            "{}/../../tests/fixtures/items/ee2/{name}.txt",
            env!("CARGO_MANIFEST_DIR")
        );
        valtrix_poe_data::parse_item(&std::fs::read_to_string(path).unwrap())
            .unwrap()
            .item
    }

    #[test]
    fn english_link_has_type_and_stat_ids() {
        let item = fixture("RareItem");
        let f = SearchFilters::from_item(&item, &FilterDefaults::default());
        let link = build(&f, &item, Lang::En, "Standard");
        assert!(
            link.url
                .starts_with("https://www.pathofexile.com/trade2/search/poe2/Standard?q=")
        );
        let q: Value = serde_json::from_str(&decode(link.url.split("?q=").nth(1).unwrap())).unwrap();
        assert_eq!(q["query"]["type"], json!(item.base_type.clone().unwrap()));
        assert_eq!(q["query"]["status"]["option"], "securable");
        assert!(link.mapped > 0);
        let ids = q["query"]["stats"][0]["filters"].as_array().unwrap();
        assert!(ids.iter().all(|s| s["id"].as_str().unwrap().contains(".stat_")));
    }

    #[test]
    fn seller_link_filters_by_account() {
        let item = fixture("RareItem");
        let f = SearchFilters::from_item(&item, &FilterDefaults::default());
        let link = build_for_seller(&f, &item, Lang::En, "Standard", "kar#1234");
        let q: Value = serde_json::from_str(&decode(link.url.split("?q=").nth(1).unwrap())).unwrap();
        let tf = &q["query"]["filters"]["trade_filters"]["filters"];
        assert_eq!(tf["account"]["input"], "kar#1234");
        assert!(tf.get("indexed").is_none());
    }

    #[test]
    fn russian_link_uses_category_not_names() {
        let item = fixture("RareItem");
        let f = SearchFilters::from_item(&item, &FilterDefaults::default());
        let link = build(&f, &item, Lang::Ru, "");
        assert!(
            link.url.contains("/poe2/Conquerors%20of%20Wraeclast?q="),
            "{}",
            link.url
        );
        assert!(link.url.starts_with("https://ru.pathofexile.com/"));
        let q: Value = serde_json::from_str(&decode(link.url.split("?q=").nth(1).unwrap())).unwrap();
        assert!(q["query"].get("type").is_none());
        assert!(q["query"]["filters"]["type_filters"]["filters"]["category"]["option"].is_string());
    }
}
