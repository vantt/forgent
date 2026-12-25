//! `fgos hook mailbox-sync --dir <project> --remote <name>`: the detached child the mailbox
//! hook and the mailbox verbs start (through `fgos_process::mapped::spawn_detached`)
//! when mail may cross machines and the last sync is older than
//! `eventStore.sync.intervalSec`. The scheduler's `mailbox-sync` job starts it with no
//! arguments in the project root, and it then takes the remote from config and holds the
//! job's lock. It runs one opportunistic Event Store sync of
//! the clone. First it publishes the mailbox heads of this machine into the
//! shared directory (Identity's signed `session-published` events, which is
//! what makes a head addressable from another machine; signing runs
//! `ssh-keygen`, so it never happens in the hook), then it seals every open
//! stream, fetches the other machines' refs and pushes the own ones. The sync
//! tries the seal lock and gives up when another process holds it. The child
//! writes nothing to the mailbox record, prints nothing unless it failed, and
//! ends with status 0 on every path: nobody waits for it.
use super::identity_log::StoreLogDoor;
use super::mailbox_body::{self, BodyFetch, Retention};
use super::mailbox_config::{project_mailbox, CrossMachine};
use super::mailbox_identity::{session_of, state_root};
use super::mailbox_ingest::{self, Hold};
use super::mailbox_remote;
use fgos_event_store::clone as event_store_clone;
use fgos_event_store::sync::{sync, sync_status, SyncRequest};
use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Wait as LockWait};
use fgos_identity::current::machine_info;
use fgos_identity::directory;
use fgos_identity::shared::{self, LogDoor};
use fgos_mailbox::limits::Loaded;
use fgos_mailbox::record::{Paths, Record, Reported, Wait};
use fgos_mailbox::verbs;
use fgos_mailbox_core::{AckStage, Limits, MailId, RemoteAckFacts, Timestamp};
use fgos_process::facts::judge_here;
use fgos_process::mapped::spawn_detached;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Runs one sync and ends the process with status 0.
pub fn main(args: &[OsString]) -> ! {
    // A panic anywhere on this path still ends the child with status 0.
    let _ = std::panic::catch_unwind(|| run(args));
    std::process::exit(0)
}

/// Who started the child, as its arguments say.
#[derive(Debug, PartialEq, Eq)]
enum Call {
    /// No arguments: the scheduler's job, started in the project root. The job row is shared by
    /// every project, so it can name neither a directory nor a remote.
    Scheduled,
    /// `--dir <project> --remote <name>`, in this order: the hook and the verbs read both from
    /// their config snapshot.
    Named { dir: PathBuf, remote: String },
}

/// `None` for arguments of neither form.
fn parse(args: &[OsString]) -> Option<Call> {
    match args {
        [] => Some(Call::Scheduled),
        [dir_flag, dir, remote_flag, remote]
            if dir_flag == "--dir"
                && remote_flag == "--remote"
                && !dir.is_empty()
                && !remote.is_empty() =>
        {
            Some(Call::Named {
                dir: PathBuf::from(dir),
                remote: remote.to_str()?.to_owned(),
            })
        }
        _ => None,
    }
}

/// The lock of the scheduler's `mailbox-sync` job, taken with one try: the pulse only asks whether
/// it is held. `None` when another run still holds it, or when it cannot be taken (said on stderr).
fn take_job_lock(dir: &Path) -> Option<Handle> {
    let job = super::scheduler::job_lock(dir, "mailbox-sync");
    if let Some(parent) = job.path.parent() {
        if let Err(why) = std::fs::create_dir_all(parent) {
            eprintln!("mailbox-sync: job lock: {why}");
            return None;
        }
    }
    match acquire(&job, Mode::Ex, LockWait::Try, 0) {
        Acquire::Acquired(handle) => Some(handle),
        Acquire::Held { .. } | Acquire::Timeout { .. } => None,
        Acquire::Unavailable { reason, detail } => {
            eprintln!("mailbox-sync: job lock: {}: {detail}", reason.as_str());
            None
        }
    }
}

