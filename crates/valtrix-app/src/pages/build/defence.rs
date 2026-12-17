//! Defence tab: the build's defences from the embedded Path of Building engine (with
//! the calculation options of the Conditions tab): effective hit pool, the biggest hit
//! survived per damage type with the weak spot, how damage is reduced, resistances
//! against the cap, recovery, and the passives that add the most effective hit pool.

use std::sync::Arc;

use egui::{Color32, CornerRadius, FontId, Sense, Ui, pos2, vec2};
use valtrix_build::Character;
use valtrix_core::config::Language;
use valtrix_pobcalc::Defence;

use super::engine::signed_pct;
use super::power::running;
use super::strings::Bt;
use super::*;
use crate::engine::{EngineService, Poll};
use crate::game_text as gt;

/// Resistance cap without extra maximum resistance.
const RES_CAP: f64 = 75.0;

pub(super) fn show(ui: &mut Ui, s: &Bt, lang: Language, svc: &EngineService, xml: &Arc<str>, _ch: &Character) {
    let d = match svc.defence(xml) {
        Poll::Ready(d) => d,
        Poll::Waiting => {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                running(ui, s.def_running);
            });
            return;
        }
        Poll::Failed(e) => {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(fmt1(s.engine_failed_fmt, e)).size(12.0).color(DANGER));
            });
            return;
        }
    };
    let int = |v: f64| group_int(v, lang);
    let names = [s.physical, s.fire, s.cold, s.lightning, s.chaos];
    let colors = [PHYSICAL, FIRE, COLD, LIGHTNING, CHAOS];
    let weakest = (0..5)
        .filter(|&i| d.max_hit[i] > 0.0)
        .min_by(|&a, &b| d.max_hit[a].total_cmp(&d.max_hit[b]));

    // Headline numbers.
    let gap = 12.0;
    let w = ((ui.available_width() - gap * 2.0) / 3.0).max(160.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        tile(ui, w, s.ehp, &int(d.stats.ehp), s.def_ehp_tip, accent_hi());
        let (weak_v, weak_c) = weakest.map_or(("—".to_owned(), skin().text), |i| {
            (format!("{} · {}", names[i], int(d.max_hit[i])), colors[i])
        });
        tile(ui, w, s.def_weak_spot, &weak_v, s.def_weak_tip, weak_c);
        let pool = d.stats.life + d.stats.es;
        let pool_text = if d.stats.es > 0.0 {
            format!("{} + {}", int(d.stats.life), int(d.stats.es))
        } else {
            int(pool)
        };
        tile(ui, w, s.def_pool, &pool_text, s.def_pool_tip, LIFE);
    });
    ui.add_space(gap);

    let wide = ui.available_width() > 760.0;
    let cw = if wide {
        (ui.available_width() - gap) / 2.0
    } else {
        ui.available_width()
    };
    let left = |ui: &mut Ui| {
        ui.set_width(cw);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            caption(ui, s.grp_max_hit);
            ui.label(RichText::new(s.def_max_hit_hint).size(11.5).color(skin().text_faint));
            ui.add_space(8.0);
            let max = d.max_hit.iter().copied().fold(1.0_f64, f64::max);
            for i in 0..5 {
                bar_row(
                    ui,
                    names[i],
                    &int(d.max_hit[i]),
                    d.max_hit[i] / max,
                    colors[i],
                    weakest == Some(i),
                    s,
                );
            }
        });
        ui.add_space(gap);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            caption(ui, s.grp_res);
            ui.add_space(8.0);
            let res = [d.stats.fire, d.stats.cold, d.stats.lightning, d.stats.chaos];
            for i in 0..4 {
                let v = res[i];
                let over = d.resist_over[i];
                let text = if over > 0.0 {
                    format!("{}% {}", num1(v), fmt1(s.overcap_fmt, num1(over)))
                } else {
                    format!("{}%", num1(v))
                };
                let cap = RES_CAP;
                let low = if i == 3 { v < 0.0 } else { v < RES_CAP };
                bar_row(
                    ui,
                    names[i + 1],
                    &text,
                    (v.max(0.0) / cap).min(1.0),
                    colors[i + 1],
                    low,
                    s,
                );
            }
        });
    };
    let right = |ui: &mut Ui| {
        ui.set_width(cw);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            caption(ui, s.def_mitigation);
            ui.add_space(8.0);
            let rows = [
                (s.def_phys_reduction, d.phys_reduction, ARMOUR),
                (s.def_evade, d.evade, EVASION),
                (s.deflect, d.deflect, EVASION),
                (s.block, d.stats.block, skin().text),
                (s.def_spell_block, d.spell_block, skin().text),
            ];
            // Zero rows only for armour and evasion (the two every build has).
            for (i, (label, v, c)) in rows.into_iter().enumerate() {
                if i >= 2 && v <= 0.0 {
                    continue;
                }
                bar_row(
                    ui,
                    label,
                    &format!("{}%", num1(v)),
                    (v / 100.0).clamp(0.0, 1.0),
                    c,
                    false,
                    s,
                );
            }
        });
        ui.add_space(gap);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            caption(ui, s.grp_recovery);
            ui.add_space(8.0);
            for (label, v, c) in [
                (s.life_regen, d.life_regen, LIFE),
                (s.es_regen, d.es_regen, ES),
                (s.def_net_regen, d.net_regen, skin().text),
            ] {
                if v.abs() > 0.05 {
                    plain_row(ui, label, &fmt1(s.per_sec_fmt, num1(v)), c);
                }
            }
            for (label, v, c) in [
                (s.life, d.life_unreserved, LIFE),
                (s.mana, d.mana_unreserved, MANA),
                (s.spirit, d.spirit_unreserved, SPIRIT),
            ] {
                if v > 0.0 {
                    plain_row(ui, &fmt1(s.def_free_fmt, label), &int(v), c);
                }
            }
        });
        ui.add_space(gap);
        improve_card(ui, s, svc, xml);
    };
    if wide {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(left);
            ui.vertical(right);
        });
    } else {
        left(ui);
        ui.add_space(gap);
        right(ui);
    }
    let _: &Defence = &d;
}

