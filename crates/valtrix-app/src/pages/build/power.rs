//! Passives tab: what the next points are worth, from the embedded Path of Building
//! engine. Every unallocated passive near the tree is allocated on its own (heat map
//! on the tree) and with the whole path to it ("best next points", by damage and by
//! effective hit pool per point).

use std::collections::HashSet;
use std::sync::Arc;

use egui::{Align, CornerRadius, Layout, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use valtrix_pobcalc::{NodeGain, NodePower};

use super::engine::{gain_color, pct_change, signed_pct};
use super::strings::Bt;
use super::tree::{TreeOverlay, take_color};
use super::*;
use crate::engine::{EngineService, Poll};
use crate::game_text as gt;
use crate::icons::Icons;

/// What the heat map shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Heat {
    #[default]
    Damage,
    Defence,
    Off,
}

#[derive(Default)]
pub(super) struct PowerView {
    pub(super) heat: Heat,
    /// Target node of the path pinned on the tree.
    pub(super) plan: Option<u32>,
    /// Target node of the path under the pointer (this frame).
    hover: Option<u32>,
}

/// Damage and effective hit pool change of `n` in percent.
fn gains(n: &NodeGain, base: &valtrix_pobcalc::Stats) -> (f64, f64) {
    (
        pct_change(n.stats.dps, base.dps).unwrap_or(0.0),
        pct_change(n.stats.ehp, base.ehp).unwrap_or(0.0),
    )
}

/// The best paths by `key` (gain per point), skipping a path that only extends (or is
/// part of) one already listed.
fn best(p: &NodePower, key: impl Fn(&NodeGain) -> f64, n: usize) -> Vec<&NodeGain> {
    let mut all: Vec<&NodeGain> = p.paths.iter().filter(|g| key(g) > 0.01).collect();
    all.sort_by(|a, b| key(b).total_cmp(&key(a)));
    let mut out: Vec<&NodeGain> = Vec::new();
    for g in all {
        let set: HashSet<u32> = g.nodes.iter().copied().collect();
        let nested = out.iter().any(|o| {
            let os: HashSet<u32> = o.nodes.iter().copied().collect();
            os.is_subset(&set) || set.is_subset(&os)
        });
        if !nested {
            out.push(g);
        }
        if out.len() == n {
            break;
        }
    }
    out
}

impl PowerView {
    /// The heat map, the tooltip lines and the shown path for the tree.
    pub(super) fn overlay(&self, s: &Bt, svc: &EngineService, xml: &Arc<str>) -> Option<TreeOverlay> {
        let p = svc.nodes(xml).ready()?.clone();
        let mut o = TreeOverlay {
            heat_color: match self.heat {
                Heat::Defence => LIFE,
                _ => take_color(),
            },
            ..Default::default()
        };
        let pick = |n: &NodeGain| {
            let (d, e) = gains(n, &p.base);
            match self.heat {
                Heat::Damage => d,
                Heat::Defence => e,
                Heat::Off => 0.0,
            }
        };
        let max = p.nodes.iter().map(&pick).fold(0.0_f64, f64::max);
        for n in &p.nodes {
            let (d, e) = gains(n, &p.base);
            if d.abs() > 0.05 || e.abs() > 0.05 {
                o.notes
                    .insert(n.id, fmt2(s.power_note_fmt, signed_pct(d), signed_pct(e)));
            }
            let v = pick(n);
            if max > 0.0 && v > 0.0 {
                o.heat.insert(n.id, (v / max).sqrt() as f32);
            }
        }
        if let Some(id) = self.hover.or(self.plan) {
            o.plan = p
                .paths
                .iter()
                .find(|g| g.id == id)
                .map(|g| g.nodes.iter().copied().collect());
        }
        Some(o)
    }
}

pub(super) fn show(ui: &mut Ui, s: &Bt, icons: &Icons, svc: &EngineService, xml: &Arc<str>, view: &mut PowerView) {
    view.hover = None;
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            caption(ui, s.power_title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                segmented(
                    ui,
                    &mut view.heat,
                    &[
                        (Heat::Damage, s.heat_damage),
                        (Heat::Defence, s.heat_defence),
                        (Heat::Off, s.heat_off),
                    ],
                );
                ui.add_space(6.0);
                ui.label(RichText::new(s.heat_label).size(12.0).color(skin().text_faint));
            });
        });
        ui.label(RichText::new(s.power_hint).size(12.0).color(skin().text_faint));
        ui.add_space(10.0);
        match svc.nodes(xml) {
            Poll::Waiting => running(ui, s.power_running),
            Poll::Failed(e) => {
                ui.label(RichText::new(fmt1(s.engine_failed_fmt, e)).size(12.0).color(DANGER));
            }
            Poll::Ready(p) => {
                let dmg = best(&p, |g| gains(g, &p.base).0 / g.dist.max(1) as f64, 5);
                let def = best(&p, |g| gains(g, &p.base).1 / g.dist.max(1) as f64, 5);
                let gap = 12.0;
                let wide = ui.available_width() > 720.0;
                let w = if wide {
                    (ui.available_width() - gap) / 2.0
                } else {
                    ui.available_width()
                };
                let mut column = |ui: &mut Ui, title: &str, list: &[&NodeGain], damage: bool| {
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        ui.label(sb(title.to_uppercase(), 11.0).color(skin().text_faint));
                        ui.add_space(4.0);
                        if list.is_empty() {
                            ui.label(RichText::new(s.power_none).size(12.0).color(skin().text_faint));
                        }
                        let top = best_per_point(list, &p, damage);
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for g in list {
                            let r = path_row(ui, s, icons, g, &p, damage, top, view.plan == Some(g.id));
                            if r.hovered() {
                                view.hover = Some(g.id);
                            }
                            if r.clicked() {
                                view.plan = if view.plan == Some(g.id) { None } else { Some(g.id) };
                            }
                        }
                    });
                };
                if wide {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        column(ui, s.power_by_damage, &dmg, true);
                        column(ui, s.power_by_defence, &def, false);
                    });
                } else {
                    column(ui, s.power_by_damage, &dmg, true);
                    ui.add_space(gap);
                    column(ui, s.power_by_defence, &def, false);
                }
            }
        }
    });
}

