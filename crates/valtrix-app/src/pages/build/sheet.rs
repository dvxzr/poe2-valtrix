//! Character sheet: the computed stats grouped like the game's character panel.

use egui::{Color32, CornerRadius, FontId, Frame, Margin, Sense, Stroke, Ui, pos2, vec2};
use valtrix_build::Character;
use valtrix_core::config::Language;

use super::strings::Bt;
use super::*;

/// Resistance cap without extra maximum resistance.
const RES_CAP: f64 = 75.0;

/// The character sheet card: grouped stats in balanced columns and every computed
/// stat behind an expander.
pub(super) fn sheet_card(ui: &mut Ui, s: &Bt, lang: Language, ch: &Character, pair: Option<Pair>) {
    let groups = sheet_groups(s, lang, ch);
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        let top = ui.cursor().top();
        caption(ui, s.sheet_title);
        ui.add_space(10.0);
        if groups.is_empty() {
            ui.label(RichText::new(s.no_stats).size(12.0).color(skin().text_faint));
        } else {
            groups_grid(ui, &groups);
        }
        let all = &ch.stats.all;
        if !all.is_empty() {
            ui.add_space(6.0);
            section(
                ui,
                "build-all-stats",
                s.all_stats,
                Some(all.len().to_string()),
                false,
                |ui| all_stats(ui, lang, all),
            );
        }
        pad_to_pair(ui, pair, top);
    });
}

// ---------------------------------------------------------------------------
// Character sheet
// ---------------------------------------------------------------------------

struct Row {
    label: String,
    value: String,
    color: Color32,
    /// Small text after the value (`+31 over cap`, `6% evade`).
    note: Option<String>,
    /// Draws the value in the danger colour.
    bad: bool,
}

struct Group {
    title: &'static str,
    rows: Vec<Row>,
}

fn row(label: &str, value: String, color: Color32) -> Row {
    Row {
        label: label.to_owned(),
        value,
        color,
        note: None,
        bad: false,
    }
}

