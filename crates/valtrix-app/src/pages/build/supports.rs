//! Supports tab: for one skill, what each socketed support gem adds (the skill without
//! it) and what each compatible support would add, from the embedded Path of
//! Building engine. A skill takes up to five supports; when all five are there, the
//! candidates are shown against the weakest one.

use std::sync::Arc;

use egui::{Align, CornerRadius, Layout, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use valtrix_build::{Character, Gem, SkillGroup};
use valtrix_core::config::Language;
use valtrix_pobcalc::SupportRank;

use super::engine::{gain_color, pct_change, signed_pct};
use super::power::running;
use super::strings::Bt;
use super::*;
use crate::engine::{EngineService, Poll};
use crate::icons::Icons;

/// Supports a skill can hold.
const MAX_SUPPORTS: usize = 5;
/// Candidates listed.
const SHOWN: usize = 12;

/// The skill's name: its active gem, else the group's label.
fn skill_name(g: &SkillGroup) -> String {
    g.gems
        .iter()
        .find(|x| !x.support)
        .map(|x| crate::game_text::gem(&x.name).to_owned())
        .unwrap_or_else(|| g.label.clone())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    ui: &mut Ui,
    s: &Bt,
    lang: Language,
    icons: &Icons,
    svc: &EngineService,
    xml: &Arc<str>,
    ch: &Character,
    selected: &mut Option<usize>,
) {
    // Skills with an active gem, the strongest first.
    let mut groups: Vec<&SkillGroup> = ch
        .skills
        .iter()
        .filter(|g| g.pob_index > 0 && g.gems.iter().any(|x| !x.support))
        .collect();
    groups.sort_by(|a, b| {
        let d = |g: &SkillGroup| super::gems::total_dps(g).unwrap_or(0.0);
        d(b).total_cmp(&d(a))
    });
    if groups.is_empty() {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(s.sup_no_skills).size(12.0).color(skin().text_faint));
        });
        return;
    }
    if selected.is_none_or(|i| !groups.iter().any(|g| g.pob_index == i)) {
        *selected = Some(groups[0].pob_index);
    }
    let sel = selected.unwrap_or(groups[0].pob_index);

    let gap = 12.0;
    let wide = ui.available_width() > 760.0;
    let list_w = if wide { 260.0 } else { ui.available_width() };
    let pick = |ui: &mut Ui, selected: &mut Option<usize>| {
        ui.set_width(list_w);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            caption(ui, s.sup_skills);
            ui.add_space(6.0);
            for g in &groups {
                let dps = super::gems::total_dps(g);
                if skill_row(ui, &skill_name(g), dps, lang, g.pob_index == sel).clicked() {
                    *selected = Some(g.pob_index);
                }
            }
        });
    };
    let group = groups.iter().find(|g| g.pob_index == sel).copied();
    let body = |ui: &mut Ui| {
        ui.set_width(if wide { ui.available_width() } else { list_w });
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            let name = group.map(skill_name).unwrap_or_default();
            ui.horizontal(|ui| {
                caption(ui, &fmt1(s.sup_title_fmt, name));
            });
            ui.label(RichText::new(s.sup_hint).size(11.5).color(skin().text_faint));
            ui.add_space(10.0);
            match svc.supports(xml, sel) {
                Poll::Waiting => running(ui, s.sup_running),
                Poll::Failed(e) => {
                    ui.label(RichText::new(fmt1(s.engine_failed_fmt, e)).size(12.0).color(DANGER));
                }
                Poll::Ready(r) => ranking(ui, s, icons, &r),
            }
        });
    };
    if wide {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(|ui| pick(ui, selected));
            ui.vertical(body);
        });
    } else {
        pick(ui, selected);
        ui.add_space(gap);
        body(ui);
    }
}

