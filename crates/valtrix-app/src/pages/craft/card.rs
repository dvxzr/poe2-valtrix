//! The crafted item drawn like an in-game tooltip: rarity header with the base art,
//! base properties, implicits, then prefixes and suffixes with tier badges, roll
//! meters and open slots.

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, pos2, vec2,
};
use valtrix_core::config::Language;
use valtrix_craft::craft::Event;
use valtrix_craft::data::{PropVal, data};
use valtrix_craft::pool::base_pool;
use valtrix_craft::{CraftItem, Rarity, RolledMod, Side};

use super::strings::{Ct, class_label, tag_label};
use crate::game_text as gt;
use crate::i18n::{fmt1, fmt2};
use crate::icons::Icons;
use crate::theme::*;
use crate::widgets::*;

pub fn rarity_color(r: Rarity) -> Color32 {
    match r {
        Rarity::Normal => RARITY_NORMAL,
        Rarity::Magic => RARITY_MAGIC,
        Rarity::Rare => RARITY_RARE,
    }
}

pub fn rarity_name(s: &Ct, r: Rarity) -> &'static str {
    match r {
        Rarity::Normal => s.rarity_normal,
        Rarity::Magic => s.rarity_magic,
        Rarity::Rare => s.rarity_rare,
    }
}

/// Colour of a tier badge: tier 1 in the accent, low tiers fade to neutral.
pub fn tier_color(tier: u32, of: u32) -> Color32 {
    let q = if of <= 1 {
        1.0
    } else {
        1.0 - (tier.saturating_sub(1) as f32 / (of - 1) as f32)
    };
    lerp_color(NEUTRAL, accent_hi(), q * q)
}

pub fn item_card(ui: &mut Ui, s: &Ct, lang: Language, icons: &Icons, item: &CraftItem, events: &[Event]) {
    let color = if item.corrupted {
        DANGER
    } else {
        rarity_color(item.rarity)
    };
    let width = ui.available_width();
    let glow_idx = ui.painter().add(egui::Shape::Noop);
    let resp = Frame::new()
        .fill(skin().bg1)
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(R_LG))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 2.0;
            header(ui, s, lang, icons, item, color);
            Frame::new().inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.set_width(width - 28.0);
                // The card never shrinks while the same base is crafted (undo, a mod
                // removed), so the currency below it stays where the mouse is.
                let top = ui.cursor().top();
                body(ui, s, lang, item, events, color);
                let natural = ui.cursor().top() - top;
                let id = ui.make_persistent_id(("craft-card-h", item.base));
                let tallest = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0).max(natural);
                ui.ctx().data_mut(|d| d.insert_temp(id, tallest));
                if tallest > natural + 0.5 {
                    ui.add_space(tallest - natural);
                }
            });
        })
        .response;
    if !flat() {
        let shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 26,
            spread: 0,
            color: color.gamma_multiply(0.08 * glow_k()),
        };
        ui.painter()
            .set(glow_idx, shadow.as_shape(resp.rect, CornerRadius::same(R_LG)));
    }
}

fn header(ui: &mut Ui, s: &Ct, lang: Language, icons: &Icons, item: &CraftItem, color: Color32) {
    let band_idx = ui.painter().add(egui::Shape::Noop);
    let width = ui.available_width();
    let r = Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: 12,
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.set_width(width - 28.0);
            ui.horizontal(|ui| {
                let (art_r, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
                if !flat() {
                    glow(ui.painter(), art_r.shrink(14.0), 12, color, 0.3);
                }
                super::picker::art(ui, icons, item.base_name(), art_r);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    // Imported rares keep their name; crafted ones show the base.
                    match item.name.as_deref().filter(|_| item.rarity == Rarity::Rare) {
                        Some(name) => {
                            ui.add(egui::Label::new(sb(name, 16.0).color(color)).wrap());
                            ui.label(
                                RichText::new(gt::name(item.base_name()))
                                    .size(13.0)
                                    .color(color.gamma_multiply(0.8)),
                            );
                        }
                        None => {
                            ui.add(egui::Label::new(sb(gt::name(item.base_name()), 16.0).color(color)).wrap());
                        }
                    }
                    ui.label(
                        RichText::new(format!(
                            "{}  ·  {}  ·  {}",
                            rarity_name(s, item.rarity),
                            class_label(item.class(), lang),
                            fmt1(s.ilvl_fmt, item.ilvl)
                        ))
                        .size(11.5)
                        .color(skin().text_faint),
                    );
                });
            });
        })
        .response
        .rect;
    let band = Rect::from_min_max(r.min, pos2(r.min.x + width, r.max.y));
    let p = ui.painter();
    let corners = CornerRadius {
        nw: R_LG,
        ne: R_LG,
        sw: 0,
        se: 0,
    };
    p.set(
        band_idx,
        egui::Shape::rect_filled(
            band.shrink(0.5),
            corners,
            color.gamma_multiply(if flat() { 0.05 } else { 0.09 }),
        ),
    );
    p.line_segment(
        [
            pos2(band.left() + 10.0, band.bottom()),
            pos2(band.right() - 10.0, band.bottom()),
        ],
        Stroke::new(1.0, color.gamma_multiply(0.35)),
    );
}

