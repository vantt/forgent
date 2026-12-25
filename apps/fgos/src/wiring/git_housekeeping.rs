//! The supervision sweep's Git journal housekeeping: finished Worktree, Refs and remote-transfer chains are
//! compacted, and old ledger entries archived, without anyone running `fgos git compact`. The work is the verb's
//! own (`compact_git_journal`); this module only decides when a pass is due, bounds it, and records what it did.
//! It never runs inside a land: a land reads the journal, and a pass costs fsyncs.

use fgos_git::incidents::{compact_git_journal_when_due, GitCompacted, HOUSEKEEPING_ABOVE_CHAINS};
use fgos_git::wal::PassBound;
use fgos_observe::record::store::RecordDoor;
use fgos_observe::record::types::SubjectRef;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

/// The least time between two passes. A pass reads every retained chain, and chains a checkout still needs stay
/// above the threshold after it, so without this a crowded journal would be scanned on every tick.
const PASS_EVERY: Duration = Duration::from_secs(300);
/// A pass this old is overdue and runs whether or not the directory is crowded: ledger entries age by the clock.
const PASS_OVERDUE_AFTER: Duration = Duration::from_secs(3_600);
/// What one pass may spend: each of its two parts stops starting new work after this long (about 85 chains at the
/// measured 0.23 s each under load, then the ledger's own time), and it never moves more than this many ledger
/// entries. A backlog clears over several passes.
const PASS_BUDGET: Duration = Duration::from_secs(20);
const PASS_MAX_CHAINS: usize = 300;
const PASS_MAX_LEDGER_MOVES: usize = 5000;
/// The stamp's content when the last pass left ledger entries at its bound.
const MORE: &[u8] = b"more";

fn stamp_path(main: &Path) -> std::path::PathBuf {
    main.join(".fgos/runtime/git-housekeeping.stamp")
}

/// What the stamp of the last pass says about the next one.
#[derive(Debug, PartialEq, Eq)]
enum Stamp {
    /// Too young: no pass, however crowded the journal is.
    Recent,
    /// Due whether or not the journal is crowded.
    Overdue,
    /// Due only if the journal is crowded.
    WhenCrowded,
}

fn read_stamp(stamp: &Path, now: SystemTime) -> Stamp {
    let age = std::fs::metadata(stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| now.duration_since(at).ok());
    match age {
        // Missing, or dated in the future.
        None => Stamp::Overdue,
        Some(age) if age < PASS_EVERY => Stamp::Recent,
        Some(age) if age >= PASS_OVERDUE_AFTER => Stamp::Overdue,
        Some(_) if std::fs::read(stamp).is_ok_and(|held| held == MORE) => Stamp::Overdue,
        Some(_) => Stamp::WhenCrowded,
    }
}

fn write_stamp(stamp: &Path, held: &[u8]) {
    if let Some(dir) = stamp.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(stamp, held);
}

/// Runs `pass` unless the stamp is recent, telling it whether it is overdue, and stamps what it did. A failed pass
/// is stamped too, so a journal that cannot be read is not tried on every keeper run.
fn run_stamped(
    stamp: &Path,
    now: SystemTime,
    pass: impl FnOnce(bool) -> Result<Option<GitCompacted>, String>,
) -> Result<Option<(GitCompacted, bool)>, String> {
    let overdue = match read_stamp(stamp, now) {
        Stamp::Recent => return Ok(None),
        Stamp::Overdue => true,
        Stamp::WhenCrowded => false,
    };
    let done = pass(overdue).inspect_err(|_| write_stamp(stamp, b""))?;
    Ok(done.map(|done| {
        let held = if done.archived.stopped_at_bound {
            MORE
        } else {
            b""
        };
        write_stamp(stamp, held);
        (done, overdue)
    }))
}

/// One sweep step: a bounded compaction pass, unless one ran in the last `PASS_EVERY`, when the journal of `main`
/// holds more than `HOUSEKEEPING_ABOVE_CHAINS` operation directories, or when the last pass is `PASS_OVERDUE_AFTER`
/// old, left ledger entries at its bound, or never ran. Whatever the pass keeps (a checkout or registration still
/// exists, an unfinished chain, another writer's chain) is the verb's rule, since it is the verb's function. `root`
/// is the project root the observe record is written under.
pub fn sweep_journal(root: &Path, main: &Path) -> Result<(), String> {
    let now = SystemTime::now();
    let started = Instant::now();
    let done = run_stamped(&stamp_path(main), now, |overdue| {
        let (state, _) = fgos_holder_lock::state_root();
        let bound = PassBound {
            max_chains: PASS_MAX_CHAINS,
            max_ledger_moves: PASS_MAX_LEDGER_MOVES,
            chain_budget: Some(PASS_BUDGET),
            ledger_budget: Some(PASS_BUDGET),
        };
        compact_git_journal_when_due(
            &state,
            main,
            now,
            overdue,
            HOUSEKEEPING_ABOVE_CHAINS,
            &bound,
        )
        .map_err(|e| format!("compact-failed: {}", e.cause()))
    })?;
    if let Some((pass, overdue)) = done {
        record_pass(root, &pass, overdue, started.elapsed());
    }
    Ok(())
}

