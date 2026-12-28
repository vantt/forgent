//! A window ledger through an opened store's sync and retention, with real git: a bare origin and clones of it.
#![cfg(unix)]
mod common;

use common::*;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    pace::Pace,
    ports::{
        ledger::Ledger,
        window::{day_of, end_day},
    },
    state::{FoldRule, Row, Rows},
};
use fgos_store_open::{open_for_writing, OpenStore, Paced, SyncRequest, Synced};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const WINDOW: &str = "project:recent";
const DAY: u64 = 86_400;
const DAYS: u32 = 4;
const PERIOD: u32 = 2;

const SYNC: SyncRequest<'static> = SyncRequest {
    remote: "origin",
    no_push: false,
    opportunistic: false,
};

/// One row per key.
struct Seen(LedgerId);
impl FoldRule for Seen {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "seen"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["key"].as_str().unwrap_or_default().to_owned(),
            value: true.into(),
            fields: BTreeMap::new(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}
impl MergeRule for Seen {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

/// [`setup`] with [`WINDOW`] declared, on the machine's clock: the core's clock is not one a caller of an opened
/// store can set, so periods pass by the days a ref is named with, and a period that rolls is made with refs of
/// earlier end days.
fn open_days(dir: &Path, days: u32) -> OpenStore {
    let mut given = setup(dir);
    given
        .declarations
        .add_document(&format!(
            r#"{{"v":1,"types":[],"ledgers":[{{"ledger":"{WINDOW}","durable":"git-window","keep":{days},"period":{PERIOD},"state":"mergeable","folds":[{{"name":"seen","ruleVersion":1}}]}}]}}"#
        ))
        .unwrap();
    given
        .rules
        .push(Box::new(Seen(LedgerId::parse(WINDOW).unwrap())));
    open_for_writing(dir, given, writer()).unwrap().unwrap()
}

fn open(dir: &Path) -> OpenStore {
    open_days(dir, DAYS)
}

fn write_at(store: &mut OpenStore, key: &str, at_sec: u64) {
    let ts = fgos_identity::text::iso_utc(at_sec, 0);
    store
        .ledger(WINDOW)
        .unwrap()
        .append(&[input_at(key, &ts)])
        .unwrap();
}

fn write(store: &mut OpenStore, key: &str) {
    write_at(store, key, now_sec());
}

fn now_sec() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn sync(store: &mut OpenStore) -> Synced {
    let synced = store.sync(SYNC).unwrap();
    assert!(synced.warnings.is_empty(), "{:?}", synced.warnings);
    synced
}

fn known(store: &mut OpenStore) -> Vec<String> {
    let rows = store.ledger(WINDOW).unwrap().state("seen").unwrap().rows;
    let mut keys: Vec<String> = rows.into_iter().map(|row| row.key).collect();
    keys.sort();
    keys
}

fn events_here(store: &mut OpenStore) -> usize {
    let read = store.ledger(WINDOW).unwrap().read(&Default::default());
    read.unwrap().events.len()
}

/// The names below `prefix` in `repo`.
fn refs(repo: &Path, prefix: &str) -> Vec<String> {
    git(repo, &["for-each-ref", "--format=%(refname)", prefix])
        .lines()
        .map(|name| name.strip_prefix(prefix).unwrap().to_owned())
        .collect()
}

const FAR: &str = "refs/fgos/window/";
const MIRRORS: &str = "refs/fgos/remotes/origin/window/";

fn current_end() -> u64 {
    end_day(
        day_of(&fgos_identity::text::iso_utc(now_sec(), 0)).unwrap(),
        PERIOD,
    )
}

/// Renames every window ref of `repo` under `prefix` as if its period had ended `back` days earlier.
fn age(repo: &Path, prefix: &str, back: u64) {
    for name in refs(repo, prefix) {
        let mut parts = name.splitn(3, '.');
        let (slug, end, machine) = (
            parts.next().unwrap(),
            parts.next().unwrap().parse::<u64>().unwrap(),
            parts.next().unwrap(),
        );
        let old = format!("{prefix}{name}");
        let tip = git(repo, &["rev-parse", &old]);
        git(
            repo,
            &[
                "update-ref",
                &format!("{prefix}{slug}.{}.{machine}", end - back),
                &tip,
            ],
        );
        git(repo, &["update-ref", "-d", &old]);
    }
}

struct Two {
    world: World,
    a: PathBuf,
    b: PathBuf,
}

impl Two {
    fn new() -> Self {
        let world = World::new();
        let a = world.clone("a", "machine-a");
        let b = world.clone("b", "machine-b");
        Self { world, a, b }
    }

