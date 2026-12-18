//! Prices of the Expedition rewards over the game ("Runeshape Combinations" panel).
//!
//! The hotkey takes one picture of the game window, the rows are read on a worker thread
//! (`valtrix-expedition`) and their poe.ninja prices are drawn beside them. The picture is
//! dropped right after reading. The window lets every click through to the game and goes
//! away on Esc, a second press, a click anywhere else, or when the game is left.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use egui::{
    Align2, Context, CornerRadius, FontId, Rect, Stroke, StrokeKind, Ui, ViewportBuilder, ViewportCommand, ViewportId,
    pos2, vec2,
};
use valtrix_core::config::{AppConfig, Language};
use valtrix_economy::{Category, EconomyService, Overview};
use valtrix_expedition::{GameLang, Panel, Picture, Row};
use valtrix_platform::screen::{self, Shot};
use valtrix_pricecheck::currency::{Currency, Rates};

use crate::pages::expedition::strings::{Et, et};
use crate::theme::*;
use crate::widgets::*;

/// The poe.ninja categories the rewards are in.
const CATEGORIES: [Category; 5] = [
    Category::Currency,
    Category::Runes,
    Category::Expedition,
    Category::Verisium,
    Category::UncutGems,
];
const OFF_SCREEN: egui::Pos2 = pos2(-32000.0, -32000.0);
/// A message (nothing found) goes away by itself.
const MESSAGE_FOR: Duration = Duration::from_secs(4);

pub fn id() -> ViewportId {
    ViewportId::from_hash_of("valtrix-runes")
}

enum Content {
    Rows(Vec<Row>),
    Message(String),
}

struct View {
    content: Content,
    /// The game window in screen pixels.
    game: Rect,
    /// This window in screen pixels.
    window: Rect,
    shown_at: Instant,
    mouse_was_down: bool,
    /// Frames drawn off-screen so far (a new window is blank until its first frame).
    staged: Option<u8>,
    /// The prices are painted: clicks pass through to the game from now on. Windows
    /// paints a click-through window only after everything under it, so while the hub
    /// animates such a window is never painted; hence it becomes one last.
    painted: bool,
    /// What the prices were drawn from: new ones have to be painted too.
    drawn: Option<(usize, bool)>,
    /// Prices in screen pixels: a click on them keeps the window.
    pills: Vec<Rect>,
    dev: bool,
}

struct State {
    view: Option<View>,
    econ: Arc<EconomyService>,
    league: String,
    lang: Language,
    dev_prices: Vec<Arc<Overview>>,
}

type Found = Result<(Rect, Option<Panel>), String>;

pub struct RuneOverlay {
    state: Arc<Mutex<State>>,
    tx: Sender<Found>,
    rx: Receiver<Found>,
    busy: bool,
    last_press: Option<Instant>,
    game_lang: Option<GameLang>,
    was_open: bool,
}

fn lock(s: &Mutex<State>) -> MutexGuard<'_, State> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

impl RuneOverlay {
    pub fn new(econ: Arc<EconomyService>) -> Self {
        let (tx, rx) = channel();
        Self {
            state: Arc::new(Mutex::new(State {
                view: None,
                econ,
                league: String::new(),
                lang: Language::default(),
                dev_prices: Vec::new(),
            })),
            tx,
            rx,
            busy: false,
            last_press: None,
            game_lang: None,
            was_open: false,
        }
    }

    pub fn is_open(&self) -> bool {
        lock(&self.state).view.is_some()
    }

    /// Esc, taken from the game while the prices are shown.
    pub fn dismiss(&mut self, ctx: &Context) {
        if lock(&self.state).view.take().is_some() {
            close(ctx);
        }
    }

