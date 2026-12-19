//! Items drawn like the game's item tooltips: rarity header, base, separators and
//! coloured mod groups (the paper doll's hover tooltip).

use egui::{Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use valtrix_build::{Item, ModKind, Rarity};

use super::strings::Bt;
use super::*;
use crate::game_text as gt;
use crate::icons::{IconKey, Icons};

/// Pack keys for an item's picture: a unique's own art, then its base type.
pub(super) fn item_keys(item: &Item) -> Vec<IconKey> {
    let mut keys = Vec::new();
    if item.rarity == Rarity::Unique && !item.name.is_empty() {
        keys.push(IconKey::Unique(item.name.clone()));
    }
    for base in [&item.base_type, &item.type_line] {
        if !base.is_empty() {
            keys.push(IconKey::Base(base.clone()));
        }
    }
    // Magic items: the base type inside "Seething Ultimate Life Flask of the Lynx".
    if item.base_type.is_empty() {
        let words: Vec<&str> = item.type_line.split_whitespace().collect();
        'outer: for len in (1..words.len()).rev() {
            for w in words.windows(len) {
                let key = IconKey::Base(w.join(" "));
                if Icons::has(&key) {
                    keys.push(key);
                    break 'outer;
                }
            }
        }
    }
    keys
}

/// The game-tooltip look shared by the cards and the hover tooltips: tinted header
/// with the slot, name and base; then properties, requirements and mod groups split
/// by separators in the rarity colour.
fn item_body(ui: &mut Ui, t: &Tr, s: &Bt, icons: &Icons, item: &Item, with_slot: bool) {
    let color = rarity(item.rarity);
    let width = ui.available_width();
    // Header (its tint is painted under the text: the slot is reserved first).
    let band_idx = ui.painter().add(egui::Shape::Noop);
    let header = Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: if with_slot { 10 } else { 12 },
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.set_width(width - 28.0);
            if with_slot {
                ui.horizontal(|ui| {
                    ui.label(sb(slot_label(s, &item.slot).to_uppercase(), 11.0).color(skin().text_faint));
                    if let Some(l) = item.item_level {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(fmt1(t.build_ilvl_fmt, l))
                                    .size(11.0)
                                    .color(skin().text_faint),
                            );
                        });
                    }
                });
                ui.add_space(2.0);
            }
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                // The item's picture above its name, at the pack's size (64 px long side).
                if let Some(tex) = icons.first(ui.ctx(), &item_keys(item)) {
                    let size = ui
                        .ctx()
                        .tex_manager()
                        .read()
                        .meta(tex)
                        .map_or([64, 64], |m| m.resolution);
                    let k = 64.0 / size[0].max(size[1]).max(1) as f32;
                    let (r, _) = ui.allocate_exact_size(vec2(size[0] as f32 * k, size[1] as f32 * k), Sense::hover());
                    if !flat() {
                        glow(
                            ui.painter(),
                            r.shrink(r.width().min(r.height()) * 0.25),
                            12,
                            color,
                            0.35,
                        );
                    }
                    ui.painter().image(
                        tex,
                        r,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    ui.add_space(4.0);
                }
                // Unique names and bases in the interface language; rare names stay.
                ui.add(egui::Label::new(sb(gt::item_line(item.title()), 15.0).color(color)).wrap());
                if let Some(sub) = item.subtitle().map(gt::name) {
                    ui.add(egui::Label::new(RichText::new(sub).size(12.5).color(color.gamma_multiply(0.8))).wrap());
                }
            });
        })
        .response
        .rect;
    {
        // Rarity wash behind the header (painted under the text) and its edge line.
        let band = Rect::from_min_max(header.min, pos2(header.min.x + width, header.max.y));
        let p = ui.painter();
        let corners = CornerRadius {
            nw: R_LG,
            ne: R_LG,
            sw: 0,
            se: 0,
        };
        let tint = color.gamma_multiply(if flat() { 0.06 } else { 0.10 });
        p.set(band_idx, egui::Shape::rect_filled(band.shrink(0.5), corners, tint));
        p.line_segment(
            [
                pos2(band.left() + 10.0, band.bottom()),
                pos2(band.right() - 10.0, band.bottom()),
            ],
            Stroke::new(1.0, color.gamma_multiply(0.35)),
        );
    }
    Frame::new().inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(width - 28.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        let mut first = true;
        let mut sep = |ui: &mut Ui| {
            if !first {
                separator(ui, color);
            }
            first = false;
        };
        if !item.properties.is_empty() {
            sep(ui);
            for p in &item.properties {
                property_line(ui, s, p);
            }
        }
        if item.level_req.is_some() || (!with_slot && item.item_level.is_some()) {
            sep(ui);
            centered(ui, |ui| {
                let mut parts = Vec::new();
                if let Some(l) = item.level_req {
                    parts.push(fmt1(s.requires_level_fmt, l));
                }
                if !with_slot && let Some(l) = item.item_level {
                    parts.push(fmt1(t.build_ilvl_fmt, l));
                }
                ui.label(RichText::new(parts.join("  ·  ")).size(12.0).color(skin().text_faint));
            });
        }
        let mut last: Option<u8> = None;
        for (kind, text) in &item.mods {
            let group = mod_group(*kind);
            if last != Some(group) {
                sep(ui);
                last = Some(group);
            }
            centered(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(gt::stat(text)).size(12.5).color(mod_color(*kind))).wrap());
            });
        }
        if !item.socketed.is_empty() {
            sep(ui);
            centered(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{}: {}",
                            t.build_runes,
                            item.socketed.iter().map(|r| gt::name(r)).collect::<Vec<_>>().join(", ")
                        ))
                        .size(12.0)
                        .color(MOD_ENCHANT.gamma_multiply(0.8)),
                    )
                    .wrap(),
                );
            });
        }
        if item.corrupted {
            sep(ui);
            centered(ui, |ui| {
                ui.label(sb(t.build_corrupted, 12.5).color(DANGER));
            });
        }
        if first {
            centered(ui, |ui| {
                ui.label(RichText::new(s.no_mods).size(12.0).color(skin().text_faint));
            });
        }
    });
}

