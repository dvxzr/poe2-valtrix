//! Trade history tab: summary tiles, filters and the list with an inline editor.

use egui::collapsing_header::CollapsingState;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};
use valtrix_clientlog::LogTime;
use valtrix_pricecheck::currency::{Currency, format_amount};
use valtrix_shop::{Direction, Kind, Price, Status, TradeEntry};

use super::ShopPage;
use super::strings::St;
use super::value::{Pic, Rates, bundled_currency, display};
use crate::game_text::item_line;
use crate::i18n::{fmt1, fmt2};
use crate::theme::*;
use crate::widgets::*;

const ROW_H: f32 = 58.0;
/// Purchases: a calm blue that reads on every theme (sales use `OK`).
const BOUGHT: Color32 = Color32::from_rgb(0x6c, 0xb6, 0xff);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DirFilter {
    #[default]
    All,
    Sold,
    Bought,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Period {
    #[default]
    All,
    Today,
    Week,
    Month,
}

/// Filters, the expanded row and its edit fields.
#[derive(Default)]
pub struct View {
    dir: DirFilter,
    period: Period,
    search: String,
    pub open: Option<String>,
    edit: Edit,
}

#[derive(Default)]
struct Edit {
    id: String,
    item: String,
    amount: String,
    currency: String,
    confirm_delete: bool,
}

enum Action {
    Toggle(String),
    SetStatus(String, Status),
    Save(String, String, Option<Price>),
    Delete(String),
}

pub fn show(ui: &mut Ui, page: &mut ShopPage, s: &St, league: &str) {
    let now = LogTime::now_local();
    sync_edit(page);
    let needle = page.view.search.trim().to_lowercase();
    let period = page.view.period;
    let base: Vec<usize> = page
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| in_period(e.time, now, period) && e.matches(&needle))
        .map(|(i, _)| i)
        .collect();

    summary(ui, page, s, &base, league);
    ui.add_space(14.0);

    // Filters.
    ui.horizontal(|ui| {
        segmented(
            ui,
            &mut page.view.dir,
            &[
                (DirFilter::All, s.f_all),
                (DirFilter::Sold, s.f_sold),
                (DirFilter::Bought, s.f_bought),
            ],
        );
        ui.add_space(4.0);
        dropdown(
            ui,
            "shop-period",
            130.0,
            &mut page.view.period,
            &[
                (Period::All, s.p_all.to_owned()),
                (Period::Today, s.p_today.to_owned()),
                (Period::Week, s.p_week.to_owned()),
                (Period::Month, s.p_month.to_owned()),
            ],
        );
        ui.add_space(4.0);
        let w = (ui.available_width() - 90.0).clamp(140.0, 260.0);
        ui.add(
            egui::TextEdit::singleline(&mut page.view.search)
                .hint_text(s.search_hint)
                .desired_width(w)
                .margin(vec2(10.0, 6.0)),
        );
        // Start from scratch: two clicks (the first arms it), like the Settings clear.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let id = ui.make_persistent_id("shop-reset-armed");
            let armed = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
            let r = danger_button(ui, if armed { s.reset_confirm } else { s.reset }, armed);
            if r.clicked() {
                if armed {
                    page.svc.clear();
                }
                ui.ctx().data_mut(|d| d.insert_temp(id, !armed));
            } else if armed && !r.hovered() && ui.input(|i| i.pointer.any_click()) {
                ui.ctx().data_mut(|d| d.insert_temp(id, false));
            }
            r.on_hover_text(s.reset_tip);
        });
    });
    let dir = page.view.dir;
    let rows: Vec<usize> = base
        .iter()
        .copied()
        .filter(|&i| match dir {
            DirFilter::All => true,
            DirFilter::Sold => page.entries[i].direction == Direction::Sold,
            DirFilter::Bought => page.entries[i].direction == Direction::Bought,
        })
        .collect();
    ui.add_space(10.0);

    let mut actions = Vec::new();
    Frame::new()
        .fill(skin().bg2)
        .stroke(Stroke::new(1.0, skin().border_soft))
        .corner_radius(CornerRadius::same(R_LG))
        .inner_margin(Margin::same(6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if page.entries.is_empty() {
                empty(ui, s.empty_title, Some(s.empty_text));
                return;
            }
            if rows.is_empty() {
                empty(ui, s.no_match, None);
                return;
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            for (n, &i) in rows.iter().enumerate() {
                if n > 0 {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [
                            pos2(r.left() + 10.0, r.center().y),
                            pos2(r.right() - 10.0, r.center().y),
                        ],
                        Stroke::new(1.0, skin().border_soft),
                    );
                }
                let e = page.entries[i].clone();
                ui.push_id(&e.id, |ui| {
                    if let Some(a) = row(ui, page, s, &e, now) {
                        actions.push(a);
                    }
                    let open = page.view.open.as_deref() == Some(e.id.as_str());
                    let id = ui.make_persistent_id("editor");
                    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, open);
                    state.set_open(open);
                    state.store(ui.ctx());
                    state.show_body_unindented(ui, |ui| {
                        if let Some(a) = editor(ui, &mut page.view.edit, s, &e) {
                            actions.push(a);
                        }
                    });
                });
            }
        });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(fmt2(s.shown_fmt, rows.len(), page.entries.len()))
                .size(11.5)
                .color(skin().text_faint),
        );
    });

    for a in actions {
        apply(page, a);
    }
}

