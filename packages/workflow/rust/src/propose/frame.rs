//! The case frame a set of slices needs, computed instead of guessed.
//!
//! Slices already classified (what each writes, its pattern and rigor) go in; the counters of a case frame come
//! out, in the shape the case start reads. The seat launches of a slice are read from the pattern catalog through
//! Execution's collaboration resolver, the same one a run uses, so a frame sized here admits what the run door will
//! plan. How much slack a frame carries is [`FRAME_ALLOWANCE`], calibrated against the frames of real cases.

use fgos_execution::hosts::{CrateSeating, CrateTables};
use fgos_execution::patterns::{resolve_collaboration, CollaborationFailure, ResolveOptions};
use serde_json::{json, Value};

use super::{rank, Refused};

/// Slack a frame carries beyond the slices themselves.
///
/// - `fix_per_slice`: writing dispatches a slice of that rigor is expected to need again after its checkers find
///   something (low, standard, high, critical). A slice reviewed at `high` drew a repeat in most recorded cases.
/// - `spare_writes`: one writing dispatch kept for the unexpected, whenever anything writes at all.
/// - `diagnoses`: read-only diagnosis dispatches a case is given by default.
/// - `spare_reads`: one read-only dispatch kept for the unexpected.
pub struct Allowance {
    pub fix_per_slice: [(&'static str, u64); 4],
    pub spare_writes: u64,
    pub diagnoses: u64,
    pub spare_reads: u64,
}

pub const FRAME_ALLOWANCE: Allowance = Allowance {
    fix_per_slice: [("low", 0), ("standard", 0), ("high", 1), ("critical", 1)],
    spare_writes: 1,
    diagnoses: 1,
    spare_reads: 1,
};

/// The pattern catalog a frame reads: the live runner config and the bundled catalog.
pub struct PatternCatalog<'a> {
    pub runner_config: &'a Value,
    pub shipped: &'a Value,
}

fn frame_error(code: impl Into<String>, message: impl Into<String>) -> Refused {
    Refused::new(code, message)
}

fn text<'a>(slice: &'a Value, key: &str) -> &'a str {
    slice
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("undefined")
}

