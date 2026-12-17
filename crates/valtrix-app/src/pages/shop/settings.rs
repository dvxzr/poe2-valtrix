//! Settings card for the shared, opt-in game log reading (`config.general.client_log`)
//! plus the trade history's maintenance actions.

use egui::{RichText, Ui};

use super::strings::st;
use crate::app::ValtrixApp;
use crate::i18n::fmt1;
use crate::pages::settings::{hint, hint_color, row, settings_card};
use crate::theme::*;
use crate::widgets::*;

impl ValtrixApp {
    /// "Game log (Client.txt)" card on the Settings page. Edits `self.cfg`; the caller
    /// saves changes.
    pub(crate) fn client_log_settings(&mut self, ui: &mut Ui) {
        let s = st(self.cfg.general.language);
        let status = self.shop.service().status();
        let btn_paste = self.t().btn_paste;
        settings_card(ui, s.s_title, |ui| {
            let log = &mut self.cfg.general.client_log;
            row(ui, s.s_enable, |ui| {
                toggle(ui, &mut log.enabled, "");
            });
            hint(ui, s.s_enable_hint);
            ui.add_space(4.0);
            row(ui, s.s_path, |ui| {
                ui.add_enabled_ui(log.enabled, |ui| {
                    // Leave room for the buttons: the card never grows wider.
                    let reserve = if log.path.is_empty() { 210.0 } else { 280.0 };
                    let w = (ui.available_width() - reserve).clamp(140.0, 300.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut log.path)
                            .hint_text(s.s_path_auto)
                            .desired_width(w)
                            .margin(egui::vec2(10.0, 6.0)),
                    );
                    if let Some(p) = paste_button(ui, btn_paste) {
                        log.path = p.trim_matches('"').to_owned();
                    }
                    if ghost_button(ui, s.s_detect).clicked()
                        && let Some(p) = valtrix_clientlog::detect()
                    {
                        log.path = p.display().to_string();
                    }
                    if !log.path.is_empty() && ghost_button(ui, s.s_auto).clicked() {
                        log.path.clear();
                    }
                });
            });
            if log.enabled {
                match (&status.path, &status.error) {
                    (Some(p), None) => hint_color(ui, &fmt1(s.s_found_fmt, p.display()), OK),
                    (Some(p), Some(_)) => hint_color(ui, &fmt1(s.s_missing_fmt, p.display()), WARN),
                    (None, _) if status.enabled => hint_color(ui, s.s_detected_none, WARN),
                    _ => {}
                }
            }
            ui.add_space(4.0);
            row(ui, s.s_history, |ui| {
                ui.add_enabled_ui(log.enabled && status.path.is_some(), |ui| {
                    if ghost_button(ui, s.s_reimport).clicked() {
                        self.shop.service().reimport();
                    }
                });
                let id = ui.make_persistent_id("shop-clear-confirm");
                let armed = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                let label = if armed { s.s_clear_confirm } else { s.s_clear };
                let r = ghost_button(ui, label);
                if r.clicked() {
                    if armed {
                        self.shop.service().clear();
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(id, !armed));
                } else if armed && !r.hovered() && ui.input(|i| i.pointer.any_click()) {
                    ui.ctx().data_mut(|d| d.insert_temp(id, false));
                }
            });
            hint(ui, s.s_reimport_hint);
            ui.horizontal(|ui| {
                ui.add_space(238.0);
                ui.label(
                    RichText::new(fmt1(
                        s.s_store_fmt,
                        self.paths.data_dir.join("shop").join("history.json").display(),
                    ))
                    .size(11.0)
                    .color(skin().text_faint),
                );
            });
        });
    }
}