fn centered(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.vertical_centered(add);
}

/// `Energy Shield: 248` → dim key, bright value, centered.
fn property_line(ui: &mut Ui, s: &Bt, p: &str) {
    centered(ui, |ui| match p.split_once(": ") {
        Some((k, v)) => {
            // Common property names in the interface language; others stay as given.
            let k = match k {
                "Quality" => s.gem_quality,
                "Armour" => s.armour,
                "Evasion" | "Evasion Rating" => s.evasion,
                "Energy Shield" => s.energy_shield,
                "Spirit" => s.spirit,
                other => other,
            };
            let mut job = LayoutJob::default();
            job.append(
                &format!("{k}: "),
                0.0,
                TextFormat {
                    font_id: FontId::proportional(12.5),
                    color: skin().text_faint,
                    ..Default::default()
                },
            );
            job.append(
                v,
                0.0,
                TextFormat {
                    font_id: semibold(12.5),
                    color: skin().text,
                    ..Default::default()
                },
            );
            ui.label(job);
        }
        None => {
            ui.label(RichText::new(p).size(12.5).color(skin().text_dim));
        }
    });
}

/// Separator line that fades out to both sides, in the rarity colour.
fn separator(ui: &mut Ui, color: Color32) {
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

/// Mod groups split by separators: enchants + runes, implicits, the rest.
fn mod_group(kind: ModKind) -> u8 {
    match kind {
        ModKind::Enchant | ModKind::Rune => 0,
        ModKind::Implicit => 1,
        _ => 2,
    }
}

/// In-game style hover tooltip for an item.
/// `trade`: the league shown under "Click to search on trade" (the slot opens the
/// trade search when clicked); `None` = no hint.
pub(super) fn item_tooltip(
    ui: &Ui,
    t: &Tr,
    s: &Bt,
    icons: &Icons,
    item: &Item,
    resp: &egui::Response,
    trade: Option<&str>,
) {
    let add = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let color = rarity(item.rarity);
        // The popup frame has its own margin; draw the item flush inside a rarity frame.
        Frame::new()
            .fill(skin().bg1)
            .stroke(Stroke::new(1.0, color.gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(R_LG))
            .inner_margin(Margin::ZERO)
            .show(ui, |ui| {
                ui.set_width(340.0);
                item_body(ui, t, s, icons, item, true);
                if let Some(league) = trade {
                    // Footer inside the frame: how to open the item on trade.
                    Frame::new()
                        .fill(accent().gamma_multiply(0.08))
                        .corner_radius(CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: R_LG,
                            se: R_LG,
                        })
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_width(340.0 - 28.0);
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 2.0);
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                                paint_icon(ui.painter(), r, Icon::External, accent_hi());
                                ui.label(sb(s.trade_hint, 12.0).color(accent_hi()));
                            });
                            ui.label(
                                RichText::new(fmt1(s.trade_league_fmt, league))
                                    .size(11.0)
                                    .color(skin().text_faint),
                            );
                        });
                }
            });
    };
    smooth_tooltip(ui, resp, 360.0, add);
}

fn mod_color(kind: ModKind) -> Color32 {
    match kind {
        ModKind::Enchant | ModKind::Rune => MOD_ENCHANT,
        ModKind::Implicit => MOD_IMPLICIT,
        ModKind::Fractured => MOD_FRACTURED,
        ModKind::Explicit => MOD_EXPLICIT,
        ModKind::Desecrated => MOD_DESECRATED,
        ModKind::Crafted => MOD_CRAFTED,
    }
}

pub(super) fn rarity(r: Rarity) -> Color32 {
    match r {
        Rarity::Normal => RARITY_NORMAL,
        Rarity::Magic => RARITY_MAGIC,
        Rarity::Rare => RARITY_RARE,
        Rarity::Unique => RARITY_UNIQUE,
        Rarity::Gem => RARITY_GEM,
        Rarity::Currency => RARITY_CURRENCY,
        Rarity::Other => skin().text,
    }
}

/// Slot label in the interface language.
pub(super) fn slot_label(s: &Bt, slot: &str) -> String {
    match slot {
        "Weapon" => s.slot_weapon,
        "Offhand" => s.slot_offhand,
        "Weapon2" => s.slot_weapon_swap,
        "Offhand2" => s.slot_offhand_swap,
        "Helm" => s.slot_helmet,
        "BodyArmour" => s.slot_body,
        "Gloves" => s.slot_gloves,
        "Boots" => s.slot_boots,
        "Belt" => s.slot_belt,
        "Amulet" => s.slot_amulet,
        "Ring" | "Ring2" | "Ring3" => s.slot_ring,
        "Flask" => s.slot_flask,
        "Charm" => s.slot_charm,
        "PassiveJewels" => s.slot_jewel,
        other => return other.to_owned(),
    }
    .to_owned()
}
