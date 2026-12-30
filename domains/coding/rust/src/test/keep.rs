//! Keeps one run in the result store, once, after its last child: each unit with its list, its fingerprint and whether
//! the list is complete. A list is complete only for a green, unfiltered run of the whole unit over inputs that did
//! not change while it ran. Whatever fails here is one printed line and changes no answer of the run.

use super::adapter::{self, Adapter, RunOutcome, UnitRecord};
use super::fingerprint::{self, Stand, WorkTree};
use super::outcome::{Status, TestResult};
use super::store::{self, RunRow, UnitRow, UnitStatus};
use crate::settings::{machine_settings, MachineSettings, TestSettings};
use fgos_host_runtime::verify_contract::TestIdentity;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One run to keep.
pub(crate) struct Ran<'a> {
    pub root: &'a Path,
    pub main: &'a Path,
    pub settings: &'a TestSettings,
    pub adapters: &'a [Box<dyn Adapter>],
    pub outcomes: &'a [(String, RunOutcome)],
    /// The listed tests no result answers.
    pub missing: &'a [TestIdentity],
    /// The caller narrowed the run by name or by runner arguments.
    pub filtered: bool,
    /// Where the checkout stood before the first child.
    pub before: Option<Stand>,
}

/// The checkout at the end of the run.
struct Checked {
    tree: WorkTree,
    state: String,
    /// The paths that changed during the run; `None`: any may have.
    changed: Option<BTreeSet<String>>,
}

impl Checked {
    fn held(&self, inputs: &[String]) -> bool {
        self.changed.as_ref().is_some_and(|changed| {
            !inputs
                .iter()
                .any(|entry| changed.iter().any(|path| fingerprint::covers(entry, path)))
        })
    }
}

/// The list with each group spelled out; `None` when a group cannot be named.
fn spelled_out(
    ran: &Ran<'_>,
    list: &[String],
    compiled: &BTreeMap<String, Vec<String>>,
) -> Option<Vec<String>> {
    let mut out = BTreeSet::new();
    for entry in list {
        let group = entry
            .split_once(':')
            .and_then(|(name, group)| Some((adapter::named(ran.adapters, name)?, group)));
        match group {
            Some((adapter, group)) => out.extend(adapter.expand(ran.root, group, compiled)?),
            None => {
                out.insert(entry.clone());
            }
        }
    }
    Some(out.into_iter().collect())
}

fn unit_status(results: &[&TestResult], missing: bool, red: bool) -> Option<UnitStatus> {
    let any = |status| results.iter().any(|r| r.status == status);
    if red || any(Status::Failed) {
        Some(UnitStatus::Failed)
    } else if missing {
        Some(UnitStatus::Missing)
    } else if any(Status::Flaky) {
        Some(UnitStatus::Flaky)
    } else if !any(Status::Passed) {
        // No test passed, none at all included: nothing to read as green.
        Some(UnitStatus::Skipped)
    } else {
        Some(UnitStatus::Passed)
    }
}

