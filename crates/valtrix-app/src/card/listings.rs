//! Listings found by the search ladder, cheapest first, in aligned columns:
//! asking price as listed · seller · similarity · listed ago · what it is worth in the
//! card's currency, when it was listed in another one.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, CornerRadius, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use valtrix_pricecheck::currency::{Currency, most_common};
use valtrix_pricecheck::session::Phase;
use valtrix_pricecheck::valuation::{Exclusion, ScoredListing, ValuationResult};

use super::format::{age, mod_text, value};
use super::{chosen_currency, price_currency};
use crate::i18n::{Tr, currency_name, data_lang, fmt1};
use crate::shared::Shared;
use crate::theme::*;
use crate::widgets::*;

const MAX_ROWS: usize = 30;
const ROW_H: f32 = 26.0;
/// Row height of the dense overlays (minimal, game-like).
const ROW_H_DENSE: f32 = 23.0;

/// Which columns the table has.
#[derive(Clone, Copy, PartialEq)]
pub enum Table {
    /// Price · seller · similarity · listed.
    Full,
    /// Price · item level · seller · listed.
    Compact,
    /// [`Table::Compact`] with dense rows and the listing's quality.
    Dense,
    /// [`Table::Dense`] without any trace of the estimate: no range marks, nothing
    /// dimmed or labelled as excluded.
    Plain,
}

impl Table {
    fn compact(self) -> bool {
        self != Self::Full
    }

    fn quality(self) -> bool {
        matches!(self, Self::Dense | Self::Plain)
    }

    fn row_h(self) -> f32 {
        if self.quality() { ROW_H_DENSE } else { ROW_H }
    }
}

/// Column layout (x offsets from the row's left edge). The seller column takes
/// whatever is left between the price and the similarity columns.
struct Cols {
    price_right: f32,
    icon_x: f32,
    seller_x: f32,
    seller_w: f32,
    sim_x: f32,
    sim_w: f32,
    age_right: f32,
    table: Table,
    ilvl_right: f32,
    quality_right: f32,
}

impl Cols {
    /// `right_w`: width of the widest right-hand cell (≈ value / exclusion chip).
    fn new(width: f32, right_w: f32, table: Table) -> Self {
        let right = if right_w > 0.0 { right_w + 12.0 } else { 0.0 };
        let age_right = width - 6.0 - right;
        let sim_w = 72.0;
        let sim_x = age_right - 38.0 - 10.0 - sim_w;
        // Compact: price · ilvl · seller (fills the middle) · listed; no similarity bar.
        let ilvl_right = 124.0;
        let compact = table.compact();
        let quality_right = ilvl_right + 40.0;
        let seller_x = match table {
            Table::Full => 94.0,
            Table::Compact => ilvl_right + 18.0,
            Table::Dense | Table::Plain => quality_right + 16.0,
        };
        let seller_end = if compact { age_right - 48.0 } else { sim_x - 12.0 };
        Self {
            price_right: 58.0,
            icon_x: 64.0,
            seller_x,
            seller_w: (seller_end - seller_x).max(40.0),
            sim_x,
            sim_w,
            age_right,
            table,
            ilvl_right,
            quality_right,
        }
    }
}

/// The currency prices in other ones are compared in: the forced display currency, else
/// the one most rows are listed in (the cheaper one on a tie).
fn column_currency(rows: &[&ScoredListing], forced: Option<Currency>) -> Currency {
    if let Some(c) = forced {
        return c;
    }
    // Rows come cheapest first, so the cheaper currency wins a tie.
    most_common(rows.iter().map(|s| s.listing.price.currency)).unwrap_or(Currency::Exalted)
}

/// Text in the right-hand cell of a row, if any.
fn right_cell(t: &Tr, r: &ValuationResult, s: &ScoredListing, unit: Currency, table: Table) -> Option<RightCell> {
    if let Some(ex) = s.excluded.filter(|_| table != Table::Plain) {
        return Some(RightCell::Excluded(match ex {
            Exclusion::LowSimilarity => t.excl_low_similarity,
            Exclusion::SellerCap => t.excl_seller_cap,
            Exclusion::Outlier => t.excl_outlier,
        }));
    }
    (s.listing.price.currency != unit).then(|| {
        let v = r.rates.from_exalted(s.price_ex, unit);
        let v = if v >= 100.0 { v.round() } else { v };
        RightCell::Worth(format!("≈ {} {}", value(v), unit.short()))
    })
}

