//! Currency text from whispers → trade2 / poe.ninja id.
//!
//! Listings price in trade2 tags (`divine`, `greater-exalted-orb`), bulk offers in full
//! names (`Divine Orb`), Russian bulk offers probably in Russian names. poe.ninja's
//! exchange data uses the same ids as trade2's tags, so the id is what the economy
//! service is asked about; anything not in this table is looked up by its name there.

/// `(trade id, English name, Russian name)` for the common currencies.
const TABLE: &[(&str, &str, &str)] = &[
    ("exalted", "Exalted Orb", "Сфера возвышения"),
    ("divine", "Divine Orb", "Божественная сфера"),
    ("chaos", "Chaos Orb", "Сфера хаоса"),
    ("regal", "Regal Orb", "Сфера царей"),
    ("alch", "Orb of Alchemy", "Сфера алхимии"),
    ("vaal", "Vaal Orb", "Сфера ваал"),
    ("annul", "Orb of Annulment", "Сфера отмены"),
    ("aug", "Orb of Augmentation", "Сфера усиления"),
    ("transmute", "Orb of Transmutation", "Сфера превращения"),
    ("mirror", "Mirror of Kalandra", "Зеркало Каландры"),
    ("chance", "Orb of Chance", ""),
    ("wisdom", "Scroll of Wisdom", ""),
    ("artificers", "Artificer's Orb", ""),
    ("gcp", "Gemcutter's Prism", ""),
    ("bauble", "Glassblower's Bauble", ""),
];

/// Short forms players type by hand.
const ALIASES: &[(&str, &str)] = &[("ex", "exalted"), ("exa", "exalted"), ("div", "divine"), ("c", "chaos")];

/// Trade id for a currency text, when it is one of the common currencies.
pub fn currency_id(text: &str) -> Option<&'static str> {
    let t = text.trim();
    let lower = t.to_lowercase();
    let singular = lower.strip_suffix('s').unwrap_or(&lower);
    if let Some((id, _, _)) = TABLE.iter().find(|(id, _, _)| *id == lower) {
        return Some(id);
    }
    if let Some((_, id)) = ALIASES.iter().find(|(a, _)| *a == lower) {
        return Some(id);
    }
    TABLE
        .iter()
        .find(|(_, en, ru)| {
            let en = en.to_lowercase();
            en == lower || en == singular || (!ru.is_empty() && ru.to_lowercase() == lower)
        })
        .map(|(id, _, _)| *id)
}

/// English display name for a trade id from the table (`divine` → `Divine Orb`).
pub fn english_name(id: &str) -> Option<&'static str> {
    TABLE.iter().find(|(i, _, _)| *i == id).map(|(_, en, _)| *en)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_tags_names_and_aliases() {
        assert_eq!(currency_id("divine"), Some("divine"));
        assert_eq!(currency_id("Divine Orb"), Some("divine"));
        assert_eq!(currency_id("Exalted Orbs"), Some("exalted"));
        assert_eq!(currency_id("ex"), Some("exalted"));
        assert_eq!(currency_id("Сфера хаоса"), Some("chaos"));
        assert_eq!(currency_id("greater-exalted-orb"), None, "left to the economy data");
        assert_eq!(english_name("annul"), Some("Orb of Annulment"));
    }
}
