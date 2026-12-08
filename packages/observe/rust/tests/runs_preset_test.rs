//! `metrics runs` runs the runs definitions under `core/observe/definitions` through the query engine; on a
//! fixture of settled runs it answers exactly what the verb's own aggregation answered before it moved there.

use fgos_observe::metrics_cli::runs::dispatch_runs;
use fgos_observe::metrics_cli::RecordEnvironment;
use fgos_observe::record::registry::EmbeddedDeclaration;
use fgos_observe::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use fgos_observe::{ObserveRequest, RecordSource, SourceError, Window};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The run owner's real declaration, as the composition root embeds it.
const KINDS: &str = include_str!("../../../run-result/rust/observe-kinds.json");

fn run(id: &str, ts: &str, attrs: &[(&str, &str)]) -> Record {
    Record {
        v: RECORD_VERSION,
        id: format!("run-settled:{id}"),
        kind: "fgos.run.settled".into(),
        ts: ts.into(),
        end_ts: None,
        subject: SubjectRef {
            kind: "run".into(),
            id: id.into(),
        },
        refs: vec![],
        attrs: attrs
            .iter()
            .map(|(k, v)| (k.to_string(), AttrValue::Str(v.to_string())))
            .collect(),
        measures: Default::default(),
        basis: Basis::Derived,
        origin: Origin::default(),
        detail: None,
        redaction: None,
    }
}

/// The run owner's source; it counts its reads.
struct Runs(Vec<Record>, Arc<AtomicUsize>);

impl RecordSource for Runs {
    fn source_id(&self) -> &'static str {
        "run-result"
    }
    fn kinds(&self) -> &[&str] {
        &["fgos.run.settled"]
    }
    fn records(&self, _: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .0
            .iter()
            .filter(|r| {
                w.since.as_ref().is_none_or(|s| r.ts.as_str() >= s.as_str())
                    && w.until.as_ref().is_none_or(|u| r.ts.as_str() <= u.as_str())
            })
            .cloned()
            .collect())
    }
}

struct Env(Vec<Record>, Arc<AtomicUsize>);

impl RecordEnvironment for Env {
    fn embedded_declarations(&self) -> Vec<EmbeddedDeclaration> {
        vec![EmbeddedDeclaration {
            label: "runs-preset-test",
            json: KINDS,
        }]
    }
    fn payload_root(&self) -> Option<PathBuf> {
        None
    }
    fn record_sources(&self) -> Vec<Box<dyn RecordSource>> {
        vec![Box::new(Runs(self.0.clone(), self.1.clone()))]
    }
    fn config_number(&self, _: &Path, _: &str) -> Result<Option<f64>, String> {
        Ok(None)
    }
}

/// Every settled-run shape the pivot must keep apart: each category, an inconclusive verdict, a run with no
/// category, one with no executor, and runs with and without an adapter or role.
fn fixture() -> Vec<Record> {
    let t = "2026-09-01T00:00:00Z";
    vec![
        run(
            "r1",
            t,
            &[
                ("fgos.executor.id", "claude"),
                ("fgos.run.adapter", "herdr-spawn"),
                ("fgos.run.role", "implementer"),
                ("fgos.run.category", "ok"),
            ],
        ),
        run(
            "r2",
            t,
            &[
                ("fgos.executor.id", "claude"),
                ("fgos.run.adapter", "herdr-spawn"),
                ("fgos.run.category", "infra"),
            ],
        ),
        run(
            "r3",
            t,
            &[
                ("fgos.executor.id", "agy"),
                ("fgos.run.category", "verdict"),
                ("fgos.run.verdict", "findings"),
            ],
        ),
        run(
            "r4",
            t,
            &[("fgos.executor.id", "agy"), ("fgos.run.category", "policy")],
        ),
        run(
            "r5",
            t,
            &[
                ("fgos.executor.id", "claude"),
                ("fgos.run.category", "verdict"),
                ("fgos.run.verdict", "inconclusive"),
            ],
        ),
        run(
            "r6",
            t,
            &[
                ("fgos.executor.id", "claude"),
                ("fgos.run.category", "blocked"),
            ],
        ),
        run(
            "r8",
            t,
            &[
                ("fgos.executor.id", "claude"),
                ("fgos.run.category", "provider"),
            ],
        ),
        run(
            "r7",
            t,
            &[("fgos.executor.id", "claude"), ("fgos.run.verdict", "pass")],
        ),
        run(
            "r9",
            t,
            &[
                ("fgos.run.category", "ok"),
                ("fgos.run.role", "implementer"),
            ],
        ),
        run(
            "r10",
            "2026-09-02T00:00:00Z",
            &[
                ("fgos.executor.id", "agy"),
                ("fgos.run.category", "corrupt"),
                ("fgos.run.role", "reviewer"),
            ],
        ),
    ]
}

