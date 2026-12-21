//! Owning proofs of the scheduler core: the pulse, the job listing and the job table. A fake `Pulse` and
//! in-memory ports drive everything; no OS timer, process or lock is involved.

use fgos_scheduler::table::{merge, parse_rows, resolve, Settings};
use fgos_scheduler::*;
use serde_json::json;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

struct Clock(Secs);
impl Pulse for Clock {
    fn beat(&self) -> Secs {
        self.0
    }
}

#[derive(Default)]
struct World {
    jobs: Vec<Job>,
    held: BTreeSet<String>,
    runs: RefCell<Vec<Run>>,
    started: RefCell<Vec<String>>,
    entries: Vec<DueEntry>,
    raised: RefCell<BTreeSet<String>>,
}
impl Jobs for World {
    fn list(&self) -> Result<Vec<Job>, String> {
        Ok(self.jobs.clone())
    }
}
impl Runner for World {
    fn start(&self, job: &Job) -> Result<(), String> {
        self.started.borrow_mut().push(job.name.clone());
        Ok(())
    }
}
impl Locks for World {
    fn held(&self, job: &str) -> Result<bool, String> {
        Ok(self.held.contains(job))
    }
}
impl RunLog for World {
    fn record(&self, run: &Run) -> Result<(), String> {
        self.runs.borrow_mut().push(run.clone());
        Ok(())
    }
    fn last(&self, job: &str) -> Result<Option<Run>, String> {
        Ok(self
            .runs
            .borrow()
            .iter()
            .rev()
            .find(|r| r.job == job && !r.skipped)
            .cloned())
    }
}
impl DueSources for World {
    fn list(&self) -> Result<Vec<DueEntry>, String> {
        Ok(self.entries.clone())
    }
}
impl DueSink for World {
    fn raise(&self, entry: &DueEntry) -> Result<Raised, String> {
        Ok(if self.raised.borrow_mut().insert(entry.id()) {
            Raised::New
        } else {
            Raised::Duplicate
        })
    }
}

fn job(name: &str, enabled: bool, interval_sec: u64) -> Job {
    Job {
        name: name.to_string(),
        argv: vec!["fgos".to_string(), name.to_string()],
        enabled,
        interval_sec,
        leaves_processes_running: false,
    }
}

fn ports(w: &World) -> Ports<'_> {
    Ports {
        jobs: w,
        runner: w,
        locks: w,
        log: w,
        sources: w,
        sink: w,
    }
}

#[test]
fn a_job_whose_lock_is_held_is_skipped_and_the_other_jobs_still_start() {
    let mut w = World {
        jobs: vec![job("slow", true, 60), job("quick", true, 60)],
        ..World::default()
    };
    w.held.insert("slow".to_string());
    let report = pulse(&Clock(1000), &ports(&w));
    assert_eq!(report.skipped, vec!["slow"]);
    assert_eq!(report.started, vec!["quick"]);
    assert_eq!(*w.started.borrow(), vec!["quick"]);
    assert!(w.runs.borrow().iter().any(|r| r.job == "slow" && r.skipped));
}

#[test]
fn a_skipped_job_is_tried_again_at_the_next_pulse() {
    let mut w = World {
        jobs: vec![job("slow", true, 600)],
        ..World::default()
    };
    w.held.insert("slow".to_string());
    pulse(&Clock(1000), &ports(&w));
    w.held.clear();
    let report = pulse(&Clock(1001), &ports(&w));
    assert_eq!(report.started, vec!["slow"]);
}

#[test]
fn a_job_not_yet_due_is_not_started_and_a_job_due_again_is() {
    let w = World {
        jobs: vec![job("tick", true, 60)],
        ..World::default()
    };
    assert_eq!(pulse(&Clock(1000), &ports(&w)).started, vec!["tick"]);
    assert!(pulse(&Clock(1059), &ports(&w)).started.is_empty());
    assert_eq!(pulse(&Clock(1060), &ports(&w)).started, vec!["tick"]);
}

#[test]
fn a_disabled_job_is_never_started() {
    let w = World {
        jobs: vec![job("off", false, 1)],
        ..World::default()
    };
    let report = pulse(&Clock(1000), &ports(&w));
    assert!(report.started.is_empty() && report.skipped.is_empty());
    assert!(w.runs.borrow().is_empty());
}

#[test]
fn a_due_entry_is_raised_once_and_a_second_pulse_answers_duplicate() {
    let w = World {
        entries: vec![
            DueEntry {
                kind: "wake".to_string(),
                reference: "plan:a".to_string(),
                instant: 900,
            },
            DueEntry {
                kind: "wake".to_string(),
                reference: "plan:b".to_string(),
                instant: 2000,
            },
        ],
        ..World::default()
    };
    let first = pulse(&Clock(1000), &ports(&w));
    assert_eq!(first.raised, vec!["due:wake:plan:a:900"]);
    let second = pulse(&Clock(1001), &ports(&w));
    assert!(second.raised.is_empty());
    assert_eq!(second.duplicates, vec!["due:wake:plan:a:900"]);
}