fn pass_attrs(pass: &GitCompacted, overdue: bool) -> Vec<(&'static str, String)> {
    let trigger = if overdue { "overdue" } else { "sweep" };
    let end = if pass.drained.stopped_at_bound || pass.archived.stopped_at_bound {
        "bound"
    } else {
        "complete"
    };
    vec![
        ("fgos.git.trigger", trigger.to_owned()),
        ("fgos.git.pass_end", end.to_owned()),
    ]
}

fn record_pass(root: &Path, pass: &GitCompacted, overdue: bool, elapsed: Duration) {
    let measures = vec![
        ("fgos.duration", elapsed.as_millis() as u64),
        (
            "fgos.git.chains_compacted",
            pass.drained.compacted.len() as u64,
        ),
        ("fgos.git.chains_kept", pass.drained.kept.len() as u64),
        ("fgos.git.chains_refused", pass.drained.skipped.len() as u64),
        ("fgos.git.ledger_archived", pass.archived.moved as u64),
    ];
    let record = super::supervision::span_record(
        "fgos.git.journal-pass",
        SubjectRef {
            kind: "repository".to_owned(),
            id: "main".to_owned(),
        },
        pass_attrs(pass, overdue),
        measures,
    );
    let door = RecordDoor::new(
        root.to_path_buf(),
        super::observe_declarations::embedded_declarations(),
        None,
    );
    let _ = door.write(record);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(chains_stopped: bool, ledger_stopped: bool) -> GitCompacted {
        let mut pass = GitCompacted {
            drained: Default::default(),
            archived: Default::default(),
            message: String::new(),
        };
        pass.drained.stopped_at_bound = chains_stopped;
        pass.archived.stopped_at_bound = ledger_stopped;
        pass
    }

    #[test]
    fn the_stamp_holds_a_young_pass_back_and_makes_an_old_missing_or_unfinished_one_overdue() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-housekeeping-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let stamp = dir.join("stamp");
        let minute = Duration::from_secs(60);
        assert_eq!(read_stamp(&stamp, SystemTime::now()), Stamp::Overdue);
        // Each read of the clock is taken after the write: a filesystem with exact timestamps (macOS) stamps the
        // file later than a clock read made before it.
        write_stamp(&stamp, b"");
        let now = SystemTime::now();
        assert_eq!(read_stamp(&stamp, now), Stamp::Recent);
        assert_eq!(read_stamp(&stamp, now + 6 * minute), Stamp::WhenCrowded);
        assert_eq!(read_stamp(&stamp, now + 61 * minute), Stamp::Overdue);
        assert_eq!(read_stamp(&stamp, now - minute), Stamp::Overdue);
        write_stamp(&stamp, MORE);
        let now = SystemTime::now();
        assert_eq!(read_stamp(&stamp, now), Stamp::Recent);
        assert_eq!(read_stamp(&stamp, now + 6 * minute), Stamp::Overdue);

        // A pass that leaves ledger entries says so in the stamp; one that stops only on chains does not.
        for (ledger_stopped, held) in [(true, MORE), (false, b"".as_slice())] {
            std::fs::remove_file(&stamp).unwrap();
            let ran = run_stamped(&stamp, SystemTime::now(), |overdue| {
                assert!(overdue);
                Ok(Some(done(true, ledger_stopped)))
            })
            .unwrap();
            assert!(ran.is_some_and(|(_, overdue)| overdue));
            assert_eq!(std::fs::read(&stamp).unwrap(), held);
        }
        let held_back = run_stamped(&stamp, SystemTime::now(), |_| {
            panic!("a young stamp runs no pass")
        });
        assert!(held_back.unwrap().is_none());

        // Nothing due leaves no stamp; a failed pass leaves one and still reports its error.
        std::fs::remove_file(&stamp).unwrap();
        assert!(run_stamped(&stamp, SystemTime::now(), |_| Ok(None))
            .unwrap()
            .is_none());
        assert!(!stamp.exists());
        let failed = run_stamped(&stamp, SystemTime::now(), |_| Err("unreadable".to_owned()));
        assert_eq!(failed.err().as_deref(), Some("unreadable"));
        assert_eq!(read_stamp(&stamp, SystemTime::now()), Stamp::Recent);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_pass_record_says_why_it_ran_and_whether_either_part_stopped_at_its_bound() {
        for (chains, ledger, overdue, trigger, end) in [
            (false, false, false, "sweep", "complete"),
            (true, false, false, "sweep", "bound"),
            (false, true, true, "overdue", "bound"),
        ] {
            assert_eq!(
                pass_attrs(&done(chains, ledger), overdue),
                [
                    ("fgos.git.trigger", trigger.to_owned()),
                    ("fgos.git.pass_end", end.to_owned()),
                ]
            );
        }
    }
}
