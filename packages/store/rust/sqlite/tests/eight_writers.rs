//! Eight processes write 150 times each: every event is there and no write waits over a second.
mod common;

use std::{
    cell::Cell,
    collections::BTreeSet,
    io::{BufRead, BufReader},
    rc::Rc,
    time::{Duration, Instant},
};

use common::{input, ledger, spawn, storage, store, store_with, QueueLock, FOLD};
use fgos_store_core::{
    error::Error,
    ports::{
        ledger::Ledger,
        local::LocalStorage,
        lock::{Lock, LockGuard},
    },
    state::Query,
};

const WRITERS: usize = 8;
const WRITES: usize = 150;

/// The queue, noting how long the last caller waited in it.
struct Timed(QueueLock, Rc<Cell<Duration>>);

impl Lock for Timed {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        let asked = Instant::now();
        let guard = self.0.acquire();
        self.1.set(asked.elapsed());
        guard
    }
}

/// One writer; it does nothing in an ordinary run.
#[test]
fn child_entry() {
    let Some((role, dir)) = common::role() else {
        return;
    };
    let queued = Rc::new(Cell::new(Duration::ZERO));
    let mut store = store_with(&dir, Box::new(Timed(QueueLock::new(&dir), queued.clone())));
    common::say("ready");
    common::wait_for(&dir.join("go"));
    for n in 0..WRITES {
        let asked = Instant::now();
        store
            .ledger(&ledger())
            .unwrap()
            .append(&[input(&format!("{role}-{n}"))])
            .unwrap();
        common::say(&format!(
            "{} {}",
            asked.elapsed().as_micros(),
            queued.get().as_micros()
        ));
    }
}

#[test]
fn eight_processes_write_without_losing_an_event_or_waiting_a_second() {
    // Beside the build output, on a disk: the temporary directory may be memory, where a commit costs nothing.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("eight-writers-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    drop(store(&dir));
    let mut children: Vec<_> = (0..WRITERS)
        .map(|n| spawn(&format!("w{n}"), &dir))
        .collect();
    let mut outputs: Vec<_> = children
        .iter_mut()
        .map(|child| {
            BufReader::new(child.stdout.take().unwrap())
                .lines()
                .map_while(Result::ok)
                .filter_map(|line| line.strip_prefix("child ").map(str::to_owned))
        })
        .collect();
    for output in &mut outputs {
        assert_eq!(output.next().as_deref(), Some("ready"));
    }
    let started = Instant::now();
    std::fs::write(dir.join("go"), "").unwrap();
    // Each output is drained on its own thread: a writer must never wait for its reader.
    let (mut whole, mut queue): (Vec<u64>, Vec<u64>) = std::thread::scope(|scope| {
        let readers: Vec<_> = outputs
            .into_iter()
            .map(|output| scope.spawn(move || output.collect::<Vec<_>>()))
            .collect();
        readers
            .into_iter()
            .flat_map(|reader| reader.join().unwrap())
            .map(|line| {
                let (whole, queue) = line.split_once(' ').unwrap();
                (whole.parse::<u64>().unwrap(), queue.parse::<u64>().unwrap())
            })
            .unzip()
    });
    let total = started.elapsed();
    for child in &mut children {
        assert!(child.wait().unwrap().success(), "a writer failed");
    }
    whole.sort_unstable();
    queue.sort_unstable();
    let ms = |us: u64| us as f64 / 1000.0;
    let at99 = |all: &[u64]| ms(all[all.len() * 99 / 100]);
    println!(
        "{} writes in {total:?}; whole write: longest {:.0} ms, p99 {:.0} ms; in the queue: longest {:.0} ms, p99 {:.0} ms",
        whole.len(),
        ms(*whole.last().unwrap()),
        at99(&whole),
        ms(*queue.last().unwrap()),
        at99(&queue),
    );

    let local = storage(&dir).unwrap();
    let events = local.events(&ledger()).unwrap();
    let keys: BTreeSet<&str> = events
        .iter()
        .map(|e| e.payload["key"].as_str().unwrap())
        .collect();
    assert_eq!(events.len(), WRITERS * WRITES);
    assert_eq!(keys.len(), WRITERS * WRITES);
    assert_eq!(
        local
            .held(&ledger())
            .unwrap()
            .into_values()
            .collect::<Vec<_>>(),
        [(WRITERS * WRITES) as u64],
        "one clone, one unbroken run"
    );
    assert_eq!(
        local
            .rows(&ledger(), FOLD, &Query::default())
            .unwrap()
            .len(),
        WRITERS * WRITES
    );
    assert_eq!(whole.len(), WRITERS * WRITES);
    assert!(
        *whole.last().unwrap() < 1_000_000,
        "a write took {:.0} ms",
        ms(*whole.last().unwrap())
    );
    // Windows removes no file that is still open.
    drop(local);
    std::fs::remove_dir_all(&dir).unwrap();
}