/// "What adds the most effective hit pool": the best passive paths by EHP per point.
fn improve_card(ui: &mut Ui, s: &Bt, svc: &EngineService, xml: &Arc<str>) {
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        caption(ui, s.def_improve);
        ui.add_space(8.0);
        match svc.nodes(xml) {
            Poll::Waiting => running(ui, s.power_running),
            Poll::Failed(e) => {
                ui.label(RichText::new(fmt1(s.engine_failed_fmt, e)).size(12.0).color(DANGER));
            }
            Poll::Ready(p) => {
                let list = super::power::best_defence(&p, 5);
                if list.is_empty() {
                    ui.label(RichText::new(s.power_none).size(12.0).color(skin().text_faint));
                }
                for (g, dmg, ehp) in list {
                    let mut meta = fmt1(s.points_cost_fmt, g.dist);
                    if dmg.abs() >= 0.05 {
                        meta = format!("{meta} · {} {}", signed_pct(dmg), s.power_dmg);
                    }
                    ui.horizontal(|ui| {
                        ui.label(sb(gt::passive(&g.name), 12.5).color(match g.kind.as_str() {
                            "Keystone" => accent2(),
                            "Notable" => accent_hi(),
                            _ => skin().text,
                        }));
                        ui.label(RichText::new(meta).size(11.0).color(skin().text_faint));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(sb(format!("{} EHP", signed_pct(ehp)), 12.5).color(OK));
                        });
                    });
                }
                ui.add_space(4.0);
                ui.label(RichText::new(s.def_improve_hint).size(11.0).color(skin().text_faint));
            }
        }
    });
}

/// A headline number in a small card.
fn tile(ui: &mut Ui, w: f32, label: &str, value: &str, tip: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.set_width(w);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(sb(label.to_uppercase(), 10.5).color(skin().text_faint));
            ui.add_space(2.0);
            ui.label(sb(value, 22.0).color(color))
        })
        .on_hover_text(tip);
    });
}

/// Label, value and a bar under them (`frac` of the width).
fn bar_row(ui: &mut Ui, label: &str, value: &str, frac: f64, color: Color32, flag: bool, s: &Bt) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let top = rect.top() + 2.0;
    p.text(
        pos2(rect.left(), top),
        egui::Align2::LEFT_TOP,
        label,
        FontId::proportional(12.0),
        skin().text_dim,
    );
    let value_color = if flag {
        DANGER
    } else {
        lerp_color(color, skin().text, 0.35)
    };
    p.text(
        pos2(rect.right(), top),
        egui::Align2::RIGHT_TOP,
        value,
        semibold(12.5),
        value_color,
    );
    let track = egui::Rect::from_min_size(pos2(rect.left(), rect.bottom() - 8.0), vec2(rect.width(), 5.0));
    p.rect_filled(track, CornerRadius::same(3), skin().bg0);
    let fill = egui::Rect::from_min_size(track.min, vec2(track.width() * frac.clamp(0.0, 1.0) as f32, 5.0));
    p.rect_filled(fill, CornerRadius::same(3), color.gamma_multiply(0.85));
    if flag {
        resp.on_hover_text(s.def_flag_tip);
    }
}

fn plain_row(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(skin().text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(sb(value, 12.5).color(lerp_color(color, skin().text, 0.35)));
        });
    });
}
