//! The game's own texts (item, gem, currency and passive names, modifier lines) in the
//! game language of the interface (see [`crate::i18n::data_lang`]).
//!
//! Data and matching live in [`valtrix_poe_data::l10n`]; English stays the key in every
//! model, so these helpers are for display only and return the English text when no
//! translation is known. The language is app-wide state, set once per frame from the
//! config ([`set_lang`]), so deeply nested drawing code needs no extra parameter.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

use valtrix_core::config::Language;
use valtrix_poe_data::trade_data::Lang;
use valtrix_poe_data::{ItemData, Rarity, l10n};

static LANG: AtomicU8 = AtomicU8::new(0);

const LANGS: [Lang; 6] = [Lang::En, Lang::Ru, Lang::De, Lang::Fr, Lang::Es, Lang::Pt];

/// Sets the game language from the interface language.
pub fn set_lang(lang: Language) {
    let data = crate::i18n::data_lang(lang);
    let i = LANGS.iter().position(|l| *l == data).unwrap_or(0);
    LANG.store(i as u8, Ordering::Relaxed);
}

/// Current game language.
pub fn lang() -> Lang {
    LANGS[(LANG.load(Ordering::Relaxed) as usize).min(LANGS.len() - 1)]
}

/// Item, unique, gem or currency name.
pub fn name(en: &str) -> &str {
    l10n::name(en, lang())
}

/// Skill gem name. Builds may carry a support's name without the rank 1.0 added
/// (`Fire Penetration` for `Fire Penetration II`): then the ranked name is translated
/// and shown without its rank.
pub fn gem(en: &str) -> &str {
    let lang = lang();
    if lang == Lang::En || l10n::has_name(en, lang) {
        return name(en);
    }
    [" I", " II", " III"]
        .iter()
        .find_map(|rank| l10n::translated_name(&format!("{}{rank}", en.trim()), lang)?.strip_suffix(rank))
        .unwrap_or(en)
}

/// What a gem does.
pub fn gem_description(en: &str) -> &str {
    l10n::gem_description(en, lang())
}

/// Tags of a gem in one line.
pub fn gem_tags(tags: &[String]) -> String {
    let tags: Vec<&str> = tags.iter().map(|t| l10n::gem_tag(t, lang())).collect();
    tags.join(", ")
}

/// Name of a passive tree node.
pub fn passive(en: &str) -> &str {
    l10n::passive_name(en, lang())
}

/// Modifier / stat text (one or more lines); untranslated lines stay English.
pub fn stat(en: &str) -> Cow<'_, str> {
    l10n::stat_text(en, lang())
}

/// [`stat`] for an owned text (no copy when nothing is translated).
pub fn stat_string(en: String) -> String {
    match l10n::stat_text(&en, lang()) {
        Cow::Owned(s) => s,
        Cow::Borrowed(_) => en,
    }
}

/// An item as a trade whisper names it (`Exalted Orb`, `Astramentis Onyx Amulet`):
/// the whole name, or a unique name followed by its base. Rare names (random words)
/// stay as the game wrote them.
pub fn item_line(en: &str) -> Cow<'_, str> {
    let lang = lang();
    if lang == Lang::En || l10n::has_name(en, lang) {
        return Cow::Borrowed(name(en));
    }
    for (i, _) in en.match_indices(' ') {
        let (head, base) = (&en[..i], &en[i + 1..]);
        if l10n::has_name(base, lang) && l10n::is_name(head) {
            return Cow::Owned(format!("{} {}", name(head), name(base)));
        }
    }
    Cow::Borrowed(en)
}

/// Title and base line of a parsed item: unique, currency and gem names and base types translated,
/// rare / magic names as the game wrote them.
pub fn item_title(item: &ItemData) -> (&str, Option<&str>) {
    let base = item.base_type.as_deref();
    let title = match (&item.rarity, item.name.as_deref()) {
        (Some(Rarity::Unique | Rarity::Currency | Rarity::Gem), Some(n)) => name(n),
        (_, Some(n)) => n,
        (_, None) => base.map_or("?", name),
    };
    let base = base.filter(|b| Some(*b) != item.name.as_deref()).map(name);
    (title, base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_interface_language() {
        set_lang(Language::De);
        assert_eq!(lang(), Lang::De);
        assert_eq!(name("Exalted Orb"), "Erhabene Sphäre");
        assert_eq!(item_line("Headhunter Heavy Belt"), "Kopfjäger Robuster Gürtel");
        assert_eq!(item_line("Ab Aeterno Grand Cuisses"), "Ab Aeterno Große Beinschienen");
        assert_eq!(item_line("Doom Grip Vile Robe"), "Doom Grip Vile Robe");
        assert_eq!(gem("Fire Penetration"), "Durchdringendes Feuer");
        assert_eq!(gem("Fireball"), "Feuerball");
        set_lang(Language::Pl);
        assert_eq!(lang(), Lang::En);
        assert_eq!(name("Exalted Orb"), "Exalted Orb");
        set_lang(Language::En);
    }
}
