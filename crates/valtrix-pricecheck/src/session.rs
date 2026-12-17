//! Price check session: owns the parsed item, editable filters and the latest result,
//! and runs valuations on a worker thread (never on the UI thread).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::SystemTime;

use valtrix_poe_data::{ItemData, ParseError, ParseWarning, parse_item};

use crate::demo::DemoMarket;
use crate::filters::{FilterDefaults, SearchFilters};
use crate::market::{MarketError, MarketSource};
use crate::valuation::{Progress, StepKind, ValuationConfig, ValuationResult, run_valuation};

#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Idle,
    Searching {
        step: usize,
        kind: StepKind,
    },
    Ready,
    /// Item class has no valuation logic yet (gems, currency, ...): no price is shown.
    Unsupported,
    Failed(String),
}

/// Gems and currency need dedicated logic (exchange market, gem levels); v1 does not
/// pretend to value them with the rare-item pipeline.
pub fn is_unsupported_for_valuation(item: &ItemData) -> bool {
    use valtrix_poe_data::Rarity;
    matches!(
        item.rarity,
        Some(Rarity::Gem | Rarity::Currency) | Some(Rarity::Other(_)) | None
    )
}

enum WorkerMsg {
    Progress(u64, Progress),
    Done(u64, Box<Result<ValuationResult, MarketError>>),
}

/// Which market source new checks use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceMode {
    Demo,
    /// Official trade site; needs [`PriceCheckSession::trade`] to be set.
    Trade,
}

pub struct PriceCheckSession {
    pub item: Option<ItemData>,
    pub warnings: Vec<ParseWarning>,
    /// Filters exactly as generated from the item (for reset / "modified" detection).
    pub original_filters: Option<SearchFilters>,
    pub filters: Option<SearchFilters>,
    /// Filters used for the currently displayed result.
    pub result_filters: Option<SearchFilters>,
    pub result: Option<ValuationResult>,
    /// Listings found so far by the running check (no estimate yet): shown while the
    /// remaining ladder steps run.
    pub partial: Option<ValuationResult>,
    pub result_time: Option<SystemTime>,
    pub phase: Phase,
    /// The error behind `Phase::Failed`, for localized messages.
    pub last_error: Option<MarketError>,
    pub source_mode: SourceMode,
    pub defaults: FilterDefaults,
    pub config: ValuationConfig,
    /// Shared official-trade source (one instance: its rate limiter and cache must
    /// outlive single checks).
    pub trade: Option<Arc<dyn MarketSource>>,
    source: Option<Arc<dyn MarketSource>>,
    generation: u64,
    cancel: Arc<AtomicBool>,
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Default for PriceCheckSession {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            item: None,
            warnings: Vec::new(),
            original_filters: None,
            filters: None,
            result_filters: None,
            result: None,
            partial: None,
            result_time: None,
            phase: Phase::Idle,
            last_error: None,
            source_mode: SourceMode::Demo,
            defaults: FilterDefaults::default(),
            config: ValuationConfig::default(),
            trade: None,
            source: None,
            generation: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            tx,
            rx,
            wake: None,
        }
    }
}

impl PriceCheckSession {
    /// Callback used by the worker to wake the UI (e.g. `egui::Context::request_repaint`).
    pub fn set_waker(&mut self, wake: Arc<dyn Fn() + Send + Sync>) {
        self.wake = Some(wake);
    }

    /// Parses clipboard text and immediately starts a valuation.
    pub fn check_text(&mut self, text: &str) -> Result<(), ParseError> {
        let parsed = parse_item(text)?;
        let filters = SearchFilters::from_item(&parsed.item, &self.defaults);
        self.source = Some(match (self.source_mode, &self.trade) {
            (SourceMode::Trade, Some(trade)) => trade.clone(),
            _ => Arc::new(DemoMarket::for_item(&parsed.item)),
        });
        self.item = Some(parsed.item);
        self.warnings = parsed.warnings;
        self.original_filters = Some(filters.clone());
        self.filters = Some(filters);
        self.result = None;
        self.result_filters = None;
        self.result_time = None;
        if self.item.as_ref().is_some_and(is_unsupported_for_valuation) {
            self.phase = Phase::Unsupported;
        } else {
            self.search();
        }
        Ok(())
    }

    /// (Re)runs the valuation with the current filters, cancelling any running one.
    pub fn search(&mut self) {
        let (Some(filters), Some(source)) = (self.filters.clone(), self.source.clone()) else {
            return;
        };
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.generation += 1;
        let generation = self.generation;
        let cancel = self.cancel.clone();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        let cfg = self.config;
        self.phase = Phase::Searching {
            step: 0,
            kind: StepKind::Exact,
        };
        self.partial = None;

        let spawned = std::thread::Builder::new().name("valuation".into()).spawn(move || {
            let notify = |msg: WorkerMsg| {
                let _ = tx.send(msg);
                if let Some(w) = &wake {
                    w();
                }
            };
            let result = run_valuation(source.as_ref(), &filters, &cfg, &cancel, |p| {
                notify(WorkerMsg::Progress(generation, p));
            });
            notify(WorkerMsg::Done(generation, Box::new(result)));
        });
        if let Err(e) = spawned {
            tracing::error!("failed to spawn valuation worker: {e}");
            self.phase = Phase::Failed(e.to_string());
        }
    }

    pub fn reset_filters(&mut self) {
        self.filters = self.original_filters.clone();
    }

    /// True when filters differ from the ones used for the displayed result.
    pub fn filters_dirty(&self) -> bool {
        self.result_filters.is_some() && self.filters != self.result_filters
    }

    pub fn filters_modified(&self) -> bool {
        self.filters != self.original_filters
    }

    /// The listings to show: the running check's partial ones while it searches,
    /// otherwise the last result's.
    pub fn listings_view(&self) -> Option<&ValuationResult> {
        match (&self.phase, &self.partial) {
            (Phase::Searching { .. }, Some(p)) => Some(p),
            _ => self.result.as_ref(),
        }
    }

    pub fn is_demo(&self) -> bool {
        self.source.as_ref().is_some_and(|s| s.is_demo())
    }

    pub fn clear(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.generation += 1;
        *self = Self {
            wake: self.wake.take(),
            source_mode: self.source_mode,
            trade: self.trade.take(),
            defaults: self.defaults,
            config: self.config,
            ..Self::default()
        };
    }

    /// Drains worker messages; call once per UI frame.
    pub fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Progress(g, Progress::StepStarted { index, kind }) if g == self.generation => {
                    self.phase = Phase::Searching { step: index, kind };
                }
                WorkerMsg::Progress(g, Progress::Partial(mut r)) if g == self.generation => {
                    // The price comes with the final result; the partial one only lists.
                    r.estimate = None;
                    self.partial = Some(*r);
                }
                WorkerMsg::Done(g, res) if g == self.generation => match *res {
                    Ok(r) => {
                        self.partial = None;
                        self.result = Some(r);
                        self.result_filters = self.filters.clone();
                        self.result_time = Some(SystemTime::now());
                        self.phase = Phase::Ready;
                    }
                    Err(MarketError::Cancelled) => {}
                    Err(e) => {
                        self.partial = None;
                        tracing::warn!("price check failed: {e}");
                        self.phase = Phase::Failed(e.to_string());
                        self.last_error = Some(e);
                    }
                },
                _ => {} // stale message from a cancelled run
            }
        }
    }
}
