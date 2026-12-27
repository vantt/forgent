//! When a command, a worker or a session end calls the store: whether a publish is due. Commits are made by the
//! publish itself and by `events seal`, never by a trigger. The store answers who holds a copy of its data; this
//! policy decides. A publish runs in the detached child the caller starts.

use super::store_host;
use fgos_store_core::error::Error;
use fgos_store_open::{open_failure, OpenStore, Paced};
use std::path::Path;

/// What a trigger reads from the `store` config section.
#[derive(Debug, Clone)]
pub struct Timers {
    /// The remote a publish goes to; a last attempt that went elsewhere makes a publish due.
    pub remote: String,
    /// Seconds between publishes; 0 turns publishing off.
    pub sync_interval_sec: u64,
    /// The longest a publish waits while some clone is not reachable over the link: git is how that one is served.
    pub link_down_interval_sec: u64,
    /// The pace that follows the copies other machines hold, when the project turned it on.
    pub paced: Option<Paced>,
}

/// What kind of trigger this is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Policy {
    /// A clean writer exit: a paced clone whose data is nowhere else publishes at once.
    pub shutdown: bool,
    /// The end of a command: also decide whether a publish is due.
    pub end: bool,
    /// A dispatched worker never publishes; only the clone owner's own session does.
    pub dispatched: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The first step that failed, its code first; later steps still ran.
    pub error: Option<String>,
    /// A publish is due and the caller starts the one detached child. Only ever set when `end` and not `dispatched`,
    /// and never while another process publishes.
    pub sync_due: bool,
    /// Events that are on this disk only are to be published now, without the pace.
    pub sync_now: bool,
}

/// A publish is due when none was attempted yet, the last one went to another remote, or the last attempt is older
/// than the interval. An attempt is any sync that ran, including one that failed before its push (an offline fetch),
/// so an offline machine tries once per interval, not once per command.
pub fn sync_due(timers: &Timers, last_attempt: Option<(u64, &str)>, now_sec: f64) -> bool {
    if timers.sync_interval_sec == 0 {
        return false;
    }
    match last_attempt {
        None => true,
        Some((time, remote)) => {
            remote != timers.remote || now_sec - time as f64 >= timers.sync_interval_sec as f64
        }
    }
}

/// The error's own display (`"{code}: {detail}"`) so the code leads; the bare code when there is no detail.
fn describe(error: &Error) -> String {
    if error.detail.is_empty() {
        error.code.to_string()
    } else {
        error.to_string()
    }
}

/// Retention writes, which the store a trigger reads with cannot: one open for writing, only when a run is due.
fn retained(store: &OpenStore, cwd: &Path, state_root: &Path, now_sec: u64) -> Result<(), Error> {
    if !store.retention_due(now_sec)? {
        return Ok(());
    }
    let mut setup = store_host::setup()?;
    setup.state_root = Some(state_root.to_owned());
    let writer = fgos_store_open::Writer::named("store-retention");
    match fgos_store_open::open_for_writing(cwd, setup, writer).map_err(open_failure)? {
        Some(mut writing) => writing.retain_at(now_sec),
        None => Ok(()),
    }
}

fn opened(cwd: &Path, state_root: &Path) -> Result<Option<OpenStore>, Error> {
    let mut setup = store_host::setup()?;
    setup.state_root = Some(state_root.to_owned());
    fgos_store_open::open_for_reading(cwd, setup).map_err(open_failure)
}

/// A clone idle this long, or not used since the machine booted, is starting work.
const IDLE_SEC: u64 = 3600;