fn run(args: &[OsString]) {
    let Some(call) = parse(args) else {
        eprintln!("mailbox-sync: expected no arguments, or `--dir <project> --remote <name>`");
        return;
    };
    let (dir, named_remote) = match call {
        Call::Named { dir, remote } => (dir, Some(remote)),
        Call::Scheduled => match std::env::current_dir() {
            Ok(dir) => (dir, None),
            Err(why) => {
                eprintln!("mailbox-sync: working directory: {why}");
                return;
            }
        },
    };
    let fgos_dir = dir.join(".fgos");
    let (loaded, cross) = match project_mailbox(&fgos_dir) {
        Ok((loaded, cross)) if cross.enabled => (loaded, cross),
        Ok(_) => return,
        Err(failure) => {
            eprintln!("mailbox-sync: {}", failure.reason());
            return;
        }
    };
    // Held until the sync ends. A child the hook or a send started is not the job.
    let _job = match named_remote {
        Some(_) => None,
        None => match take_job_lock(&dir) {
            Some(handle) => Some(handle),
            None => return,
        },
    };
    let remote = named_remote.unwrap_or_else(|| cross.remote.clone());
    stamp(&fgos_dir, &remote);
    if let Err(why) = publish_heads(&dir, &fgos_dir, &loaded.limits) {
        eprintln!("mailbox-sync: {why}");
    }
    // Bodies are fetched only after an event sync that ran to its end: a body fetch that did not
    // follow an event fetch says nothing about whether a body is gone.
    let events_fetched = match publish(&dir, &remote) {
        Ok(ran) => ran,
        Err(why) => {
            eprintln!("mailbox-sync: {why}");
            false
        }
    };
    let bodies = if events_fetched {
        mailbox_body::fetch(&dir, &remote)
    } else {
        BodyFetch::NotFetched("the event sync did not run to its end".into())
    };
    // The fetch whose events the mail below is taken from: a later sync of this child fetches
    // events nothing here ingested, so its start never says what the taken mail covered.
    let fetch_started = last_fetch_started(&dir, &remote);
    // The mail taken may leave settlements for the senders in the log; one more sync pushes them now
    // instead of at the next interval. Mail taken may be the replies that acknowledge what this
    // machine asked for, so the watches are judged after it, and only when it ran to its end.
    match take_mail(&fgos_dir, &loaded, &cross, &bodies) {
        Ok(taken) => {
            if taken.settled {
                if let Err(why) = publish(&dir, &remote) {
                    eprintln!("mailbox-sync: {why}");
                }
            }
            if let Some(started) = fetch_started {
                if let Err(why) =
                    judge_remote_acks(&dir, &fgos_dir, &loaded, started, &taken.unread)
                {
                    eprintln!("mailbox-sync: {why}");
                }
            }
        }
        Err(why) => eprintln!("mailbox-sync: {why}"),
    }
    // A machine that keeps its bodies in its own mail-body ref cuts the old ones now and then; a
    // sync that did not run to its end says nothing about what the remote holds.
    if cross.body_ref && events_fetched {
        if let Err(why) = rotate_bodies(&dir, &remote, &cross) {
            eprintln!("mailbox-sync: {why}");
        }
    }
}

/// When, in seconds, the clone's last event fetch from `remote` began, if it ran to its end: the
/// sync record says so for the sync as a whole and for its fetch. `None` for a fetch that failed,
/// went to another remote, or never ran.
fn last_fetch_started(dir: &Path, remote: &str) -> Option<u64> {
    let clone = event_store_clone::open(dir).ok()??;
    let record = sync_status(&clone.layout).ok()?;
    record
        .last_fetch
        .filter(|fetch| fetch.error.is_none() && fetch.remote == remote)
        .filter(|_| record.error.is_none())
        .map(|fetch| fetch.time)
}

