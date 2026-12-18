//! `fgos.plan.status` records of a plan's phases, projected from the work-item record: every status fact
//! `fgos backlog set plan:<dir>#phase-<id> --status ...` wrote is one record, at the instant the fact carries
//! (`Envelope.at`), not the instant a checkpoint rendered it. Nothing is stored: every query reads the stream again
//! through the backlog door's own log port and converging fold, so an event that lost a race is no fact here either.
//!
//! A record's subject is the plan, `plan:plans/<dir>`, the id the plan history and a run attempt's plan ref carry;
//! its refs are that plan and the phase id. `fgos.plan.change` is `phase-status`, so every reader of the plan's own
//! status (which filters on `status` or `priority`) never sees one. The id is `(address, status, at)`.
//!
//! The source shares its kind with the plan history, so a store it cannot open answers no record rather than a
//! failure; a stream it opened but cannot read is still a failure, as for every other source.

use super::PLAN_STATUS_KIND;
use crate::wiring::backlog_door::refusal_text;
use crate::wiring::backlog_host::StoreItemLog;
use fgos_host_runtime::civil_time::{format_unix_millis_rfc3339, parse_rfc3339_millis};
use fgos_observe::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use fgos_observe::{RecordSource, SourceError, Window};
use fgos_work_item::model::artifact::{kind_of, ArtifactKind};
use fgos_work_item::model::view::View;
use fgos_work_item::{Event, ItemLog};
use std::collections::BTreeMap;
use std::path::Path;

const SOURCE_ID: &str = "phase-status";
/// The reader name the store is opened under: this source never appends.
const READER: &str = "observe-phase-status";
pub const PHASE_STATUS_CHANGE: &str = "phase-status";

/// Reads the phase status facts of the work-item record of the clone the project root is in.
#[derive(Debug, Clone, Default)]
pub struct PhaseStatusSource;

impl PhaseStatusSource {
    pub fn new() -> Self {
        Self
    }
}

impl RecordSource for PhaseStatusSource {
    fn source_id(&self) -> &'static str {
        SOURCE_ID
    }

    fn kinds(&self) -> &[&str] {
        &[PLAN_STATUS_KIND]
    }

    fn records(&self, root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        let failed = |message: String| SourceError::ReadFailed {
            source_id: SOURCE_ID,
            message,
        };
        // Outside a repository, or in a clone whose event store cannot be opened (no machine identity yet), there is
        // no phase fact to read. That is not a read failure: it would fail `fgos.plan.status` as a whole and take the
        // plan history's own records, which every plan status reader needs, down with it.
        let Ok(Some(log)) = StoreItemLog::open_if_present(root, READER) else {
            return Ok(Vec::new());
        };
        let events = log.read_since(0).map_err(|r| failed(refusal_text(&r)))?;
        let since = w.since.as_deref().and_then(parse_rfc3339_millis);
        let until = w.until.as_deref().and_then(parse_rfc3339_millis);
        Ok(phase_status_records(events)
            .into_iter()
            .filter(|(ms, _)| since.is_none_or(|s| *ms >= s) && until.is_none_or(|u| *ms < u))
            .map(|(_, record)| record)
            .collect())
    }
}

/// One record per accepted status event on a phase address, with its instant in milliseconds. Events the converging
/// fold drops, events on any other address and events whose instant does not parse give none.
pub fn phase_status_records(events: Vec<(u64, Event)>) -> Vec<(i64, Record)> {
    let mut view = View::default();
    let mut out = Vec::new();
    for (sequence, event) in events {
        if !view.apply_converging(sequence, &event) {
            continue;
        }
        let Event::ArtifactStatusSet(set) = event else {
            continue;
        };
        if kind_of(&set.artifact) != Some(ArtifactKind::Phase) {
            continue;
        }
        let Some((dir, phase)) = set
            .artifact
            .strip_prefix("plan:")
            .and_then(|rest| rest.split_once("#phase-"))
        else {
            continue;
        };
        let Some(ms) = parse_rfc3339_millis(&set.envelope.at) else {
            continue;
        };
        let Some(ts) = format_unix_millis_rfc3339(ms, 0) else {
            continue;
        };
        out.push((ms, record(&set.artifact, dir, phase, &set.status, ts, ms)));
    }
    out
}

fn record(address: &str, dir: &str, phase: &str, status: &str, ts: String, ms: i64) -> Record {
    let plan = SubjectRef {
        kind: "plan".to_owned(),
        id: format!("plans/{dir}"),
    };
    Record {
        v: RECORD_VERSION,
        id: format!("phase-status:{address}:{status}:{ms}"),
        kind: PLAN_STATUS_KIND.to_owned(),
        ts,
        end_ts: None,
        subject: plan.clone(),
        refs: vec![
            plan,
            SubjectRef {
                kind: "phase".to_owned(),
                id: phase.to_owned(),
            },
        ],
        attrs: BTreeMap::from([
            (
                "fgos.plan.change".to_owned(),
                AttrValue::Str(PHASE_STATUS_CHANGE.to_owned()),
            ),
            ("fgos.plan.to".to_owned(), AttrValue::Str(status.to_owned())),
        ]),
        measures: BTreeMap::new(),
        basis: Basis::Derived,
        origin: Origin {
            source: SOURCE_ID.to_owned(),
            component: Some("host".to_owned()),
            ..Origin::default()
        },
        detail: None,
        redaction: None,
    }
}