    /// The hotkey: shows the prices, or hides them when they are on screen.
    pub fn press(&mut self, ctx: &Context) {
        let now = Instant::now();
        if self.busy || self.last_press.is_some_and(|t| now - t < Duration::from_millis(250)) {
            return;
        }
        self.last_press = Some(now);
        {
            let mut st = lock(&self.state);
            if st.view.take().is_some() {
                drop(st);
                close(ctx);
                return;
            }
        }
        self.busy = true;
        let (tx, ctx, last) = (self.tx.clone(), ctx.clone(), self.game_lang);
        let spawned = std::thread::Builder::new().name("runes".into()).spawn(move || {
            let found = screen::capture_game()
                .map_err(|e| e.to_string())
                .map(|s| read(&s, last));
            let _ = tx.send(found);
            ctx.request_repaint();
        });
        self.busy = spawned.is_ok();
    }

    /// Every root pass: takes the finished reading and keeps the prices fresh.
    pub fn poll(&mut self, ctx: &Context, cfg: &AppConfig) {
        let league = valtrix_poe_data::trade_data::resolve_league(&cfg.price_check.league);
        {
            let mut st = lock(&self.state);
            if st.league != league {
                st.league = league.to_owned();
            }
            st.lang = cfg.general.language;
        }
        while let Ok(found) = self.rx.try_recv() {
            self.busy = false;
            let s = et(cfg.general.language);
            match found {
                Ok((game, Some(panel))) => {
                    tracing::info!("expedition rewards: {} rows, client {:?}", panel.rows.len(), panel.lang);
                    self.game_lang = Some(panel.lang);
                    self.open(ctx, game, Content::Rows(panel.rows), false);
                }
                Ok((game, None)) => self.open(ctx, game, Content::Message(s.ov_nothing.to_owned()), false),
                // Pressed outside the game: nothing to show and nowhere to show it.
                Err(e) => tracing::info!("expedition rewards: {e}"),
            }
        }
        {
            // The window checks this by itself as well, but it may not be painted while
            // the hub is busy.
            let mut st = lock(&self.state);
            let st = &mut *st;
            if let Some(v) = st.view.as_mut().filter(|v| !v.dev) {
                if leaves(v) {
                    st.view = None;
                    close(ctx);
                } else if v.painted && matches!(v.content, Content::Rows(_)) {
                    let (data, loading, _) = prices(&st.econ, &st.league);
                    if v.drawn != Some((data.len(), loading)) {
                        v.painted = false;
                        ctx.send_viewport_cmd_to(id(), ViewportCommand::MousePassthrough(false));
                        ctx.request_repaint_of(id());
                    }
                }
            }
        }
        let open = lock(&self.state).view.is_some();
        if open != self.was_open {
            // The hub may be hidden: a root pass has to run to create or drop the window.
            self.was_open = open;
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    fn open(&mut self, ctx: &Context, game: Rect, content: Content, dev: bool) {
        let mut st = lock(&self.state);
        if matches!(content, Content::Rows(_)) && !dev {
            for cat in CATEGORIES {
                st.econ.ensure(&st.league, cat);
            }
        }
        let window = window_rect(game, &content);
        st.view = Some(View {
            content,
            game,
            window,
            shown_at: Instant::now(),
            mouse_was_down: valtrix_platform::window::mouse_button_down(),
            staged: Some(0),
            painted: false,
            drawn: None,
            pills: Vec::new(),
            dev,
        });
        drop(st);
        ctx.request_repaint();
    }

    /// Developer screenshot: the panel on a picture, with fixture prices.
    pub fn dev_fixture(&mut self, ctx: &Context, path: &str) {
        let Ok(img) = image::open(path) else {
            return;
        };
        let img = img.to_rgba8();
        let (width, height) = img.dimensions();
        let shot = Shot {
            left: 0,
            top: 0,
            width,
            height,
            bgra: img.pixels().flat_map(|p| [p[2], p[1], p[0], 255]).collect(),
        };
        const PRICES: &str = include_str!("../../valtrix-economy/tests/fixtures/currency.json");
        lock(&self.state).dev_prices = valtrix_economy::parse_overview(PRICES)
            .ok()
            .map(Arc::new)
            .into_iter()
            .collect();
        let (game, panel) = read(&shot, None);
        if let Some(panel) = panel {
            self.open(ctx, game, Content::Rows(panel.rows), true);
        }
    }

    /// Call every root pass; keeps the window alive while there is something to show.
    pub fn show(&self, ctx: &Context) {
        let (window, staged, painted) = {
            let st = lock(&self.state);
            let Some(v) = &st.view else {
                return;
            };
            (v.window, v.staged.is_some(), v.painted)
        };
        let ppp = ctx.pixels_per_point().max(0.1);
        let builder = ViewportBuilder::default()
            .with_title("Valtrix — Expedition")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(false)
            .with_has_shadow(false)
            .with_active(false)
            .with_mouse_passthrough(painted)
            .with_position(if staged { OFF_SCREEN } else { window.min / ppp })
            .with_inner_size(window.size() / ppp);
        let state = self.state.clone();
        ctx.show_viewport_deferred(id(), builder, move |ui, _class| {
            overlay_ui(ui, &mut lock(&state));
        });
    }
}

fn close(ctx: &Context) {
    ctx.send_viewport_cmd_to(id(), ViewportCommand::Visible(false));
    ctx.request_repaint_of(ViewportId::ROOT);
}

/// The game window and the rewards on it, positions in screen pixels.
fn read(shot: &Shot, last: Option<GameLang>) -> (Rect, Option<Panel>) {
    let game = Rect::from_min_size(
        pos2(shot.left as f32, shot.top as f32),
        vec2(shot.width as f32, shot.height as f32),
    );
    let tag = screen::languages().into_iter().find(|l| is_traditional_chinese(l));
    let chinese = |line: &valtrix_expedition::Gray| -> Option<String> {
        let line = Shot {
            left: 0,
            top: 0,
            width: line.w as u32,
            height: line.h as u32,
            bgra: line.px.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        };
        let lines = screen::read_text(&line.enlarged(2.0), tag.as_deref()?).ok()?;
        let words = lines.into_iter().flat_map(|l| l.words).map(|w| w.text);
        Some(words.collect::<Vec<_>>().join(" "))
    };
    let pic = Picture {
        width: shot.width as usize,
        height: shot.height as usize,
        bgra: &shot.bgra,
        window_height: shot.height as usize,
    };
    let mut panel = valtrix_expedition::read(pic, last, tag.is_some().then_some(&chinese));
    for r in panel.iter_mut().flat_map(|p| &mut p.rows) {
        r.area = [
            r.area[0] + game.left(),
            r.area[1] + game.top(),
            r.area[2] + game.left(),
            r.area[3] + game.top(),
        ];
        r.edge += game.left();
    }
    (game, panel)
}

/// Windows' name of the recognizer for Traditional Chinese.
pub fn is_traditional_chinese(tag: &str) -> bool {
    ["zh-Hant", "zh-TW", "zh-HK"].iter().any(|t| tag.starts_with(t))
}

/// Sizes below are for a game window 1080 px high.
fn scale(game: Rect) -> f32 {
    game.height() / 1080.0
}

const PILL_W: f32 = 250.0;
/// From the edge of the rows to the prices: past the panel's frame and scroll bar.
const GAP: f32 = 50.0;
const ROW_W: f32 = 494.0;

/// Where the prices start, and whether they are left of the panel.
fn pills_x(game: Rect, edge: f32) -> f32 {
    let k = scale(game);
    let right = edge + GAP * k;
    if right + PILL_W * k <= game.right() {
        right
    } else {
        edge - (ROW_W + 30.0 + PILL_W) * k
    }
}

fn window_rect(game: Rect, content: &Content) -> Rect {
    let k = scale(game);
    match content {
        Content::Message(_) => Rect::from_center_size(
            pos2(game.center().x, game.top() + game.height() * 0.2),
            vec2(620.0, 90.0) * k.max(0.8),
        ),
        Content::Rows(rows) => {
            let edge = rows.first().map_or(game.center().x, |r| r.edge);
            let x = pills_x(game, edge);
            let left = rows.iter().map(|r| r.area[0]).fold(x, f32::min);
            let (top, bottom) = (
                rows.iter().map(|r| r.area[1]).fold(f32::MAX, f32::min),
                rows.iter().map(|r| r.area[3]).fold(f32::MIN, f32::max),
            );
            Rect::from_min_max(
                pos2(left - 24.0 * k, top - 34.0 * k),
                pos2((x + PILL_W * k).max(edge) + 12.0 * k, bottom + 62.0 * k),
            )
        }
    }
}

/// What a row is worth, in exalted orbs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Worth {
    each: f64,
    /// `None`: the number of items could not be read.
    quantity: Option<u32>,
}

impl Worth {
    fn total(self) -> f64 {
        self.each * f64::from(self.quantity.unwrap_or(1))
    }
}

fn worth(row: &Row, prices: &[Arc<Overview>]) -> Option<Worth> {
    let m = row.found.filter(|m| !m.reward.unpriced)?;
    Some(Worth {
        each: crate::pages::craft::history::price_ex(prices, &m.reward.name)?,
        quantity: m.quantity,
    })
}

/// The most expensive row, when there is something to compare it with.
fn best(worths: &[Option<Worth>]) -> Option<usize> {
    let mut priced: Vec<(usize, f64)> = worths
        .iter()
        .enumerate()
        .filter_map(|(i, w)| Some((i, (*w)?.total())))
        .collect();
    priced.sort_by(|a, b| b.1.total_cmp(&a.1));
    match priced.as_slice() {
        [first, second, ..] if first.1 > second.1 => Some(first.0),
        _ => None,
    }
}

fn overlay_ui(ui: &mut Ui, st: &mut State) {
    let ctx = ui.ctx().clone();
    let Some(v) = &mut st.view else {
        return;
    };
    ctx.request_repaint_after(Duration::from_millis(33));
    if !v.dev && leaves(v) {
        st.view = None;
        close(&ctx);
        return;
    }
    let ppp = ctx.pixels_per_point().max(0.1);
    let origin = v.window.min;
    let at = |x: f32, y: f32| pos2((x - origin.x) / ppp, (y - origin.y) / ppp);
    let k = scale(v.game) / ppp;
    let s = et(st.lang);

    let age = v.shown_at.elapsed().as_secs_f32() / 0.16;
    if v.staged.is_some() {
        ui.multiply_opacity(0.0);
        ctx.request_repaint();
    } else if age < 1.0 {
        ui.multiply_opacity(egui::emath::easing::cubic_out(age.max(0.0)));
        ctx.request_repaint();
    }

    match &v.content {
        Content::Message(text) => message(ui, text, k),
        Content::Rows(rows) => {
            let (prices, loading, fetched) = if v.dev {
                (st.dev_prices.clone(), false, None)
            } else {
                prices(&st.econ, &st.league)
            };
            v.drawn = Some((prices.len(), loading));
            let worths: Vec<Option<Worth>> = rows.iter().map(|r| worth(r, &prices)).collect();
            let top = best(&worths);
            let rates = prices.first().and_then(rates);
            v.pills.clear();
            let x = pills_x(v.game, rows.first().map_or(0.0, |r| r.edge));
            for (i, (row, w)) in rows.iter().zip(&worths).enumerate() {
                let y = (row.area[1] + row.area[3]) / 2.0;
                let is_top = top == Some(i);
                if is_top {
                    let m = 9.0 * scale(v.game);
                    let r = Rect::from_min_max(
                        at(row.area[0] - m, row.area[1] - m * 0.8),
                        at(row.area[2] + m, row.area[3] + m * 0.8),
                    );
                    let p = ui.painter();
                    // Light outside the row only: its text stays readable.
                    for (w, a) in [(9.0, 0.10), (6.0, 0.16), (4.0, 0.25)] {
                        let soft = Stroke::new(w, accent().gamma_multiply(a));
                        p.rect_stroke(r, CornerRadius::same(5), soft, StrokeKind::Outside);
                    }
                    p.rect_stroke(
                        r,
                        CornerRadius::same(5),
                        Stroke::new(2.0, accent_hi()),
                        StrokeKind::Outside,
                    );
                }
                let r = pill(ui, s, at(x, y), k, *w, rates.as_ref(), is_top, loading);
                v.pills.push(Rect::from_min_max(
                    origin + r.min.to_vec2() * ppp,
                    origin + r.max.to_vec2() * ppp,
                ));
            }
            if let Some(last) = rows.last() {
                footer(ui, st.lang, at(x, last.area[3] + 34.0 * scale(v.game)), k, fetched);
            }
        }
    }

    if let Some(frames) = v.staged {
        if frames >= 2 {
            v.staged = None;
            v.shown_at = Instant::now();
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(v.window.min / ppp));
        } else {
            v.staged = Some(frames + 1);
        }
        ctx.request_repaint();
        ctx.request_repaint_of(ViewportId::ROOT);
    } else if age >= 1.0 && !v.painted && !v.dev {
        v.painted = true;
        ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(true));
    }
}

