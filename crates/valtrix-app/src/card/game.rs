//! Game-like overlay: the item as the game's own tooltip, its modifiers switching the
//! search filters, then the plain listings table. Frame and ornaments are drawn here;
//! no game art is used. Never shows an estimate.

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Color32, CornerRadius, DragValue, Label, Layout, Rect, Sense, Stroke, Ui, pos2, vec2};
use valtrix_core::config::DisplayCurrency;
use valtrix_poe_data::trade_data::Lang;
use valtrix_poe_data::{Affix, ItemData, ModKind};
use valtrix_pricecheck::currency::Currency;
use valtrix_pricecheck::filters::StatFilter;
use valtrix_pricecheck::session::Phase;

use super::filters::{more_filters, opt_value, quick_row, stat_color, stat_tip, tier_tag};
use super::format::mod_text;
use super::{CardAction, PriceLine, listings};
use crate::i18n::{Tr, currency_name, data_lang, fmt2};
use crate::pages::settings::strings::{Ss, ss};
use crate::shared::Shared;
use crate::theme::*;
use crate::widgets::*;

const PREFIX: Color32 = Color32::from_rgb(0xe0, 0x7a, 0x72);
const SUFFIX: Color32 = Color32::from_rgb(0x7c, 0xb0, 0xf0);
const AUGMENTED: Color32 = Color32::from_rgb(0x9a, 0xa2, 0xff);
const BLOOD: Color32 = Color32::from_rgb(0xe0, 0x30, 0x30);
/// Width of the tier column left of a modifier.
const TAG_W: f32 = 28.0;
const INPUT_W: f32 = 42.0;

/// The nameplate: name and base centred in the rarity colour between two gold lines.
pub fn nameplate(ui: &mut Ui, title: &str, base: Option<&str>, rarity: Color32) {
    let h = if base.is_some() { 54.0 } else { 36.0 };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::ZERO, lerp_color(Color32::BLACK, rarity, 0.10));
    // Light from the middle, dark ends.
    p.add(fading_band(r, rarity.gamma_multiply(0.14)));
    let edge = Stroke::new(1.0, accent().gamma_multiply(0.85));
    let inner = Stroke::new(1.0, accent().gamma_multiply(0.3));
    for (y, d) in [(r.top(), 3.0), (r.bottom(), -3.0)] {
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], edge);
        p.line_segment([pos2(r.left() + 12.0, y + d), pos2(r.right() - 12.0, y + d)], inner);
    }
    for x in [r.left() + 9.0, r.right() - 9.0] {
        diamond(p, pos2(x, r.center().y), 4.5, accent());
    }
    let max_w = r.width() - 44.0;
    let line = |text: &str| {
        // Long names shrink instead of running into the ornaments.
        let mut size = 20.0;
        loop {
            let g = p.layout_no_wrap(text.to_owned(), semibold(size), rarity);
            if g.size().x <= max_w || size <= 12.0 {
                return g;
            }
            size -= 1.0;
        }
    };
    let lines: Vec<_> = std::iter::once(title).chain(base).map(line).collect();
    let total: f32 = lines.iter().map(|g| g.size().y - 3.0).sum();
    let mut y = r.center().y - total / 2.0 - 1.5;
    for g in lines {
        let size = g.size();
        p.galley(pos2(r.center().x - size.x / 2.0, y), g, rarity);
        y += size.y - 3.0;
    }
}

/// `color` in the middle of `r`, transparent at its left and right ends.
fn fading_band(r: Rect, color: Color32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    for (x, c) in [
        (r.left(), Color32::TRANSPARENT),
        (r.center().x, color),
        (r.right(), Color32::TRANSPARENT),
    ] {
        mesh.colored_vertex(pos2(x, r.top()), c);
        mesh.colored_vertex(pos2(x, r.bottom()), c);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    mesh
}

fn diamond(p: &egui::Painter, c: egui::Pos2, r: f32, color: Color32) {
    p.add(egui::Shape::convex_polygon(
        vec![c + vec2(0.0, -r), c + vec2(r, 0.0), c + vec2(0.0, r), c + vec2(-r, 0.0)],
        color.gamma_multiply(0.35),
        Stroke::new(1.0, color),
    ));
}

/// Gold line fading out at both ends.
fn separator(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    let line = Rect::from_center_size(r.center(), vec2(r.width() * 0.72, 1.2));
    ui.painter().add(fading_band(line, accent()));
}

fn span(job: &mut LayoutJob, text: &str, size: f32, color: Color32) {
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: regular(size),
            color,
            ..Default::default()
        },
    );
}

/// Centred, wrapped line.
fn centered(ui: &mut Ui, mut job: LayoutJob) {
    job.halign = Align::Center;
    job.wrap.max_width = ui.available_width();
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    ui.painter().galley(pos2(r.center().x, r.top()), g, skin().text);
}