fn sheet_groups(s: &Bt, lang: Language, ch: &Character) -> Vec<Group> {
    let st = &ch.stats;
    let g = |k: &str| st.get(k);
    let int = |v: f64| group_int(v, lang);
    let mut out = Vec::new();

    let mut pool = Vec::new();
    for (label, v, c, always) in [
        (s.life, st.life, LIFE, true),
        (s.energy_shield, st.energy_shield, ES, false),
        (s.mana, st.mana, MANA, true),
    ] {
        if let Some(v) = v.filter(|v| always || *v > 0.0) {
            pool.push(row(label, int(v), c));
        }
    }
    if let Some(v) = st.spirit.filter(|v| *v > 0.0) {
        let mut r = row(s.spirit, int(v), SPIRIT);
        r.note = g("SpiritUnreserved").map(|u| fmt1(s.free_fmt, int(u)));
        pool.push(r);
    }
    if let Some(v) = st.ward.filter(|v| *v > 0.0) {
        pool.push(row(s.ward, int(v), ES));
    }
    out.push(Group {
        title: s.grp_pool,
        rows: pool,
    });

    let mut def = Vec::new();
    if let Some(v) = g("TotalEHP") {
        def.push(row(s.ehp, int(v), accent_hi()));
    }
    if let Some(v) = st.armour {
        let mut r = row(s.armour, int(v), ARMOUR);
        r.note = g("PhysicalDamageReduction")
            .filter(|p| *p > 0.0)
            .map(|p| fmt1(s.phys_reduction_fmt, num1(p)));
        def.push(r);
    }
    if let Some(v) = st.evasion {
        let mut r = row(s.evasion, int(v), EVASION);
        r.note = g("EvadeChance")
            .or(g("EffectiveEvadeChance"))
            .map(|p| fmt1(s.evade_fmt, num1(p)));
        def.push(r);
    }
    if let Some(v) = st.block.filter(|v| *v > 0.0) {
        def.push(row(s.block, format!("{}%", num1(v)), skin().text));
    }
    if let Some(v) = st.deflect.filter(|v| *v > 0.0) {
        def.push(row(s.deflect, format!("{}%", num1(v)), skin().text));
    }
    if let Some(v) = g("EffectiveMovementSpeedMod") {
        let pct = (v - 1.0) * 100.0;
        let mut r = row(
            s.move_speed,
            format!("{}{}%", if pct >= 0.0 { "+" } else { "" }, num1(pct)),
            skin().text,
        );
        r.bad = pct < 0.0;
        def.push(r);
    } else if let Some(v) = g("movementSpeed") {
        def.push(row(s.move_speed, format!("+{}%", num1(v)), skin().text));
    }
    out.push(Group {
        title: s.grp_defence,
        rows: def,
    });

    let mut hits = Vec::new();
    for (label, key, c) in [
        (s.physical, "PhysicalMaximumHitTaken", PHYSICAL),
        (s.fire, "FireMaximumHitTaken", FIRE),
        (s.cold, "ColdMaximumHitTaken", COLD),
        (s.lightning, "LightningMaximumHitTaken", LIGHTNING),
        (s.chaos, "ChaosMaximumHitTaken", CHAOS),
    ] {
        if let Some(v) = g(key) {
            hits.push(row(label, int(v), c));
        }
    }
    out.push(Group {
        title: s.grp_max_hit,
        rows: hits,
    });

    let mut res = Vec::new();
    for (label, v, key, c, capped) in [
        (s.fire, st.fire_res, "FireResistOverCap", FIRE, true),
        (s.cold, st.cold_res, "ColdResistOverCap", COLD, true),
        (s.lightning, st.lightning_res, "LightningResistOverCap", LIGHTNING, true),
        (s.chaos, st.chaos_res, "ChaosResistOverCap", CHAOS, false),
    ] {
        if let Some(v) = v {
            let mut r = row(label, format!("{}%", num1(v)), c);
            r.bad = if capped { v < RES_CAP } else { v < 0.0 };
            r.note = g(key).filter(|o| *o > 0.0).map(|o| fmt1(s.overcap_fmt, num1(o)));
            res.push(r);
        }
    }
    out.push(Group {
        title: s.grp_res,
        rows: res,
    });

    let mut attr = Vec::new();
    for (label, key, req, c) in [
        (s.strength, "Str", "ReqStr", STR),
        (s.dexterity, "Dex", "ReqDex", DEX),
        (s.intelligence, "Int", "ReqInt", INT),
    ] {
        if let Some(v) = g(key).or(g(&key.to_ascii_lowercase())) {
            let mut r = row(label, int(v), c);
            if let Some(q) = g(req).filter(|q| *q > 0.0) {
                r.note = Some(fmt1(s.req_fmt, int(q)));
                r.bad = q > v;
            }
            attr.push(r);
        }
    }
    out.push(Group {
        title: s.grp_attr,
        rows: attr,
    });

    let mut off = Vec::new();
    let dps = g("CombinedDPS").or(g("TotalDPS")).filter(|v| *v > 0.0);
    if let Some(v) = dps {
        off.push(row(s.dps, compact(v), accent_hi()));
    }
    if let Some(v) = g("TotalDotDPS").or(g("TotalDot")).filter(|v| *v > 0.0) {
        off.push(row(s.dot_dps, compact(v), skin().text));
    }
    if let Some(v) = g("Speed").filter(|v| *v > 0.0) {
        off.push(row(s.speed, fmt1(s.per_sec_fmt, format!("{v:.2}")), skin().text));
    }
    if let Some(v) = g("CritChance").filter(|v| *v > 0.0) {
        off.push(row(s.crit_chance, format!("{}%", num1(v)), skin().text));
    }
    if dps.is_some()
        && let Some(v) = g("CritMultiplier").filter(|v| *v > 0.0)
    {
        off.push(row(s.crit_multi, format!("{}%", num1(v * 100.0)), skin().text));
    }
    if dps.is_some()
        && let Some(v) = g("HitChance").filter(|v| *v > 0.0)
    {
        off.push(row(s.hit_chance, format!("{}%", num1(v)), skin().text));
    }
    out.push(Group {
        title: s.grp_offence,
        rows: off,
    });

    let mut rec = Vec::new();
    for (label, key, c) in [
        (s.life_regen, "LifeRegenRecovery", LIFE),
        (s.mana_regen, "ManaRegenRecovery", MANA),
        (s.es_regen, "EnergyShieldRegenRecovery", ES),
    ] {
        if let Some(v) = g(key).filter(|v| *v > 0.0) {
            rec.push(row(label, fmt1(s.per_sec_fmt, num1(v)), c));
        }
    }
    // Charges only when they differ from the default maximum of 3.
    for (label, key) in [
        (s.power_charges, "PowerChargesMax"),
        (s.frenzy_charges, "FrenzyChargesMax"),
        (s.endurance_charges, "EnduranceChargesMax"),
    ] {
        if let Some(v) = g(key).filter(|v| *v > 0.0 && (*v - 3.0).abs() > 0.5) {
            rec.push(row(label, int(v), skin().text_dim));
        }
    }
    out.push(Group {
        title: s.grp_recovery,
        rows: rec,
    });

    out.retain(|g| !g.rows.is_empty());
    out
}

/// Groups in rows of two or three boxes; the boxes of a row share one height, so the
/// grid reads as even rows (life | defence, max hit | resistances, ...).
fn groups_grid(ui: &mut Ui, groups: &[Group]) {
    let cols = match ui.available_width() {
        w if w > 720.0 => 3,
        w if w > 360.0 => 2,
        _ => 1,
    };
    let gap = 8.0;
    let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    ui.spacing_mut().item_spacing.y = gap;
    for line in groups.chunks(cols) {
        let rows = line.iter().map(|g| g.rows.len()).max().unwrap_or(0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for g in line {
                ui.vertical(|ui| {
                    ui.set_width(w);
                    group_box(ui, g, rows);
                });
            }
        });
    }
}

