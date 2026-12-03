//! CLI handler for `fgos metrics runs` (Lane A - Phase F7).
//!
//! Subcommand: `fgos metrics runs [--by executor|adapter|role] [--since <iso> [--until <iso>]] [--case <name>] [--dir <root>]`
//!
//! The counting is three named definitions under `core/observe/definitions` (`runs-total`, `runs-by-category`,
//! `runs-inconclusive`) run through the one query engine. What this module keeps is the pivot: it binds each
//! definition to one grouping axis and folds the category counts into the status buckets.

use super::query::dispatch_query;
use super::{parse_flags, RecordEnvironment};
use crate::case_journal;
use crate::contract::{ObserveRequest, RecordSource, SourceError, Window};
use crate::definition::Definition;
use crate::query::{Cond, Filter, Op};
use crate::record::types::Record;
use crate::scorecard::{RunStatusBuckets, RunsSection, RUN_RESULT_SOURCE, RUN_SETTLED_KIND};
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

/// One definition's counts, one entry per group: the group's attrs and its record count.
fn count_rows(
    req: &ObserveRequest,
    env: &dyn RecordEnvironment,
    definition: &str,
    by: &[&str],
    window: &Window,
    extra: Option<Filter>,
) -> Result<Vec<(BTreeMap<String, String>, u64)>, String> {
    let mut query = Definition::parse("core/observe/definitions", definition)
        .map_err(|e| e.to_string())?
        .query;
    query.by = by.iter().map(|b| (*b).to_owned()).collect();
    query.since = window.since.clone();
    query.until = window.until.clone();
    query.where_.extend(extra);
    let ask = ObserveRequest {
        operation: req.operation.clone(),
        sub: "query".to_owned(),
        args: vec!["--query".to_owned(), "-".to_owned()],
        root: req.root.clone(),
        stdin: Some(serde_json::to_vec(&query).map_err(|e| e.to_string())?),
    };
    let answer = dispatch_query(&ask, env)?;
    // A kind nobody declared or serves is an empty answer; a source that failed is an error.
    if let Some(reason) = answer.get("unmeasured").and_then(Value::as_str) {
        return if reason.starts_with("source-failed") {
            Err(reason.to_owned())
        } else {
            Ok(Vec::new())
        };
    }
    let rows = answer
        .get("rows")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    Ok(rows
        .iter()
        .map(|row| {
            let group = row
                .get("group")
                .and_then(Value::as_object)
                .map(|g| {
                    g.iter()
                        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                        .collect()
                })
                .unwrap_or_default();
            (group, row.get("count").and_then(Value::as_u64).unwrap_or(0))
        })
        .collect())
}

/// The status buckets of the runs grouped by `axis` (one group, keyed "", when there is none).
fn buckets(
    req: &ObserveRequest,
    env: &dyn RecordEnvironment,
    window: &Window,
    axis: Option<&str>,
    extra: Option<Filter>,
) -> Result<BTreeMap<String, RunStatusBuckets>, String> {
    let key = |group: &BTreeMap<String, String>| {
        axis.and_then(|a| group.get(a)).cloned().unwrap_or_default()
    };
    let by: Vec<&str> = axis.into_iter().collect();
    let by_category: Vec<&str> = by.iter().copied().chain([CATEGORY]).collect();
    let mut out: BTreeMap<String, RunStatusBuckets> = BTreeMap::new();

    for (group, n) in count_rows(req, env, TOTAL, &by, window, extra.clone())? {
        out.entry(key(&group)).or_default().total += n;
    }
    for (group, n) in count_rows(req, env, BY_CATEGORY, &by_category, window, extra.clone())? {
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
    for (group, n) in count_rows(req, env, INCONCLUSIVE, &by, window, extra)? {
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

/// The runs section for `window`: the overall buckets, plus one map per requested axis (`executor`, `adapter`,
/// `role`). A run with no executor is counted under "unknown"; one with no adapter or role is in no group of it.
pub(crate) fn runs_section(
    req: &ObserveRequest,
    env: &dyn RecordEnvironment,
    window: &Window,
    axes: &[&str],
) -> Result<RunsSection, String> {
    let overall = buckets(req, env, window, None, None)?
        .remove("")
        .unwrap_or_default();
    let mut by_executor = BTreeMap::new();
    let mut by_adapter = BTreeMap::new();
    let mut by_role = BTreeMap::new();
    for axis in axes {
        match *axis {
            "executor" => {
                by_executor = buckets(req, env, window, Some(EXECUTOR), None)?;
                let no_executor = Filter::Cond(Cond {
                    field: EXECUTOR.to_owned(),
                    op: Op::Exists,
                    value: Some(json!(false)),
                });
                if let Some(unknown) = buckets(req, env, window, None, Some(no_executor))?
                    .remove("")
                    .filter(|b| b.total > 0)
                {
                    by_executor.insert("unknown".to_owned(), unknown);
                }
            }
            "adapter" => by_adapter = buckets(req, env, window, Some(ADAPTER), None)?,
            "role" => by_role = buckets(req, env, window, Some(ROLE), None)?,
            _ => {}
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
    let runs_sec =
        runs_section(req, env, &window, axes).map_err(|e| format!("source error: {}", e))?;

    Ok(match by_filter {
        Some("executor") => serde_json::to_value(&runs_sec.by_executor),
        Some("adapter") => serde_json::to_value(&runs_sec.by_adapter),
        Some(_) => serde_json::to_value(&runs_sec.by_role),
        None => serde_json::to_value(&runs_sec),
    }
    .map_err(|e| e.to_string())?)
}