fn line(ui: &mut Ui, text: &str, color: Color32) {
    let mut job = LayoutJob::default();
    span(&mut job, text, 14.0, color);
    centered(ui, job);
}

/// The game's name of a property in the interface language.
fn prop_label<'a>(s: &'a Ss, name: &'a str) -> &'a str {
    match name {
        "Physical Damage" => s.p_phys,
        "Elemental Damage" => s.p_elem,
        "Fire Damage" => s.p_fire,
        "Cold Damage" => s.p_cold,
        "Lightning Damage" => s.p_light,
        "Chaos Damage" => s.p_chaos,
        "Critical Hit Chance" => s.p_crit,
        "Attacks per Second" => s.p_aps,
        "Armour" => s.p_armour,
        "Evasion Rating" | "Evasion" => s.p_evasion,
        "Energy Shield" => s.p_es,
        "Block chance" | "Block Chance" => s.p_block,
        "Quality" => s.p_quality,
        "Spirit" => s.p_spirit,
        other => other,
    }
}

fn prop_color(name: &str, augmented: bool) -> Color32 {
    match name {
        "Fire Damage" => Color32::from_rgb(0xe8, 0x5a, 0x3c),
        "Cold Damage" => Color32::from_rgb(0x5c, 0x94, 0xe0),
        "Lightning Damage" => Color32::from_rgb(0xf0, 0xd0, 0x3c),
        "Chaos Damage" => Color32::from_rgb(0xd0, 0x40, 0xa0),
        _ if augmented => AUGMENTED,
        _ => skin().text,
    }
}

/// Property value without the game's notes: `82-142 (augmented)` → `82-142`.
fn bare_value(v: &str) -> &str {
    v.split(" (").next().unwrap_or(v).trim()
}

fn properties(ui: &mut Ui, sh: &Shared, s: &Ss, item: &ItemData) {
    if let Some(class) = &item.item_class {
        line(ui, &super::class_label(sh, class), skin().text_dim);
    }
    for p in &item.properties {
        let mut job = LayoutJob::default();
        let label = prop_label(s, &p.name);
        match p.value.as_deref() {
            Some(v) => {
                span(&mut job, &format!("{label}: "), 14.0, skin().text_dim);
                let augmented = p.augmented || v.contains("augmented");
                span(&mut job, bare_value(v), 14.0, prop_color(&p.name, augmented));
            }
            None => span(&mut job, label, 14.0, skin().text_dim),
        }
        centered(ui, job);
    }
}