/// Loads the open entry into the edit fields (when another entry was opened).
fn sync_edit(page: &mut ShopPage) {
    let Some(id) = page.view.open.clone() else {
        return;
    };
    if page.view.edit.id == id {
        return;
    }
    if let Some(e) = page.entries.iter().find(|e| e.id == id) {
        page.view.edit = Edit {
            id,
            item: e.item.clone(),
            amount: e.price.as_ref().map(|p| format_amount(p.amount)).unwrap_or_default(),
            currency: e.price.as_ref().map(|p| p.currency.clone()).unwrap_or_default(),
            confirm_delete: false,
        };
    }
}

fn apply(page: &mut ShopPage, a: Action) {
    match a {
        Action::Toggle(id) => {
            if page.view.open.as_deref() == Some(id.as_str()) {
                page.view.open = None;
            } else {
                page.view.open = Some(id);
                page.view.edit.id.clear();
                sync_edit(page);
            }
        }
        Action::SetStatus(id, st) => page.svc.update(&id, |e| e.status = st),
        Action::Save(id, item, price) => page.svc.update(&id, |e| {
            e.item = item;
            e.price = price;
        }),
        Action::Delete(id) => {
            page.svc.delete(&id);
            page.view.open = None;
        }
    }
}

// ---------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------

fn summary(ui: &mut Ui, page: &ShopPage, s: &St, base: &[usize], league: &str) {
    let rates = &page.rates;
    let (mut sold, mut bought) = (0.0, 0.0);
    let (mut n_sold, mut n_bought, mut pending) = (0usize, 0usize, 0usize);
    let mut best: Option<(f64, usize)> = None;
    for &i in base {
        let e = &page.entries[i];
        match e.status {
            Status::Requested => pending += 1,
            Status::Completed => {
                let v = e.price.as_ref().and_then(|p| rates.price_ex(p));
                match e.direction {
                    Direction::Sold => {
                        n_sold += 1;
                        if let Some(v) = v {
                            sold += v;
                            if best.is_none_or(|(b, _)| v > b) {
                                best = Some((v, i));
                            }
                        }
                    }
                    Direction::Bought => {
                        n_bought += 1;
                        bought += v.unwrap_or(0.0);
                    }
                }
            }
            _ => {}
        }
    }
    let loaded = rates.loaded();
    let gap = 10.0;
    let w = ((ui.available_width() - gap * 4.0) / 5.0).floor();
    crate::pages::craft::fixed_columns(ui, &[w; 5], gap, |col, ui| match col {
        0 => tile(ui, s.sum_sold, false, |ui| {
            value_line(ui, loaded.then_some(sold), rates, skin().text);
            sub(ui, &fmt1(s.sum_count_fmt, n_sold));
        }),
        1 => tile(ui, s.sum_bought, false, |ui| {
            value_line(ui, loaded.then_some(bought), rates, skin().text);
            sub(ui, &fmt1(s.sum_count_fmt, n_bought));
        }),
        2 => tile(ui, s.sum_net, true, |ui| {
            let net = sold - bought;
            let color = if !loaded || net.abs() < 1e-9 {
                skin().text
            } else if net > 0.0 {
                OK
            } else {
                DANGER
            };
            value_line(ui, loaded.then_some(net), rates, color);
            sub(ui, s.today_rate_tip);
        }),
        3 => tile(ui, s.sum_trades, false, |ui| {
            ui.label(sb((n_sold + n_bought).to_string(), 20.0).color(skin().text));
            sub(ui, &fmt1(s.sum_pending_fmt, pending));
        }),
        _ => tile(ui, s.sum_best, false, |ui| match best.filter(|_| loaded) {
            Some((v, i)) => {
                value_line(ui, Some(v), rates, skin().text);
                let e = &page.entries[i];
                let name = if e.item.is_empty() {
                    s.merchant_item.to_owned()
                } else {
                    item_line(&e.item).into_owned()
                };
                truncated(ui, &name, 11.5, skin().text_faint);
            }
            None => {
                ui.label(sb(s.sum_none, 20.0).color(skin().text_faint));
                sub(ui, " ");
            }
        }),
    });
    ui.add_space(6.0);
    let note = if loaded {
        fmt1(s.sum_rate_note_fmt, league)
    } else {
        s.sum_rate_missing.to_owned()
    };
    ui.label(RichText::new(note).size(11.0).color(skin().text_faint));
}

