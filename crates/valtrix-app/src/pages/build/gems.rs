//! Skills: one card per skill group. The active gem with its picture, level, quality,
//! tags and description (bundled Path of Building gem data); the damage Path of
//! Building computed (total, and for the main skill its hit / damage-over-time parts
//! as a stacked bar); the damage types it deals (`valtrix_build::damage`: gem tags,
//! ailments, the build's conversions — no per-element numbers exist); the weapon sets it
//! is enabled in (I / II tabs like the paper doll's; dimmed when off in the doll's set);
//! supports as small gems with names; in-game style tooltips.

use egui::{Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use valtrix_build::damage::{Element, ElementTag, Source, skill_elements};
use valtrix_build::data::{GemInfo, gems};
use valtrix_build::{Character, Gem, SkillGroup, WeaponSets};

use super::strings::Bt;
use super::*;
use crate::icons::{Icons, gem_keys};

/// `doll_set`: the weapon set shown on the paper doll; skills not enabled in it are dimmed.
#[allow(clippy::too_many_arguments)]
pub(super) fn skills_section(ui: &mut Ui, t: &Tr, s: &Bt, lang: Language, icons: &Icons, ch: &Character, doll_set: u8) {
    section_title(ui, s.skills_title, Some(ch.skills.len().to_string()));
    ui.add_space(8.0);
    if ch.skills.is_empty() {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(s.no_skills).size(12.5).color(skin().text_dim));
        });
        return;
    }
    let top = ch.top_dps().map(|(i, _)| i);
    // Weapon set badges once the build uses its second set (a swap weapon or a skill
    // limited to one set); skills off in the doll's set are dimmed.
    let has_swap = ch.equipment.iter().any(|i| i.slot == "Weapon2" || i.slot == "Offhand2");
    let show_sets = has_swap || ch.skills.iter().any(|g| !g.weapon_sets.all_of(2));
    let set_of = |g: &SkillGroup| {
        show_sets.then(|| SetsShown {
            sets: g.weapon_sets,
            off: (!g.weapon_sets.contains(doll_set)).then_some(doll_set),
        })
    };
    let gap = 12.0;
    let cols = if ui.available_width() > 760.0 { 2 } else { 1 };
    let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); cols];
    let mut heights = vec![0usize; cols];
    for (i, g) in ch.skills.iter().enumerate() {
        let c = (0..cols).min_by_key(|&c| heights[c]).unwrap_or(0);
        heights[c] += 6 + g.gems.len() + if g.calc.is_some() { 4 } else { 0 };
        columns[c].push(i);
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for col in columns {
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing.y = gap;
                for i in col {
                    let g = &ch.skills[i];
                    let elements = skill_elements(ch, g);
                    ui.push_id(i, |ui| {
                        skill_card(ui, t, s, lang, icons, g, top == Some(i), set_of(g), &elements);
                    });
                }
            });
        }
    });
}

/// The game's gem colours: Strength red, Dexterity green, Intelligence blue.
fn attr_color(info: Option<&GemInfo>) -> Color32 {
    match info.map(|g| g.attribute.as_str()) {
        Some("s") => STR,
        Some("d") => DEX,
        Some("i") => INT,
        _ => RARITY_GEM,
    }
}

fn tag_color(tag: &str) -> Color32 {
    match tag {
        "Fire" => FIRE,
        "Cold" => COLD,
        "Lightning" => LIGHTNING,
        "Chaos" => CHAOS,
        "Physical" => PHYSICAL,
        "Minion" | "Companion" => EVASION,
        "Persistent" | "Herald" | "Aura" | "Buff" => SPIRIT,
        _ => skin().text_dim,
    }
}

/// A skill's weapon sets as shown on its card.
#[derive(Clone, Copy)]
struct SetsShown {
    sets: WeaponSets,
    /// The doll's weapon set, when the skill is not enabled in it.
    off: Option<u8>,
}