/// "Item Level: 58" as a switch of the item-level filter, then the requirements.
fn level_and_requirements(ui: &mut Ui, sh: &mut Shared, t: &Tr, s: &Ss, item: &ItemData) {
    if let Some(level) = item.item_level {
        let mut job = LayoutJob::default();
        span(&mut job, &format!("{}: ", s.p_ilvl), 14.0, skin().text_dim);
        span(&mut job, &level.to_string(), 14.0, skin().text);
        match sh.session.filters.as_mut().filter(|f| f.item_level_min.is_some()) {
            Some(f) => {
                let on = f.use_item_level;
                let w = ui.available_width();
                let g = ui.fonts_mut(|f| f.layout_job(job));
                let (row, _) = ui.allocate_exact_size(vec2(w, g.size().y + 4.0), Sense::hover());
                let chip = Rect::from_center_size(row.center(), g.size() + vec2(20.0, 4.0));
                let resp = ui
                    .interact(chip, ui.scope_id().with("game-ilvl"), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(s.click_filter);
                filter_back(ui, chip, on, resp.hovered());
                ui.painter().galley(chip.min + vec2(10.0, 2.0), g, skin().text);
                if resp.clicked() {
                    f.use_item_level = !on;
                }
                if on && let Some(min) = f.item_level_min.as_mut() {
                    let input =
                        Rect::from_min_size(pos2(row.right() - INPUT_W, row.center().y - 10.0), vec2(INPUT_W, 20.0));
                    ui.put(input, DragValue::new(min).range(1..=100).speed(0.2))
                        .on_hover_text(t.min);
                }
            }
            None => centered(ui, job),
        }
    }
    let r = &item.requirements;
    let mut req = Vec::new();
    if let Some(l) = r.level {
        req.push(format!("{} {l}", t.item_level_short));
    }
    for (v, name) in [(r.str, t.attr_str), (r.dex, t.attr_dex), (r.int, t.attr_int)] {
        if let Some(v) = v {
            req.push(format!("{v} {name}"));
        }
    }
    if !req.is_empty() {
        let text = format!("{} {}", t.item_requires, req.join(", "));
        line(ui, &text, skin().text_dim);
    }
    if let Some(n) = item.sockets.filter(|n| *n > 0) {
        line(ui, &format!("{} {n}", t.item_sockets), skin().text_dim);
    }
}

/// Background of a line that can be a filter: lit while it is one.
fn filter_back(ui: &Ui, r: Rect, on: bool, hovered: bool) {
    let a = match (on, hovered) {
        (true, true) => 0.26,
        (true, false) => 0.18,
        (false, true) => 0.10,
        (false, false) => return,
    };
    ui.painter()
        .rect_filled(r, CornerRadius::same(2), accent().gamma_multiply(a));
}

/// One modifier: tier on the left, the text in the middle (a click switches the filter),
/// the bounds on the right while it is one.
fn modifier(ui: &mut Ui, t: &Tr, s: &Ss, f: &mut StatFilter, i: usize, lang: Lang) {
    let shown = mod_text(&f.template, &f.text, lang);
    let color = match f.kind {
        ModKind::Explicit | ModKind::Unique | ModKind::Implicit if !f.fractured && !f.desecrated => AUGMENTED,
        _ => stat_color(f),
    };
    let color = if f.enabled { color } else { color.gamma_multiply(0.62) };
    let w = ui.available_width();
    // The text keeps its place and width when the bounds appear.
    let side = 2.0 * INPUT_W + 6.0;
    let mut job = LayoutJob::default();
    span(&mut job, &shown, 14.0, color);
    job.halign = Align::Center;
    job.wrap.max_width = w - TAG_W - side - 8.0;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let h = (g.size().y + 3.0).max(22.0);
    let (row, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let click = Rect::from_min_max(row.min, pos2(row.right() - side, row.bottom()));
    let resp = ui
        .interact(click, ui.scope_id().with(("game-mod", i)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    filter_back(ui, click, f.enabled, resp.hovered());
    if f.tier.is_some() || matches!(f.kind, ModKind::Rune | ModKind::Enchant) {
        let tag_color = match f.affix {
            Some(Affix::Prefix) => PREFIX,
            Some(Affix::Suffix) => SUFFIX,
            _ => skin().text_faint,
        };
        let at = pos2(row.left() + 4.0, row.center().y);
        ui.painter()
            .text(at, Align2::LEFT_CENTER, tier_tag(f), regular(14.0), tag_color);
    }
    let cx = (row.left() + TAG_W + click.right() - 4.0) / 2.0;
    let top = row.center().y - g.size().y / 2.0;
    ui.painter().galley(pos2(cx, top), g, color);
    let mut tip = stat_tip(t, f, &shown);
    if !tip.is_empty() {
        tip.push('\n');
    }
    tip.push_str(s.click_filter);
    if resp.on_hover_text(tip).clicked() {
        f.enabled = !f.enabled;
    }
    if f.enabled && f.item_value.is_some() {
        let area = Rect::from_min_max(
            pos2(row.right() - side + 4.0, row.center().y - 10.0),
            pos2(row.right(), row.center().y + 10.0),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("game-bounds", i))
                .max_rect(area)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 2.0;
        opt_value(&mut child, &mut f.min, f.item_value, t.min, INPUT_W);
        opt_value(&mut child, &mut f.max, f.item_value, t.max, INPUT_W);
    }
}

/// Rune, enchant and implicit lines stand apart from the item's own modifiers.
fn block(kind: ModKind) -> u8 {
    match kind {
        ModKind::Rune | ModKind::Enchant => 0,
        ModKind::Implicit => 1,
        _ => 2,
    }
}

fn modifiers(ui: &mut Ui, sh: &mut Shared, t: &Tr, s: &Ss, item: &ItemData) {
    let lang = data_lang(sh.config.general.language);
    if let Some(f) = sh.session.filters.as_mut().filter(|f| !f.stats.is_empty()) {
        for b in 0..3u8 {
            let rows: Vec<usize> = (0..f.stats.len()).filter(|i| block(f.stats[*i].kind) == b).collect();
            if rows.is_empty() {
                continue;
            }
            separator(ui);
            for i in rows {
                modifier(ui, t, s, &mut f.stats[i], i, lang);
            }
        }
        return;
    }
    // Nothing to search by (currency, gems): the texts only.
    let lines: Vec<&str> = item
        .mods
        .iter()
        .flat_map(|m| &m.lines)
        .map(|l| l.text.as_str())
        .chain(item.description.iter().map(String::as_str))
        .take(8)
        .collect();
    if !lines.is_empty() {
        separator(ui);
    }
    for l in lines {
        line(ui, l, AUGMENTED);
    }
}

fn flags(ui: &mut Ui, t: &Tr, item: &ItemData) {
    let f = &item.flags;
    let marks = [
        (f.corrupted, t.chip_corrupted, BLOOD),
        (f.mirrored, t.chip_mirrored, MOD_ENCHANT),
        (f.unidentified, t.chip_unidentified, BLOOD),
    ];
    if marks.iter().any(|m| m.0) {
        separator(ui);
    }
    for (_, text, color) in marks.into_iter().filter(|m| m.0) {
        line(ui, text, color);
    }
    if let Some(note) = &item.note {
        separator(ui);
        line(ui, note, RARITY_CURRENCY);
    }
}

/// DPS of a weapon in one bar under the tooltip.
fn dps_bar(ui: &mut Ui, t: &Tr, item: &ItemData) {
    let Some(w) = item.weapon_stats().filter(|w| w.total_dps() > 0.0) else {
        return;
    };
    let cells: Vec<(&str, f64, Color32)> = [
        (t.item_dps, w.total_dps(), AUGMENTED),
        (t.item_phys, w.physical_dps, skin().text),
        (t.item_elem, w.elemental_dps, skin().text),
        (t.item_chaos, w.chaos_dps, skin().text),
    ]
    .into_iter()
    .filter(|c| c.1 > 0.0)
    .collect();
    ui.add_space(6.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::same(2), skin().bg3);
    let cell_w = r.width() / cells.len() as f32;
    for (i, (label, v, color)) in cells.into_iter().enumerate() {
        let mut job = LayoutJob::default();
        span(&mut job, &format!("{label} "), 13.0, skin().text_dim);
        span(&mut job, &format!("{v:.1}"), 14.0, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(cell_w - 4.0);
        let g = ui.fonts_mut(|f| f.layout_job(job));
        let c = pos2(r.left() + cell_w * (i as f32 + 0.5), r.center().y);
        ui.painter().galley(c - g.size() / 2.0, g, color);
    }
}

/// Card body (the nameplate is the window's title bar).
pub fn show(ui: &mut Ui, sh: &mut Shared, t: &Tr, item: &ItemData) -> Vec<CardAction> {
    let s = ss(sh.config.general.language);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().button_padding = vec2(4.0, 1.0);
        properties(ui, sh, s, item);
        if item.item_level.is_some() || !item.requirements.is_empty() {
            separator(ui);
            level_and_requirements(ui, sh, t, s, item);
        }
        modifiers(ui, sh, t, s, item);
        flags(ui, t, item);
        dps_bar(ui, t, item);
    });
    ui.add_space(8.0);

    if sh.session.phase == Phase::Unsupported {
        super::price_line(ui, sh, t, PriceLine::Count);
        ui.add_space(4.0);
        if super::exchange::actions(ui, sh, t) {
            return Vec::new();
        }
        super::action_row(ui, sh, t);
        return Vec::new();
    }
    super::action_row(ui, sh, t);
    ui.add_space(4.0);
    quick_row(ui, sh, t, item, false);
    ui.add_space(2.0);
    more_filters(ui, sh, t, s.more_filters);
    // Once the listings are in, their number stands next to the currency.
    if sh.session.phase != Phase::Ready {
        super::price_line(ui, sh, t, PriceLine::Count);
    }
    let Some(result) = sh.session.listings_view().cloned() else {
        return Vec::new();
    };
    let partial = super::is_partial(sh);
    ui.horizontal(|ui| {
        currency_picker(ui, sh, t, s);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let found = if partial {
                result.listings.len().to_string()
            } else {
                fmt2(t.sample_fmt, result.listings.len(), result.total_found)
            };
            ui.add(Label::new(egui::RichText::new(found).size(13.0).color(skin().text_dim)).truncate());
        });
    });
    ui.add_space(2.0);
    if listings::show(ui, sh, t, &result, listings::Table::Plain) {
        sh.session.load_more();
    }
    if !partial {
        super::footer(ui, sh, t, &result);
    }
    Vec::new()
}

/// The currency other prices are compared in. Only a view: it changes no search.
fn currency_picker(ui: &mut Ui, sh: &mut Shared, t: &Tr, s: &Ss) {
    let configured = sh.config.price_check.display_currency;
    let before = sh.overlay.currency.or(super::forced_currency(configured));
    let mut value = before;
    let mut options: Vec<(Option<Currency>, String)> = Vec::new();
    if configured == DisplayCurrency::Auto {
        options.push((None, s.cur_as_listed.to_owned()));
    }
    let main = Currency::MAIN.into_iter();
    options.extend(main.map(|c| (Some(c), currency_name(t, c).to_owned())));
    dropdown(ui, "game-currency", 150.0, &mut value, &options);
    if value != before {
        sh.overlay.currency = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_values_lose_the_games_notes() {
        assert_eq!(bare_value("288-534 (augmented)"), "288-534");
        assert_eq!(bare_value("+20% (augmented)"), "+20%");
        assert_eq!(bare_value("1.20"), "1.20");
    }
}