fn tile(ui: &mut Ui, label: &str, hero: bool, body: impl FnOnce(&mut Ui)) {
    let inner = |ui: &mut Ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(68.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        caption(ui, label);
        body(ui);
    };
    if hero {
        hero_card(ui, accent(), inner);
    } else {
        card(ui, inner);
    }
}

/// A value in exalted orbs, shown in divines from one divine up.
fn value_line(ui: &mut Ui, ex: Option<f64>, rates: &Rates, color: Color32) {
    match ex {
        Some(v) => {
            let (amount, cur) = display(v, rates);
            let sign = if v < -1e-9 { "−" } else { "" };
            money(
                ui,
                &format!("{sign}{}", format_amount(amount.abs())),
                cur,
                20.0,
                color,
                None,
            );
        }
        None => {
            ui.label(sb("—", 20.0).color(skin().text_faint));
        }
    }
}

fn sub(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(skin().text_faint));
}

fn truncated(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(FontId::proportional(size), color));
    job.wrap = TextWrapping::truncate_at_width(ui.available_width());
    ui.label(job);
}

fn empty(ui: &mut Ui, title: &str, text: Option<&str>) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        paint_icon(ui.painter(), r.shrink(8.0), Icon::Bag, skin().text_faint);
        ui.add_space(6.0);
        ui.label(sb(title, 15.0).color(skin().text));
        if let Some(t) = text {
            ui.add_space(2.0);
            ui.set_max_width(440.0);
            ui.label(RichText::new(t).size(12.5).color(skin().text_dim));
        }
    });
    ui.add_space(28.0);
}

// ---------------------------------------------------------------------------
// Rows
// ---------------------------------------------------------------------------

fn dir_color(d: Direction) -> Color32 {
    match d {
        Direction::Sold => OK,
        Direction::Bought => BOUGHT,
    }
}

fn status_look(e: &TradeEntry, s: &St) -> (&'static str, Color32, &'static str) {
    match e.status {
        Status::Requested => (s.st_requested, WARN, s.st_requested_tip),
        Status::Completed => (s.st_completed, OK, s.st_completed_tip),
        Status::Cancelled if e.edited => (s.st_not_happened, DANGER, s.e_edit_note),
        Status::Cancelled => (s.st_cancelled, DANGER, s.st_cancelled_tip),
        Status::Unknown => (s.st_unknown, NEUTRAL, s.st_unknown_tip),
    }
}

fn item_title(e: &TradeEntry, s: &St) -> String {
    match (e.kind, e.quantity) {
        (Kind::Merchant, _) if e.item.is_empty() => s.merchant_item.to_owned(),
        (_, Some(q)) => format!("{} × {}", format_amount(q), item_line(&e.item)),
        _ => item_line(&e.item).into_owned(),
    }
}