/// `set`: the weapon sets, when worth showing; `elements`: its damage types.
#[allow(clippy::too_many_arguments)]
fn skill_card(
    ui: &mut Ui,
    t: &Tr,
    s: &Bt,
    lang: Language,
    icons: &Icons,
    g: &SkillGroup,
    top: bool,
    set: Option<SetsShown>,
    elements: &[ElementTag],
) {
    if g.main().is_none() {
        return;
    }
    // Not enabled in the weapon set the doll shows: quietly dimmed.
    let off = set.and_then(|v| v.off);
    let dim = anim(ui.ctx(), ui.scope_id().with("set-dim"), off.is_some(), 0.2);
    ui.scope(|ui| {
        if dim > 0.0 {
            ui.multiply_opacity(1.0 - 0.45 * dim);
        }
        skill_card_body(ui, t, s, lang, icons, g, top, set, elements);
    });
}

#[allow(clippy::too_many_arguments)]
fn skill_card_body(
    ui: &mut Ui,
    t: &Tr,
    s: &Bt,
    lang: Language,
    icons: &Icons,
    g: &SkillGroup,
    top: bool,
    set: Option<SetsShown>,
    elements: &[ElementTag],
) {
    let Some(main) = g.main() else {
        return;
    };
    let db = gems();
    let info = db.find(&main.gem_id, &main.skill_id, &main.name);
    let frame_color = if g.main_skill || top {
        accent().gamma_multiply(0.5)
    } else {
        skin().border_soft
    };
    Frame::new()
        .fill(skin().bg2)
        .stroke(Stroke::new(1.0, frame_color))
        .corner_radius(CornerRadius::same(R_LG))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Head: gem, name, level / quality, meta; total DPS on the right.
            let total = g.calc.as_ref().and_then(|c| c.combined).or(g.best_dps().map(|d| d.dps));
            let head = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                gem_picture(ui, r, icons, main, info, g.main_skill || top);
                let dps_w = if total.is_some() { 96.0 } else { 0.0 };
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - dps_w).max(80.0));
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.label(sb(&main.name, 15.5).color(skin().text));
                        if let Some(l) = main.level {
                            chip(ui, &fmt1(t.build_gem_level_fmt, l), skin().text_dim, skin().bg3);
                        }
                        if let Some(q) = main.quality {
                            chip(ui, &format!("{q}%"), skin().text_dim, skin().bg3);
                        }
                        if g.main_skill {
                            chip(ui, s.main_skill, accent_hi(), accent().gamma_multiply(0.18));
                        }
                        if let Some(v) = set {
                            sets_badge(ui, s, v.sets, v.off);
                        }
                    });
                    let mut meta = Vec::new();
                    if let Some(i) = info {
                        if !i.kind.is_empty() {
                            meta.push(i.kind.clone());
                        }
                        if let Some(req) = main.level.and_then(|l| db.level_req(i, l)).filter(|r| *r > 0) {
                            meta.push(fmt1(s.req_level_fmt, req));
                        }
                        if i.spirit > 0 {
                            meta.push(fmt1(s.spirit_cost_fmt, i.spirit));
                        }
                    }
                    if !g.slot.is_empty() {
                        meta.push(fmt1(s.from_slot_fmt, pob_slot_label(s, &g.slot)));
                    }
                    if !meta.is_empty() {
                        ui.label(RichText::new(meta.join("  ·  ")).size(11.5).color(skin().text_faint));
                    }
                });
                if let Some(v) = total {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        ui.with_layout(Layout::top_down(Align::Max), |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(RichText::new("DPS").size(10.0).color(skin().text_faint));
                            ui.label(sb(compact(v), 20.0).color(if g.main_skill || top {
                                accent_hi()
                            } else {
                                skin().text
                            }))
                            .on_hover_text(format!("{} DPS", group_int(v, lang)));
                        });
                    });
                }
            });
            gem_tooltip(ui, s, icons, main, info, &head.response);
            // Gem tags without the damage types (those have their own row).
            let tags: Vec<String> = info
                .map(|i| {
                    i.tags
                        .iter()
                        .filter(|t| !Element::ALL.iter().any(|e| e.name() == t.as_str()))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            if !tags.is_empty() {
                ui.add_space(6.0);
                tags_row(ui, &tags);
            }
            if !elements.is_empty() {
                ui.add_space(8.0);
                elements_row(ui, s, elements);
            }
            damage(ui, s, lang, g);
            if let Some(d) = info.map(|i| i.description.as_str()).filter(|d| !d.is_empty()) {
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new(d).size(12.0).color(skin().text_dim)).wrap());
            }
            let supports: Vec<&Gem> = g.supports().collect();
            if !supports.is_empty() {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(sb(s.supports.to_uppercase(), 10.0).color(skin().text_faint));
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                    ui.painter().line_segment(
                        [pos2(r.left() + 4.0, r.center().y), pos2(r.right(), r.center().y)],
                        Stroke::new(1.0, skin().border_soft),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    // No `push_id` here: a child scope would break the wrapping.
                    for (i, sup) in supports.into_iter().enumerate() {
                        support_chip(ui, t, s, icons, sup, i);
                    }
                });
            }
        });
}

