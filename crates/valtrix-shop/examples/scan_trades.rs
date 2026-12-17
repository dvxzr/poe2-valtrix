//! Developer check: runs the trade tracker over a `Client.txt` (detected, or the path
//! given) in memory and prints only counts by kind and status — no names, items or
//! chat text.
//!
//! `cargo run -p valtrix-shop --example scan_trades [-- <path>]`

use std::collections::BTreeMap;

use valtrix_shop::store::Store;
use valtrix_shop::tracker::Tracker;

fn main() {
    let Some(path) = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .or_else(valtrix_clientlog::detect)
    else {
        println!("no Client.txt found");
        return;
    };
    let started = std::time::Instant::now();
    let mut tail = valtrix_clientlog::Tailer::new(&path, Default::default());
    let mut store = Store::default();
    let mut tracker = Tracker::new();
    loop {
        let p = tail
            .poll(8 << 20, |l| {
                tracker.feed_line(l, &mut store);
            })
            .expect("read");
        if p.at_end {
            break;
        }
    }
    tracker.expire(valtrix_clientlog::LogTime::now_local(), &mut store);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for e in &store.entries {
        *counts
            .entry(format!("{:?} {:?} {:?}", e.kind, e.direction, e.status))
            .or_default() += 1;
    }
    println!("{} entries in {:?}", store.entries.len(), started.elapsed());
    for (k, n) in counts {
        println!("  {k}: {n}");
    }
}
