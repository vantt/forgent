//! `metrics entropy` reads its trend baseline from the last snapshot record, not from the old snapshot shards.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use fgos_observe::contract::{
    ObserveRequest, SourceError, WorkEntropySignalsRecord, WorkObservationSource,
    WorkOutcomesRecord,
};
use fgos_observe::metrics_cli::entropy::dispatch_entropy;
use fgos_observe::metrics_cli::snapshot::dispatch_snapshot;

struct Work(AtomicU64);

impl WorkObservationSource for Work {
    fn read_outcomes_report(
        &self,
        _root: &Path,
        _filter_id: Option<&str>,
    ) -> Result<WorkOutcomesRecord, SourceError> {
        Ok(WorkOutcomesRecord {
            outcomes: Vec::new(),
            settlement: None,
            learning: None,
            missing_outcome_nag: None,
        })
    }

    fn read_entropy_signals(&self, _root: &Path) -> Result<WorkEntropySignalsRecord, SourceError> {
        Ok(WorkEntropySignalsRecord {
            missing_actual: self.0.load(Ordering::SeqCst),
            ..Default::default()
        })
    }
}

fn request(root: &Path, sub: &str) -> ObserveRequest {
    ObserveRequest {
        operation: "metrics".into(),
        sub: sub.into(),
        args: Vec::new(),
        root: root.to_path_buf(),
        stdin: None,
    }
}

#[test]
fn entropy_trend_is_the_delta_from_the_last_snapshot_record() {
    let root = std::env::temp_dir().join(format!("fgos-entropy-trend-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".fgos/observe")).unwrap();
    let work = Work(AtomicU64::new(1));

    let before = dispatch_entropy(&request(&root, "entropy"), &work).unwrap();
    assert_eq!(before["trend"]["baseline"], true, "{before}");

    dispatch_snapshot(&request(&root, "snapshot"), &work).unwrap();
    assert!(
        !root.join(".fgos/observe/snapshots").exists(),
        "the snapshot must not write the old shard store"
    );
    work.0.store(3, Ordering::SeqCst);

    let after = dispatch_entropy(&request(&root, "entropy"), &work).unwrap();
    assert_eq!(after["trend"]["baseline"], false, "{after}");
    assert_eq!(after["trend"]["delta"], 10, "{after}");
    let _ = std::fs::remove_dir_all(&root);
}