// ---------------------------------------------------------------------------
// Damage
// ---------------------------------------------------------------------------

pub(super) struct Part {
    pub(super) label: &'static str,
    pub(super) value: f64,
    pub(super) color: Color32,
}

/// The skill's damage parts from Path of Building / poe.ninja, facts (average hit,
/// speed, crit) and a note on where they come from. Path of Building's export has no
/// per-element numbers: only the main skill's hit DPS and its damage over time (own
/// DoT, ignite, bleed, poison), and a total per skill (Full DPS). Nothing is estimated.
pub(super) fn damage_parts(s: &Bt, g: &SkillGroup) -> Option<(Vec<Part>, Vec<String>, &'static str)> {
    let mut parts = Vec::new();
    let mut facts = Vec::new();
    let note;
    if let Some(c) = &g.calc {
        for (label, v, color) in [
            (s.dmg_hit, c.hit, accent_hi()),
            (s.dmg_dot, c.dot, accent2()),
            (s.dmg_ignite, c.ignite, FIRE),
            (s.dmg_bleed, c.bleed, PHYSICAL),
            (s.dmg_poison, c.poison, CHAOS),
        ] {
            if let Some(value) = v.filter(|v| *v > 0.0) {
                parts.push(Part { label, value, color });
            }
        }
        // PoB's combined number can include parts it does not list separately.
        if let Some(total) = c.combined {
            let sum: f64 = parts.iter().map(|p| p.value).sum();
            if sum > 0.0 && total - sum > total * 0.01 {
                parts.push(Part {
                    label: s.dmg_other,
                    value: total - sum,
                    color: skin().text_faint,
                });
            }
        }
        if let Some(v) = c.average_hit {
            facts.push(fmt1(s.avg_hit_fmt, compact(v)));
        }
        if let Some(v) = c.speed {
            facts.push(fmt1(s.uses_fmt, format!("{v:.2}")));
        }
        if let Some(v) = c.crit_chance {
            facts.push(fmt1(s.crit_fmt, num1(v)));
        }
        note = s.dmg_note_main;
    } else {
        // poe.ninja: hit and damage over time; Path of Building's Full DPS: a total.
        let d = g.best_dps()?;
        match d.dot_dps {
            Some(dot) => {
                parts.push(Part {
                    label: s.dmg_hit,
                    value: d.dps,
                    color: accent_hi(),
                });
                parts.push(Part {
                    label: s.dmg_dot,
                    value: dot,
                    color: accent2(),
                });
                note = s.dmg_note_ninja;
            }
            None => note = s.dmg_note_full,
        }
    }
    Some((parts, facts, note))
}

/// The skill's total damage per second (Path of Building's combined number for the
/// main skill, else its Full DPS / poe.ninja number).
pub(super) fn total_dps(g: &SkillGroup) -> Option<f64> {
    g.calc.as_ref().and_then(|c| c.combined).or(g.best_dps().map(|d| d.dps))
}