fn answer(args: &[&str]) -> Value {
    let req = ObserveRequest {
        operation: "observe.metrics".into(),
        sub: "runs".into(),
        args: args.iter().map(|s| s.to_string()).collect(),
        root: "/no-such-runs-preset-root".into(),
        stdin: None,
    };
    dispatch_runs(&req, &Env(fixture(), Arc::default())).unwrap()
}

#[test]
fn the_runs_verb_reads_the_run_source_once_and_never_opens_the_record_store() {
    // A root with a record store that cannot be read: opening it would fail the verb.
    let root = std::env::temp_dir().join(format!("fgos-runs-preset-{}", std::process::id()));
    std::fs::create_dir_all(root.join(".fgos/observe")).unwrap();
    std::fs::write(
        root.join(".fgos/observe/records"),
        "not a directory of shards",
    )
    .unwrap();
    let reads = Arc::new(AtomicUsize::new(0));
    let req = ObserveRequest {
        operation: "observe.metrics".into(),
        sub: "runs".into(),
        args: vec![],
        root: root.clone(),
        stdin: None,
    };
    let started = std::time::Instant::now();
    let out = dispatch_runs(&req, &Env(fixture(), reads.clone())).unwrap();
    eprintln!("metrics runs over the fixture: {:?}", started.elapsed());
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(out["total"], 10);
    // 5 pivots x 3 definitions, one read of the source.
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[allow(clippy::too_many_arguments)]
fn buckets(
    total: u64,
    ok: u64,
    exec_failed: u64,
    verdict_fail: u64,
    inconclusive: u64,
    blocked: u64,
    policy_refused: u64,
    provider_limited: u64,
    unclassified: u64,
) -> Value {
    json!({
        "total": total, "ok": ok, "exec_failed": exec_failed, "verdict_fail": verdict_fail,
        "inconclusive": inconclusive, "blocked": blocked, "policy_refused": policy_refused,
        "provider_limited": provider_limited, "unclassified": unclassified
    })
}

#[test]
fn the_runs_preset_answers_the_status_buckets_the_verb_always_answered() {
    let agy = buckets(3, 0, 1, 1, 0, 0, 1, 0, 0);
    let claude = buckets(6, 1, 1, 0, 1, 1, 0, 1, 1);
    let unknown = buckets(1, 1, 0, 0, 0, 0, 0, 0, 0);
    let herdr = buckets(2, 1, 1, 0, 0, 0, 0, 0, 0);
    let implementer = buckets(2, 2, 0, 0, 0, 0, 0, 0, 0);
    let reviewer = buckets(1, 0, 1, 0, 0, 0, 0, 0, 0);

    assert_eq!(
        answer(&[]),
        json!({
            "total": 10,
            "unclassified_rate": 0.1,
            "overall": buckets(10, 2, 2, 1, 1, 1, 1, 1, 1),
            "by_executor": { "agy": agy, "claude": claude, "unknown": unknown },
            "by_adapter": { "herdr-spawn": herdr },
            "by_role": { "implementer": implementer, "reviewer": reviewer },
        })
    );
    assert_eq!(
        answer(&["--by", "executor"]),
        json!({ "agy": agy, "claude": claude, "unknown": unknown })
    );
    assert_eq!(
        answer(&["--by", "adapter"]),
        json!({ "herdr-spawn": herdr })
    );
    assert_eq!(
        answer(&["--by", "role"]),
        json!({ "implementer": implementer, "reviewer": reviewer })
    );
    // `--json` is accepted and changes nothing.
    assert_eq!(
        answer(&["--json", "--by", "role"]),
        answer(&["--by", "role"])
    );
    assert_eq!(
        answer(&["--since", "2026-09-02T00:00:00Z"]),
        json!({
            "total": 1,
            "unclassified_rate": 0.0,
            "overall": buckets(1, 0, 1, 0, 0, 0, 0, 0, 0),
            "by_executor": { "agy": buckets(1, 0, 1, 0, 0, 0, 0, 0, 0) },
            "by_role": { "reviewer": buckets(1, 0, 1, 0, 0, 0, 0, 0, 0) },
        })
    );
}
