//! Currencies a trade listing can be priced in (the trade site's price filter list)
//! and conversion to the internal unit of value, the exalted orb.

use serde::{Deserialize, Serialize};
use valtrix_poe_data::trade_data::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    Exalted,
    Divine,
    Chaos,
    Regal,
    Alchemy,
    Vaal,
    Annulment,
    Augmentation,
    Transmutation,
    Mirror,
}

impl Currency {
    pub const ALL: [Currency; 10] = [
        Currency::Exalted,
        Currency::Divine,
        Currency::Chaos,
        Currency::Regal,
        Currency::Alchemy,
        Currency::Vaal,
        Currency::Annulment,
        Currency::Augmentation,
        Currency::Transmutation,
        Currency::Mirror,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Id used by the trade site in listing prices (`"exalted"`, `"annul"`, …).
    pub fn trade_id(self) -> &'static str {
        match self {
            Self::Exalted => "exalted",
            Self::Divine => "divine",
            Self::Chaos => "chaos",
            Self::Regal => "regal",
            Self::Alchemy => "alch",
            Self::Vaal => "vaal",
            Self::Annulment => "annul",
            Self::Augmentation => "aug",
            Self::Transmutation => "transmute",
            Self::Mirror => "mirror",
        }
    }

    pub fn from_trade_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.trade_id() == id)
    }

    /// Compact label (`ex`, `div`, `annul`, …).
    pub fn short(self) -> &'static str {
        match self {
            Self::Exalted => "ex",
            Self::Divine => "div",
            other => other.trade_id(),
        }
    }

    /// Official name (trade site static data; the game's own names for languages
    /// other than English and Russian) in the given language.
    pub fn name(self, lang: Lang) -> &'static str {
        let (en, ru) = match self {
            Self::Exalted => ("Exalted Orb", "Сфера возвышения"),
            Self::Divine => ("Divine Orb", "Божественная сфера"),
            Self::Chaos => ("Chaos Orb", "Сфера хаоса"),
            Self::Regal => ("Regal Orb", "Сфера царей"),
            Self::Alchemy => ("Orb of Alchemy", "Сфера алхимии"),
            Self::Vaal => ("Vaal Orb", "Сфера ваал"),
            Self::Annulment => ("Orb of Annulment", "Сфера отмены"),
            Self::Augmentation => ("Orb of Augmentation", "Сфера усиления"),
            Self::Transmutation => ("Orb of Transmutation", "Сфера превращения"),
            Self::Mirror => ("Mirror of Kalandra", "Зеркало Каландры"),
        };
        match lang {
            Lang::En => en,
            Lang::Ru => ru,
            _ => valtrix_poe_data::l10n::name(en, lang),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub amount: f64,
    pub currency: Currency,
}

/// Exchange rates: value of one unit of each currency in exalted orbs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    /// Indexed by [`Currency::index`].
    pub ex_per_unit: [f64; 10],
    /// True when rates are placeholders (demo), not market data.
    pub is_demo: bool,
}

impl Rates {
    /// Placeholder rates used only by the demo market. NOT market data: the live
    /// stage takes them from GGG's Currency Exchange.
    pub const DEMO: Rates = Rates {
        // ex, div, chaos, regal, alch, vaal, annul, aug, transmute, mirror
        ex_per_unit: [1.0, 300.0, 12.0, 0.6, 0.35, 2.0, 9.0, 0.12, 0.06, 250_000.0],
        is_demo: true,
    };

    /// Value of one unit of `c` in exalted orbs.
    pub fn rate(&self, c: Currency) -> f64 {
        self.ex_per_unit[c.index()]
    }

    pub fn to_exalted(&self, p: Price) -> f64 {
        p.amount * self.rate(p.currency)
    }

    pub fn from_exalted(&self, ex: f64, currency: Currency) -> f64 {
        ex / self.rate(currency)
    }

    /// Picks the most readable currency for a value: divine above one divine, else exalted.
    pub fn display(&self, ex: f64) -> Price {
        let div = self.rate(Currency::Divine);
        if ex >= div {
            Price {
                amount: ex / div,
                currency: Currency::Divine,
            }
        } else {
            Price {
                amount: ex,
                currency: Currency::Exalted,
            }
        }
    }
}

/// Formats an amount compactly: `1.2k`, `35`, `2.4`, `0.35`.
pub fn format_amount(v: f64) -> String {
    let a = v.abs();
    if a >= 10_000.0 {
        format!("{:.0}k", v / 1000.0)
    } else if a >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else if a >= 100.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        let s = format!("{v:.1}");
        s.trim_end_matches(".0").to_owned()
    } else if a >= 1.0 {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        format!("{v:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(format_amount(2.4), "2.4");
        assert_eq!(format_amount(35.0), "35");
        assert_eq!(format_amount(1234.0), "1.2k");
        assert_eq!(format_amount(0.35), "0.35");
    }

    #[test]
    fn conversions_roundtrip() {
        let r = Rates::DEMO;
        let ex = r.to_exalted(Price {
            amount: 2.0,
            currency: Currency::Divine,
        });
        assert_eq!(ex, 600.0);
        assert_eq!(r.display(ex).currency, Currency::Divine);
        assert_eq!(r.display(50.0).currency, Currency::Exalted);
    }

    #[test]
    fn trade_ids_roundtrip() {
        for c in Currency::ALL {
            assert_eq!(Currency::from_trade_id(c.trade_id()), Some(c));
            assert_eq!(Currency::ALL[c.index()], c);
        }
        let annul = Price {
            amount: 3.0,
            currency: Currency::Annulment,
        };
        assert_eq!(Rates::DEMO.to_exalted(annul), 27.0);
    }
}
