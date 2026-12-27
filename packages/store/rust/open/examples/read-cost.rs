//! What opening a ledger and taking its kept state costs, and how that grows with history.
//!
//! `cargo run --release -p fgos-store-open --example read-cost` builds a scratch history twice the second time.
//! `... --example read-cost -- --from <clone>` instead fetches the event refs of an existing clone into a scratch
//! origin and measures on that data; the clone is only read, and only counts and times are printed.
//! `TMPDIR` chooses the disk the scratch repositories are on.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{git, input, rules, state_of, writer, World, ITEMS, LEDGER};
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    ports::ledger::{Decision, EventInput, Ledger},
    state::{FieldValue, FoldRule, Query, Row, Rows},
};
use fgos_store_open::{open_for_reading, open_for_writing, OpenStore, Setup};
use std::{path::Path, time::Instant};

const SAMPLES: usize = 200;
const OPEN: usize = 500;
const BATCH: usize = 100;

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

fn p95(mut run: impl FnMut() -> usize) -> (f64, f64, usize) {
    let mut rows = 0;
    let mut times: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            rows = run();
            ms(start)
        })
        .collect();
    times.sort_by(f64::total_cmp);
    (times[SAMPLES / 2], times[SAMPLES * 95 / 100], rows)
}

fn open_entries() -> Query {
    Query {
        wanted: vec![("open".into(), FieldValue::Boolean(true))],
        ..Query::default()
    }
}

fn event(key: String, open: bool) -> EventInput {
    EventInput {
        payload: serde_json::json!({ "key": key, "open": open, "text": "x".repeat(300) }),
        ..input("")
    }
}

/// The fold measured, alone: the other fold of the tests keeps one row that grows with the history.
fn setup(dir: &Path) -> Setup {
    let mut setup = common::setup(dir);
    setup.rules = rules().into_iter().filter(|r| r.name() == ITEMS).collect();
    setup
}

fn write_to(dir: &Path) -> OpenStore {
    open_for_writing(dir, setup(dir), writer())
        .unwrap()
        .unwrap()
}

fn push(store: &OpenStore) {
    use fgos_store_core::ports::durable::DurablePlace;
    let mut place = store.durable_place().unwrap();
    let held = place.held().unwrap();
    place
        .take(&store.store().due_for_durable(&held).unwrap())
        .unwrap();
}

/// Appends closed entries in batches, each batch pushed as one commit.
fn grow(store: &mut OpenStore, from: usize, to: usize) {
    let mut place = store.durable_place().unwrap();
    for start in (from..to).step_by(BATCH) {
        let batch: Vec<EventInput> = (start..to.min(start + BATCH))
            .map(|n| event(format!("closed-{n:07}"), false))
            .collect();
        store.ledger(LEDGER).unwrap().append(&batch).unwrap();
        use fgos_store_core::ports::durable::DurablePlace;
        let due = store
            .store()
            .due_for_durable(&place.held().unwrap())
            .unwrap();
        place.take(&due).unwrap();
    }
}

fn measure(dir: &Path, events: usize) {
    let (median, high, rows) = p95(|| {
        let mut store = open_for_reading(dir, setup(dir)).unwrap().unwrap();
        let state = store
            .ledger(LEDGER)
            .unwrap()
            .select(ITEMS, &open_entries())
            .unwrap();
        state.rows.len()
    });
    println!("{events} events: open for reading + open entries ({rows} rows): median {median:.1} ms, p95 {high:.1} ms");
    let (median, high, _) = p95(|| {
        let mut store = write_to(dir);
        let state = store
            .ledger(LEDGER)
            .unwrap()
            .select(ITEMS, &open_entries())
            .unwrap();
        state.rows.len()
    });
    println!(
        "{events} events: open for writing + open entries: median {median:.1} ms, p95 {high:.1} ms"
    );

    let mut store = write_to(dir);
    let start = Instant::now();
    common::append(&mut store, "plain");
    println!("{events} events: one append: {:.1} ms", ms(start));
    let read = store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .positions;
    let start = Instant::now();
    store
        .ledger(LEDGER)
        .unwrap()
        .append_after(&read, &mut |_| Ok(Decision::Write(vec![input("if")])))
        .unwrap();
    println!(
        "{events} events: one conditional write (held under the short lock): {:.1} ms",
        ms(start)
    );
    push(&store);

    let start = Instant::now();
    store.durable_place().unwrap();
    println!(
        "{events} events: opening the durable place (walks every mirror): {:.0} ms",
        ms(start)
    );
}