fn body(ui: &mut Ui, s: &Ct, lang: Language, item: &CraftItem, events: &[Event], color: Color32) {
    let b = &data().bases[item.base];
    // Base properties (unmodified base values).
    let props = prop_lines(s, &b.props);
    if !props.is_empty() {
        for (k, v) in &props {
            centered_kv(ui, k, v);
        }
        separator(ui, color);
    }
    let req = req_text(s, b.req);
    if !req.is_empty() {
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(format!("{} {req}", s.requires))
                    .size(11.5)
                    .color(skin().text_faint),
            );
        });
        separator(ui, color);
    }
    if !item.enchants.is_empty() {
        for m in &item.enchants {
            simple_mod(ui, s, item, m, MOD_ENCHANT);
        }
        separator(ui, color);
    }
    if !item.implicits.is_empty() {
        for m in &item.implicits {
            simple_mod(ui, s, item, m, MOD_IMPLICIT);
        }
        separator(ui, color);
    }
    let added: Vec<&RolledMod> = events
        .iter()
        .filter_map(|e| match e {
            Event::Added(m) | Event::Fractured(m) => Some(m),
            _ => None,
        })
        .collect();
    let (max_p, max_s) = item.limits();
    // The affix block takes the room of a rare's three prefixes and three suffixes from
    // the start: normal → magic → rare adds rows without moving what is below.
    let affix_top = ui.cursor().top();
    if item.rarity == Rarity::Normal && item.affixes.is_empty() {
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(s.no_affixes).size(12.0).color(skin().text_faint));
        });
    } else {
        for (side, max, label) in [
            (Side::Prefix, max_p, s.prefixes_fmt),
            (Side::Suffix, max_s, s.suffixes_fmt),
        ] {
            let count = item.count(side);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                caption(ui, &fmt2(label, count, max));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    slot_pips(ui, count, max);
                });
            });
            for m in item.of_side(side) {
                let is_new = added.contains(&m);
                affix_row(ui, s, lang, item, m, is_new);
            }
            for _ in count..max {
                open_row(
                    ui,
                    if side == Side::Prefix {
                        s.open_prefix
                    } else {
                        s.open_suffix
                    },
                );
            }
            ui.add_space(4.0);
        }
        // Unmapped lines without a side.
        for m in item.affixes.iter().filter(|m| m.side.is_none()) {
            affix_row(ui, s, lang, item, m, false);
        }
    }
    let gap = ui.spacing().item_spacing.y;
    let caption_h = ui.text_style_height(&egui::TextStyle::Small).max(14.0);
    let rare_block = 2.0 * (2.0 + caption_h + gap + 4.0) + 6.0 * (OPEN_ROW_H + gap);
    let used = ui.cursor().top() - affix_top;
    if used < rare_block {
        ui.add_space(rare_block - used);
    }
    if item.extra_sockets > 0 || item.corrupted {
        separator(ui, color);
        ui.vertical_centered(|ui| {
            if item.extra_sockets > 0 {
                ui.label(
                    RichText::new(fmt1(s.sockets_fmt, item.extra_sockets))
                        .size(12.0)
                        .color(MOD_ENCHANT),
                );
            }
            if item.corrupted {
                ui.label(sb(s.corrupted, 13.0).color(DANGER));
            }
        });
    }
}

pub fn prop_lines(s: &Ct, p: &valtrix_craft::data::Props) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut push = |k: &str, v: Option<String>| {
        if let Some(v) = v {
            out.push((k.to_owned(), v));
        }
    };
    push(s.p_armour, p.armour.map(PropVal::text));
    push(s.p_evasion, p.evasion.map(PropVal::text));
    push(s.p_es, p.energy_shield.map(PropVal::text));
    push(s.p_block, p.block.map(|v| format!("{}%", v.text())));
    if let (Some(a), Some(b)) = (p.phys_min, p.phys_max) {
        push(s.p_phys, Some(format!("{}-{}", a.text(), b.text())));
    }
    push(s.p_crit, p.crit.map(|v| format!("{:.2}%", v.max() / 100.0)));
    push(
        s.p_aps,
        p.attack_time
            .filter(|v| v.max() > 0.0)
            .map(|v| format!("{:.2}", 1000.0 / v.max())),
    );
    out
}