fn damage(ui: &mut Ui, s: &Bt, lang: Language, g: &SkillGroup) {
    let Some((parts, facts, note)) = damage_parts(s, g) else {
        return;
    };
    ui.add_space(10.0);
    if !parts.is_empty() {
        damage_bar(ui, &parts, lang);
        ui.add_space(5.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(12.0, 2.0);
            for p in &parts {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(2), p.color);
                    ui.label(RichText::new(p.label).size(11.5).color(skin().text_dim));
                    ui.label(sb(compact(p.value), 12.0).color(lerp_color(p.color, skin().text, 0.25)));
                });
            }
        });
    }
    if !facts.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(facts.join("  ·  ")).size(11.5).color(skin().text_dim));
    }
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(note).size(10.5).color(skin().text_faint)).wrap());
}

/// Stacked bar of the damage parts; each part's share and number on hover.
pub(super) fn damage_bar(ui: &mut Ui, parts: &[Part], lang: Language) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let total: f64 = parts.iter().map(|p| p.value).sum();
    if total <= 0.0 {
        return;
    }
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(4), skin().bg0);
    let mut x = rect.left();
    let n = parts.len();
    for (i, part) in parts.iter().enumerate() {
        let w = (part.value / total) as f32 * rect.width();
        if w <= 0.0 {
            continue;
        }
        let seg = Rect::from_min_max(pos2(x, rect.top()), pos2((x + w).min(rect.right()), rect.bottom()));
        let corners = CornerRadius {
            nw: if i == 0 { 4 } else { 0 },
            sw: if i == 0 { 4 } else { 0 },
            ne: if i + 1 == n { 4 } else { 0 },
            se: if i + 1 == n { 4 } else { 0 },
        };
        p.rect_filled(seg, corners, part.color.gamma_multiply(0.85));
        x += w;
    }
    if !flat() {
        glow(p, rect, 4, parts[0].color, 0.25);
    }
    resp.on_hover_ui(|ui| {
        for part in parts {
            ui.label(
                RichText::new(format!(
                    "{}: {} ({}%)",
                    part.label,
                    group_int(part.value, lang),
                    num1(part.value / total * 100.0)
                ))
                .size(12.0)
                .color(lerp_color(part.color, skin().text, 0.3)),
            );
        }
    });
}

