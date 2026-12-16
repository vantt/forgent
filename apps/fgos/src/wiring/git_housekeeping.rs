//! The supervision sweep's Git journal housekeeping: finished Worktree, Refs and remote-transfer chains are
//! compacted, and old ledger entries archived, without anyone running `fgos git compact`. The work is the verb's
//! own (`compact_git_journal`); this module only decides when a pass is due, bounds it, and records what it did.
//! It never runs inside a land: a land reads the journal, and a pass costs fsyncs.

use fgos_git::incidents::{
    compact_git_journal_when_crowded, GitCompacted, HOUSEKEEPING_ABOVE_CHAINS,
};
use fgos_git::wal::PassBound;
use fgos_observe::record::store::RecordDoor;
use fgos_observe::record::types::SubjectRef;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

/// The least time between two passes. A pass reads every retained chain, and chains a checkout still needs stay
/// above the threshold after it, so without this a crowded journal would be scanned on every tick.
const PASS_EVERY: Duration = Duration::from_secs(300);
/// What one pass may spend: it stops starting new work after this long (about 85 chains at the measured 0.23 s each
/// under load), and never moves more than this many ledger entries. A backlog clears over several passes.
const PASS_BUDGET: Duration = Duration::from_secs(20);
const PASS_MAX_CHAINS: usize = 300;
const PASS_MAX_LEDGER_MOVES: usize = 5000;

fn stamp_path(main: &Path) -> std::path::PathBuf {
    main.join(".fgos/runtime/git-housekeeping.stamp")
}

fn pass_is_recent(stamp: &Path, now: SystemTime) -> bool {
    std::fs::metadata(stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| now.duration_since(at).ok())
        .is_some_and(|age| age < PASS_EVERY)
}

/// One sweep step: a bounded compaction pass when the journal of `main` holds more than
/// `HOUSEKEEPING_ABOVE_CHAINS` operation directories and no pass ran in the last `PASS_EVERY`. Whatever the pass
/// keeps (a checkout or registration still exists, an unfinished chain, another writer's chain) is the verb's rule,
/// since it is the verb's function. `root` is the project root the observe record is written under.
pub fn sweep_journal(root: &Path, main: &Path) -> Result<(), String> {
    let now = SystemTime::now();
    let stamp = stamp_path(main);
    if pass_is_recent(&stamp, now) {
        return Ok(());
    }
    let (state, _) = fgos_holder_lock::state_root();
    let started = Instant::now();
    let bound = PassBound {
        max_chains: PASS_MAX_CHAINS,
        max_ledger_moves: PASS_MAX_LEDGER_MOVES,
        deadline: Some(started + PASS_BUDGET),
    };
    let Some(pass) =
        compact_git_journal_when_crowded(&state, main, now, HOUSEKEEPING_ABOVE_CHAINS, &bound)
            .map_err(|e| format!("compact-failed: {}", e.cause()))?
    else {
        return Ok(());
    };
    if let Some(dir) = stamp.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&stamp, b"");
    record_pass(root, &pass, started.elapsed());
    Ok(())
}

fn record_pass(root: &Path, pass: &GitCompacted, elapsed: Duration) {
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
    let end = if pass.drained.stopped_at_bound {
        "bound"
    } else {
        "complete"
    };
    let record = super::supervision::span_record(
        "fgos.git.journal-pass",
        SubjectRef {
            kind: "repository".to_owned(),
            id: "main".to_owned(),
        },
        vec![
            ("fgos.git.trigger", "sweep".to_owned()),
            ("fgos.git.pass_end", end.to_owned()),
        ],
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

    #[test]
    fn a_pass_stamp_younger_than_the_interval_holds_the_next_pass_back() {
        let dir = std::env::temp_dir().join(format!("fgos-housekeeping-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let stamp = dir.join("stamp");
        let now = SystemTime::now();
        assert!(
            !pass_is_recent(&stamp, now),
            "no stamp means no recent pass"
        );
        std::fs::write(&stamp, b"").unwrap();
        // Taken after the write: a filesystem with exact timestamps (macOS) stamps the file later than a
        // clock read made before it.
        let now = SystemTime::now();
        assert!(pass_is_recent(&stamp, now));
        assert!(!pass_is_recent(
            &stamp,
            now + PASS_EVERY + Duration::from_secs(1)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