#[test]
fn a_job_that_fails_to_start_is_reported_and_does_not_stop_the_others() {
    struct Failing(World);
    impl Runner for Failing {
        fn start(&self, job: &Job) -> Result<(), String> {
            if job.name == "bad" {
                Err("no such file".to_string())
            } else {
                self.0.start(job)
            }
        }
    }
    let w = World {
        jobs: vec![job("bad", true, 60), job("good", true, 60)],
        ..World::default()
    };
    let f = Failing(w);
    let p = Ports {
        jobs: &f.0,
        runner: &f,
        locks: &f.0,
        log: &f.0,
        sources: &f.0,
        sink: &f.0,
    };
    let report = pulse(&Clock(1000), &p);
    assert_eq!(
        report.failed,
        vec![("bad".to_string(), "no such file".to_string())]
    );
    assert_eq!(report.started, vec!["good"]);
}

#[test]
fn jobs_answers_switch_interval_last_run_and_next_due() {
    let w = World {
        jobs: vec![
            job("tick", true, 60),
            job("off", false, 30),
            job("new", true, 10),
        ],
        ..World::default()
    };
    pulse(&Clock(1000), &ports(&w));
    let list = jobs(&ports(&w), 1010).unwrap();
    let tick = &list[0];
    assert_eq!(
        (tick.enabled, tick.interval_sec, tick.next_due),
        (true, 60, Some(1060))
    );
    assert_eq!(tick.last.as_ref().map(|r| r.started), Some(1000));
    assert_eq!(
        (list[1].enabled, list[1].next_due, list[1].last.is_none()),
        (false, None, true)
    );
    assert_eq!(list[2].next_due, Some(1010));
}

struct Config(BTreeMap<&'static str, u64>);
impl Settings for Config {
    fn flag(&self, key: &str) -> Option<bool> {
        self.0.get(key).map(|v| *v != 0)
    }
    fn seconds(&self, key: &str) -> Option<u64> {
        self.0.get(key).copied()
    }
}

#[test]
fn a_row_resolves_its_switch_and_interval_from_configuration() {
    let rows = parse_rows(&json!([
        {"name": "detect", "argv": ["fgos", "watcher", "tick"], "intervalKey": "watcher.activeIntervalSec", "switchKey": "watcher.enabled", "leavesProcessesRunning": true},
        {"name": "presence", "argv": ["fgos", "presence"], "intervalSec": 60}
    ]))
    .unwrap();
    let on = Config(BTreeMap::from([
        ("watcher.enabled", 1),
        ("watcher.activeIntervalSec", 45),
    ]));
    let detect = resolve(&rows[0], &on).unwrap();
    assert_eq!(
        (
            detect.enabled,
            detect.interval_sec,
            detect.leaves_processes_running
        ),
        (true, 45, true)
    );
    assert!(resolve(&rows[1], &on).unwrap().enabled);
    let off = Config(BTreeMap::from([("watcher.activeIntervalSec", 45)]));
    assert!(!resolve(&rows[0], &off).unwrap().enabled);
    let zero = Config(BTreeMap::from([
        ("watcher.enabled", 1),
        ("watcher.activeIntervalSec", 0),
    ]));
    assert!(!resolve(&rows[0], &zero).unwrap().enabled);
    assert!(resolve(&rows[0], &Config(BTreeMap::new()))
        .unwrap_err()
        .contains("watcher.activeIntervalSec"));
}

#[test]
fn a_project_row_that_clashes_with_a_built_in_row_is_refused_by_name() {
    let builtin =
        parse_rows(&json!([{"name": "detect", "argv": ["fgos"], "intervalSec": 60}])).unwrap();
    let clash = parse_rows(&json!([{"name": "detect", "argv": ["x"], "intervalSec": 5}])).unwrap();
    assert!(merge(builtin.clone(), clash)
        .unwrap_err()
        .contains("'detect'"));
    let own = parse_rows(&json!([{"name": "report", "argv": ["x"], "intervalSec": 5}])).unwrap();
    assert_eq!(merge(builtin, own).unwrap().len(), 2);
}

#[test]
fn a_malformed_row_is_refused_naming_the_job() {
    for bad in [
        json!([{"name": "a", "argv": [], "intervalSec": 5}]),
        json!([{"name": "a", "argv": ["x"]}]),
        json!([{"name": "a", "argv": ["x"], "intervalSec": 5, "intervalKey": "k"}]),
        json!([{"argv": ["x"], "intervalSec": 5}]),
    ] {
        assert!(parse_rows(&bad).is_err(), "{bad}");
    }
}