fn tags_row(ui: &mut Ui, tags: &[String]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for tag in tags {
            let c = tag_color(tag);
            pill(
                ui,
                &tag.to_uppercase(),
                semibold(9.5),
                lerp_color(c, skin().text, 0.15),
                c.gamma_multiply(0.08),
                c.gamma_multiply(0.25),
                vec2(6.0, 2.5),
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Weapon sets and damage types
// ---------------------------------------------------------------------------

/// `I`, `II`, `I+II` (the sets among the two every build has; a third set when only it).
pub(super) fn sets_text(sets: WeaponSets) -> String {
    let roman = |n: &u8| {
        ["I", "II", "III"]
            .get(usize::from(*n).saturating_sub(1))
            .copied()
            .unwrap_or("?")
    };
    sets.sets(2).iter().map(roman).collect::<Vec<_>>().join("+")
}

/// Mini weapon-set tabs (like the paper doll's I / II): the sets the skill is enabled in
/// are lit. `off`: the doll's set, when the skill is not enabled in it (said on hover).
pub(super) fn sets_badge(ui: &mut Ui, s: &Bt, sets: WeaponSets, off: Option<u8>) -> egui::Response {
    sets_badge_tinted(ui, s, sets, off, accent())
}

pub(super) fn sets_badge_tinted(
    ui: &mut Ui,
    s: &Bt,
    sets: WeaponSets,
    off: Option<u8>,
    tint: Color32,
) -> egui::Response {
    let on = sets.sets(2);
    let count = on.iter().copied().max().unwrap_or(2).max(2);
    let tab = |n: u8| if n == 1 { 16.0 } else { 20.0 };
    let w: f32 = (1..=count).map(tab).sum::<f32>() + 2.0 * f32::from(count - 1);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let mut x = rect.left();
        for n in 1..=count {
            let r = Rect::from_min_size(pos2(x, rect.top()), vec2(tab(n), rect.height()));
            let lit = on.contains(&n);
            let (fill, stroke, fg) = if lit {
                (
                    tint.gamma_multiply(0.22),
                    tint.gamma_multiply(0.6),
                    lerp_color(tint, skin().text, 0.45),
                )
            } else {
                (
                    Color32::TRANSPARENT,
                    skin().border_soft,
                    skin().text_faint.gamma_multiply(0.7),
                )
            };
            p.rect(
                r,
                CornerRadius::same(R_SM),
                fill,
                Stroke::new(1.0, stroke),
                StrokeKind::Inside,
            );
            let label = ["I", "II", "III"][usize::from(n - 1)];
            let g = p.layout_no_wrap(label.to_owned(), semibold(10.0), fg);
            p.galley(r.center() - g.size() / 2.0, g, fg);
            x += tab(n) + 2.0;
        }
    }
    let mut tip = if sets.all_of(2) {
        s.ws_both.to_owned()
    } else {
        fmt1(s.weapon_set_only_fmt, sets_text(sets))
    };
    if let Some(n) = off {
        tip.push('\n');
        tip.push_str(&fmt1(s.ws_off_fmt, if n == 1 { "I" } else { "II" }));
    }
    resp.on_hover_text(tip)
}

pub(super) fn element_color(e: Element) -> Color32 {
    match e {
        Element::Physical => PHYSICAL,
        Element::Fire => FIRE,
        Element::Cold => COLD,
        Element::Lightning => LIGHTNING,
        Element::Chaos => CHAOS,
    }
}

pub(super) fn element_name(s: &Bt, e: Element) -> &'static str {
    match e {
        Element::Physical => s.physical,
        Element::Fire => s.fire,
        Element::Cold => s.cold,
        Element::Lightning => s.lightning,
        Element::Chaos => s.chaos,
    }
}

/// One damage type: a coloured dot and its name; dashed-looking (fainter) when it only
/// comes from the build's conversion / extra damage mods. Why it is listed on hover.
pub(super) fn element_chip(ui: &mut Ui, s: &Bt, tag: ElementTag) -> egui::Response {
    let c = element_color(tag.element);
    let weak = tag.source == Source::Build;
    let name = element_name(s, tag.element);
    let g = ui
        .painter()
        .layout_no_wrap(name.to_owned(), semibold(11.0), lerp_color(c, skin().text, 0.3));
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 20.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(10),
            c.gamma_multiply(if weak { 0.04 } else { 0.12 }),
            Stroke::new(1.0, c.gamma_multiply(if weak { 0.3 } else { 0.5 })),
            StrokeKind::Inside,
        );
        let dot = pos2(rect.left() + 10.0, rect.center().y);
        if weak {
            p.circle_stroke(dot, 3.2, Stroke::new(1.2, c));
        } else {
            p.circle_filled(dot, 3.6, c);
        }
        let fg = if weak {
            lerp_color(c, skin().text_dim, 0.5)
        } else {
            lerp_color(c, skin().text, 0.3)
        };
        p.galley(pos2(rect.left() + 18.0, rect.center().y - g.size().y / 2.0), g, fg);
    }
    let why = match tag.source {
        Source::Skill => s.el_src_skill,
        Source::Ailment => s.el_src_ailment,
        Source::Build => s.el_src_build,
    };
    resp.on_hover_text(why)
}

/// "Deals" and the skill's damage types; the honest hint on hover of the caption.
fn elements_row(ui: &mut Ui, s: &Bt, elements: &[ElementTag]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        ui.label(sb(s.el_deals.to_uppercase(), 10.0).color(skin().text_faint))
            .on_hover_text(s.el_hint);
        for tag in elements {
            element_chip(ui, s, *tag);
        }
    });
}

// ---------------------------------------------------------------------------
// Gems
// ---------------------------------------------------------------------------