/// `rows`: the row count of the tallest box in the line; shorter boxes are padded.
fn group_box(ui: &mut Ui, g: &Group, rows: usize) {
    Frame::new()
        .fill(skin().bg1)
        .stroke(Stroke::new(1.0, skin().border_soft))
        .corner_radius(CornerRadius::same(R_MD))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(sb(g.title.to_uppercase(), 10.0).color(skin().text_faint));
            ui.add_space(2.0);
            for r in &g.rows {
                stat_row(ui, r);
            }
            let missing = rows.saturating_sub(g.rows.len());
            if missing > 0 {
                ui.add_space(missing as f32 * (ROW_H + ui.spacing().item_spacing.y));
            }
        });
}

/// Height of one stat row.
const ROW_H: f32 = 21.0;

fn stat_row(ui: &mut Ui, r: &Row) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
    let p = ui.painter();
    let dot = pos2(rect.left() + 3.0, rect.center().y);
    p.circle_filled(dot, 2.6, r.color);
    let value_color = if r.bad {
        DANGER
    } else {
        lerp_color(r.color, skin().text, 0.35)
    };
    let vg = p.layout_no_wrap(r.value.clone(), semibold(13.0), value_color);
    let vx = rect.right() - vg.size().x;
    // A long label (narrow column, Russian) is cut short; the full one is on hover.
    let full = p.layout_no_wrap(r.label.clone(), FontId::proportional(12.0), skin().text_dim);
    let room = vx - 8.0 - (rect.left() + 11.0);
    let label_cut = full.size().x > room;
    let label = if label_cut {
        super::truncated(ui, &r.label, FontId::proportional(12.0), skin().text_dim, room)
    } else {
        full
    };
    let p = ui.painter();
    let label_w = label.size().x;
    p.galley(
        pos2(rect.left() + 11.0, rect.center().y - label.size().y / 2.0),
        label,
        skin().text_dim,
    );
    // The note goes next to the value when it fits, else into the hover text.
    let mut note_hidden = false;
    if let Some(n) = &r.note {
        let ng = p.layout_no_wrap(n.clone(), FontId::proportional(10.5), skin().text_faint);
        if rect.left() + 11.0 + label_w + 8.0 + ng.size().x + 5.0 < vx {
            p.galley(
                pos2(vx - 5.0 - ng.size().x, rect.center().y - ng.size().y / 2.0 + 0.5),
                ng,
                skin().text_faint,
            );
        } else {
            note_hidden = true;
        }
    }
    p.galley(pos2(vx, rect.center().y - vg.size().y / 2.0), vg, value_color);
    let hover = match (&r.note, note_hidden, label_cut) {
        (Some(n), true, true) => Some(format!("{}\n{n}", r.label)),
        (Some(n), true, false) => Some(n.clone()),
        (_, _, true) => Some(r.label.clone()),
        _ => None,
    };
    if let Some(h) = hover {
        resp.on_hover_text(h);
    }
}

fn all_stats(ui: &mut Ui, lang: Language, all: &[(String, f64)]) {
    ui.add_space(6.0);
    let cols = if ui.available_width() > 700.0 { 3 } else { 2 };
    let per = all.len().div_ceil(cols);
    let gap = 18.0;
    let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for chunk in all.chunks(per.max(1)) {
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing.y = 0.0;
                for (k, v) in chunk {
                    let (rect, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
                    let p = ui.painter();
                    let g = super::truncated(ui, &humanize(k), FontId::proportional(11.5), skin().text_dim, w - 80.0);
                    p.galley(
                        pos2(rect.left(), rect.center().y - g.size().y / 2.0),
                        g,
                        skin().text_dim,
                    );
                    let value = if v.fract().abs() < 1e-9 || v.abs() >= 1000.0 {
                        group_int(*v, lang)
                    } else {
                        format!("{v:.2}")
                    };
                    p.text(
                        pos2(rect.right(), rect.center().y),
                        Align2::RIGHT_CENTER,
                        value,
                        FontId::monospace(11.5),
                        skin().text,
                    );
                }
            });
        }
    });
}

/// `PhysicalMaximumHitTaken` → `Physical Maximum Hit Taken`.
fn humanize(k: &str) -> String {
    let mut out = String::with_capacity(k.len() + 8);
    let mut prev: Option<char> = None;
    for c in k.chars() {
        if let Some(p) = prev
            && c.is_ascii_uppercase()
            && (p.is_ascii_lowercase() || p.is_ascii_digit())
        {
            out.push(' ');
        }
        if c == ':' {
            out.push(':');
            out.push(' ');
            prev = Some(' ');
            continue;
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humanized_names() {
        assert_eq!(humanize("PhysicalMaximumHitTaken"), "Physical Maximum Hit Taken");
        assert_eq!(humanize("Spec:LifeInc"), "Spec: Life Inc");
        assert_eq!(humanize("Str"), "Str");
    }
}
