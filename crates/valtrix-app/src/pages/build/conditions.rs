//! Conditions tab: Path of Building's calculation options for the build (is the enemy a
//! boss, charges, Onslaught, enemy ailments…) as switches. A change recalculates the
//! skills, defences and passives with the embedded engine; the build file is not
//! changed and the changes last for the session. The common options have names in the
//! interface language; the others are listed with Path of Building's (English) labels.

use std::sync::Arc;

use egui::{Align, Layout, Ui};
use valtrix_build::Character;
use valtrix_core::config::Language;
use valtrix_pobcalc::{ConfigOption, ConfigValue};

use super::engine::{gain_color, pct_change, signed_pct};
use super::power::running;
use super::strings::Bt;
use super::*;
use crate::engine::{EngineService, Poll};

/// The common options, in this order, with their names.
fn common(s: &Bt) -> [(&'static str, &'static str); 17] {
    [
        ("enemyIsBoss", s.cond_boss),
        ("usePowerCharges", s.cond_power),
        ("useFrenzyCharges", s.cond_frenzy),
        ("useEnduranceCharges", s.cond_endurance),
        ("buffOnslaught", s.cond_onslaught),
        ("conditionFullLife", s.cond_full_life),
        ("conditionLowLife", s.cond_low_life),
        ("conditionEnemyShocked", s.cond_shocked),
        ("conditionEnemyElectrocuted", s.cond_electrocuted),
        ("conditionEnemyIgnited", s.cond_ignited),
        ("conditionEnemyChilled", s.cond_chilled),
        ("conditionEnemyFrozen", s.cond_frozen),
        ("conditionEnemyPoisoned", s.cond_poisoned),
        ("conditionEnemyBleeding", s.cond_bleeding),
        ("conditionEnemyArmourBroken", s.cond_armour_broken),
        ("conditionEnemyHeavyStunned", s.cond_heavy_stunned),
        ("conditionEnemyDazed", s.cond_dazed),
    ]
}

/// Names of the boss list's values.
fn boss_label(s: &Bt, val: &str) -> Option<&'static str> {
    Some(match val {
        "None" => s.boss_none,
        "Boss" => s.boss_standard,
        "Pinnacle" => s.boss_pinnacle,
        "Uber" => s.boss_uber,
        _ => return None,
    })
}