/// Esc, a click outside the prices, the game left, or a message read.
fn leaves(v: &mut View) -> bool {
    use valtrix_platform::window;
    let down = window::mouse_button_down();
    let pressed = down && !v.mouse_was_down;
    v.mouse_was_down = down;
    if v.staged.is_some() {
        return false;
    }
    let outside = pressed
        && window::cursor_pos().is_some_and(|(x, y)| {
            let at = pos2(x as f32, y as f32);
            !v.pills.iter().any(|r| r.contains(at))
        });
    let read = matches!(v.content, Content::Message(_)) && v.shown_at.elapsed() > MESSAGE_FOR;
    outside || read || window::escape_down() || !window::game_is_foreground()
}

type Prices = (Vec<Arc<Overview>>, bool, Option<std::time::SystemTime>);

fn prices(econ: &EconomyService, league: &str) -> Prices {
    let states: Vec<_> = CATEGORIES.iter().map(|c| econ.state(league, *c)).collect();
    (
        states.iter().filter_map(|s| s.data.clone()).collect(),
        states.iter().any(|s| s.loading),
        states.iter().filter_map(|s| s.fetched_at).min(),
    )
}

fn rates(currency: &Arc<Overview>) -> Option<Rates> {
    valtrix_pricecheck::trade::rates_from_divine_values(currency.ex_per_div, |id| {
        currency.items.iter().find(|i| i.id == id).map(|i| i.value_div)
    })
}

