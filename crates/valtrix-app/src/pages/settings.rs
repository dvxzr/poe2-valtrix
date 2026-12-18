//! Settings page. Edits `self.cfg`; changes apply immediately and are saved
//! to TOML after a short idle delay.

use egui::{RichText, Slider, Ui};
use valtrix_core::config::{
    AppearanceConfig, CopyMode, DisplayCurrency, GlowPreset, Language, NetworkMode, OverlayAnchor, OverlayStyle,
    ThemeId, to_hex,
};
use valtrix_poe_data::trade_data::{LEAGUES, latest_league};

use valtrix_pricecheck::currency::Currency;

use crate::app::ValtrixApp;
use crate::i18n::{data_lang, fmt1};
use crate::shared::lock;
use crate::theme::*;
use crate::widgets::*;

impl ValtrixApp {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui) {
        let t = self.t();
        ui.label(sb(t.settings_title, 26.0));
        ui.add_space(14.0);
        let before = self.cfg.clone();
        ui.set_max_width(720.0);

        settings_card(ui, t.safety_title, |ui| {
            ui.label(RichText::new(t.safety_text).color(skin().text_dim));
        });

        settings_card(ui, t.s_general, |ui| {
            row(ui, t.s_language, |ui| {
                // Each language by its own name; a dropdown, eight do not fit a segmented control.
                let options: Vec<(Language, String)> =
                    Language::ALL.iter().map(|l| (*l, l.native_name().to_owned())).collect();
                dropdown(ui, "language", 200.0, &mut self.cfg.general.language, &options);
            });
            hint(ui, t.s_language_hint);
            row(ui, t.s_account, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.cfg.build.account)
                        .hint_text(t.build_account_hint)
                        .desired_width(240.0)
                        .margin(egui::vec2(10.0, 6.0)),
                );
                let pasted = paste_button(ui, t.btn_paste);
                if let Some(text) = &pasted {
                    self.cfg.build.account = text.clone();
                }
                // A pasted poe.ninja profile link becomes `Name#1234`.
                if (r.changed() || pasted.is_some())
                    && self.cfg.build.account.contains("poe.ninja/")
                    && let Some(link) = valtrix_build::profile::parse_link(&self.cfg.build.account)
                {
                    self.cfg.build.account = valtrix_build::profile::account_display(&link.account);
                    if let Some(c) = link.character {
                        self.cfg.build.character = c;
                    }
                }
            });
            hint(ui, t.s_account_hint);
            row(ui, t.s_autostart, |ui| {
                ui.add_enabled_ui(false, |ui| toggle(ui, &mut self.cfg.general.autostart, t.s_not_yet));
            });
            row(ui, t.s_close_to_tray, |ui| {
                toggle(ui, &mut self.cfg.general.close_to_tray, "");
            });
            row(ui, t.s_start_minimized, |ui| {
                toggle(ui, &mut self.cfg.general.start_minimized, "");
            });
            hint(ui, t.s_tray_hint);
        });

        // The module's own settings live on its page: point there.
        settings_card(ui, t.feat_price_check, |ui| {
            ui.label(RichText::new(t.s_pc_link_hint).color(skin().text_dim));
            ui.add_space(6.0);
            if ghost_button(ui, t.s_pc_link).clicked() {
                self.page = crate::app::Page::PriceCheck;
                self.pc_settings = true;
            }
        });

        self.updates_settings(ui);

        self.client_log_settings(ui);

        settings_card(ui, t.s_appearance, |ui| self.appearance_settings(ui));

        settings_card(ui, t.s_network, |ui| {
            row(ui, t.s_network_mode, |ui| {
                segmented(
                    ui,
                    &mut self.cfg.network.mode,
                    &[
                        (NetworkMode::Economy, t.mode_economy),
                        (NetworkMode::Standard, t.mode_standard),
                    ],
                );
            });
            hint(ui, t.mode_hint);
            row(ui, t.s_user_agent, |ui| {
                ui.label(
                    RichText::new(self.cfg.user_agent())
                        .monospace()
                        .size(12.0)
                        .color(skin().text_dim),
                );
            });
        });

        settings_card(ui, t.s_data, |ui| {
            row(ui, t.s_cache, |ui| {
                if confirm_button(ui, "clear-cache", t.s_clear_cache, t.s_clear_sure, t.s_cleared) {
                    self.clear_cache();
                }
            });
            row(ui, t.s_history, |ui| {
                if confirm_button(ui, "clear-history", t.s_clear_history, t.s_clear_sure, t.s_cleared) {
                    self.clear_history();
                }
            });
            hint(ui, t.s_data_hint);
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new(t.settings_file).size(12.0).color(skin().text_faint));
            ui.label(
                RichText::new(self.paths.config_file().display().to_string())
                    .monospace()
                    .size(11.5)
                    .color(skin().text_faint),
            );
        });

        if self.cfg != before {
            self.mark_config_changed();
        }
    }

    /// Settings → Data → Clear cache: poe.ninja data and icons, the dashboard's log
    /// statistics. Never the game's files, the config, the build library or our logs.
    fn clear_cache(&mut self) {
        let cache = self.paths.data_dir.join("cache");
        for dir in ["ninja", "ninja-icons"] {
            let path = cache.join(dir);
            if let Err(e) = std::fs::remove_dir_all(&path)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!("clearing {}: {e}", path.display());
            }
        }
        let activity = cache.join("activity.json");
        if let Err(e) = std::fs::remove_file(&activity)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!("clearing {}: {e}", activity.display());
        }
        tracing::info!("cache cleared");
    }

    /// Settings → Data → Clear history: price checks and Shop trades.
    fn clear_history(&mut self) {
        lock(&self.shared).history.clear();
        self.dashboard.clear_checks();
        self.shop.service().clear();
        tracing::info!("history cleared");
    }

    /// Price Checker settings, shown in the Price Checker page's "Settings" sub-tab:
    /// hotkey & copying, estimate & search, overlay.
    pub(crate) fn price_check_settings(&mut self, ui: &mut Ui) {
        let t = self.t();
        let before = self.cfg.clone();
        ui.set_max_width(720.0);

        settings_card(ui, t.s_hotkeys, |ui| {
            row(ui, t.s_hotkey_price, |ui| {
                if self.capturing_hotkey {
                    status_pill(ui, t.hotkey_press_prompt, accent());
                } else {
                    kbd(ui, &self.cfg.hotkeys.price_check);
                    if ghost_button(ui, t.btn_change).clicked() {
                        self.capturing_hotkey = true;
                    }
                }
            });
            hint_color(ui, t.s_hotkey_game_note, WARN);
            ui.add_space(8.0);
            caption(ui, t.s_copy_mode);
            for (mode, title, hint) in [
                (CopyMode::CtrlAltC, t.copy_ctrl_alt_c, Some(t.copy_ctrl_alt_c_hint)),
                (CopyMode::CtrlC, t.copy_ctrl_c, None),
                (CopyMode::ClipboardOnly, t.copy_none, Some(t.copy_none_hint)),
            ] {
                ui.radio_value(&mut self.cfg.price_check.copy_mode, mode, title);
                if let Some(h) = hint {
                    ui.indent(title, |ui| {
                        ui.label(RichText::new(h).size(12.0).color(skin().text_faint))
                    });
                }
            }
            ui.add_space(6.0);
            toggle(ui, &mut self.cfg.price_check.restore_clipboard, t.s_restore_clipboard);
            ui.add_space(6.0);
            toggle(
                ui,
                &mut self.cfg.price_check.open_trade_when_limited,
                t.s_open_trade_limited,
            );
            hint(ui, t.s_open_trade_limited_hint);
        });

        settings_card(ui, t.s_search, |ui| {
            ui.label(RichText::new(t.s_search_hint).size(12.0).color(skin().text_faint));
            ui.add_space(4.0);
            row(ui, t.s_source, |ui| {
                ui.vertical(|ui| {
                    ui.radio_value(&mut self.cfg.price_check.demo_mode, false, t.source_trade);
                    ui.radio_value(&mut self.cfg.price_check.demo_mode, true, t.source_demo);
                });
            });
            if !self.cfg.price_check.demo_mode {
                hint(ui, t.source_trade_hint);
            }
            self.league_row(ui);
            row(ui, t.s_min_roll_damage, |ui| {
                pct_slider(ui, &mut self.cfg.price_check.damage_defence_pct);
            });
            row(ui, t.s_min_roll_core, |ui| {
                pct_slider(ui, &mut self.cfg.price_check.core_stat_pct);
            });
            row(ui, t.s_max_age, |ui| {
                let ages: Vec<(u32, String)> = [1u32, 3, 7, 14, 30, 60]
                    .into_iter()
                    .map(|d| (d, fmt1(t.days_fmt, d)))
                    .collect();
                dropdown(
                    ui,
                    "max-age",
                    120.0,
                    &mut self.cfg.price_check.max_listing_age_days,
                    &ages,
                );
            });
            row(ui, t.s_display_currency, |ui| {
                segmented(
                    ui,
                    &mut self.cfg.price_check.display_currency,
                    &[
                        (DisplayCurrency::Auto, t.cur_auto),
                        (DisplayCurrency::Exalted, Currency::Exalted.short()),
                        (DisplayCurrency::Chaos, Currency::Chaos.short()),
                        (DisplayCurrency::Divine, Currency::Divine.short()),
                    ],
                );
            });
        });

        settings_card(ui, t.s_overlay, |ui| {
            row(ui, t.s_overlay_style, |ui| {
                segmented(
                    ui,
                    &mut self.cfg.overlay.style,
                    &[
                        (OverlayStyle::Detailed, t.style_detailed),
                        (OverlayStyle::Compact, t.style_compact),
                    ],
                );
            });
            hint(ui, t.s_overlay_style_hint);
            toggle(ui, &mut self.cfg.price_check.show_estimate, t.s_show_estimate);
            hint(ui, t.s_show_estimate_hint);
            row(ui, t.s_anchor, |ui| {
                segmented(
                    ui,
                    &mut self.cfg.overlay.anchor,
                    &[
                        (OverlayAnchor::Center, t.anchor_center),
                        (OverlayAnchor::Cursor, t.anchor_cursor),
                        (OverlayAnchor::Fixed, t.anchor_fixed),
                    ],
                );
            });
            if self.cfg.overlay.anchor == OverlayAnchor::Fixed {
                row(ui, "X / Y", |ui| {
                    ui.add(egui::DragValue::new(&mut self.cfg.overlay.fixed_pos[0]).range(0.0..=7680.0));
                    ui.add(egui::DragValue::new(&mut self.cfg.overlay.fixed_pos[1]).range(0.0..=4320.0));
                });
            }
            row(ui, t.s_scale, |ui| {
                ui.add(
                    Slider::new(&mut self.cfg.overlay.scale, 0.8..=1.4)
                        .step_by(0.05)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                );
            });
            row(ui, t.s_width, |ui| {
                ui.add(
                    Slider::new(&mut self.cfg.overlay.width, 380.0..=560.0)
                        .step_by(10.0)
                        .suffix(" px"),
                );
            });
        });

        if self.capturing_hotkey {
            self.capture_hotkey_input(ui);
        }
        if self.cfg != before {
            self.mark_config_changed();
        }
    }

    fn league_row(&mut self, ui: &mut Ui) {
        let t = self.t();
        let lang = data_lang(self.cfg.general.language);
        let league = &mut self.cfg.price_check.league;
        let known = league.is_empty() || LEAGUES.iter().any(|l| l.id == league.as_str());
        let latest = fmt1(t.s_league_latest_fmt, latest_league().name(lang));
        // Choice: "" = latest, a known league id, or "\u{0}custom" for free text.
        const CUSTOM: &str = "\u{0}custom";
        let mut choice: String = if league.is_empty() {
            String::new()
        } else if self.league_custom || !known {
            CUSTOM.to_owned()
        } else {
            league.clone()
        };
        let mut options: Vec<(String, String)> = vec![(String::new(), latest)];
        options.extend(LEAGUES.iter().map(|l| (l.id.to_owned(), l.name(lang).to_owned())));
        options.push((CUSTOM.to_owned(), t.s_league_custom.to_owned()));
        row(ui, t.s_league, |ui| {
            if dropdown(ui, "league", 250.0, &mut choice, &options).changed() {
                if choice == CUSTOM {
                    self.league_custom = true;
                } else {
                    *league = choice.clone();
                    self.league_custom = false;
                }
            }
            if self.league_custom || !known {
                ui.add(
                    egui::TextEdit::singleline(league)
                        .desired_width(170.0)
                        .hint_text("League id"),
                );
            }
        });
        hint(ui, t.s_league_hint);
    }

    fn appearance_settings(&mut self, ui: &mut Ui) {
        let t = self.t();
        let a = &mut self.cfg.appearance;
        caption(ui, t.s_theme);
        ui.add_space(2.0);
        for (label, neon) in [(t.s_theme_neon, true), (t.s_theme_calm, false)] {
            ui.label(RichText::new(label).size(11.5).color(skin().text_faint));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                for (i, theme) in ThemeId::ALL.into_iter().enumerate() {
                    if theme.neon() == neon && theme_tile(ui, t.theme_names[i], theme, a.theme == theme).clicked() {
                        a.set_theme(theme);
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);

        let neon = a.theme.neon();
        caption(ui, if neon { t.s_glow_color } else { t.s_accent });
        ui.add_space(2.0);
        if neon {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                for (i, preset) in GlowPreset::ALL.into_iter().enumerate() {
                    let colors = preset.colors().unwrap_or_else(|| {
                        AppearanceConfig {
                            glow_preset: GlowPreset::Custom,
                            ..a.clone()
                        }
                        .colors()
                    });
                    if glow_swatch(ui, t.glow_presets[i], colors, a.glow_preset == preset).clicked() {
                        a.glow_preset = preset;
                    }
                }
            });
            ui.add_space(6.0);
        }
        let (mut c0, mut c1) = a.colors();
        row(ui, t.s_glow_primary, |ui| {
            let r0 = egui::color_picker::color_edit_button_srgb(ui, &mut c0);
            ui.label(
                RichText::new(to_hex(c0))
                    .monospace()
                    .size(12.0)
                    .color(skin().text_faint),
            );
            ui.add_space(14.0);
            ui.label(RichText::new(t.s_glow_secondary).color(skin().text_dim));
            let r1 = egui::color_picker::color_edit_button_srgb(ui, &mut c1);
            ui.label(
                RichText::new(to_hex(c1))
                    .monospace()
                    .size(12.0)
                    .color(skin().text_faint),
            );
            if r0.changed() || r1.changed() {
                a.glow_preset = GlowPreset::Custom;
                a.custom_primary = to_hex(c0);
                a.custom_secondary = to_hex(c1);
            }
        });
        if neon {
            row(ui, t.s_glow_intensity, |ui| {
                ui.add(
                    Slider::new(&mut a.glow_intensity, 0.0..=1.5)
                        .step_by(0.05)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                );
            });
        }
        hint(ui, t.s_glow_hint);
        ui.add_space(8.0);

        // Live preview built from the real widgets (they read the runtime palette).
        caption(ui, t.s_glow_preview);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            let top = ui.max_rect();
            let line = egui::Rect::from_min_max(
                egui::pos2(top.left() + 24.0, top.top() - 11.0),
                egui::pos2(top.right() - 24.0, top.top() - 9.5),
            );
            light_bar(ui.painter(), line, accent(), accent2(), 0.0, 12.0, 1.0);
            ui.horizontal(|ui| {
                let _ = primary_button(ui, t.btn_refresh);
                let _ = ghost_button(ui, t.btn_change);
                status_pill(ui, t.status_instant, accent());
                let mut on = true;
                toggle(ui, &mut on, "");
            });
            ui.add_space(4.0);
            range_bar(ui, 8.0, 12.0, 19.0, Some(11.0), accent());
        });
        ui.add_space(6.0);
        if *a != AppearanceConfig::default() && ghost_button(ui, t.btn_reset_default).clicked() {
            *a = AppearanceConfig::default();
        }
    }

    /// Reads the next key combination pressed inside the hub window.
    fn capture_hotkey_input(&mut self, ui: &mut Ui) {
        match crate::keys::record(ui) {
            Some(crate::keys::Recorded::Cancel) => self.capturing_hotkey = false,
            Some(crate::keys::Recorded::Combo(spec)) => {
                self.capturing_hotkey = false;
                self.apply_hotkey(&spec);
            }
            None => {}
        }
    }
}