/// A support: small gem, name and level; the gem tooltip on hover.
fn support_chip(ui: &mut Ui, t: &Tr, s: &Bt, icons: &Icons, gem: &Gem, i: usize) {
    let db = gems();
    let info = db.find(&gem.gem_id, &gem.skill_id, &gem.name);
    let name = ui
        .painter()
        .layout_no_wrap(gem.name.clone(), semibold(12.0), skin().text);
    let lvl = gem.level.map(|l| fmt1(t.build_gem_level_fmt, l)).unwrap_or_default();
    let lvl_g = ui
        .painter()
        .layout_no_wrap(lvl, FontId::proportional(10.5), skin().text_faint);
    let max_w = ui.available_width().max(120.0);
    let want = 6.0 + 20.0 + 6.0 + name.size().x + 6.0 + lvl_g.size().x + 9.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(want.min(max_w), 28.0), Sense::hover());
    let resp = ui
        .interact(rect, ui.make_persistent_id(("support", i)), Sense::hover())
        .union(resp);
    if ui.is_rect_visible(rect) {
        let hov = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
        let color = attr_color(info);
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(R_SM),
            lerp_color(skin().bg1, skin().bg3, hov * 0.6),
            Stroke::new(1.0, lerp_color(skin().border_soft, color.gamma_multiply(0.6), hov)),
            StrokeKind::Inside,
        );
        let ir = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(20.0, 20.0));
        gem_picture(ui, ir, icons, gem, info, false);
        let x = ir.right() + 6.0;
        let name_w = (rect.right() - 9.0 - lvl_g.size().x - 6.0 - x).max(30.0);
        let name = truncated(ui, &gem.name, semibold(12.0), skin().text, name_w);
        let p = ui.painter();
        p.galley(pos2(x, rect.center().y - name.size().y / 2.0), name, skin().text);
        p.galley(
            pos2(
                rect.right() - 9.0 - lvl_g.size().x,
                rect.center().y - lvl_g.size().y / 2.0,
            ),
            lvl_g,
            skin().text_faint,
        );
    }
    gem_tooltip(ui, s, icons, gem, info, &resp);
}

/// The gem's picture from the icon layer, else a faceted gem in its attribute colour.
pub(super) fn gem_picture(ui: &Ui, r: Rect, icons: &Icons, gem: &Gem, info: Option<&GemInfo>, lit: bool) {
    let color = attr_color(info);
    let p = ui.painter();
    if let Some(tex) = icons.first(ui.ctx(), &gem_keys(&gem.name)) {
        if lit {
            glow(p, r.shrink(r.width() * 0.2), 10, color, 0.6);
        }
        p.image(
            tex,
            r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let support = gem.support || info.is_some_and(GemInfo::support);
    if !support {
        // Active gem: a socket-like tile behind the gem.
        p.rect(
            r,
            CornerRadius::same(R_MD),
            color.gamma_multiply(0.07),
            Stroke::new(1.0, color.gamma_multiply(0.3)),
            StrokeKind::Inside,
        );
    }
    gem_glyph(
        p,
        r.shrink(r.width() * if support { 0.0 } else { 0.12 }),
        color,
        lit,
        support,
    );
}

/// Faceted gem: a diamond (active) or a round cut (support) with a highlight.
fn gem_glyph(p: &egui::Painter, r: Rect, color: Color32, lit: bool, round: bool) {
    let c = r.center();
    let d = r.width() * 0.42;
    if lit {
        glow(p, r.shrink(r.width() * 0.25), 8, color, 0.7);
    }
    if round {
        p.circle(c, d, color.gamma_multiply(0.22), Stroke::new(1.2, color));
        p.circle_filled(c + vec2(-d * 0.25, -d * 0.25), d * 0.32, color.gamma_multiply(0.65));
        return;
    }
    let pts = vec![
        pos2(c.x, c.y - d),
        pos2(c.x + d, c.y),
        pos2(c.x, c.y + d),
        pos2(c.x - d, c.y),
    ];
    p.add(egui::Shape::convex_polygon(
        pts,
        color.gamma_multiply(0.16),
        Stroke::new(1.4, color),
    ));
    let k = d * 0.45;
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(c.x, c.y - k),
            pos2(c.x + k, c.y),
            pos2(c.x, c.y + k),
            pos2(c.x - k, c.y),
        ],
        color.gamma_multiply(0.5),
        Stroke::NONE,
    ));
}

