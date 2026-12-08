//! CLI handler for `fgos metrics runs` (Lane A - Phase F7).
//!
//! Subcommand: `fgos metrics runs [--by executor|adapter|role] [--since <iso> [--until <iso>]] [--case <name>] [--dir <root>]`
//!
//! The counting is three named definitions under `core/observe/definitions` (`runs-total`, `runs-by-category`,
//! `runs-inconclusive`) run through the one query engine, all of them in one pass. What this module keeps is the
//! pivot: it binds each definition to one grouping axis and folds the category counts into the status buckets.

use super::{parse_flags, RecordEnvironment};
use crate::case_journal;
use crate::contract::{ObserveRequest, RecordSource, SourceError, Window};
use crate::definition::Definition;
use crate::query::{run_all, Cond, Filter, Op, Query, QueryContext, QueryResult};
use crate::record::registry::load_registry;
use crate::record::types::Record;
use crate::scorecard::{RunStatusBuckets, RunsSection, RUN_RESULT_SOURCE, RUN_SETTLED_KIND};
use crate::time::now_iso;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

const TOTAL: &str = include_str!("../../../../../core/observe/definitions/runs-total.query.json");
const BY_CATEGORY: &str =
    include_str!("../../../../../core/observe/definitions/runs-by-category.query.json");
const INCONCLUSIVE: &str =
    include_str!("../../../../../core/observe/definitions/runs-inconclusive.query.json");

const EXECUTOR: &str = "fgos.executor.id";
const ADAPTER: &str = "fgos.run.adapter";
const ROLE: &str = "fgos.run.role";
const CATEGORY: &str = "fgos.run.category";

/// The settled runs of the run owner's record source; any other source is never read.
pub(crate) fn settled_runs(
    sources: &[Box<dyn RecordSource>],
    root: &Path,
    window: &Window,
) -> Result<Vec<Record>, (&'static str, SourceError)> {
    let mut runs = Vec::new();
    for src in sources
        .iter()
        .filter(|src| src.source_id() == RUN_RESULT_SOURCE)
    {
        let records = src
            .records(root, window)
            .map_err(|e| (src.source_id(), e))?;
        runs.extend(
            records
                .into_iter()
                .filter(|record| record.kind == RUN_SETTLED_KIND),
        );
    }
    Ok(runs)
}

/// One grouping of the runs: an axis (none for the overall counts) and an extra filter.
struct Pivot {
    axis: Option<&'static str>,
    extra: Option<Filter>,
}

/// The query one definition asks for under a pivot, in the window.
fn query_of(
    definition: &str,
    by: &[&str],
    window: &Window,
    extra: Option<&Filter>,
) -> Result<Query, String> {
    let mut query = Definition::parse("core/observe/definitions", definition)
        .map_err(|e| e.to_string())?
        .query;
    query.by = by.iter().map(|b| (*b).to_owned()).collect();
    query.since = window.since.clone();
    query.until = window.until.clone();
    query.where_.extend(extra.cloned());
    Ok(query)
}

/// One answer's counts, one entry per group: the group's attrs and its record count.
type CountRow = (BTreeMap<String, String>, u64);

fn count_rows(answer: &QueryResult) -> Result<Vec<CountRow>, String> {
    // A kind nobody declared or serves is an empty answer; a source that failed is an error.
    if let Some(reason) = answer.unmeasured.as_deref() {
        return if reason.starts_with("source-failed") {
            Err(reason.to_owned())
        } else {
            Ok(Vec::new())
        };
    }
    Ok(answer
        .rows
        .iter()
        .map(|row| (row.group.clone(), row.count as u64))
        .collect())
}