/// One price; returns its rectangle. `at`: the left edge and the middle of the row.
#[allow(clippy::too_many_arguments)]
fn pill(
    ui: &Ui,
    s: &Et,
    at: egui::Pos2,
    k: f32,
    w: Option<Worth>,
    rates: Option<&Rates>,
    top: bool,
    loading: bool,
) -> Rect {
    let p = ui.painter();
    let size = if top { 17.0 } else { 14.5 } * k;
    let (h, pad, icon) = (if top { 36.0 } else { 28.0 } * k, 10.0 * k, size * 1.25);
    let (text, cur) = match (w, rates) {
        (Some(w), Some(r)) => {
            let (a, c) = price_parts(r, w.total(), None);
            (a, Some(c))
        }
        (Some(w), None) => (format!("{:.1}", w.total()), Some(Currency::Exalted)),
        (None, _) if loading => ("…".to_owned(), None),
        (None, _) => ("?".to_owned(), None),
    };
    let color = if w.is_some() { skin().text } else { skin().text_faint };
    let amount = p.layout_no_wrap(text, semibold(size), color);
    // "3 × 317" beside a total; "for 1" when the number was not read.
    let note = match (w, rates) {
        (Some(w), Some(r)) => match w.quantity {
            Some(1) => None,
            Some(n) => Some(format!("{n} × {}", price_parts(r, w.each, cur).0)),
            None => Some(s.ov_each.to_owned()),
        },
        _ => None,
    };
    let note = note.map(|n| p.layout_no_wrap(n, FontId::proportional(11.5 * k), skin().text_dim));
    let tag = top.then(|| p.layout_no_wrap(s.ov_best.to_owned(), semibold(10.5 * k), skin().bg0));

    let mut width = pad * 2.0 + amount.size().x;
    if cur.is_some() {
        width += 5.0 * k + icon;
    }
    if let Some(n) = &note {
        width += 9.0 * k + n.size().x;
    }
    let r = Rect::from_min_size(pos2(at.x, at.y - h / 2.0), vec2(width.max(40.0 * k), h));
    let round = CornerRadius::same((h * 0.25) as u8);
    if top {
        glow(p, r, round.nw, accent(), 0.8);
    }
    p.rect_filled(r, round, skin().bg1.gamma_multiply(0.95));
    let edge = if top {
        Stroke::new(1.5, accent())
    } else {
        Stroke::new(1.0, skin().border)
    };
    p.rect_stroke(r, round, edge, StrokeKind::Inside);
    let mut x = r.left() + pad;
    let mut put = |g: Arc<egui::Galley>, gap: f32| {
        x += gap;
        let w = g.size().x;
        p.galley(pos2(x, r.center().y - g.size().y / 2.0), g, color);
        x += w;
        x
    };
    let end = put(amount, 0.0);
    if let Some(c) = cur {
        let ir = Rect::from_center_size(pos2(end + 5.0 * k + icon / 2.0, r.center().y), vec2(icon, icon));
        currency_icon(p, ir, c);
    }
    if let Some(n) = note {
        put(n, if cur.is_some() { 14.0 * k + icon } else { 9.0 * k });
    }
    if let Some(g) = tag {
        let tr = Rect::from_min_size(
            pos2(r.left() + pad, r.top() - g.size().y * 0.75),
            g.size() + vec2(10.0 * k, 2.0 * k),
        );
        p.rect_filled(tr, CornerRadius::same(4), accent());
        p.galley(tr.min + vec2(5.0 * k, k), g, skin().bg0);
        return r.union(tr);
    }
    r
}