/// Gem tooltip in the game's style: gem-coloured header with the name and tags,
/// level / quality / requirement, description.
pub(super) fn gem_tooltip(ui: &Ui, s: &Bt, icons: &Icons, gem: &Gem, info: Option<&GemInfo>, resp: &egui::Response) {
    smooth_tooltip(ui, resp, 380.0, |ui| gem_tooltip_content(ui, s, icons, gem, info));
}

fn gem_tooltip_content(ui: &mut Ui, s: &Bt, icons: &Icons, gem: &Gem, info: Option<&GemInfo>) {
    let db = gems();
    let color = if gem.support || info.is_some_and(GemInfo::support) {
        attr_color(info)
    } else {
        RARITY_GEM
    };
    Frame::new()
        .fill(skin().bg1)
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(R_MD))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(340.0);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                gem_picture(ui, r, icons, gem, info, false);
                ui.add_space(2.0);
                ui.label(sb(&gem.name, 15.0).color(color));
                if let Some(i) = info.filter(|i| !i.tags.is_empty()) {
                    ui.add(
                        egui::Label::new(RichText::new(i.tags.join(", ")).size(11.5).color(skin().text_faint)).wrap(),
                    );
                }
            });
            let mut facts = Vec::new();
            if let Some(l) = gem.level {
                facts.push((s.gem_level, l.to_string()));
            }
            if let Some(q) = gem.quality {
                facts.push((s.gem_quality, format!("+{q}%")));
            }
            if let Some(i) = info {
                if let Some(r) = gem.level.and_then(|l| db.level_req(i, l)).filter(|r| *r > 0) {
                    facts.push((s.gem_req, r.to_string()));
                }
                if i.spirit > 0 {
                    facts.push((s.gem_spirit, i.spirit.to_string()));
                }
                if !i.weapons.is_empty() {
                    facts.push((s.gem_weapons, i.weapons.clone()));
                }
            }
            if !facts.is_empty() {
                tip_separator(ui, color);
                for (k, v) in facts {
                    ui.vertical_centered(|ui| {
                        let mut job = LayoutJob::default();
                        job.append(
                            &format!("{k}: "),
                            0.0,
                            TextFormat {
                                font_id: FontId::proportional(12.0),
                                color: skin().text_faint,
                                ..Default::default()
                            },
                        );
                        job.append(
                            &v,
                            0.0,
                            TextFormat {
                                font_id: semibold(12.0),
                                color: skin().text,
                                ..Default::default()
                            },
                        );
                        job.wrap.max_width = 320.0;
                        ui.label(job);
                    });
                }
            }
            if let Some(d) = info.map(|i| i.description.as_str()).filter(|d| !d.is_empty()) {
                tip_separator(ui, color);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Label::new(RichText::new(d).size(12.0).color(MOD_ENCHANT)).wrap());
                });
            }
            if info.is_none() {
                tip_separator(ui, color);
                ui.label(RichText::new(s.gem_unknown).size(11.5).color(skin().text_faint));
            }
        });
}

fn tip_separator(ui: &mut Ui, color: Color32) {
    ui.add_space(3.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(r.left() + 20.0, r.center().y),
            pos2(r.right() - 20.0, r.center().y),
        ],
        Stroke::new(1.0, color.gamma_multiply(0.35)),
    );
    ui.add_space(3.0);
}

/// PoB socket-group slot (`Weapon 1`, `Body Armour`) → label.
fn pob_slot_label(s: &Bt, slot: &str) -> String {
    let id = match slot {
        "Weapon 1" => "Weapon",
        "Weapon 2" => "Offhand",
        "Helmet" => "Helm",
        "Body Armour" => "BodyArmour",
        "Ring 1" => "Ring",
        "Ring 2" => "Ring2",
        other => other,
    };
    gear::slot_label(s, id)
}