    /// Everything published so far becomes `back` days old, at the origin and in both clones.
    fn age(&self, back: u64) {
        age(&self.world.remote, FAR, back);
        for dir in [&self.a, &self.b] {
            age(dir, FAR, back);
            age(dir, MIRRORS, back);
        }
    }
}

#[test]
fn a_sync_publishes_window_events_and_another_clone_receives_them() {
    let two = Two::new();
    let (mut a, mut b) = (open(&two.a), open(&two.b));
    write(&mut a, "one");
    sync(&mut a);
    assert_eq!(
        refs(&two.world.remote, FAR),
        [format!("recent.{}.machine-a", current_end())]
    );
    assert!(refs(&two.world.remote, "refs/fgos/events/").is_empty());
    assert_eq!(a.sync_record().unwrap().unpublished_since, None);

    assert!(sync(&mut b).mirrors_changed);
    assert_eq!(known(&mut b), ["one"]);
    assert_eq!(refs(&two.b, MIRRORS).len(), 1);
}

#[test]
fn a_ref_past_the_window_goes_at_the_origin_here_and_in_the_mirrors_and_a_new_one_starts_with_the_state(
) {
    let two = Two::new();
    let (mut a, mut b) = (open(&two.a), open(&two.b));
    write(&mut a, "one");
    sync(&mut a);
    sync(&mut b);
    let past = u64::from(DAYS + PERIOD) * 2;
    two.age(past);
    write(&mut a, "two");
    sync(&mut a);
    let current = [format!("recent.{}.machine-a", current_end())];
    assert_eq!(refs(&two.world.remote, FAR), current);
    assert_eq!(refs(&two.a, FAR), current);
    assert_eq!(refs(&two.a, MIRRORS), current);

    sync(&mut b);
    assert_eq!(refs(&two.b, MIRRORS), current);
    assert_eq!(known(&mut b), ["one", "two"]);
    // A clone that comes after the deletion takes the old event from the snapshot.
    let c = two.world.clone("c", "machine-c");
    let mut c = open(&c);
    sync(&mut c);
    assert_eq!(known(&mut c), ["one", "two"]);
}

#[test]
fn a_clone_offline_over_several_periods_publishes_what_it_wrote_and_both_converge() {
    let two = Two::new();
    let (mut a, mut b) = (open(&two.a), open(&two.b));
    write(&mut a, "before");
    sync(&mut a);
    sync(&mut b);
    write_at(&mut b, "offline", now_sec() - 30 * DAY);
    two.age(u64::from(DAYS + PERIOD) * 4);
    write(&mut a, "meanwhile");
    sync(&mut a);
    sync(&mut b);
    sync(&mut a);
    for store in [&mut a, &mut b] {
        assert_eq!(known(store), ["before", "meanwhile", "offline"]);
    }
}

#[test]
fn a_window_ledger_that_cannot_be_published_leaves_a_forever_ledger_syncing() {
    let two = Two::new();
    let mut a = open(&two.a);
    append(&mut a, "kept");
    write(&mut a, "recent");
    // The origin cannot write the window ref: its lock is taken.
    let held = two
        .world
        .remote
        .join(format!("{FAR}recent.{}.machine-a.lock", current_end()));
    fs::create_dir_all(held.parent().unwrap()).unwrap();
    fs::write(&held, "").unwrap();
    let synced = a.sync(SYNC).unwrap();
    assert!(
        synced.warnings.iter().any(|w| w.contains(WINDOW)),
        "{:?}",
        synced.warnings
    );
    let record = a.sync_record().unwrap();
    assert_eq!(record.error, None);
    assert!(record.unpublished_since.is_some());
    assert_eq!(refs(&two.world.remote, "refs/fgos/events/"), ["machine-a"]);
    write(&mut a, "still-writable");

    fs::remove_file(held).unwrap();
    sync(&mut a);
    assert_eq!(a.sync_record().unwrap().unpublished_since, None);
}

#[test]
fn a_paced_clone_publishes_when_only_window_events_wait() {
    const PACE: Paced = Paced {
        pace: Pace {
            copied_sec: 1800,
            alone_sec: 120,
            apart_sec: 300,
        },
        down_after_sec: 120,
    };
    let two = Two::new();
    let mut a = open(&two.a);
    let now = now_sec();
    assert!(!a.due(&PACE, now, false).unwrap().push);
    write_at(&mut a, "one", now - DAY);
    assert!(a.due(&PACE, now, false).unwrap().push);
    let background = SyncRequest {
        opportunistic: true,
        ..SYNC
    };
    a.sync_at(background, Some(PACE), now).unwrap();
    assert_eq!(refs(&two.world.remote, FAR).len(), 1);
    assert!(!a.due(&PACE, now + 3600, false).unwrap().push);
}

#[test]
fn a_sync_told_not_to_push_publishes_and_deletes_nothing() {
    let two = Two::new();
    let (mut a, mut b) = (open(&two.a), open(&two.b));
    write(&mut a, "one");
    sync(&mut a);
    two.age(u64::from(DAYS + PERIOD) * 2);
    write(&mut b, "two");
    let before = refs(&two.world.remote, FAR);
    b.sync(SyncRequest {
        no_push: true,
        ..SYNC
    })
    .unwrap();
    assert_eq!(known(&mut b), ["one", "two"]);
    assert_eq!(refs(&two.world.remote, FAR), before);
    assert!(b.sync_record().unwrap().unpublished_since.is_some());
}

#[test]
fn retention_removes_published_events_past_the_days_and_keeps_the_unpublished() {
    let two = Two::new();
    let mut a = open(&two.a);
    let old = now_sec() - 30 * DAY;
    write_at(&mut a, "published", old);
    sync(&mut a);
    write_at(&mut a, "waiting", old);

    a.retain_at(now_sec()).unwrap();
    assert_eq!(events_here(&mut a), 1);
    assert_eq!(known(&mut a), ["published", "waiting"]);

    // A clone that never reached the origin keeps everything.
    let mut b = open(&two.b);
    write_at(&mut b, "alone", old);
    b.retain_at(now_sec()).unwrap();
    assert_eq!(events_here(&mut b), 1);
}

#[test]
fn three_clones_that_write_and_sync_as_periods_pass_end_with_every_effect_with_a_period_as_long_as_the_days_or_shorter(
) {
    for (days, seed) in [(PERIOD, 7u64), (DAYS, 11)] {
        let two = Two::new();
        let c = two.world.clone("c", "machine-c");
        let dirs = [two.a.clone(), two.b.clone(), c];
        let mut stores: Vec<OpenStore> = dirs.iter().map(|d| open_days(d, days)).collect();
        let mut state = seed;
        let mut roll = move |n: u64| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) % n
        };
        let mut written = Vec::new();
        let mut deleted = false;
        for step in 0..30 {
            let who = roll(3) as usize;
            match roll(5) {
                0 | 1 => {
                    let key = format!("{who}-{step}");
                    write(&mut stores[who], &key);
                    written.push(key);
                }
                2 | 3 => {
                    let before = refs(&two.world.remote, FAR);
                    sync(&mut stores[who]);
                    let after = refs(&two.world.remote, FAR);
                    deleted |= before.iter().any(|name| !after.contains(name));
                }
                _ => {
                    let back = u64::from(PERIOD);
                    age(&two.world.remote, FAR, back);
                    for dir in &dirs {
                        age(dir, FAR, back);
                        age(dir, MIRRORS, back);
                    }
                }
            }
        }
        for _ in 0..3 {
            stores.iter_mut().for_each(|store| {
                sync(store);
            });
        }
        let new = two.world.clone("d", "machine-d");
        let mut new = open_days(&new, days);
        sync(&mut new);
        stores.push(new);
        written.sort();
        for (i, store) in stores.iter_mut().enumerate() {
            assert_eq!(known(store), written, "days {days}, clone {i}");
        }
        assert!(deleted, "days {days}: no ref was ever deleted");
    }
}