pub fn req_text(s: &Ct, r: [u32; 4]) -> String {
    let mut parts = Vec::new();
    for (v, k) in r.iter().zip([s.r_lvl, s.r_str, s.r_dex, s.r_int]) {
        if *v > 0 {
            parts.push(format!("{k} {v}"));
        }
    }
    parts.join(", ")
}

fn centered_kv(ui: &mut Ui, k: &str, v: &str) {
    ui.vertical_centered(|ui| {
        let mut job = LayoutJob::default();
        job.append(
            &format!("{k}: "),
            0.0,
            TextFormat::simple(FontId::proportional(12.5), skin().text_faint),
        );
        job.append(v, 0.0, TextFormat::simple(semibold(12.5), skin().text));
        ui.label(job);
    });
}

/// Separator that fades out to both sides, in the rarity colour.
pub fn separator(ui: &mut Ui, color: Color32) {
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    let mut m = egui::Mesh::default();
    let mid = r.center().x;
    let c = color.gamma_multiply(0.45);
    let clear = color.gamma_multiply(0.0);
    for (x0, x1, c0, c1) in [(r.left(), mid, clear, c), (mid, r.right(), c, clear)] {
        let i = m.vertices.len() as u32;
        m.colored_vertex(pos2(x0, r.top()), c0);
        m.colored_vertex(pos2(x1, r.top()), c1);
        m.colored_vertex(pos2(x1, r.bottom()), c1);
        m.colored_vertex(pos2(x0, r.bottom()), c0);
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i, i + 2, i + 3);
    }
    ui.painter().add(egui::Shape::Mesh(m.into()));
    ui.add_space(4.0);
}

fn slot_pips(ui: &mut Ui, count: usize, max: usize) {
    let (r, _) = ui.allocate_exact_size(vec2(max as f32 * 10.0, 10.0), Sense::hover());
    let p = ui.painter();
    for i in 0..max {
        // Right-to-left layout: draw left to right inside the allocated rect.
        let c = pos2(r.left() + 5.0 + i as f32 * 10.0, r.center().y);
        if i < count {
            p.circle_filled(c, 3.0, accent());
        } else {
            p.circle_stroke(c, 2.6, Stroke::new(1.0, skin().text_faint));
        }
    }
}

fn simple_mod(ui: &mut Ui, s: &Ct, item: &CraftItem, m: &RolledMod, color: Color32) {
    let resp = ui
        .vertical_centered(|ui| {
            ui.add(egui::Label::new(RichText::new(gt::stat_string(m.text())).size(12.5).color(color)).wrap())
        })
        .inner;
    mod_tooltip(ui, s, None, item, m, &resp);
}

/// Height of an empty affix slot (and about one affix line).
const OPEN_ROW_H: f32 = 24.0;

fn open_row(ui: &mut Ui, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), OPEN_ROW_H), Sense::hover());
    let p = ui.painter();
    let box_r = r.shrink2(vec2(0.0, 2.0));
    // Dashed outline.
    let dash = 5.0;
    let stroke = Stroke::new(1.0, skin().border);
    let mut x = box_r.left();
    while x < box_r.right() {
        let x1 = (x + dash).min(box_r.right());
        p.line_segment([pos2(x, box_r.top()), pos2(x1, box_r.top())], stroke);
        p.line_segment([pos2(x, box_r.bottom()), pos2(x1, box_r.bottom())], stroke);
        x += dash * 2.0;
    }
    p.line_segment([box_r.left_top(), box_r.left_bottom()], stroke);
    p.line_segment([box_r.right_top(), box_r.right_bottom()], stroke);
    p.text(
        box_r.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.5),
        skin().text_faint,
    );
}