fn ranking(ui: &mut Ui, s: &Bt, icons: &Icons, r: &SupportRank) {
    if r.base.dps <= 0.0 {
        ui.label(RichText::new(s.sup_no_damage).size(12.0).color(skin().text_faint));
        return;
    }
    // What each socketed support adds: the skill's damage over the damage without it.
    let mut current: Vec<(String, f64)> = r
        .current
        .iter()
        .map(|c| {
            let without = c.stats.dps;
            let adds = if without > 0.0 {
                (r.base.dps / without - 1.0) * 100.0
            } else {
                100.0
            };
            (c.name.clone(), adds)
        })
        .collect();
    current.sort_by(|a, b| b.1.total_cmp(&a.1));
    let full = r.supports >= MAX_SUPPORTS;
    let weakest = current.last().cloned();

    ui.label(sb(fmt2(s.sup_now_fmt, r.supports, MAX_SUPPORTS).to_uppercase(), 10.5).color(skin().text_faint));
    ui.add_space(4.0);
    if current.is_empty() {
        ui.label(RichText::new(s.sup_none_socketed).size(12.0).color(skin().text_faint));
    }
    for (i, (name, adds)) in current.iter().enumerate() {
        let note = (full && i + 1 == current.len()).then_some(s.sup_weakest);
        gem_row(ui, icons, name, *adds, note, ("cur", i));
    }
    ui.add_space(10.0);
    ui.label(sb(s.sup_best.to_uppercase(), 10.5).color(skin().text_faint));
    ui.add_space(4.0);
    let mut cands: Vec<(String, f64)> = r
        .candidates
        .iter()
        .filter_map(|c| pct_change(c.stats.dps, r.base.dps).map(|p| (c.name.clone(), p)))
        .filter(|(_, p)| *p > 0.05)
        .collect();
    cands.sort_by(|a, b| b.1.total_cmp(&a.1));
    if cands.is_empty() {
        ui.label(RichText::new(s.sup_no_better).size(12.0).color(skin().text_faint));
    }
    for (i, (name, gain)) in cands.iter().take(SHOWN).enumerate() {
        // With five supports a new one replaces the weakest: about the gain over it.
        let note = match (&weakest, full) {
            (Some((w, w_adds)), true) => {
                let net = ((1.0 + gain / 100.0) / (1.0 + w_adds / 100.0) - 1.0) * 100.0;
                Some(fmt2(s.sup_instead_fmt, crate::game_text::gem(w), signed_pct(net)))
            }
            _ => None,
        };
        gem_row(ui, icons, name, *gain, note.as_deref(), ("cand", i));
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new(fmt1(s.sup_checked_fmt, r.candidates.len()))
            .size(11.0)
            .color(skin().text_faint),
    );
}

/// A support gem with its icon, name and damage change.
fn gem_row(ui: &mut Ui, icons: &Icons, name: &str, gain: f64, note: Option<&str>, id: (&str, usize)) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let resp = ui.interact(rect, ui.make_persistent_id(id), Sense::hover()).union(resp);
    if !ui.is_rect_visible(rect) {
        return;
    }
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect(
        rect.shrink2(vec2(0.0, 1.5)),
        CornerRadius::same(R_SM),
        lerp_color(skin().bg1, skin().bg3, h * 0.6),
        Stroke::new(1.0, skin().border_soft),
        StrokeKind::Inside,
    );
    let gem = Gem {
        name: name.to_owned(),
        gem_id: String::new(),
        skill_id: String::new(),
        level: None,
        quality: None,
        support: true,
        icon: None,
    };
    let info = valtrix_build::data::gems().find("", "", name);
    let ir = egui::Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(20.0, 20.0));
    super::gems::gem_picture(ui, ir, icons, &gem, info, false);
    let value = ui
        .painter()
        .layout_no_wrap(signed_pct(gain), semibold(13.0), gain_color(gain));
    let vx = rect.right() - 10.0 - value.size().x;
    let x = ir.right() + 8.0;
    let note_g = note.map(|n| {
        ui.painter()
            .layout_no_wrap(n.to_owned(), egui::FontId::proportional(10.5), skin().text_faint)
    });
    let note_w = note_g.as_ref().map_or(0.0, |g| g.size().x + 10.0);
    let name_g = truncated(
        ui,
        crate::game_text::gem(name),
        semibold(12.5),
        skin().text,
        (vx - 10.0 - note_w - x).max(40.0),
    );
    let p = ui.painter();
    let name_w = name_g.size().x;
    p.galley(pos2(x, rect.center().y - name_g.size().y / 2.0), name_g, skin().text);
    if let Some(g) = note_g {
        p.galley(
            pos2(x + name_w + 10.0, rect.center().y - g.size().y / 2.0),
            g,
            skin().text_faint,
        );
    }
    p.galley(
        pos2(vx, rect.center().y - value.size().y / 2.0),
        value,
        gain_color(gain),
    );
}

/// A skill in the list: name and damage.
fn skill_row(ui: &mut Ui, name: &str, dps: Option<f64>, _lang: Language, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let t = anim(ui.ctx(), resp.id.with("sel"), selected, 0.16);
    let p = ui.painter();
    if t > 0.0 || h > 0.0 {
        p.rect_filled(
            rect,
            CornerRadius::same(R_SM),
            lerp_color(skin().bg3.gamma_multiply(h), accent().gamma_multiply(0.12), t),
        );
    }
    let color = lerp_color(skin().text_dim, skin().text, t.max(h));
    let dps_text = dps.filter(|v| *v > 0.0).map(compact).unwrap_or_else(|| "—".into());
    let dg = p.layout_no_wrap(dps_text, semibold(11.5), skin().text_faint);
    let vx = rect.right() - 8.0 - dg.size().x;
    let name_g = truncated(ui, name, semibold(12.5), color, vx - 8.0 - (rect.left() + 10.0));
    let p = ui.painter();
    p.galley(
        pos2(rect.left() + 10.0, rect.center().y - name_g.size().y / 2.0),
        name_g,
        color,
    );
    p.galley(pos2(vx, rect.center().y - dg.size().y / 2.0), dg, skin().text_faint);
    let _ = Layout::left_to_right(Align::Center);
    resp
}