enum RightCell {
    Excluded(&'static str),
    /// The asking price in the currency of most listings ("≈ 0.2 chaos").
    Worth(String),
}

fn right_cell_width(ui: &Ui, cell: &RightCell) -> f32 {
    let text_w =
        |s: &str, size: f32| ui.fonts_mut(|f| f.layout_no_wrap(s.to_owned(), regular(size), skin().text).size().x);
    match cell {
        RightCell::Excluded(s) => text_w(s, 11.0) + 12.0,
        RightCell::Worth(s) => text_w(s, 11.5),
    }
}

/// Returns true when "show more" was clicked.
pub fn show(ui: &mut Ui, sh: &Shared, t: &Tr, r: &ValuationResult, table: Table) -> bool {
    if r.listings.is_empty() {
        ui.label(RichText::new(t.listings_empty).color(skin().text_faint));
        return false;
    }
    let forced = chosen_currency(sh, r);
    let mut rows: Vec<&ScoredListing> = r.listings.iter().collect();
    if r.steps.len() > 1 {
        rows.sort_by(|a, b| a.price_ex.total_cmp(&b.price_ex));
    } else {
        // One search: in the trade site's order, so both lists read the same.
        rows.sort_by_key(|s| s.place);
    }

    let width = ui.available_width();
    let shown = &rows[..rows.len().min(MAX_ROWS)];
    let unit = column_currency(shown, forced);
    let right_w = shown
        .iter()
        .filter_map(|s| right_cell(t, r, s, unit, table))
        .map(|c| right_cell_width(ui, &c))
        .fold(0.0, f32::max)
        .min(width * 0.26);
    let cols = Cols::new(width, right_w, table);
    header(ui, t, &cols, width);
    let estimate = r
        .estimate
        .filter(|_| sh.config.price_check.show_estimate && table != Table::Plain);
    let band = estimate.map(|e| (e.low_ex, e.high_ex));
    for (i, s) in rows.iter().take(MAX_ROWS).enumerate() {
        ui.push_id(i, |ui| row(ui, sh, t, r, s, unit, &cols, band));
    }
    if rows.len() > MAX_ROWS {
        ui.label(
            RichText::new(format!("+{}", rows.len() - MAX_ROWS))
                .size(12.0)
                .color(skin().text_faint),
        );
    }
    let clicked = more_row(ui, sh, t, r);
    ui.add_space(6.0);
    ui.label(
        RichText::new(t.listing_disclaimer)
            .size(12.0)
            .italics()
            .color(skin().text_faint),
    );
    clicked
}

/// "Show 10 more": the rest of the found listings, fetched only on request (one
/// trade request, no new search).
fn more_row(ui: &mut Ui, sh: &Shared, t: &Tr, r: &ValuationResult) -> bool {
    let left = r.more_count();
    let s = &sh.session;
    if left == 0 || s.phase != Phase::Ready {
        return false;
    }
    let mut clicked = false;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if s.more_loading {
            ui.add(egui::Spinner::new().size(13.0).color(accent()));
            ui.label(RichText::new(t.more_loading).size(12.0).color(skin().text_dim));
            return;
        }
        // One fetch, and the button says so.
        let label = format!("{} · {}", fmt1(t.more_fmt, left.min(10)), fmt1(t.req_cost_fmt, 1));
        clicked = ui
            .add(egui::Button::new(RichText::new(label).size(12.5)))
            .on_hover_text(t.more_tip)
            .clicked();
        if let Some(e) = &s.more_error {
            let text = super::error_text(t, e).unwrap_or_else(|| e.to_string());
            ui.label(RichText::new(text).size(12.0).color(DANGER));
        }
    });
    clicked
}