fn writes_of(slice: &Value) -> usize {
    slice
        .get("writes")
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

fn count(value: Option<&Value>) -> Option<u64> {
    value
        .and_then(Value::as_f64)
        .filter(|n| n.fract() == 0.0 && *n >= 0.0)
        .map(|n| n as u64)
}

/// Seat launches a slice plans for one dispatch, times the fallback a seat may use.
fn seat_launches_of(
    slice: &Value,
    catalog: &PatternCatalog<'_>,
    fallback: u64,
) -> Result<u64, Refused> {
    let mut unit = json!({
        "pattern": slice.get("pattern"),
        "rigor": slice.get("rigor"),
        "writes": slice.get("writes"),
    });
    if let Some(capability) = slice
        .get("capability")
        .filter(|c| c.as_str().is_some_and(|s| !s.is_empty()))
    {
        unit["capability"] = capability.clone();
    }
    let selectors = json!({ "callerString": slice.get("pattern") });
    let options = ResolveOptions {
        unit: Some(&unit),
        selectors: Some(&selectors),
        request: None,
        in_case: false,
        reason: None,
        runner_config: Some(catalog.runner_config),
        shipped: Some(catalog.shipped),
        origins: None,
    };
    let id = text(slice, "id");
    let pattern = text(slice, "pattern");
    let collaboration = resolve_collaboration(&options, &CrateTables, &CrateSeating).map_err(|failure| {
        let (code, message) = match failure {
            CollaborationFailure::Collaboration(e) => (e.code, e.message),
            CollaborationFailure::Seat(e) => (e.code, e.message),
        };
        let code = if code.is_empty() { "pattern-unresolved".to_string() } else { code };
        frame_error(
            code,
            format!("slice \"{id}\": pattern \"{pattern}\" at rigor {} does not resolve ({message})", text(slice, "rigor")),
        )
    })?;
    let bound = count(collaboration.launch_bound.as_ref()).ok_or_else(|| {
        frame_error(
            "launch-bound-unknown",
            format!("slice \"{id}\": pattern \"{pattern}\" plans no known number of seat launches"),
        )
    })?;
    Ok(bound * fallback)
}

/// The frame a set of classified slices needs: `{ frame, breakdown }`.
///
/// Each slice is `{ id, writes, pattern, rigor, kind?, capability?, earlyReview?, followUp? }`. A slice that writes is
/// a writing dispatch; one that does not is a read-only dispatch. The rigor floor is the lowest rigor of any slice.
/// Writing dispatches are the writing slices, the repeats their rigor makes likely, and one spare. Read-only
/// dispatches are the read-only slices, a plan validation and a decision lock (both dropped when `inherit`), the
/// diagnoses, the early reviews, the follow-ups, one gate when anything writes, and one spare. `read_passes`
/// (`{ id, pattern, rigor }`) are already counted among the reads; only their seat launches are taken here.
pub fn propose_frame(
    slices: &[Value],
    catalog: &PatternCatalog<'_>,
    frame_defaults: &Value,
    inherit: bool,
    read_passes: &[Value],
) -> Result<Value, Refused> {
    if slices.is_empty() {
        return Err(frame_error("no-slices", "a frame needs at least one slice"));
    }
    let (Some(fallback), Some(deviations)) = (
        count(frame_defaults.get("fallbackPerSeat")),
        count(frame_defaults.get("deviationsBeforeAsk")),
    ) else {
        return Err(frame_error(
            "frame-defaults-missing",
            "the guide must state numeric fallbackPerSeat and deviationsBeforeAsk",
        ));
    };
    for slice in slices {
        let rigor = slice.get("rigor").and_then(Value::as_str);
        if writes_of(slice) > 0
            && slice.get("kind").and_then(Value::as_str) != Some("docs")
            && rank(rigor) < rank(Some("standard"))
        {
            return Err(frame_error(
                "code-slice-below-standard",
                format!(
                    "slice \"{}\" writes outside documents at rigor {}; code is reviewed at standard or more",
                    text(slice, "id"),
                    text(slice, "rigor")
                ),
            ));
        }
    }
    let allowance = &FRAME_ALLOWANCE;
    let writing: Vec<&Value> = slices.iter().filter(|s| writes_of(s) > 0).collect();
    let read_only = slices.len() - writing.len();
    let fixes: u64 = writing
        .iter()
        .map(|s| {
            let rigor = s.get("rigor").and_then(Value::as_str);
            allowance
                .fix_per_slice
                .iter()
                .find(|(r, _)| Some(*r) == rigor)
                .map_or(0, |(_, n)| *n)
        })
        .sum();
    let spare_writes = if writing.is_empty() {
        0
    } else {
        allowance.spare_writes
    };
    let mutating = writing.len() as u64 + fixes + spare_writes;
    let reads = [
        ("readOnlySlices", read_only as u64),
        ("validatePlan", u64::from(!inherit)),
        ("lockDecisions", u64::from(!inherit)),
        ("diagnoses", allowance.diagnoses),
        (
            "earlyReviews",
            slices
                .iter()
                .filter(|s| s.get("earlyReview") == Some(&Value::Bool(true)))
                .count() as u64,
        ),
        (
            "followUps",
            slices
                .iter()
                .filter(|s| s.get("followUp").is_some_and(|f| !f.is_null()))
                .count() as u64,
        ),
        ("gate", u64::from(!writing.is_empty())),
        ("spare", allowance.spare_reads),
    ];
    let dispatches = mutating + reads.iter().map(|(_, n)| n).sum::<u64>();

    let passes: Vec<Value> = read_passes
        .iter()
        .map(|p| json!({ "id": p.get("id"), "pattern": p.get("pattern"), "rigor": p.get("rigor"), "writes": [] }))
        .collect();
    let mut launches = Vec::new();
    let mut ceiling = 0;
    for slice in slices.iter().chain(passes.iter()) {
        let per = seat_launches_of(slice, catalog, fallback)?;
        ceiling = ceiling.max(per);
        launches.push(json!({ "id": slice.get("id"), "perDispatch": per }));
    }
    let floor = slices.iter().fold("critical", |lowest, s| {
        let rigor = s.get("rigor").and_then(Value::as_str);
        if rank(rigor) < rank(Some(lowest)) {
            rigor.unwrap_or("undefined")
        } else {
            lowest
        }
    });
    let reads: serde_json::Map<String, Value> = reads
        .iter()
        .map(|(k, n)| ((*k).to_string(), json!(n)))
        .collect();
    Ok(json!({
        "frame": {
            "dispatches": dispatches,
            "mutatingDispatches": mutating,
            "seatLaunchesPerDispatch": ceiling,
            "fallbackPerSeat": fallback,
            "deviationsBeforeAsk": deviations,
            "rigorFloor": floor,
        },
        "breakdown": {
            "writingSlices": writing.len(),
            "fixes": fixes,
            "spareWrites": spare_writes,
            "reads": reads,
            "seatLaunches": launches,
        },
    }))
}