/// Whether this call is the first of the clone at `main` since the machine booted or after an hour without one, and
/// notes that it was used. Only where there is a store: nothing else is written into a clone. A note that cannot be
/// written answers no, so that no call starts a fetch of its own.
pub fn starts_work(main: &Path, boot: &str, now_sec: u64) -> bool {
    let dir = main.join(".fgos/runtime");
    if !main.join(".git/fgos/events/store.json").is_file() {
        return false;
    }
    let path = dir.join("store-used");
    let due = match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut words = text.split_whitespace();
            let then = words.next().and_then(|at| at.parse::<u64>().ok());
            words.next() != Some(boot)
                || then.is_none_or(|then| now_sec >= then.saturating_add(IDLE_SEC))
        }
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    let written = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, format!("{now_sec} {boot}\n")));
    due && written.is_ok()
}

/// Run the trigger for the store of `cwd`. Every step is attempted on its own and the first failure is the outcome's
/// error: a trigger never fails its caller. What is not published stays in the store for the next one.
pub fn maintain(
    cwd: &Path,
    state_root: &Path,
    timers: &Timers,
    policy: Policy,
    now_sec: f64,
) -> Outcome {
    let mut outcome = Outcome::default();
    let failed = |error: Error| Outcome {
        error: Some(describe(&error)),
        ..Outcome::default()
    };
    let mut store = match opened(cwd, state_root) {
        Ok(Some(store)) => store,
        Ok(None) => {
            outcome.error = Some("store-no-repository".into());
            return outcome;
        }
        Err(e) => return failed(e),
    };
    if policy.end && !policy.dispatched {
        if let Err(e) = retained(&store, cwd, state_root, now_sec as u64) {
            outcome.error = Some(describe(&e));
        }
    }
    if policy.dispatched || !(policy.end || policy.shutdown) {
        return outcome;
    }
    let due = match &timers.paced {
        Some(paced) => match store.due(paced, now_sec as u64, policy.shutdown) {
            Ok(due) => (due.push || due.fetch, due.now),
            Err(e) => {
                outcome.error.get_or_insert(describe(&e));
                (false, false)
            }
        },
        None if policy.end => (interval_due(&store, timers, now_sec, &mut outcome), false),
        None => (false, false),
    };
    if !due.0 {
        return outcome;
    }
    // A publish already running holds the publication lock: a second child would only find it busy.
    match store.publishing() {
        Ok(true) => (),
        Ok(false) => (outcome.sync_due, outcome.sync_now) = (!due.1, due.1),
        Err(e) => {
            outcome.error.get_or_insert(describe(&e));
        }
    }
    outcome
}

