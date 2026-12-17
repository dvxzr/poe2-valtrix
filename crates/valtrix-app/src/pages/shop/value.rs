//! Today's value of a trade price, from the poe.ninja currency overview the Economy
//! module already loads (no extra requests), and the pictures for items and currencies.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{ColorImage, Context, TextureHandle, TextureId};
use valtrix_economy::{EconomyService, Overview};
use valtrix_pricecheck::currency::Currency;
use valtrix_shop::currency::currency_id;
use valtrix_shop::{Kind, Price, TradeEntry};

use crate::icons::{IconKey, Icons};

/// Currency values in divine orbs, by trade id and by lowercase name.
#[derive(Default)]
pub struct Rates {
    pub ex_per_div: f64,
    by_id: HashMap<String, usize>,
    by_name: HashMap<String, usize>,
    data: Option<Arc<Overview>>,
}

impl Rates {
    pub fn from_overview(data: Arc<Overview>) -> Self {
        let mut by_id = HashMap::new();
        let mut by_name = HashMap::new();
        for (i, item) in data.items.iter().enumerate() {
            by_id.insert(item.id.clone(), i);
            by_name.insert(item.name.to_lowercase(), i);
        }
        Self {
            ex_per_div: data.ex_per_div,
            by_id,
            by_name,
            data: Some(data),
        }
    }

    pub fn loaded(&self) -> bool {
        self.data.is_some() && self.ex_per_div > 0.0
    }

    pub fn same(&self, data: &Arc<Overview>) -> bool {
        self.data.as_ref().is_some_and(|d| Arc::ptr_eq(d, data))
    }

    fn item(&self, text: &str) -> Option<&valtrix_economy::EconItem> {
        let data = self.data.as_ref()?;
        let lower = text.trim().to_lowercase();
        let i = currency_id(text)
            .and_then(|id| self.by_id.get(id))
            .or_else(|| self.by_id.get(&lower))
            .or_else(|| self.by_name.get(&lower))
            .or_else(|| self.by_name.get(lower.strip_suffix('s').unwrap_or(&lower)))?;
        data.items.get(*i)
    }

    /// One unit of `currency` in exalted orbs.
    pub fn unit_ex(&self, currency: &str) -> Option<f64> {
        if currency_id(currency) == Some("exalted") {
            return Some(1.0);
        }
        if !self.loaded() {
            return None;
        }
        if currency_id(currency) == Some("divine") {
            return Some(self.ex_per_div);
        }
        self.item(currency).map(|i| i.value_div * self.ex_per_div)
    }

    pub fn price_ex(&self, p: &Price) -> Option<f64> {
        self.unit_ex(&p.currency).map(|u| u * p.amount)
    }

    /// poe.ninja icon URL for a currency / exchange item name.
    pub fn icon_url(&self, text: &str) -> Option<&str> {
        self.item(text).and_then(|i| i.icon_url.as_deref())
    }
}

/// The bundled currency icon (`Currency`) for a currency text, when it is one of them.
pub fn bundled_currency(text: &str) -> Option<Currency> {
    currency_id(text).and_then(Currency::from_trade_id)
}

/// Display currency for an exalted amount: divines from one divine up.
pub fn display(ex: f64, rates: &Rates) -> (f64, Currency) {
    if rates.loaded() && ex.abs() >= rates.ex_per_div {
        (ex / rates.ex_per_div, Currency::Divine)
    } else {
        (ex, Currency::Exalted)
    }
}

/// Textures for item art (bundled pack) and poe.ninja currency icons.
pub struct Art {
    icons: Icons,
    ninja: HashMap<String, TextureHandle>,
    keys: HashMap<String, Option<IconKey>>,
}

/// What to draw in an entry's picture slot.
pub enum Pic {
    Texture(TextureId),
    Currency(Currency),
    None,
}

impl Art {
    pub fn new(ctx: &Context) -> Self {
        Self {
            icons: Icons::new(ctx),
            ninja: HashMap::new(),
            keys: HashMap::new(),
        }
    }

    /// Item picture: unique art, the base type inside the name, or the currency icon
    /// for bulk trades.
    pub fn item(&mut self, ctx: &Context, e: &TradeEntry, rates: &Rates, econ: &EconomyService) -> Pic {
        if e.kind == Kind::Merchant || e.item.is_empty() {
            return Pic::None;
        }
        if e.kind == Kind::Bulk {
            return self.currency(ctx, &e.item, rates, econ);
        }
        let key = self
            .keys
            .entry(e.item.clone())
            .or_insert_with(|| item_key(&e.item))
            .clone();
        match key.and_then(|k| self.icons.get(ctx, &k)) {
            Some(t) => Pic::Texture(t),
            None => Pic::None,
        }
    }

    /// Currency picture: bundled art for the main currencies, else poe.ninja's icon
    /// (downloaded once by the economy service, cached on disk).
    pub fn currency(&mut self, ctx: &Context, text: &str, rates: &Rates, econ: &EconomyService) -> Pic {
        if let Some(c) = bundled_currency(text) {
            return Pic::Currency(c);
        }
        let Some(url) = rates.icon_url(text) else {
            return Pic::None;
        };
        if let Some(t) = self.ninja.get(url) {
            return Pic::Texture(t.id());
        }
        let Some(img) = econ.take_icon(url) else {
            return Pic::None;
        };
        let tex = ctx.load_texture(
            format!("ninja:{url}"),
            ColorImage::from_rgba_unmultiplied(img.size, &img.rgba),
            egui::TextureOptions::LINEAR,
        );
        let id = tex.id();
        self.ninja.insert(url.to_owned(), tex);
        Pic::Texture(id)
    }
}

/// Pack key for a listing name: a unique's name, the full base, or the longest run of
/// words that is a known base (`Gloom Spiral Sapphire Ring` → `Sapphire Ring`).
fn item_key(name: &str) -> Option<IconKey> {
    let name = name.trim().trim_start_matches("Superior ");
    for key in [IconKey::Unique(name.to_owned()), IconKey::Base(name.to_owned())] {
        if Icons::has(&key) {
            return Some(key);
        }
    }
    let words: Vec<&str> = name.split_whitespace().collect();
    for len in (1..words.len()).rev() {
        for w in words.windows(len) {
            let key = IconKey::Base(w.join(" "));
            if Icons::has(&key) {
                return Some(key);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_art_for_listing_names() {
        assert_eq!(
            item_key("Gloom Spiral Sapphire Ring"),
            Some(IconKey::Base("Sapphire Ring".into()))
        );
        assert_eq!(item_key("Not An Item Name"), None);
    }

    #[test]
    fn values_from_the_overview() {
        let json = include_str!("../../../../valtrix-economy/tests/fixtures/currency.json");
        let rates = Rates::from_overview(Arc::new(valtrix_economy::parse_overview(json).unwrap()));
        let ex = |c: &str| rates.unit_ex(c).unwrap();
        assert_eq!(ex("exalted"), 1.0);
        assert_eq!(ex("Divine Orb"), rates.ex_per_div);
        assert!(ex("greater-exalted-orb") > 1.0);
        assert!((ex("Chaos Orb") - ex("chaos")).abs() < 1e-9);
        assert!(rates.unit_ex("not a currency").is_none());
        assert_eq!(display(rates.ex_per_div * 2.0, &rates).1, Currency::Divine);
    }
}
