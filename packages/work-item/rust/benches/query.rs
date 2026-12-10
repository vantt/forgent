//! Times every query over a synthetic view of 1000 items and 3000 links (`cargo bench -p fgos-work-item`).
//! Each must answer in under 10 ms in-process; the bench fails otherwise.

use std::time::{Duration, Instant};

use fgos_work_item::model::view::View;
use fgos_work_item::query;

#[path = "../tests/query/support.rs"]
mod support;

const LIMIT: Duration = Duration::from_millis(10);
const RUNS: u32 = 20;
const NOW: &str = "2026-12-10T00:00:00Z";

fn main() {
    let view = synthetic();
    let links: usize = view.items.values().map(|i| i.links.depends_on.len()).sum();
    println!("view: {} items, {} links", view.items.len(), links);
    let mut failed = false;
    let mut run = |name: &str, f: &dyn Fn() -> usize| {
        let mut worst = Duration::ZERO;
        let mut total = Duration::ZERO;
        let mut rows = 0;
        for _ in 0..RUNS {
            let start = Instant::now();
            rows = std::hint::black_box(f());
            let took = start.elapsed();
            worst = worst.max(took);
            total += took;
        }
        let verdict = if worst < LIMIT { "ok" } else { "OVER 10 ms" };
        failed |= worst >= LIMIT;
        println!(
            "{:<14} mean {:>10.3?}  worst {:>10.3?}  rows {:<5} {}",
            name,
            total / RUNS,
            worst,
            rows,
            verdict
        );
    };
    run("ready", &|| query::ready(&view, NOW).len());
    run("order", &|| {
        query::order(&view)
            .unwrap()
            .layers
            .iter()
            .map(Vec::len)
            .sum()
    });
    run("what-if", &|| query::what_if(&view, NOW, "i0003").len());
    run("stale-blocked", &|| {
        query::stale_blocked(&view, "2026-12-05").len()
    });
    run("top-unblock", &|| query::top_unblock(&view, None, 10).len());
    run("top-unblock-g", &|| {
        query::top_unblock(&view, Some("g1"), 10).len()
    });
    run("goal", &|| query::goal_scope(&view, "g1").len());
    run("goals", &|| query::goals(&view).len());
    if failed {
        eprintln!("a query took 10 ms or more");
        std::process::exit(1);
    }
}

/// 1000 items; each of the 3000 links points at a lower-numbered item, so the graph is acyclic.
fn synthetic() -> View {
    let statuses = [
        "todo",
        "todo",
        "done",
        "blocked",
        "awaiting-human",
        "backlog",
    ];
    let mut items = Vec::new();
    for n in 0..1000usize {
        let mut it = support::item(&format!("i{:04}", n), statuses[n % statuses.len()]);
        it.created = format!("2026-12-{:02}", 1 + n % 9);
        if n % 10 == 0 {
            it.goal = Some("g1".into());
        }
        if n >= 3 {
            it.links.depends_on = (1..=3usize)
                .map(|k| format!("i{:04}", (n * (k * 7 + 3) + k) % n))
                .collect();
        }
        items.push(it);
    }
    let mut g = support::item("g1", "todo");
    g.work_type = "goal".into();
    g.goal_rank = Some(1);
    items.push(g);
    support::view(items)
}