fn footer(ui: &Ui, lang: Language, at: egui::Pos2, k: f32, fetched: Option<std::time::SystemTime>) {
    let s = et(lang);
    let age = fetched.and_then(|t| t.elapsed().ok()).map(|a| {
        let age = crate::pages::economy::age_text(crate::i18n::tr(lang), a.as_secs());
        format!("poe.ninja · {age} · ")
    });
    let text = format!("{}{}", age.unwrap_or_default(), s.ov_close);
    let p = ui.painter();
    let g = p.layout_no_wrap(text, FontId::proportional(11.0 * k), skin().text_dim);
    let r = Rect::from_min_size(at, g.size() + vec2(16.0, 8.0) * k);
    p.rect_filled(r, CornerRadius::same(5), skin().bg1.gamma_multiply(0.9));
    p.galley(r.min + vec2(8.0, 4.0) * k, g, skin().text_dim);
}

fn message(ui: &Ui, text: &str, k: f32) {
    let p = ui.painter();
    let full = ui.max_rect().shrink(6.0);
    let g = p.layout(
        text.to_owned(),
        FontId::proportional(14.0 * k.max(0.8)),
        skin().text,
        full.width() - 32.0,
    );
    let r = Rect::from_center_size(full.center(), g.size() + vec2(32.0, 20.0));
    p.rect_filled(r, CornerRadius::same(R_MD), skin().bg1.gamma_multiply(0.96));
    p.rect_stroke(
        r,
        CornerRadius::same(R_MD),
        Stroke::new(1.0, skin().border),
        StrokeKind::Inside,
    );
    p.galley(
        Align2::CENTER_CENTER.anchor_size(r.center(), g.size()).min,
        g,
        skin().text,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(each: f64, quantity: u32) -> Option<Worth> {
        Some(Worth {
            each,
            quantity: Some(quantity),
        })
    }

    #[test]
    fn the_number_of_items_decides_the_best_row() {
        assert_eq!(best(&[w(10.0, 1), w(4.0, 3), None]), Some(1));
        assert_eq!(best(&[w(10.0, 1), None]), None, "nothing to compare with");
        assert_eq!(best(&[w(6.0, 2), w(12.0, 1)]), None, "equal rows");
        assert_eq!(best(&[]), None);
    }

    #[test]
    fn prices_go_left_when_there_is_no_room_on_the_right() {
        let game = Rect::from_min_size(pos2(100.0, 50.0), vec2(1920.0, 1080.0));
        assert_eq!(pills_x(game, 641.0), 691.0);
        assert!(pills_x(game, 1900.0) < 1900.0 - ROW_W);
    }
}