pub(super) fn show(ui: &mut Ui, s: &Bt, lang: Language, svc: &EngineService, xml: &Arc<str>, _ch: &Character) {
    let changes = svc.config_changes(xml);
    // What the changes do to the main skill and the defences.
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            caption(ui, s.cond_title);
            if !changes.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, s.cond_reset).clicked() {
                        svc.reset_config(xml);
                    }
                });
            }
        });
        ui.label(RichText::new(s.cond_hint).size(11.5).color(skin().text_faint));
        ui.add_space(8.0);
        match (svc.defence_plain(xml), svc.defence(xml)) {
            (Poll::Ready(a), Poll::Ready(b)) => {
                ui.horizontal(|ui| {
                    effect(
                        ui,
                        s.cond_main_dps,
                        compact(b.stats.dps),
                        pct_change(b.stats.dps, a.stats.dps),
                    );
                    ui.add_space(24.0);
                    effect(
                        ui,
                        s.ehp,
                        group_int(b.stats.ehp, lang),
                        pct_change(b.stats.ehp, a.stats.ehp),
                    );
                });
            }
            (Poll::Failed(e), _) | (_, Poll::Failed(e)) => {
                ui.label(RichText::new(fmt1(s.engine_failed_fmt, e)).size(12.0).color(DANGER));
            }
            _ => running(ui, s.cond_running),
        }
    });
    ui.add_space(12.0);

    let options = match svc.config(xml) {
        Poll::Ready(o) => o,
        Poll::Waiting => {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                running(ui, s.cond_running);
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
    let common = common(s);
    let changed = |var: &str| changes.iter().any(|(v, _)| v == var);

    card(ui, |ui| {
        ui.set_width(ui.available_width());
        caption(ui, s.cond_common);
        ui.add_space(8.0);
        let cols = if ui.available_width() > 640.0 { 2 } else { 1 };
        let list: Vec<(&ConfigOption, &str)> = common
            .iter()
            .filter_map(|(var, label)| options.iter().find(|o| o.var == *var).map(|o| (o, *label)))
            .collect();
        if list.is_empty() {
            ui.label(RichText::new(s.cond_none).size(12.0).color(skin().text_faint));
        }
        egui::Grid::new("cond-common")
            .num_columns(cols)
            .spacing(vec2(24.0, 10.0))
            .min_col_width((ui.available_width() - 24.0 * (cols as f32 - 1.0)) / cols as f32)
            .show(ui, |ui| {
                for (i, (o, label)) in list.iter().enumerate() {
                    option(ui, s, svc, xml, o, label, changed(&o.var));
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    });
    ui.add_space(12.0);

    let others: Vec<&ConfigOption> = options
        .iter()
        .filter(|o| !common.iter().any(|(v, _)| *v == o.var))
        .collect();
    if !others.is_empty() {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            section(
                ui,
                "build-cond-others",
                s.cond_others,
                Some(others.len().to_string()),
                false,
                |ui| {
                    ui.label(RichText::new(s.cond_others_hint).size(11.5).color(skin().text_faint));
                    ui.add_space(6.0);
                    let mut last = "";
                    for o in others {
                        if o.section != last {
                            last = &o.section;
                            ui.add_space(6.0);
                            ui.label(sb(o.section.to_uppercase(), 10.0).color(skin().text_faint));
                        }
                        option(ui, s, svc, xml, o, &o.label, changed(&o.var));
                    }
                },
            );
        });
    }
}

/// A number with its change against the build's own options.
fn effect(ui: &mut Ui, label: &str, value: String, change: Option<f64>) {
    ui.vertical(|ui| {
        ui.label(sb(label.to_uppercase(), 10.5).color(skin().text_faint));
        ui.horizontal(|ui| {
            ui.label(sb(value, 20.0).color(skin().text));
            if let Some(c) = change.filter(|c| c.abs() >= 0.05) {
                ui.label(sb(signed_pct(c), 13.0).color(gain_color(c)));
            }
        });
    });
}

/// One option: a switch, or a list as a dropdown.
fn option(ui: &mut Ui, s: &Bt, svc: &EngineService, xml: &Arc<str>, o: &ConfigOption, label: &str, changed: bool) {
    ui.horizontal(|ui| {
        if o.kind == "check" {
            let mut on = o.on;
            if toggle(ui, &mut on, label).changed() {
                svc.set_config(xml, &o.var, Some(ConfigValue::Check(on)));
            }
        } else {
            ui.label(RichText::new(label).size(12.5).color(skin().text));
            let shown = |val: &str| -> String {
                if o.var == "enemyIsBoss"
                    && let Some(l) = boss_label(s, val)
                {
                    return l.to_owned();
                }
                o.options
                    .iter()
                    .find(|c| c.val == val)
                    .map_or_else(|| val.to_owned(), |c| c.label.clone())
            };
            let mut value = o.value.clone();
            let choices: Vec<(String, String)> = o.options.iter().map(|c| (c.val.clone(), shown(&c.val))).collect();
            egui::ComboBox::from_id_salt(("cond", &o.var))
                .selected_text(shown(&o.value))
                .show_ui(ui, |ui| {
                    for (val, text) in &choices {
                        ui.selectable_value(&mut value, val.clone(), text);
                    }
                });
            if value != o.value {
                svc.set_config(xml, &o.var, Some(ConfigValue::List(value)));
            }
        }
        if changed {
            ui.label(RichText::new("●").size(10.0).color(WARN))
                .on_hover_text(s.cond_changed_one);
        }
    });
}