fn row(ui: &mut Ui, page: &mut ShopPage, s: &St, e: &TradeEntry, now: LogTime) -> Option<Action> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp.clicked().then(|| Action::Toggle(e.id.clone()));
    }
    let open = page.view.open.as_deref() == Some(e.id.as_str());
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let o = anim(ui.ctx(), resp.id.with("o"), open, 0.18);
    let fresh = grow_in(ui, resp.id.with("in"), 0.35);
    let ctx = ui.ctx().clone();
    let pic = page.art.item(&ctx, e, &page.rates, &page.econ);
    let price_pic = e
        .price
        .as_ref()
        .map(|p| page.art.currency(&ctx, &p.currency, &page.rates, &page.econ));
    let p = ui.painter();
    let bgk = (h * 0.8).max(o * 0.6);
    if bgk > 0.0 {
        p.rect_filled(rect, CornerRadius::same(R_MD), skin().bg3.gamma_multiply(bgk));
    }
    if o > 0.0 {
        let bar = Rect::from_min_size(pos2(rect.left(), rect.top() + 12.0), vec2(3.0, rect.height() - 24.0));
        gradient_rect(p, bar, 2, o);
    }
    let y = rect.center().y;
    let x0 = rect.left() + (1.0 - fresh) * 10.0;
    let dc = dir_color(e.direction);

    // Direction badge.
    let bc = pos2(x0 + 22.0, y);
    p.circle_filled(bc, 13.0, dc.gamma_multiply(0.13));
    p.circle_stroke(bc, 13.0, Stroke::new(1.0, dc.gamma_multiply(0.35)));
    arrow(p, bc, e.direction == Direction::Sold, dc);

    // Picture.
    let slot = Rect::from_center_size(pos2(x0 + 66.0, y), vec2(42.0, 42.0));
    p.rect(
        slot,
        CornerRadius::same(R_SM),
        skin().bg0,
        Stroke::new(1.0, skin().border_soft),
        StrokeKind::Inside,
    );
    draw_pic(ui, slot.shrink(4.0), &pic, e);

    // Right side: status chip, time, price.
    let right = rect.right() - 12.0;
    let (label, color, tip) = status_look(e, s);
    let chip_rect = paint_chip(ui, pos2(right, y), label, color);
    let chip_resp = ui.interact(chip_rect, resp.id.with("chip"), Sense::hover());
    smooth_tooltip(ui, &chip_resp, 280.0, |ui| {
        ui.label(RichText::new(tip).size(12.0).color(skin().text_dim));
    });
    // The time column sits left of the widest status chip of this language.
    let chip_col = [
        s.st_requested,
        s.st_completed,
        s.st_cancelled,
        s.st_not_happened,
        s.st_unknown,
    ]
    .iter()
    .map(|l| {
        ui.painter()
            .layout_no_wrap((*l).to_owned(), semibold(11.0), color)
            .size()
            .x
            + 26.0
    })
    .fold(0.0, f32::max);
    let time_right = right - chip_col - 16.0;
    let p = ui.painter();
    p.text(
        pos2(time_right, y),
        Align2::RIGHT_CENTER,
        when(e.time, now, s),
        FontId::proportional(12.0),
        skin().text_dim,
    );
    let price_right = time_right - 116.0;
    match (&e.price, price_pic) {
        (Some(price), Some(cpic)) => {
            let ir = Rect::from_center_size(pos2(price_right - 9.0, y - 8.0), vec2(18.0, 18.0));
            draw_currency(ui, ir, &cpic);
            let p = ui.painter();
            p.text(
                pos2(ir.left() - 5.0, ir.center().y),
                Align2::RIGHT_CENTER,
                format_amount(price.amount),
                semibold(14.0),
                skin().text,
            );
            let sub = match page.rates.price_ex(price) {
                Some(v) => {
                    // The other unit when the price is already in the display one.
                    let (mut a, mut c) = display(v, &page.rates);
                    if page.rates.loaded() && bundled_currency(&price.currency) == Some(c) {
                        (a, c) = if c == Currency::Divine {
                            (v, Currency::Exalted)
                        } else {
                            (v / page.rates.ex_per_div, Currency::Divine)
                        };
                    }
                    let unit = if c == Currency::Divine { "div" } else { "ex" };
                    format!("≈ {} {unit}", format_amount(a))
                }
                None => price.currency.clone(),
            };
            p.text(
                pos2(price_right, y + 10.0),
                Align2::RIGHT_CENTER,
                sub,
                FontId::proportional(11.0),
                skin().text_faint,
            );
        }
        _ => {
            ui.painter().text(
                pos2(price_right, y),
                Align2::RIGHT_CENTER,
                s.no_price,
                FontId::proportional(12.0),
                skin().text_faint,
            );
        }
    }

    // Name and details.
    let text_x = x0 + 98.0;
    let text_w = (price_right - 110.0 - text_x).max(60.0);
    let title_color = lerp_color(skin().text, Color32::WHITE, h * 0.5);
    let title = fit(ui, &item_title(e, s), semibold(13.5), title_color, text_w);
    let mut job = LayoutJob::default();
    let faint = TextFormat::simple(FontId::proportional(11.5), skin().text_faint);
    let dir_label = match e.direction {
        Direction::Sold => s.dir_sold,
        Direction::Bought => s.dir_bought,
    };
    job.append(dir_label, 0.0, TextFormat::simple(FontId::proportional(11.5), dc));
    if e.kind == Kind::Merchant {
        let npc = e.note.as_deref().unwrap_or("Ange");
        let text = if e.item.is_empty() {
            fmt1(s.merchant_sub_fmt, npc)
        } else {
            npc.to_owned()
        };
        job.append(&format!("  ·  {text}"), 0.0, faint.clone());
    } else {
        let who = TextFormat::simple(FontId::proportional(11.5), skin().text_dim);
        job.append("  ·  ", 0.0, faint.clone());
        job.append(&e.counterparty, 0.0, who);
        if let Some(g) = &e.guild {
            job.append(&format!(" <{g}>"), 0.0, faint.clone());
        }
        if let Some(l) = &e.league {
            job.append(&format!("  ·  {l}"), 0.0, faint.clone());
        }
    }
    if e.edited {
        job.append(&format!("  ·  {}", s.edited), 0.0, faint);
    }
    job.wrap = TextWrapping::truncate_at_width(text_w);
    let details = ui.fonts_mut(|f| f.layout_job(job));
    let total = title.size().y + 3.0 + details.size().y;
    let top = y - total / 2.0;
    let p = ui.painter();
    p.galley(pos2(text_x, top), title.clone(), title_color);
    p.galley(pos2(text_x, top + title.size().y + 3.0), details, skin().text_faint);

    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked().then(|| Action::Toggle(e.id.clone()))
}