/// The status buckets of one pivot, folded from its three answers (total, by category, inconclusive).
fn fold(
    axis: Option<&str>,
    [total, by_category, inconclusive]: [&QueryResult; 3],
) -> Result<BTreeMap<String, RunStatusBuckets>, String> {
    let key = |group: &BTreeMap<String, String>| {
        axis.and_then(|a| group.get(a)).cloned().unwrap_or_default()
    };
    let mut out: BTreeMap<String, RunStatusBuckets> = BTreeMap::new();

    for (group, n) in count_rows(total)? {
        out.entry(key(&group)).or_default().total += n;
    }
    for (group, n) in count_rows(by_category)? {
        let b = out.entry(key(&group)).or_default();
        match group.get(CATEGORY).map(String::as_str) {
            Some("ok") => b.ok += n,
            Some("infra" | "corrupt") => b.exec_failed += n,
            Some("policy") => b.policy_refused += n,
            Some("blocked") => b.blocked += n,
            Some("provider") => b.provider_limited += n,
            // Inconclusive ones are moved out below.
            Some("verdict") => b.verdict_fail += n,
            _ => {}
        }
    }
    for (group, n) in count_rows(inconclusive)? {
        let b = out.entry(key(&group)).or_default();
        b.inconclusive += n;
        b.verdict_fail = b.verdict_fail.saturating_sub(n);
    }
    // A run with no category, or one this pivot does not know, is unclassified.
    for b in out.values_mut() {
        let known = b.ok
            + b.exec_failed
            + b.policy_refused
            + b.blocked
            + b.provider_limited
            + b.verdict_fail
            + b.inconclusive;
        b.unclassified = b.total.saturating_sub(known);
    }
    Ok(out)
}

/// The settled runs, for a verb that already read them: the window was applied when they were read.
pub(crate) struct HeldRuns<'a>(pub(crate) &'a [Record]);

impl RecordSource for HeldRuns<'_> {
    fn source_id(&self) -> &'static str {
        RUN_RESULT_SOURCE
    }
    fn kinds(&self) -> &[&str] {
        &[RUN_SETTLED_KIND]
    }
    fn records(&self, _: &Path, _: &Window) -> Result<Vec<Record>, SourceError> {
        Ok(self.0.to_vec())
    }
}