#[test]
fn what_git_reaches_stays_the_same_size_over_ten_periods_and_old_objects_can_be_collected() {
    let two = Two::new();
    let mut a = open(&two.a);
    let reachable = || {
        let size = git(
            &two.world.remote,
            &["rev-list", "--objects", "--disk-usage", "--all"],
        );
        size.parse::<u64>().unwrap()
    };
    let mut sizes = Vec::new();
    let mut first = None;
    for _ in 0..10 {
        // One key, so the state stays as large as it is while events keep coming.
        write(&mut a, "one");
        sync(&mut a);
        let name = format!("{FAR}recent.{}.machine-a", current_end());
        first.get_or_insert_with(|| git(&two.world.remote, &["rev-parse", &name]));
        sizes.push(reachable());
        two.age(u64::from(PERIOD));
    }
    let (early, late) = (sizes[4], sizes[9]);
    assert!(late <= early + early / 5, "{sizes:?}");
    let first = first.unwrap();
    git(&two.world.remote, &["gc", "-q", "--prune=now"]);
    let kept = std::process::Command::new("git")
        .arg("-C")
        .arg(&two.world.remote)
        .args(["cat-file", "-e", &first])
        .status()
        .unwrap();
    assert!(!kept.success(), "the first period's commit is still there");
}