/// Up-right arrow for a sale (the item goes out), down-left for a purchase.
fn arrow(p: &egui::Painter, c: Pos2, out: bool, color: Color32) {
    let k = if out { 1.0 } else { -1.0 };
    let a = c + vec2(-4.0 * k, 4.0 * k);
    let b = c + vec2(4.0 * k, -4.0 * k);
    let st = Stroke::new(1.6, color);
    p.line_segment([a, b], st);
    p.add(egui::Shape::line(
        vec![b + vec2(-5.0 * k, 0.0), b, b + vec2(0.0, 5.0 * k)],
        st,
    ));
}

fn draw_pic(ui: &Ui, r: Rect, pic: &Pic, e: &TradeEntry) {
    let p = ui.painter();
    match pic {
        Pic::Texture(tex) => {
            let size = ui.ctx().tex_manager().read().meta(*tex).map(|m| m.resolution);
            p.image(
                *tex,
                fit_rect(r, size),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        Pic::Currency(c) => currency_icon(p, r.shrink(3.0), *c),
        Pic::None => {
            // No item in the log (merchant sales): a tinted coin instead of an empty frame.
            let (icon, color) = if e.kind == Kind::Merchant {
                (Icon::Coin, dir_color(e.direction))
            } else {
                (Icon::Bag, skin().text_dim)
            };
            p.rect_filled(r.shrink(2.0), CornerRadius::same(R_MD), color.gamma_multiply(0.12));
            paint_icon(p, r.shrink(10.0), icon, color);
        }
    }
}

fn draw_currency(ui: &Ui, r: Rect, pic: &Pic) {
    match pic {
        Pic::Currency(c) => currency_icon(ui.painter(), r, *c),
        Pic::Texture(tex) => {
            ui.painter().image(
                *tex,
                r.expand(2.0),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        Pic::None => {
            ui.painter()
                .circle_stroke(r.center(), r.width() / 2.0 - 2.0, Stroke::new(1.0, skin().border));
        }
    }
}

/// Largest rect of the image's aspect inside `r`.
fn fit_rect(r: Rect, size: Option<[usize; 2]>) -> Rect {
    let Some([w, h]) = size.filter(|s| s[0] > 0 && s[1] > 0) else {
        return r;
    };
    let k = (r.width() / w as f32).min(r.height() / h as f32);
    Rect::from_center_size(r.center(), vec2(w as f32 * k, h as f32 * k))
}

/// Status pill painted with its right edge at `right_center`.
fn paint_chip(ui: &Ui, right_center: Pos2, text: &str, color: Color32) -> Rect {
    let p = ui.painter();
    let g = p.layout_no_wrap(text.to_owned(), semibold(11.0), color);
    let w = g.size().x + 26.0;
    let r = Rect::from_min_max(
        pos2(right_center.x - w, right_center.y - 11.0),
        pos2(right_center.x, right_center.y + 11.0),
    );
    p.rect(
        r,
        CornerRadius::same(11),
        color.gamma_multiply(0.10),
        Stroke::new(1.0, color.gamma_multiply(0.32)),
        StrokeKind::Inside,
    );
    let dot = pos2(r.left() + 11.0, r.center().y);
    p.circle_filled(dot, 5.0, color.gamma_multiply(0.18));
    p.circle_filled(dot, 2.6, color);
    p.galley(pos2(r.left() + 19.0, r.center().y - g.size().y / 2.0), g, color);
    r
}

fn fit(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.fonts_mut(|f| f.layout_job(job))
}

fn when(t: LogTime, now: LogTime, s: &St) -> String {
    let p = t.parts();
    let hm = format!("{:02}:{:02}", p.hour, p.minute);
    match now.day() - t.day() {
        0 => fmt1(s.today_fmt, hm),
        1 => fmt1(s.yesterday_fmt, hm),
        _ => {
            let date = s.date(p.day, p.month);
            let year = if p.year != now.parts().year {
                format!(" {}", p.year)
            } else {
                String::new()
            };
            format!("{date}{year}, {hm}")
        }
    }
}

fn in_period(t: LogTime, now: LogTime, period: Period) -> bool {
    match period {
        Period::All => true,
        Period::Today => t.day() == now.day(),
        Period::Week => now.day() - t.day() < 7,
        Period::Month => now.day() - t.day() < 30,
    }
}

// ---------------------------------------------------------------------------
// Editor
// ---------------------------------------------------------------------------

fn editor(ui: &mut Ui, edit: &mut Edit, s: &St, e: &TradeEntry) -> Option<Action> {
    if edit.id != e.id {
        return None;
    }
    let mut action = None;
    Frame::new()
        .inner_margin(Margin {
            left: 98,
            right: 12,
            top: 2,
            bottom: 14,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(18.0, 6.0);
            // Details.
            ui.horizontal_wrapped(|ui| {
                label_value(ui, s.d_when, &e.time.to_string());
                if !e.counterparty.is_empty() {
                    let who = match &e.guild {
                        Some(g) => format!("{} <{g}>", e.counterparty),
                        None => e.counterparty.clone(),
                    };
                    label_value(ui, s.d_player, &who);
                }
                if let Some(l) = &e.league {
                    label_value(ui, s.d_league, l);
                }
                if let Some(st) = &e.stash {
                    let pos = fmt2(s.stash_pos_fmt, st.left, st.top);
                    label_value(ui, s.d_stash, &fmt2(s.d_stash_fmt, &st.tab, pos));
                }
                if let Some(at) = e.status_at {
                    label_value(ui, s.d_settled, &at.to_string());
                }
                if e.kind != Kind::Merchant
                    && let Some(n) = &e.note
                {
                    label_value(ui, s.d_note, n);
                }
            });
            ui.add_space(8.0);

            // Status.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let done = match e.direction {
                    Direction::Sold => s.e_mark_sold,
                    Direction::Bought => s.e_mark_bought,
                };
                let is_done = e.status == Status::Completed;
                let is_not = e.status == Status::Cancelled;
                if button(ui, done, !is_done && !is_not, is_done) {
                    action = Some(Action::SetStatus(e.id.clone(), Status::Completed));
                }
                if button(ui, s.e_not_happened, false, is_not) {
                    action = Some(Action::SetStatus(e.id.clone(), Status::Cancelled));
                }
            });
            ui.add_space(6.0);

            // Item and price.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new(s.e_item).size(12.0).color(skin().text_faint));
                ui.add(
                    egui::TextEdit::singleline(&mut edit.item)
                        .hint_text(s.e_item_hint)
                        .desired_width(220.0)
                        .margin(vec2(8.0, 5.0)),
                );
                ui.add_space(6.0);
                ui.label(RichText::new(s.e_price).size(12.0).color(skin().text_faint));
                ui.add(
                    egui::TextEdit::singleline(&mut edit.amount)
                        .hint_text("0")
                        .desired_width(56.0)
                        .margin(vec2(8.0, 5.0)),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut edit.currency)
                        .hint_text(s.e_currency_hint)
                        .desired_width(120.0)
                        .margin(vec2(8.0, 5.0)),
                );
                let price = parse_price(&edit.amount, &edit.currency);
                let dirty = edit.item.trim() != e.item || price != e.price;
                if ui
                    .add_enabled_ui(dirty, |ui| primary_button(ui, s.e_save))
                    .inner
                    .clicked()
                {
                    action = Some(Action::Save(e.id.clone(), edit.item.trim().to_owned(), price));
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let label = if edit.confirm_delete {
                    s.e_delete_confirm
                } else {
                    s.e_delete
                };
                let r = danger_button(ui, label, edit.confirm_delete);
                if r.clicked() {
                    if edit.confirm_delete {
                        action = Some(Action::Delete(e.id.clone()));
                    } else {
                        edit.confirm_delete = true;
                    }
                }
                ui.label(RichText::new(s.e_edit_note).size(11.0).color(skin().text_faint));
            });
        });
    action
}