/// Judges the acknowledgement requests this machine's senders made of sessions on other machines,
/// from the fetch that began at `fetch_started` (seconds) and whose events were just ingested: a
/// deadline is judged only when that fetch began after the deadline plus the clock skew, because
/// an earlier fetch cannot carry the answer. A machine in `unread` has mail this sync held back, so
/// its watches wait. Nothing is read or written when no watch is open.
fn judge_remote_acks(
    dir: &Path,
    fgos_dir: &Path,
    loaded: &Loaded,
    fetch_started: u64,
    unread: &[String],
) -> Result<(), String> {
    let Some(root) = state_root() else {
        return Ok(());
    };
    let record = Record::open(fgos_dir).map_err(|e| e.to_string())?;
    let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
    let limits = &loaded.limits;
    let held = record
        .hold(wait, now(), limits, |state, _| {
            let open: Vec<(MailId, String)> = state
                .ack_watches()
                .filter(|w| !w.acked && w.stage != AckStage::Overdue)
                .filter_map(|w| Some((w.id.clone(), w.to_machine.clone()?)))
                .collect();
            Reported::unchanged(open)
        })
        .map_err(|e| e.to_string())?;
    let watched = held.value.value;
    if watched.is_empty() {
        return Ok(());
    }
    let main = fgos_dir.parent().unwrap_or(dir);
    let settlements = mailbox_remote::signed_settlements(main, &root, &watched)?;
    let facts = RemoteAckFacts {
        fetch_started: Timestamp::from_millis(fetch_started.saturating_mul(1000)),
        skew_sec: mailbox_ingest::CLOCK_SKEW_SEC,
        offers: &settlements.offers,
        refusals: &settlements.refusals,
        unread,
    };
    record
        .hold(wait, now(), limits, |state, ids| {
            state.judge_remote_ack_watches(&facts, now(), limits, ids);
            Reported::changing(())
        })
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Resets this machine's mail-body ref when some body in it is older than the lifetime. A rotation
/// the remote refused (it moved since the fetch) is an error here and is tried again next sync.
fn rotate_bodies(dir: &Path, remote: &str, cross: &CrossMachine) -> Result<(), String> {
    let Some(root) = state_root() else {
        return Ok(());
    };
    let sent = mailbox_remote::body_sent_times(dir, &root)?;
    let retention = Retention {
        sent: &sent,
        now_secs: now().as_millis() / 1000,
        lifetime_secs: cross.body_lifetime_sec,
    };
    mailbox_body::rotate(dir, remote, &retention).map(|_| ())
}

/// Records that a child took mail now, for the hook's due test. A stamp that cannot be written
/// loses nothing: the next hook call starts another child.
fn stamp(fgos_dir: &Path, remote: &str) {
    let stamp = Paths::new(fgos_dir).take_stamp();
    if stamp.parent().is_some_and(Path::is_dir) {
        let _ = std::fs::write(stamp, remote);
    }
}

/// Takes the mail the fetch brought into the record. A project that has no record yet takes none:
/// the record is made by the first hook call of a session, not by the child. Whether settlements
/// were appended, and the machines whose mail was held back.
fn take_mail(
    fgos_dir: &Path,
    loaded: &Loaded,
    cross: &CrossMachine,
    bodies: &BodyFetch,
) -> Result<Taken, String> {
    let record = Record::open(fgos_dir).map_err(|e| e.to_string())?;
    let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
    // The wake of mail from another machine runs here, after the record's hold is released and
    // never in the hook, through the same nudge as a send on this machine.
    let versions = super::mailbox_verbs::version_sources(loaded.hook.hook.max_read_bytes);
    let nudge = super::mailbox_verbs::system_nudge(&versions);
    let wake = |wake: &fgos_mailbox_core::RemoteWake| {
        fgos_mailbox::verbs::nudge_remote(wake, &versions, &nudge)
    };
    let hold = Hold {
        record: &record,
        limits: &loaded.limits,
        wait,
        now: now(),
    };
    mailbox_ingest::ingest(fgos_dir, &hold, cross, bodies, &wake).map(|report| {
        for (id, sent) in &report.nudges {
            eprintln!("mailbox-sync: nudge for {id}: {sent:?}");
        }
        for (id, why) in &report.held {
            eprintln!("mailbox-sync: held {id}: {why}");
        }
        Taken {
            settled: report.settled > 0,
            unread: report.held_machines.into_iter().collect(),
        }
    })
}

/// What taking mail left for the rest of the sync.
struct Taken {
    settled: bool,
    unread: Vec<String>,
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    Timestamp::from_millis(millis)
}

/// Starts the detached child that publishes the heads of `main`'s mailbox and
/// seals, fetches and pushes its clone against `remote`. Nothing is waited
/// for and nothing is printed; a child that cannot start loses nothing, as
/// the hook's next due call (or the next send) starts one again. The child's
/// stderr goes to the mailbox sync log when the record directory exists.
pub fn spawn(main: &Path, paths: &Paths, remote: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let argv = [
        exe.into_os_string(),
        "hook".into(),
        "mailbox-sync".into(),
        "--dir".into(),
        main.into(),
        "--remote".into(),
        remote.into(),
    ];
    let log = paths.sync_log();
    let log = log
        .parent()
        .is_some_and(Path::is_dir)
        .then_some(log.as_path());
    let _ = spawn_detached(&argv, main, &[], &[], log);
}

/// Publishes each live head of this project's mailbox record that Identity
/// registered with a project id, when it is new or changed since this
/// machine's last published event for it. Identity's own rule decides what
/// is appended; a head without a directory entry is skipped, and so is one
/// registered outside a project. The writer of each event is the head itself.
/// Two children running at once (a rare overlap) can both append the same
/// entry; the directory's fold keeps the last event per session, so the
/// duplicate changes nothing a reader sees.
fn publish_heads(main: &Path, fgos_dir: &Path, limits: &Limits) -> Result<(), String> {
    let Some(root) = state_root() else {
        return Ok(());
    };
    let heads = verbs::heads(fgos_dir, limits)?;
    if heads.is_empty() {
        return Ok(());
    }
    let refusal = |r: fgos_identity::Refusal| format!("{}: {}", r.reason, r.detail);
    let live = directory::list(&root, None, false, &judge_here, None)
        .map_err(refusal)?
        .sessions;
    let machine = machine_info(&root).map_err(refusal)?;
    for head in heads {
        let Some(info) = session_of(&root, &head.key, &head.cli, Some(&head.head)) else {
            continue;
        };
        let Some(own) = live.iter().find(|listed| listed.id == info.id) else {
            continue;
        };
        let Some(log) = StoreLogDoor.open(main, &own.id).map_err(refusal)? else {
            return Ok(());
        };
        shared::publish_changes(&root, log.as_ref(), &machine, Some(own), &live)
            .map_err(refusal)?;
    }
    Ok(())
}

/// One opportunistic sync of the clone `dir` is in; nothing for a directory
/// in no repository. The hook starts this child only for a clone with a store
/// or a migrated-events fence. Whether the sync ran to its end: false for a
/// directory in no repository and when another process held the seal.
fn publish(dir: &Path, remote: &str) -> Result<bool, String> {
    let Some(clone) =
        event_store_clone::open(dir).map_err(|f| format!("{}: {}", f.reason, f.detail))?
    else {
        return Ok(false);
    };
    let request = SyncRequest {
        layout: &clone.layout,
        machine: &clone.machine,
        remote,
        no_push: false,
        opportunistic: true,
        held_ranks: &[],
        hot_lock_depth: 0,
    };
    sync(&clone.driver, &clone.repo, request)
        .map(|synced| !synced.busy)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{parse, Call};
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn only_a_dir_and_a_remote_flag_with_values_name_the_project() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(
            parse(&args(&["--dir", "/project", "--remote", "origin"])),
            Some(Call::Named {
                dir: PathBuf::from("/project"),
                remote: "origin".to_owned()
            })
        );
        assert_eq!(parse(&args(&[])), Some(Call::Scheduled));
        for bad in [
            &["--dir"][..],
            &["--dir", "/project"],
            &["--dir", "", "--remote", "origin"],
            &["--dir", "/project", "--remote", ""],
            &["--remote", "origin", "--dir", "/project"],
            &["/project"],
            &["--cli", "x"],
        ] {
            assert_eq!(parse(&args(bad)), None, "{bad:?}");
        }
    }
}