fn header(ui: &mut Ui, t: &Tr, c: &Cols, width: f32) {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
    resp.on_hover_text(t.sorted_by_price);
    let p = ui.painter();
    let y = rect.center().y;
    let f = semibold(11.0);
    let col = skin().text_faint;
    // Prices are sorted ascending: the arrow sits on the price column.
    p.text(
        pos2(rect.left() + 8.0, y),
        Align2::LEFT_CENTER,
        format!("{} ↑", t.col_price.to_uppercase()),
        f.clone(),
        col,
    );
    p.text(
        pos2(rect.left() + c.seller_x, y),
        Align2::LEFT_CENTER,
        t.col_seller.to_uppercase(),
        f.clone(),
        col,
    );
    if c.table.quality() {
        p.text(
            pos2(rect.left() + c.quality_right, y),
            Align2::RIGHT_CENTER,
            "Q%",
            f.clone(),
            col,
        );
    }
    if c.table.compact() {
        p.text(
            pos2(rect.left() + c.ilvl_right, y),
            Align2::RIGHT_CENTER,
            t.col_ilvl.to_uppercase(),
            f.clone(),
            col,
        );
    } else {
        p.text(
            pos2(rect.left() + c.sim_x, y),
            Align2::LEFT_CENTER,
            t.col_match.to_uppercase(),
            f.clone(),
            col,
        );
    }
    p.text(
        pos2(rect.left() + c.age_right, y),
        Align2::RIGHT_CENTER,
        t.col_listed.to_uppercase(),
        f,
        col,
    );
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    sh: &Shared,
    t: &Tr,
    r: &ValuationResult,
    s: &ScoredListing,
    unit: Currency,
    c: &Cols,
    band: Option<(f64, f64)>,
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), c.table.row_h()), Sense::click());
    let excluded = s.excluded.is_some() && c.table != Table::Plain;
    // The estimate range is in roll-adjusted terms.
    let in_band = band.is_some_and(|(lo, hi)| s.adjusted_ex >= lo && s.adjusted_ex <= hi) && !excluded;
    let h = anim(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let p = ui.painter();
    if h > 0.0 {
        p.rect_filled(rect, CornerRadius::same(R_SM), skin().bg3.gamma_multiply(h));
    }
    // Rows inside the estimate range get a slim neon marker.
    if in_band {
        let m = Rect::from_min_size(pos2(rect.left(), rect.top() + 6.0), vec2(2.0, rect.height() - 12.0));
        gradient_rect(p, m, 1, 0.9);
    }
    let alpha = if excluded { 0.42 } else { 1.0 };
    let y = rect.center().y;
    let x0 = rect.left();

    // Price: amount right-aligned in its column, currency icon in a fixed slot, as listed.
    let price = s.listing.price;
    p.text(
        pos2(x0 + c.price_right, y),
        Align2::RIGHT_CENTER,
        value(price.amount),
        semibold(13.5),
        skin().text.gamma_multiply(alpha),
    );
    let icon = Rect::from_center_size(pos2(x0 + c.icon_x + 9.0, y), vec2(20.0, 20.0));
    currency_icon(p, icon, price.currency);

    if c.table.quality() {
        let q = s.listing.quality;
        p.text(
            pos2(x0 + c.quality_right, y),
            Align2::RIGHT_CENTER,
            format!("{q}%"),
            regular(12.5),
            if q > 0 { skin().text_dim } else { skin().text_faint }.gamma_multiply(alpha),
        );
    }
    if c.table.compact() {
        let ilvl = s.listing.item_level.map_or_else(|| "—".to_owned(), |l| l.to_string());
        p.text(
            pos2(x0 + c.ilvl_right, y),
            Align2::RIGHT_CENTER,
            ilvl,
            regular(12.5),
            skin().text_dim.gamma_multiply(alpha),
        );
    }
    {
        // Seller account: the name truncates with "…", the #discriminator always stays.
        let seller = &s.listing.seller;
        let (name, tag) = seller.split_once('#').map_or((seller.as_str(), ""), |(n, d)| (n, d));
        let tag_g = (!tag.is_empty()).then(|| {
            p.layout_no_wrap(
                format!("#{tag}"),
                regular(11.0),
                skin().text_faint.gamma_multiply(alpha),
            )
        });
        let tag_w = tag_g.as_ref().map_or(0.0, |g| g.size().x);
        let mut job = LayoutJob::single_section(
            name.to_owned(),
            TextFormat {
                font_id: regular(12.0),
                color: skin().text_dim.gamma_multiply(alpha),
                ..Default::default()
            },
        );
        job.wrap = TextWrapping::truncate_at_width((c.seller_w - tag_w).max(28.0));
        let name_g = ui.fonts_mut(|f| f.layout_job(job));
        let name_w = name_g.size().x;
        p.galley(
            pos2(x0 + c.seller_x, y - name_g.size().y / 2.0),
            name_g,
            skin().text_dim,
        );
        if let Some(g) = tag_g {
            p.galley(
                pos2(x0 + c.seller_x + name_w, y - g.size().y / 2.0 + 0.5),
                g,
                skin().text_faint,
            );
        }
    }
    if !c.table.compact() {
        // Similarity bar.
        let bar = Rect::from_min_size(pos2(x0 + c.sim_x, y - 2.0), vec2(c.sim_w - 36.0, 4.0));
        p.rect_filled(bar, CornerRadius::same(2), skin().bg4);
        let mut fill = bar;
        fill.set_width(bar.width() * s.similarity.score.clamp(0.0, 1.0));
        p.rect_filled(
            fill,
            CornerRadius::same(2),
            score_color(s.similarity.score).gamma_multiply(alpha),
        );
        p.text(
            pos2(x0 + c.sim_x + c.sim_w, y),
            Align2::RIGHT_CENTER,
            format!("{:.0}%", s.similarity.score * 100.0),
            regular(12.0),
            skin().text_dim.gamma_multiply(alpha),
        );
    }

    // Listed ago.
    p.text(
        pos2(x0 + c.age_right, y),
        Align2::RIGHT_CENTER,
        age(t, s.listing.indexed_hours_ago),
        regular(12.0),
        skin().text_dim.gamma_multiply(alpha),
    );

    // Right column: exclusion reason, or the price in the card's currency when it differs.
    let right = rect.right() - 6.0;
    match right_cell(t, r, s, unit, c.table) {
        Some(RightCell::Excluded(txt)) => {
            let g = p.layout_no_wrap(txt.to_owned(), regular(11.0), skin().text_dim);
            let chip = Rect::from_min_max(pos2(right - g.size().x - 12.0, y - 9.0), pos2(right, y + 9.0));
            p.rect(
                chip,
                CornerRadius::same(R_SM),
                skin().bg3,
                Stroke::new(1.0, skin().border_soft),
                egui::StrokeKind::Inside,
            );
            p.galley(pos2(chip.left() + 6.0, y - g.size().y / 2.0), g, skin().text_dim);
        }
        Some(RightCell::Worth(text)) => {
            p.text(
                pos2(right, y),
                Align2::RIGHT_CENTER,
                text,
                regular(12.0),
                skin().text_faint,
            );
        }
        None => {}
    }

    smooth_tooltip(ui, &resp, 340.0, |ui| tooltip(ui, sh, t, r, s));
    // Click: that seller's matching offers on the trade site (no per-listing URLs exist).
    if resp.clicked()
        && let (Some(f), Some(item)) = (sh.session.filters.as_ref(), sh.session.item.as_ref())
    {
        let link = valtrix_pricecheck::trade_url::build_for_seller(
            f,
            item,
            data_lang(sh.config.general.language),
            &sh.config.price_check.league,
            &s.listing.seller,
        );
        if let Err(e) = open::that(&link.url) {
            tracing::warn!("open trade link: {e}");
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
}

fn tooltip(ui: &mut Ui, sh: &Shared, t: &Tr, r: &ValuationResult, s: &ScoredListing) {
    let lang = data_lang(sh.config.general.language);
    ui.set_max_width(340.0);
    ui.label(sb(crate::game_text::name(&s.listing.base_type), 13.0));
    ui.label(
        RichText::new(format!("{} {}", t.col_seller, s.listing.seller))
            .size(12.0)
            .color(skin().text_dim),
    );
    ui.label(
        RichText::new(format!(
            "{} {}",
            value(s.listing.price.amount),
            currency_name(t, s.listing.price.currency)
        ))
        .size(12.0)
        .color(currency_color(s.listing.price.currency)),
    );
    if (s.similarity.roll_factor - 1.0).abs() >= 0.03 {
        let (a, cur) = price_parts(&r.rates, s.adjusted_ex, Some(price_currency(sh, r)));
        ui.label(
            RichText::new(fmt1(t.listing_adjusted_fmt, format!("{a} {}", currency_name(t, cur))))
                .size(12.0)
                .color(skin().text_dim),
        );
    }
    ui.separator();
    caption(ui, t.listing_stats_header);
    let filters = sh.session.filters.as_ref();
    for st in &s.listing.stats {
        let ours = filters
            .and_then(|f| f.stats.iter().find(|x| x.template == st.template))
            .and_then(|x| x.item_value);
        let color = match ours {
            Some(v) if st.value >= v => OK,
            Some(_) => ORANGE,
            None => skin().text_faint,
        };
        // Listings carry one number per stat; for "# to #" ranges it is the average.
        let en = if st.template.contains("# to #") {
            st.template.replacen("# to #", &format!("~{}", value(st.value)), 1)
        } else {
            st.template.replacen('#', &value(st.value), 1)
        };
        ui.label(RichText::new(mod_text(&st.template, &en, lang)).size(12.0).color(color));
    }
    if let Some(f) = filters {
        for missing in f
            .stats
            .iter()
            .filter(|x| x.item_value.is_some() && s.listing.stat(&x.template).is_none())
        {
            ui.label(
                RichText::new(format!("× {}", mod_text(&missing.template, &missing.text, lang)))
                    .size(12.0)
                    .color(DANGER.gamma_multiply(0.8)),
            );
        }
    }
    ui.add_space(4.0);
    ui.label(RichText::new(t.listing_open_hint).size(11.0).color(skin().text_faint));
}