/// The runs section for `window`: the overall buckets, plus one map per requested axis (`executor`, `adapter`,
/// `role`). A run with no executor is counted under "unknown"; one with no adapter or role is in no group of it.
///
/// Every definition of every pivot runs in one engine pass: the registry loads once and each source is read once.
/// Only the `sources` that serve the settled-run kind are asked, so the record store is never opened for it.
pub(crate) fn runs_section(
    req: &ObserveRequest,
    env: &dyn RecordEnvironment,
    sources: &[&dyn RecordSource],
    window: &Window,
    axes: &[&str],
) -> Result<RunsSection, String> {
    let mut pivots = vec![Pivot {
        axis: None,
        extra: None,
    }];
    for axis in axes {
        match *axis {
            "executor" => {
                pivots.push(Pivot {
                    axis: Some(EXECUTOR),
                    extra: None,
                });
                pivots.push(Pivot {
                    axis: None,
                    extra: Some(Filter::Cond(Cond {
                        field: EXECUTOR.to_owned(),
                        op: Op::Exists,
                        value: Some(json!(false)),
                    })),
                });
            }
            "adapter" => pivots.push(Pivot {
                axis: Some(ADAPTER),
                extra: None,
            }),
            "role" => pivots.push(Pivot {
                axis: Some(ROLE),
                extra: None,
            }),
            _ => {}
        }
    }
    let mut queries = Vec::with_capacity(pivots.len() * 3);
    for p in &pivots {
        let by: Vec<&str> = p.axis.into_iter().collect();
        let by_category: Vec<&str> = by.iter().copied().chain([CATEGORY]).collect();
        queries.push(query_of(TOTAL, &by, window, p.extra.as_ref())?);
        queries.push(query_of(
            BY_CATEGORY,
            &by_category,
            window,
            p.extra.as_ref(),
        )?);
        queries.push(query_of(INCONCLUSIVE, &by, window, p.extra.as_ref())?);
    }

    let registry = load_registry(
        &env.embedded_declarations(),
        env.payload_root().as_deref(),
        Some(&req.root),
    )
    .map_err(|e| format!("registry load failed: {e}"))?;
    let serving: Vec<&dyn RecordSource> = sources
        .iter()
        .copied()
        .filter(|s| s.kinds().contains(&RUN_SETTLED_KIND))
        .collect();
    let now_millis =
        parse_rfc3339_millis(&now_iso()).ok_or("the clock gave no valid instant".to_owned())?;
    let answers = run_all(
        &queries,
        &QueryContext {
            registry: &registry,
            sources: &serving,
            root: &req.root,
            now_millis,
            params: BTreeMap::new(),
        },
    )
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    let mut overall = RunStatusBuckets::default();
    let mut by_executor = BTreeMap::new();
    let mut by_adapter = BTreeMap::new();
    let mut by_role = BTreeMap::new();
    for (i, (pivot, a)) in pivots.iter().zip(answers.chunks(3)).enumerate() {
        let mut buckets = fold(pivot.axis, [&a[0], &a[1], &a[2]])?;
        match (i, pivot.axis) {
            (0, _) => overall = buckets.remove("").unwrap_or_default(),
            (_, Some(EXECUTOR)) => by_executor = buckets,
            (_, Some(ADAPTER)) => by_adapter = buckets,
            (_, Some(_)) => by_role = buckets,
            // The runs with no executor: counted under "unknown" when there are any.
            (_, None) => {
                if let Some(unknown) = buckets.remove("").filter(|b| b.total > 0) {
                    by_executor.insert("unknown".to_owned(), unknown);
                }
            }
        }
    }
    let unclassified_rate = if overall.total > 0 {
        (overall.unclassified as f64) / (overall.total as f64)
    } else {
        0.0
    };
    Ok(RunsSection {
        total: overall.total,
        unclassified_rate,
        overall,
        by_executor,
        by_adapter,
        by_role,
    })
}

pub fn dispatch_runs(req: &ObserveRequest, env: &dyn RecordEnvironment) -> Result<Value, String> {
    let flags = parse_flags(
        "runs",
        &req.args,
        &["--by", "--since", "--until", "--case"],
        &[],
        false,
    )?;
    let by_filter = match flags.value("--by") {
        None => None,
        Some(by @ ("executor" | "adapter" | "role")) => Some(by),
        Some(other) => {
            return Err(format!(
                "invalid --by value \"{other}\". Allowed: executor, adapter, role"
            ))
        }
    };

    // 1. Resolve case window or timeframe window
    let window = if let Some(cn) = flags.value("--case") {
        let cw = case_journal::find(&req.root, cn)
            .ok_or_else(|| format!("case \"{}\" not found", cn))?;
        Window {
            since: Some(cw.since),
            until: cw.until,
        }
    } else {
        Window {
            since: flags.value("--since").map(str::to_owned),
            until: flags.value("--until").map(str::to_owned),
        }
    };

    // 2. Run the definitions and pivot
    let axes: &[&str] = match by_filter {
        Some(by) => &[by][..],
        None => &["executor", "adapter", "role"],
    };
    let owned = env.record_sources();
    let sources: Vec<&dyn RecordSource> = owned.iter().map(|s| s.as_ref()).collect();
    let runs_sec = runs_section(req, env, &sources, &window, axes)
        .map_err(|e| format!("source error: {}", e))?;

    match by_filter {
        Some("executor") => serde_json::to_value(&runs_sec.by_executor),
        Some("adapter") => serde_json::to_value(&runs_sec.by_adapter),
        Some(_) => serde_json::to_value(&runs_sec.by_role),
        None => serde_json::to_value(&runs_sec),
    }
    .map_err(|e| e.to_string())
}