pub(super) fn settings_card(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(sb(title, 15.0).color(skin().text));
        ui.add_space(8.0);
        add(ui);
    });
    ui.add_space(10.0);
}

pub(super) fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui(egui::vec2(230.0, 30.0), |ui| {
            ui.set_min_width(230.0);
            ui.set_max_width(230.0);
            // Long labels wrap instead of pushing the controls column right.
            ui.add(egui::Label::new(RichText::new(label).color(skin().text_dim)).wrap());
        });
        add(ui);
    });
}

/// Secondary explanation under a row, aligned with the controls column.
pub(super) fn hint(ui: &mut Ui, text: &str) {
    hint_color(ui, text, skin().text_faint);
}

pub(super) fn hint_color(ui: &mut Ui, text: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        ui.add_space(238.0);
        ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
    });
}

fn pct_slider(ui: &mut Ui, v: &mut f64) {
    ui.add(
        Slider::new(v, 0.5..=1.0)
            .step_by(0.01)
            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
    );
}

/// Theme tile: a miniature window in the theme's own colours (surfaces, card, accent
/// strip, text lines) plus its name. Painted with the theme's colours, not the active
/// ones, so every tile previews its own look.
fn theme_tile(ui: &mut Ui, name: &str, theme: ThemeId, selected: bool) -> egui::Response {
    use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, pos2, vec2};
    let sk = Skin::of(theme);
    let (c0, c1) = {
        let mut cfg = AppearanceConfig::default();
        cfg.set_theme(theme);
        let (a, b) = cfg.colors();
        (Color32::from_rgb(a[0], a[1], a[2]), Color32::from_rgb(b[0], b[1], b[2]))
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(132.0, 96.0), egui::Sense::click());
    let p = ui.painter();
    let hover = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let sel = anim(ui.ctx(), resp.id.with("s"), selected, 0.18);
    if sel > 0.0 {
        glow(p, rect, R_MD, c0, 0.6 * sel);
    }
    // Window.
    p.rect_filled(rect, R_MD, sk.bg1);
    let stroke = lerp_color(skin().border_soft, c0, sel.max(hover * 0.5));
    p.rect_stroke(rect, R_MD, Stroke::new(1.0 + sel, stroke), StrokeKind::Inside);
    // Sidebar.
    let side = Rect::from_min_max(
        rect.min + vec2(6.0, 6.0),
        pos2(rect.left() + 28.0, rect.bottom() - 28.0),
    );
    p.rect_filled(side, 4.0, sk.bg0);
    for k in 0..3 {
        let y = side.top() + 8.0 + k as f32 * 9.0;
        let c = if k == 0 { c0 } else { sk.text_faint };
        p.rect_filled(Rect::from_min_size(pos2(side.left() + 5.0, y), vec2(12.0, 3.0)), 1.5, c);
    }
    // Card with an accent strip and text lines.
    let card = Rect::from_min_max(
        pos2(side.right() + 6.0, rect.top() + 10.0),
        pos2(rect.right() - 6.0, rect.bottom() - 28.0),
    );
    p.rect(
        card,
        CornerRadius::same(5),
        sk.bg2,
        Stroke::new(1.0, sk.border_soft),
        StrokeKind::Inside,
    );
    let strip = Rect::from_min_max(
        pos2(card.left() + 8.0, card.top() - 1.0),
        pos2(card.right() - 8.0, card.top() + 1.0),
    );
    if theme.neon() {
        let mut mesh = egui::Mesh::default();
        for (pt, c) in [
            (strip.left_top(), c0),
            (strip.right_top(), c1),
            (strip.right_bottom(), c1),
            (strip.left_bottom(), c0),
        ] {
            mesh.colored_vertex(pt, c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        let bloom = Rect::from_min_max(strip.left_bottom(), pos2(strip.right(), strip.bottom() + 12.0));
        let mut b = egui::Mesh::default();
        let a = c0.gamma_multiply(0.35);
        let z = Color32::TRANSPARENT;
        for (pt, c) in [
            (bloom.left_top(), a),
            (bloom.right_top(), c1.gamma_multiply(0.35)),
            (bloom.right_bottom(), z),
            (bloom.left_bottom(), z),
        ] {
            b.colored_vertex(pt, c);
        }
        b.add_triangle(0, 1, 2);
        b.add_triangle(0, 2, 3);
        p.add(b);
        p.add(mesh);
    }
    let line = |y: f32, w: f32, c: Color32| {
        p.rect_filled(
            Rect::from_min_size(pos2(card.left() + 8.0, card.top() + y), vec2(w, 3.5)),
            1.75,
            c,
        );
    };
    line(10.0, 46.0, sk.text);
    line(19.0, 62.0, sk.text_dim);
    line(28.0, 38.0, sk.text_faint);
    let button = Rect::from_min_size(pos2(card.right() - 30.0, card.bottom() - 13.0), vec2(22.0, 7.0));
    p.rect_filled(button, 3.5, c0);
    // Name.
    p.text(
        pos2(rect.left() + 10.0, rect.bottom() - 14.0),
        egui::Align2::LEFT_CENTER,
        name,
        if selected {
            semibold(12.0)
        } else {
            egui::FontId::proportional(12.0)
        },
        if selected { skin().text } else { skin().text_dim },
    );
    if selected {
        p.circle_filled(pos2(rect.right() - 14.0, rect.bottom() - 14.0), 4.0, c0);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Preset tile: a small neon tube in the preset's colours plus its name.
fn glow_swatch(ui: &mut Ui, name: &str, (c0, c1): ([u8; 3], [u8; 3]), selected: bool) -> egui::Response {
    let (c0, c1) = (
        egui::Color32::from_rgb(c0[0], c0[1], c0[2]),
        egui::Color32::from_rgb(c1[0], c1[1], c1[2]),
    );
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(88.0, 62.0), egui::Sense::click());
    let p = ui.painter();
    let hover = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let sel = anim(ui.ctx(), resp.id.with("s"), selected, 0.18);
    let mid = lerp_color(c0, c1, 0.5);
    if sel > 0.0 {
        glow(p, rect, R_MD, mid, 0.7 * sel);
    }
    p.rect_filled(rect, R_MD, lerp_color(skin().bg2, skin().bg3, hover));
    let stroke = lerp_color(skin().border_soft, mid, sel.max(hover * 0.4));
    p.rect_stroke(
        rect,
        R_MD,
        egui::Stroke::new(1.0 + 0.5 * sel, stroke),
        egui::StrokeKind::Inside,
    );
    let tube = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 12.0, rect.top() + 20.0),
        egui::pos2(rect.right() - 12.0, rect.top() + 22.5),
    );
    light_bar(p, tube, c0, c1, 9.0, 9.0, 0.6 + 0.4 * sel.max(hover));
    p.text(
        egui::pos2(rect.center().x, rect.bottom() - 15.0),
        egui::Align2::CENTER_CENTER,
        name,
        if selected {
            semibold(12.0)
        } else {
            egui::FontId::proportional(12.0)
        },
        if selected { skin().text } else { skin().text_dim },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Two-click button: the first click arms it ("Sure?"), the second returns `true`;
/// clicking elsewhere disarms it. Shows `done` briefly afterwards.
fn confirm_button(ui: &mut Ui, key: &str, label: &str, sure: &str, done: &str) -> bool {
    let id = ui.make_persistent_id(key);
    let now = ui.input(|i| i.time);
    let (armed, done_at) = ui
        .ctx()
        .data(|d| d.get_temp::<(bool, f64)>(id).unwrap_or((false, f64::NEG_INFINITY)));
    let showing_done = now - done_at < 2.0;
    let text = if armed {
        sure
    } else if showing_done {
        done
    } else {
        label
    };
    let r = ghost_button(ui, text);
    let mut fire = false;
    if r.clicked() {
        if armed {
            fire = true;
            ui.ctx().data_mut(|d| d.insert_temp(id, (false, now)));
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
        } else {
            ui.ctx().data_mut(|d| d.insert_temp(id, (true, done_at)));
        }
    } else if armed && !r.hovered() && ui.input(|i| i.pointer.any_click()) {
        ui.ctx().data_mut(|d| d.insert_temp(id, (false, done_at)));
    }
    fire
}