/// A spinner with a line of text.
pub(super) fn running(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(14.0).color(accent()));
        ui.label(RichText::new(text).size(12.0).color(skin().text_dim));
    });
}

/// The list's biggest gain per point: the full length of the rows' bars.
pub(super) fn best_per_point(list: &[&NodeGain], p: &NodePower, damage: bool) -> f64 {
    list.iter()
        .map(|g| {
            let (d, e) = gains(g, &p.base);
            (if damage { d } else { e }) / g.dist.max(1) as f64
        })
        .fold(0.0, f64::max)
}

/// One path: the passive's picture and name, points, the gain it is ranked by (and per
/// point, also as a bar against `top`), the other gain.
#[allow(clippy::too_many_arguments)]
pub(super) fn path_row(
    ui: &mut Ui,
    s: &Bt,
    icons: &Icons,
    g: &NodeGain,
    p: &NodePower,
    damage: bool,
    top: f64,
    pinned: bool,
) -> egui::Response {
    let (d, e) = gains(g, &p.base);
    let (main, other, other_label) = if damage {
        (d, e, s.power_ehp)
    } else {
        (e, d, s.power_dmg)
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 47.0), Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered() || pinned, 0.12);
    let col = if damage { take_color() } else { LIFE };
    let painter = ui.painter();
    painter.rect(
        rect.shrink2(vec2(0.0, 1.5)),
        CornerRadius::same(R_SM),
        lerp_color(skin().bg1, skin().bg3, h * 0.7),
        Stroke::new(1.0, lerp_color(skin().border_soft, col.gamma_multiply(0.7), h)),
        StrokeKind::Inside,
    );
    // Gain per point against the best row: a line along the bottom edge.
    if top > 0.0 {
        let k = ((main / g.dist.max(1) as f64) / top).clamp(0.0, 1.0) as f32;
        let line = egui::Rect::from_min_size(
            pos2(rect.left() + 8.0, rect.bottom() - 5.0),
            vec2((rect.width() - 16.0) * k, 2.0),
        );
        painter.rect_filled(
            line,
            CornerRadius::same(1),
            gain_color(main).gamma_multiply(0.5 + 0.3 * h),
        );
    }
    let pic = egui::Rect::from_center_size(pos2(rect.left() + 23.0, rect.center().y - 1.0), vec2(32.0, 32.0));
    if !super::tree::node_art(ui, pic, icons, g.id) {
        ui.painter().circle(
            pic.center(),
            8.0,
            col.gamma_multiply(0.15),
            Stroke::new(1.2, col.gamma_multiply(0.7)),
        );
    }
    let painter = ui.painter();
    let name_color = match g.kind.as_str() {
        "Keystone" => accent2(),
        "Notable" => accent_hi(),
        _ => skin().text,
    };
    // Gain on the right.
    let main_g = painter.layout_no_wrap(signed_pct(main), semibold(14.0), gain_color(main));
    let per = fmt1(s.per_point_fmt, signed_pct(main / g.dist.max(1) as f64));
    let per_g = painter.layout_no_wrap(per, egui::FontId::proportional(11.0), skin().text_faint);
    let right = rect.right() - 10.0;
    let col_w = main_g.size().x.max(per_g.size().x);
    painter.galley(
        pos2(right - main_g.size().x, rect.top() + 5.0),
        main_g.clone(),
        gain_color(main),
    );
    painter.galley(
        pos2(right - per_g.size().x, rect.bottom() - 9.0 - per_g.size().y),
        per_g,
        skin().text_faint,
    );
    let x = rect.left() + 46.0;
    let room = right - col_w - 10.0 - x;
    let name = truncated(ui, gt::passive(&g.name), semibold(12.5), name_color, room);
    let painter = ui.painter();
    painter.galley(pos2(x, rect.top() + 5.0), name, name_color);
    let font = egui::FontId::proportional(11.0);
    let cost = painter.text(
        pos2(x, rect.bottom() - 9.0),
        egui::Align2::LEFT_BOTTOM,
        fmt1(s.points_cost_fmt, g.dist),
        font.clone(),
        skin().text_faint,
    );
    if other.abs() >= 0.05 {
        painter.text(
            pos2(cost.right(), rect.bottom() - 9.0),
            egui::Align2::LEFT_BOTTOM,
            format!("  ·  {} {other_label}", signed_pct(other)),
            font,
            gain_color(other).gamma_multiply(0.85),
        );
    }
    resp.on_hover_text(s.power_row_tip)
}

/// The best paths for defence, for the Defence tab.
pub(super) fn best_defence(p: &NodePower, n: usize) -> Vec<&NodeGain> {
    best(p, |g| gains(g, &p.base).1 / g.dist.max(1) as f64, n)
}