/// A second clone takes the whole history from the origin.
fn first_pull(world: &World, name: &str, events: usize) {
    let dir = world.clone(name, "machine-pull");
    let mut store = write_to(&dir);
    let start = Instant::now();
    let pulled = store.pull().unwrap();
    println!(
        "{events} events: a new clone's first pull ({} stored): {:.0} ms",
        pulled.stored,
        ms(start)
    );
}

fn synthetic(events: usize) {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    let open: Vec<EventInput> = (0..OPEN)
        .map(|n| event(format!("open-{n:05}"), true))
        .collect();
    store.ledger(LEDGER).unwrap().append(&open).unwrap();
    let start = Instant::now();
    grow(&mut store, 0, events);
    println!(
        "built {events} closed and {OPEN} open entries, {} commits, in {:.0} s",
        events / BATCH + 1,
        ms(start) / 1000.0
    );
    measure(&dir, events);
    first_pull(&world, "b", events);
    let start = Instant::now();
    grow(&mut store, events, events * 2);
    println!("doubled the history in {:.0} s", ms(start) / 1000.0);
    measure(&dir, events * 2);
    first_pull(&world, "c", events * 2);
}

/// The last event of each subject, open unless it says it is done: a stand-in for an owner's rule.
struct Latest(LedgerId);

impl FoldRule for Latest {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        ITEMS
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let text = |name: &str| event.payload.get(name).and_then(serde_json::Value::as_str);
        let key = text("id")
            .or_else(|| text("itemId"))
            .map_or_else(|| format!("{}:{}", event.origin, event.seq), str::to_owned);
        let open = text("status") != Some("done");
        rows.put(Row {
            value: event.payload.clone(),
            fields: [("open".to_owned(), FieldValue::Boolean(open))].into(),
            key,
        });
        Ok(())
    }
}

fn real_setup(dir: &Path, ledger: &LedgerId) -> Setup {
    let mut declarations = Declarations::new();
    declarations
        .add_document(&format!(
            r#"{{"v":1,"types":[],"ledgers":[{{"ledger":"{ledger}","folds":[
                {{"name":"{ITEMS}","ruleVersion":1,"fields":[{{"name":"open","type":"boolean"}}]}}]}}]}}"#
        ))
        .unwrap();
    Setup {
        declarations,
        rules: vec![Box::new(Latest(ledger.clone()))],
        state_root: Some(state_of(dir)),
        link: None,
    }
}

fn real(source: &str) {
    let world = World::new();
    for refs in [
        "+refs/fgos/remotes/origin/events/*:refs/fgos/events/*",
        "+refs/fgos/events/*:refs/fgos/events/*",
    ] {
        git(&world.remote, &["fetch", "-q", source, refs]);
    }
    let dir = world.clone("a", "machine-reader");
    let mut store = write_to(&dir);
    let start = Instant::now();
    let pulled = store.pull().unwrap();
    println!(
        "real data: {} events taken from the event refs in {:.0} ms, {} mirrors or writers skipped",
        pulled.stored,
        ms(start),
        pulled.skipped.len()
    );
    let start = Instant::now();
    store.durable_place().unwrap();
    println!("real data: opening the durable place: {:.0} ms", ms(start));
    let held = store.held().unwrap();
    let mut ledgers: std::collections::BTreeMap<String, u64> = Default::default();
    for (writer, high) in held {
        let (_, ledger) = writer.split_once(':').unwrap();
        *ledgers.entry(ledger.to_owned()).or_default() += high;
    }
    drop(store);
    for (name, events) in ledgers {
        let ledger = LedgerId::parse(&name).unwrap();
        let open = || {
            open_for_writing(&dir, real_setup(&dir, &ledger), writer())
                .unwrap()
                .unwrap()
        };
        let take = |mut store: OpenStore| {
            store
                .ledger(&name)
                .unwrap()
                .select(ITEMS, &open_entries())
                .unwrap()
                .rows
                .len()
        };
        let start = Instant::now();
        take(open());
        let fold = ms(start);
        let (median, high, rows) = p95(|| take(open()));
        println!("real {name}: {events} events, first fold {fold:.0} ms; open + open entries ({rows} rows): median {median:.1} ms, p95 {high:.1} ms");
    }
    std::fs::rename(dir.parent().unwrap(), "/var/tmp/fgos-p6/identity/kept").unwrap();
    std::mem::forget(world);
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--from") => real(&args.next().expect("--from <clone>")),
        Some(events) => synthetic(events.parse().expect("number of closed entries")),
        None => synthetic(20_000),
    }
}