fn parse_price(amount: &str, currency: &str) -> Option<Price> {
    let amount: f64 = amount.trim().replace(',', ".").parse().ok()?;
    let currency = currency.trim();
    (amount.is_finite() && amount >= 0.0 && !currency.is_empty()).then(|| Price {
        amount,
        currency: currency.to_owned(),
    })
}

/// Quiet button; `primary` lights it, `selected` shows it as the current state.
fn button(ui: &mut Ui, text: &str, primary: bool, selected: bool) -> bool {
    if selected {
        status_pill(ui, text, accent_hi());
        return false;
    }
    if primary {
        primary_button(ui, text).clicked()
    } else {
        ghost_button(ui, text).clicked()
    }
}

/// Outline button in the danger colour (filled when `armed`).
fn danger_button(ui: &mut Ui, text: &str, armed: bool) -> egui::Response {
    let g = ui.painter().layout_no_wrap(text.to_owned(), semibold(12.5), DANGER);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 28.0), Sense::click());
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let fill = DANGER.gamma_multiply(if armed { 0.22 } else { 0.06 + 0.10 * h });
    ui.painter().rect(
        r,
        CornerRadius::same(R_MD),
        fill,
        Stroke::new(1.0, DANGER.gamma_multiply(0.35 + 0.3 * h)),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(pos2(r.left() + 13.0, r.center().y - g.size().y / 2.0), g, DANGER);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_and_prices() {
        let now = LogTime::parse("2026/12/17 12:00:00").unwrap();
        let t = |s: &str| LogTime::parse(s).unwrap();
        assert!(in_period(t("2026/12/17 00:00:01"), now, Period::Today));
        assert!(!in_period(t("2026/12/16 23:59:59"), now, Period::Today));
        assert!(in_period(t("2026/12/11 00:00:00"), now, Period::Week));
        assert!(!in_period(t("2026/12/10 23:00:00"), now, Period::Week));
        assert_eq!(
            parse_price("2,5", " divine "),
            Some(Price {
                amount: 2.5,
                currency: "divine".into()
            })
        );
        assert_eq!(parse_price("", "divine"), None);
        assert_eq!(parse_price("3", ""), None);
    }
}