/// The publish decision of a clone on the fixed interval.
fn interval_due(store: &OpenStore, timers: &Timers, now_sec: f64, outcome: &mut Outcome) -> bool {
    let record = match store.sync_record() {
        Ok(record) => record,
        Err(e) => {
            outcome.error.get_or_insert(describe(&e));
            return false;
        }
    };
    let mut pace = timers.clone();
    if pace.sync_interval_sec > pace.link_down_interval_sec {
        match store.apart() {
            Ok(false) => (),
            Ok(true) => pace.sync_interval_sec = pace.link_down_interval_sec,
            Err(e) => {
                outcome.error.get_or_insert(describe(&e));
                pace.sync_interval_sec = pace.link_down_interval_sec;
            }
        }
    }
    let last = (record.time > 0).then_some((record.time, record.remote.as_str()));
    sync_due(&pace, last, now_sec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_store_core::ports::ledger::{EventInput, Ledger};
    use std::{fs, path::PathBuf, process::Command, time::SystemTime};

    struct World {
        root: PathBuf,
        state: PathBuf,
    }

    impl World {
        fn new(name: &str) -> Self {
            let base = fgos_process::test_support::temp_dir()
                .join(format!("fgos-store-triggers-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            let (root, state) = (base.join("repo"), base.join("state"));
            fs::create_dir_all(&root).unwrap();
            fs::create_dir_all(&state).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
            }
            let world = Self { root, state };
            world.git(&["init", "-q"]);
            world.git(&["config", "user.name", "Fixture"]);
            world.git(&["config", "user.email", "fixture@example.test"]);
            world.git(&["config", "fgos.machineId", "trigger-fixture"]);
            // The fence an initialised project holds, which publication needs.
            let fence = world.root.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&fence).unwrap();
            fs::write(
                fence.join("TOMBSTONE"),
                "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
            )
            .unwrap();
            world
        }

        fn git(&self, args: &[&str]) {
            let out = Command::new("git")
                .arg("-C")
                .arg(&self.root)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}");
        }

        /// One event whose timestamp is `age_sec` in the past.
        fn add_at(&self, age_sec: u64) {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let mut setup = store_host::setup().unwrap();
            setup.state_root = Some(self.state.clone());
            let writer = fgos_store_open::Writer::named("writer-one");
            let mut store = fgos_store_open::open_for_writing(&self.root, setup, writer)
                .unwrap()
                .unwrap();
            store
                .ledger("project")
                .unwrap()
                .append(&[EventInput {
                    event_type: "work.add".into(),
                    schema_version: 1,
                    payload: serde_json::json!({"id": format!("item-{age_sec}")}),
                    ts: fgos_identity::text::iso_utc(now - age_sec, 0),
                }])
                .unwrap();
        }

        fn unsealed(&self) -> u64 {
            let store = opened(&self.root, &self.state).unwrap().unwrap();
            let facts = store.lifecycle().unwrap();
            facts.streams.iter().map(|row| row.unsealed_count).sum()
        }

        fn run(&self, timers: &Timers, policy: Policy) -> Outcome {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs_f64();
            maintain(&self.root, &self.state, timers, policy, now)
        }
    }

    fn timers(sync: u64) -> Timers {
        Timers {
            remote: "origin".into(),
            sync_interval_sec: sync,
            link_down_interval_sec: 300,
            paced: None,
        }
    }

    const TRIGGER: Policy = Policy {
        shutdown: false,
        end: false,
        dispatched: false,
    };
    const END: Policy = Policy {
        shutdown: false,
        end: true,
        dispatched: false,
    };
    const SHUTDOWN: Policy = Policy {
        shutdown: true,
        end: false,
        dispatched: false,
    };

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn no_trigger_makes_a_commit() {
        let w = World::new("seal");
        w.add_at(3600);
        for policy in [TRIGGER, END, SHUTDOWN] {
            assert_eq!(w.run(&timers(0), policy), Outcome::default());
        }
        assert_eq!(w.unsealed(), 1, "commits are made when pushing");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn a_paced_writer_that_closes_with_the_only_copy_publishes_at_once() {
        let w = World::new("paced");
        w.add_at(1);
        let paced = Timers {
            paced: Some(Paced {
                pace: fgos_store_core::pace::Pace {
                    copied_sec: 1800,
                    alone_sec: 120,
                    apart_sec: 300,
                },
                down_after_sec: 120,
            }),
            ..timers(1800)
        };
        let outcome = w.run(&paced, SHUTDOWN);
        assert!(outcome.sync_now && !outcome.sync_due, "{outcome:?}");
        let dispatched = Policy {
            dispatched: true,
            ..SHUTDOWN
        };
        assert_eq!(w.run(&paced, dispatched), Outcome::default());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn a_publish_is_due_only_at_an_end_trigger_of_a_worker_that_is_not_dispatched() {
        let w = World::new("due");
        w.add_at(1);
        let t = timers(300);
        assert!(!w.run(&t, TRIGGER).sync_due, "a start never publishes");
        assert!(!w.run(&t, SHUTDOWN).sync_due, "a shutdown never publishes");
        let dispatched = Policy {
            dispatched: true,
            ..END
        };
        assert!(!w.run(&t, dispatched).sync_due, "a worker never publishes");
        assert!(w.run(&t, END).sync_due, "no attempt yet");
        assert!(!w.run(&timers(0), END).sync_due, "interval 0");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_due_end_trigger_answers_no_sync_while_another_process_publishes() {
        let w = World::new("held");
        w.add_at(1);
        let resolved = fgos_store_open::resolve(&w.root, &w.state, &w.root, false).unwrap();
        let layout = fgos_store_open::Layout::new(resolved.repo.common_dir()).unwrap();
        fgos_store_open::prepare_directories(&layout).unwrap();
        let fgos_holder_lock::Acquire::Acquired(held) = fgos_holder_lock::acquire(
            &fgos_store_open::publication_lock(&layout.common_dir),
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Ms(1_000),
            1_000,
        ) else {
            panic!("the publication lock is free");
        };
        assert_eq!(w.run(&timers(300), END), Outcome::default());
        let _ = fgos_holder_lock::release(held);
        assert!(w.run(&timers(300), END).sync_due);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_long_interval_is_cut_while_some_clone_is_not_reachable() {
        let w = World::new("apart");
        w.add_at(1);
        let resolved = fgos_store_open::resolve(&w.root, &w.state, &w.root, false).unwrap();
        let layout = fgos_store_open::Layout::new(resolved.repo.common_dir()).unwrap();
        // A publish was attempted ten minutes ago.
        let attempted = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            - 600;
        fs::write(
            layout.root.join("sync.json"),
            format!(r#"{{"v":1,"time":{attempted},"remote":"origin","tips":{{}},"error":null,"warnings":[],"unpublishedSince":null}}"#),
        )
        .unwrap();
        let t = timers(1800);
        assert!(!w.run(&t, END).sync_due, "no other clone is known");
        fs::create_dir_all(layout.root.join("sync")).unwrap();
        fs::write(
            layout.root.join("sync/link.json"),
            r#"{"peers":{"peer/":{"at_ms":1,"receiving":true}},"sent":[],"delays_ms":{}}"#,
        )
        .unwrap();
        assert!(w.run(&t, END).sync_due, "one was last heard long ago");
    }

    #[test]
    fn work_starts_at_the_first_call_after_a_boot_or_an_idle_hour() {
        let w = World::new("start");
        assert!(!starts_work(&w.root, "boot-1", 10_000), "no store yet");
        w.add_at(1);
        assert!(starts_work(&w.root, "boot-1", 10_000), "first use");
        assert!(!starts_work(&w.root, "boot-1", 13_599), "in use");
        assert!(!starts_work(&w.root, "boot-1", 17_000), "used 3401 s ago");
        assert!(starts_work(&w.root, "boot-1", 20_600), "idle an hour");
        assert!(starts_work(&w.root, "boot-2", 20_601), "booted again");
    }

    #[test]
    fn the_publish_decision_follows_the_last_attempt_the_remote_and_the_interval() {
        let t = timers(300);
        let now = 10_000.0;
        assert!(sync_due(&t, None, now), "no attempt yet");
        assert!(sync_due(&t, Some((9_000, "origin")), now), "older");
        assert!(sync_due(&t, Some((9_000, "origin")), 9_300.0), "exactly");
        assert!(!sync_due(&t, Some((9_900, "origin")), now), "inside");
        assert!(sync_due(&t, Some((9_900, "other")), now), "other remote");
        assert!(!sync_due(&timers(0), None, now), "interval 0");
        assert!(!sync_due(&timers(0), Some((1, "other")), now));
    }

    #[test]
    fn a_store_that_cannot_be_opened_is_a_code_and_never_a_publish() {
        let w = World::new("outside");
        let outcome = maintain(&w.state, &w.state, &timers(300), END, 0.0);
        assert_eq!(
            outcome,
            Outcome {
                error: Some("store-no-repository".into()),
                ..Outcome::default()
            }
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn no_trigger_reads_the_remote() {
        let w = World::new("failing");
        w.git(&["remote", "add", "origin", "/nonexistent/remote.git"]);
        w.add_at(3600);
        assert_eq!(
            w.run(&timers(300), END),
            Outcome {
                sync_due: true,
                ..Outcome::default()
            },
            "a bad remote reaches the publish child, not the trigger"
        );
        // A remote whose name no ref can be made under.
    }
}