pub(crate) fn keep(ran: &Ran<'_>) {
    // What earlier runs kept; a store that cannot be read is told of when it cannot be written either.
    let mut compiled = store::compiled(ran.main).unwrap_or_default();
    let after = Stand::read(ran.root);
    let build_output: Vec<&str> = ran
        .adapters
        .iter()
        .flat_map(|a| a.build_output().iter().copied())
        .collect();
    let checked = ran.before.as_ref().zip(after).and_then(|(before, after)| {
        Some(Checked {
            tree: WorkTree::read(ran.root, &after, &build_output)?,
            state: after.digest(),
            changed: before.changed(&after),
        })
    });
    let mut row = RunRow {
        commit: ran.before.as_ref().map(|s| s.commit.clone()),
        clean: ran.before.as_ref().is_some_and(|s| s.dirty.is_empty()),
        ..RunRow::default()
    };
    let records: Vec<(&str, &RunOutcome, Vec<UnitRecord>)> = ran
        .outcomes
        .iter()
        .filter_map(|(name, outcome)| {
            let adapter = adapter::named(ran.adapters, name)?;
            let records = adapter.records(ran.root, ran.settings, &outcome.results);
            Some((name.as_str(), outcome, records))
        })
        .collect();
    // This run's build knows better than any kept one what it compiled.
    for record in records.iter().flat_map(|(_, _, records)| records) {
        if record.compile && record.complete {
            compiled.insert(record.unit.clone(), record.entries.clone());
        }
    }
    for (name, outcome, records) in &records {
        let context = checked
            .as_ref()
            .zip(outcome.identity.as_ref())
            .and_then(|(checked, identity)| fingerprint::context(&checked.tree, identity));
        // A red of the run as a whole: a failure nothing names, so it may be any unit's.
        let whole_red = outcome.unnamed.iter().any(|u| u.unit.is_none())
            || outcome.status != 0
                && outcome.unnamed.is_empty()
                && !outcome.results.iter().any(|r| r.status == Status::Failed)
                && !ran.missing.iter().any(|t| t.adapter == *name);
        let mut results: BTreeMap<&str, Vec<&TestResult>> = BTreeMap::new();
        for result in &outcome.results {
            results.entry(&result.test.suite).or_default().push(result);
        }
        let tests = records.iter().filter(|r| !r.compile);
        let units: BTreeSet<&str> = results
            .keys()
            .copied()
            .chain(tests.clone().map(|r| r.unit.as_str()))
            .chain(
                ran.missing
                    .iter()
                    .filter(|t| t.adapter == *name)
                    .map(|t| t.suite.as_str()),
            )
            .collect();
        let inputs_of = |list: &[String]| {
            let checked = checked.as_ref()?;
            let inputs = spelled_out(ran, list, &compiled)?;
            let digest = checked
                .held(&inputs)
                .then(|| checked.tree.digest(&inputs))??;
            Some((inputs, digest))
        };
        let row_of = |unit: &str, record: Option<&UnitRecord>| {
            let taken = record.and_then(|r| inputs_of(&r.entries));
            let (inputs, digest) = taken.map_or((None, None), |(i, d)| (Some(i), Some(d)));
            UnitRow {
                adapter: (*name).to_owned(),
                unit: unit.to_owned(),
                list: record.map(|r| r.entries.clone()),
                fingerprint: context
                    .as_ref()
                    .zip(digest.as_ref())
                    .map(|(context, digest)| fingerprint::fingerprint(context, digest)),
                inputs,
                inputs_digest: digest,
                context: context.clone(),
                state: checked.as_ref().map(|c| c.state.clone()),
                ..UnitRow::default()
            }
        };
        for unit in units {
            let record = tests.clone().find(|r| r.unit == unit);
            let answered = results.get(unit).map_or(&[][..], Vec::as_slice);
            let missing = ran
                .missing
                .iter()
                .any(|t| t.adapter == *name && t.suite == unit);
            let red = outcome
                .unnamed
                .iter()
                .any(|u| u.unit.as_deref() == Some(unit));
            let mut kept = row_of(unit, record);
            kept.status = unit_status(answered, missing, red);
            let millis: Vec<u64> = answered.iter().filter_map(|r| r.millis).collect();
            kept.millis = (!millis.is_empty()).then(|| millis.iter().sum());
            // Inputs that changed under the run, or that have no digest, leave the list incomplete.
            kept.complete = record.is_some_and(|r| r.complete)
                && kept.inputs_digest.is_some()
                && !ran.filtered
                && !whole_red
                && kept.status == Some(UnitStatus::Passed);
            // A red unit also spoils every list kept of it, as they stand now.
            if matches!(kept.status, Some(UnitStatus::Failed | UnitStatus::Flaky)) {
                if let (Some(checked), Some(context)) = (&checked, &context) {
                    let lists = store::proven_inputs(ran.main, name, unit).unwrap_or_default();
                    row.reds.extend(
                        lists
                            .into_iter()
                            .filter_map(|list| checked.tree.digest(&list))
                            .map(|digest| fingerprint::fingerprint(context, &digest)),
                    );
                }
            }
            row.units.push(kept);
        }
        for record in records.iter().filter(|r| r.compile) {
            let mut kept = row_of(&record.unit, Some(record));
            kept.compile = true;
            kept.complete = record.complete && kept.inputs_digest.is_some();
            row.units.push(kept);
        }
        row.tests.extend(outcome.results.iter().cloned());
        row.untraced.extend(outcome.run_untraced.iter().cloned());
    }
    let days = machine_settings(ran.main)
        .unwrap_or_else(|_| MachineSettings::default())
        .result_days;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Err(why) = store::record(ran.main, &row, days, now) {
        eprintln!(
            "coding test: test results not kept: {}: {why}",
            store::path(ran.main).display()
        );
    }
}
