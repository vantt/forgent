//! Keeps one run in the result store, once, after its last child: each unit with its list, its fingerprint and whether
//! the list is complete. A list is complete only for a green, unfiltered run of the whole unit over inputs that did
//! not change while it ran. Whatever fails here is one printed line and changes no answer of the run.

use super::adapter::{self, Adapter, Inputs, RunOutcome, UnitRecord};
use super::fingerprint::{self, Stand, WorkTree};
use super::outcome::{Status, TestResult};
use super::store::{self, RunRow, UnitRow, UnitStatus};
use crate::settings::{machine_settings, MachineSettings, TestSettings};
use fgos_host_runtime::verify_contract::TestIdentity;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::SystemTime;

/// One run to keep.
pub(crate) struct Ran<'a> {
    pub root: &'a Path,
    pub main: &'a Path,
    pub settings: &'a TestSettings,
    pub adapters: &'a [Box<dyn Adapter>],
    pub outcomes: &'a [(String, RunOutcome)],
    /// The units each adapter was asked to run, where they are listed before the run.
    pub asked: &'a [(String, Vec<String>)],
    /// The listed tests no result answers.
    pub missing: &'a [TestIdentity],
    /// A signal ended the run: its reds are no word about any test.
    pub interrupted: bool,
    /// The caller narrowed the run by name or by runner arguments.
    pub filtered: bool,
    /// Where the checkout stood before the first child, and when that was.
    pub before: Option<Stand>,
    pub since: SystemTime,
}

/// The checkout at the end of the run.
struct Checked {
    tree: WorkTree,
    since: SystemTime,
    state: String,
    /// The paths that changed during the run; `None`: any may have.
    changed: Option<BTreeSet<String>>,
}

impl Checked {
    fn held(&self, inputs: &[String]) -> bool {
        self.changed.as_ref().is_some_and(|changed| {
            !inputs.iter().any(|entry| {
                changed.iter().any(|path| fingerprint::covers(entry, path))
                    || self.tree.written_since(entry, self.since)
            })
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

/// The fingerprints these lists have now.
fn red_as_of(
    checked: &Checked,
    context: &str,
    lists: Vec<Vec<String>>,
) -> impl Iterator<Item = String> {
    let digests: Vec<String> = lists
        .iter()
        .filter_map(|list| checked.tree.digest(list))
        .collect();
    let context = context.to_owned();
    digests
        .into_iter()
        .map(move |digest| fingerprint::fingerprint(&context, &digest))
}

pub(crate) fn keep(ran: &Ran<'_>) {
    // What earlier runs kept.
    let mut compiled = store::or_said(ran.main, store::compiled(ran.main));
    let after = Stand::read(ran.root);
    // Clean: exactly its commit, from the start to the end.
    let clean = ran
        .before
        .as_ref()
        .is_some_and(|before| before.dirty.is_empty() && after.as_ref() == Some(before));
    let build_output: Vec<&str> = ran
        .adapters
        .iter()
        .flat_map(|a| a.build_output().iter().copied())
        .collect();
    let checked = ran.before.as_ref().zip(after).and_then(|(before, after)| {
        Some(Checked {
            tree: WorkTree::read(ran.root, &after, &build_output)?,
            since: ran.since,
            state: after.digest(),
            changed: before.changed(&after),
        })
    });
    let mut row = RunRow {
        commit: ran.before.as_ref().map(|s| s.commit.clone()),
        clean,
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
        // A file the command names that changed under the run is not what the tests ran with.
        let rewritten =
            checked
                .as_ref()
                .zip(outcome.identity.as_ref())
                .is_some_and(|(checked, identity)| {
                    !checked.held(&fingerprint::command_files(&checked.tree, identity))
                });
        let context = checked
            .as_ref()
            .zip(outcome.identity.as_ref())
            .filter(|_| !rewritten)
            .and_then(|(checked, identity)| fingerprint::context(&checked.tree, identity));
        // A red of the run as a whole: a failure nothing names, so it may be any unit's.
        let whole_red = outcome.unnamed.iter().any(|u| u.unit.is_none())
            || outcome.status != 0
                && outcome.unnamed.is_empty()
                && !outcome.results.iter().any(|r| r.status == Status::Failed)
                && !ran.missing.iter().any(|t| t.adapter == *name);
        // A red nothing names spoils every proof it may be of; not one of a build that started no test.
        let spoils_all = whole_red && !ran.interrupted && !outcome.built_nothing;
        let mut results: BTreeMap<&str, Vec<&TestResult>> = BTreeMap::new();
        for result in &outcome.results {
            results.entry(&result.test.suite).or_default().push(result);
        }
        let tests = records.iter().filter(|r| !r.compile);
        let units: BTreeSet<&str> = results
            .keys()
            .copied()
            .chain(tests.clone().map(|r| r.unit.as_str()))
            .chain(outcome.unnamed.iter().filter_map(|u| u.unit.as_deref()))
            // A red nothing names leaves no result to know the asked units by.
            .chain(
                ran.asked
                    .iter()
                    .filter(|(adapter, _)| spoils_all && adapter == name)
                    .flat_map(|(_, units)| units.iter().map(String::as_str)),
            )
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
                && !rewritten
                && !ran.filtered
                && !whole_red
                && kept.status == Some(UnitStatus::Passed);
            // A red unit also spoils every list kept of it, as they stand now.
            let red_unit = matches!(
                kept.status,
                Some(UnitStatus::Failed | UnitStatus::Flaky | UnitStatus::Missing)
            );
            if red_unit || spoils_all {
                row.reds.extend(kept.fingerprint.clone());
                if let (Some(checked), Some(context)) = (&checked, &context) {
                    let mut lists =
                        store::or_said(ran.main, store::proven_inputs(ran.main, name, unit));
                    // A red that left no result may still have inputs the adapter knows without one.
                    let adapter = adapter::named(ran.adapters, name);
                    if let Some(Inputs::Known(list)) =
                        adapter.map(|a| a.inputs(ran.root, unit, ran.settings))
                    {
                        lists.extend(spelled_out(ran, &list, &compiled));
                    }
                    row.reds.extend(red_as_of(checked, context, lists));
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
        if let (true, Some(checked), Some(context)) = (spoils_all, &checked, &context) {
            let lists = store::or_said(ran.main, store::proven(ran.main, name));
            row.reds.extend(red_as_of(checked, context, lists));
        }
        row.tests.extend(outcome.results.iter().cloned());
        row.untraced.extend(outcome.run_untraced.iter().cloned());
    }
    let days = machine_settings(ran.main)
        .unwrap_or_else(|_| MachineSettings::default())
        .result_days;
    let now = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Err(why) = store::record(ran.main, &row, days, now) {
        store::say(&format!(
            "test results not kept: {}: {why}",
            store::path(ran.main).display()
        ));
    }
}