fn affix_row(ui: &mut Ui, s: &Ct, lang: Language, item: &CraftItem, m: &RolledMod, is_new: bool) {
    let pool = base_pool(item.base);
    let tier = m.id.and_then(|i| pool.tier(i));
    let color = if m.id.is_none() {
        skin().text_faint
    } else if m.fractured {
        MOD_FRACTURED
    } else if m.desecrated {
        MOD_DESECRATED
    } else {
        MOD_EXPLICIT
    };
    let w = ui.available_width();
    // Hover background goes under the row: reserve its slot before the content.
    let bg = ui.painter().add(egui::Shape::Noop);
    let resp = ui
        .allocate_ui_with_layout(vec2(w, 22.0), Layout::left_to_right(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            tier_badge(ui, tier);
            let right_w = 44.0;
            let text_w = (ui.available_width() - right_w).max(60.0);
            let mut text = RichText::new(gt::stat_string(m.text())).size(12.5).color(color);
            if m.id.is_none() {
                text = text.italics();
            }
            ui.allocate_ui_with_layout(vec2(text_w, 18.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(text_w);
                ui.add(egui::Label::new(text).wrap());
                let mut chips: Vec<(&str, Color32)> = Vec::new();
                if m.fractured {
                    chips.push((s.fractured, MOD_FRACTURED));
                }
                if m.desecrated {
                    chips.push((s.desecrated, MOD_DESECRATED));
                }
                if m.id.is_none() {
                    chips.push((s.unknown_mod, WARN));
                }
                if m.id.is_some_and(|i| data().m(i).essence_only) {
                    chips.push((s.essence_only, MOD_CRAFTED));
                }
                if !chips.is_empty() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (t, c) in chips {
                            chip(ui, t, c, c.gamma_multiply(0.12));
                        }
                    });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.add_space(2.0);
                if is_new {
                    new_dot(ui, s);
                } else if let Some(q) = m.roll_quality() {
                    ui.add_space(4.0);
                    roll_meter(ui, q).on_hover_text(s.roll_tip);
                }
            });
        })
        .response;
    let resp = resp.interact(Sense::hover());
    if resp.hovered() {
        ui.painter().set(
            bg,
            egui::Shape::rect_filled(
                resp.rect.expand2(vec2(4.0, 1.0)),
                CornerRadius::same(R_SM),
                skin().bg3.gamma_multiply(0.6),
            ),
        );
    }
    mod_tooltip(ui, s, Some(lang), item, m, &resp);
}

fn new_dot(ui: &mut Ui, s: &Ct) {
    let g = ui
        .painter()
        .layout_no_wrap(s.new_mod.to_uppercase(), semibold(9.0), accent_hi());
    let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 10.0, 16.0), Sense::hover());
    let p = ui.painter();
    if !flat() {
        glow(p, r, 8, accent(), 0.5);
    }
    p.rect_filled(r, CornerRadius::same(8), accent().gamma_multiply(0.22));
    p.galley(pos2(r.left() + 5.0, r.center().y - g.size().y / 2.0), g, accent_hi());
}

fn tier_badge(ui: &mut Ui, tier: Option<(u32, u32)>) {
    let (r, _) = ui.allocate_exact_size(vec2(28.0, 18.0), Sense::hover());
    let p = ui.painter();
    let (text, c) = match tier {
        Some((t, n)) => (format!("T{t}"), tier_color(t, n)),
        None => ("—".to_owned(), skin().text_faint),
    };
    p.rect(
        r,
        CornerRadius::same(R_SM),
        c.gamma_multiply(0.12),
        Stroke::new(1.0, c.gamma_multiply(0.45)),
        egui::StrokeKind::Inside,
    );
    if tier.is_some_and(|(t, _)| t == 1) && !flat() {
        glow(p, r, R_SM, c, 0.35);
    }
    p.text(r.center(), Align2::CENTER_CENTER, text, semibold(10.5), c);
}

/// Hover details of a modifier: name, tier, level, range, group, tags.
fn mod_tooltip(ui: &Ui, s: &Ct, lang: Option<Language>, item: &CraftItem, m: &RolledMod, resp: &egui::Response) {
    smooth_tooltip(ui, resp, 320.0, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let Some(id) = m.id else {
            ui.label(sb(s.unknown_mod, 13.0).color(WARN));
            ui.label(RichText::new(s.unknown_mod_tip).size(12.0).color(skin().text_dim));
            return;
        };
        let def = data().m(id);
        let name = if def.name.is_empty() {
            def.id.as_str()
        } else {
            def.name.as_str()
        };
        ui.label(sb(name, 14.0).color(skin().text));
        if let Some((t, n)) = base_pool(item.base).tier(id) {
            ui.label(sb(fmt2(s.tier_fmt, t, n), 12.0).color(tier_color(t, n)));
        }
        ui.label(
            RichText::new(fmt1(s.mod_level_fmt, def.level))
                .size(12.0)
                .color(skin().text_dim),
        );
        if def.range_count() > 0 {
            ui.label(RichText::new(s.mod_range).size(11.0).color(skin().text_faint));
            ui.label(
                RichText::new(gt::stat_string(def.render(&[])))
                    .size(12.0)
                    .color(MOD_EXPLICIT),
            );
        }
        let groups = def.groups.join(", ");
        ui.label(
            RichText::new(format!("{}: {}   ·   {}: {}", s.mod_group, groups, s.mod_id, def.id))
                .size(11.0)
                .color(skin().text_faint),
        );
        if let Some(lang) = lang
            && !def.tags.is_empty()
        {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for t in &def.tags {
                    chip(ui, tag_label(t, lang), skin().text_dim, skin().bg3);
                }
            });
        }
    });
}
