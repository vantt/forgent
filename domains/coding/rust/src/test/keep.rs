//! Keeps one run in the result store, once, after its last child: each unit with its list, its fingerprint and whether
//! the list is complete. A list is complete only for a green, unfiltered run of the whole unit over inputs that did
//! not change while it ran. Whatever fails here is one printed line and changes no answer of the run.

use super::adapter::{self, Adapter, Inputs, RunOutcome, UnitRecord};
use super::fingerprint::{self, Difference, Files, Stand, WorkTree, DIGEST_ONLY};
use super::outcome::{Status, TestResult};
use super::store::{self, Proof, RunRow, UnitRow, UnitStatus};
use crate::settings::{machine_settings, MachineSettings, TestSettings};
use fgos_host_runtime::verify_contract::TestIdentity;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::SystemTime;

/// What one adapter was to run.
pub(crate) struct Asked {
    pub adapter: String,
    /// The units chosen; `None` is all of them.
    pub units: Option<Vec<String>>,
    /// The units listed before the run.
    pub listed: Vec<String>,
}

/// One run to keep.
pub(crate) struct Ran<'a> {
    pub root: &'a Path,
    pub main: &'a Path,
    pub settings: &'a TestSettings,
    pub adapters: &'a [Box<dyn Adapter>],
    pub outcomes: &'a [(String, RunOutcome)],
    /// What each adapter was to run.
    pub asked: &'a [Asked],
    /// The listed tests no result answers.
    pub missing: &'a [TestIdentity],
    /// The units, as `(adapter, unit)`, two of whose results had one name.
    pub ambiguous: &'a BTreeSet<(String, String)>,
    /// A signal ended the run: its reds are no word about any test.
    pub interrupted: bool,
    /// The caller narrowed the run by name or by runner arguments.
    pub filtered: bool,
    /// Where the checkout stood before the first child, and its files then.
    pub before: Option<Stand>,
    pub files: Option<Files>,
}

/// The checkout at the end of the run.
struct Checked {
    tree: WorkTree,
    state: String,
    /// The paths that changed during the run; `None`: any may have.
    changed: Option<BTreeSet<String>>,
    /// The same of the files on disk, those git does not answer for included.
    touched: Option<Vec<Difference>>,
}

impl Checked {
    fn held(&self, inputs: &[String]) -> bool {
        self.changed
            .as_ref()
            .zip(self.touched.as_ref())
            .is_some_and(|(changed, touched)| {
                !inputs.iter().any(|entry| {
                    // One that changed under the run is not what the tests ran with, whatever it counts for.
                    let entry = entry.strip_prefix(DIGEST_ONLY).unwrap_or(entry);
                    changed.iter().any(|path| fingerprint::covers(entry, path))
                        || touched.iter().any(|difference| difference.touches(entry))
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

/// Whether the kept unit `unit` is the chosen one or a part of it.
fn within(unit: &str, chosen: &str) -> bool {
    unit.strip_prefix(chosen)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// The fingerprints these proofs have now, each under its own context.
fn red_as_of<'a>(
    checked: &'a Checked,
    proofs: impl Iterator<Item = &'a Proof> + 'a,
) -> impl Iterator<Item = String> + 'a {
    proofs.filter_map(|proof| {
        let digest = checked.tree.digest(&proof.inputs)?;
        Some(fingerprint::fingerprint(&proof.context, &digest))
    })
}

/// What one kept unit's run answers to whether it could have been left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub adapter: String,
    pub unit: String,
    pub why: &'static str,
    /// An earlier green run had these very inputs and they were never red or flaky.
    pub skippable: bool,
    /// An earlier run had these very inputs.
    pub rerun: bool,
    /// The same inputs once answered otherwise.
    pub contradiction: bool,
    pub millis: u64,
}

/// What the store says of the inputs `unit` just ran with, asked before this run is added to it.
fn answer(main: &Path, unit: &UnitRow) -> Answer {
    let (mut seen, mut green, mut red) = (false, false, false);
    if let Some(fingerprint) = &unit.fingerprint {
        (seen, green) = store::or_said(main, store::seen(main, fingerprint));
        red = store::or_said(main, store::was_red(main, fingerprint));
    }
    let skippable = green && !red;
    let why = match (&unit.fingerprint, red, green) {
        (None, ..) => "it could not: its inputs are not all known",
        (Some(_), true, _) => "it could not: these inputs were red or flaky before",
        (Some(_), false, true) => "it could have been skipped: a green run had these inputs",
        (Some(_), false, false) => "it could not: no green run had these inputs",
    };
    let red_now = matches!(unit.status, Some(UnitStatus::Failed | UnitStatus::Flaky));
    Answer {
        adapter: unit.adapter.clone(),
        unit: unit.unit.clone(),
        why,
        skippable,
        rerun: seen,
        contradiction: (red_now && green) || (unit.status == Some(UnitStatus::Passed) && red),
        millis: unit.millis.unwrap_or(0),
    }
}

impl Ran<'_> {
    /// Whether nothing is kept of `unit`.
    fn drops(&self, adapter: &str, unit: &str) -> bool {
        self.ambiguous
            .iter()
            .any(|(a, u)| a == adapter && u == unit)
    }
}

pub(crate) fn keep(ran: &Ran<'_>) -> Vec<Answer> {
    let mut answers = Vec::new();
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
            state: after.digest(),
            changed: before.changed(&after),
            touched: ran
                .files
                .as_ref()
                .zip(Files::read(ran.root, &build_output))
                .map(|(before, after)| before.differences(&after)),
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
        // A file they name that changed under the run is not what the tests ran with.
        let around = checked.as_ref().zip(adapter::named(ran.adapters, name));
        let around = around.and_then(|(checked, adapter)| {
            let identity = adapter.surroundings(ran.root, ran.settings)?;
            checked
                .held(&fingerprint::command_files(&checked.tree, &identity))
                .then(|| fingerprint::surroundings(&checked.tree, &identity))?
        });
        row.surroundings
            .extend(around.map(|digest| ((*name).to_owned(), digest)));
        let proofs = store::or_said(ran.main, store::proofs(ran.main, name));
        let tests = records.iter().filter(|r| !r.compile);
        let asked = ran.asked.iter().find(|a| a.adapter == *name);
        let chosen = asked.and_then(|a| a.units.as_deref());
        let units: BTreeSet<&str> = results
            .keys()
            .copied()
            .chain(tests.clone().map(|r| r.unit.as_str()))
            .chain(outcome.unnamed.iter().filter_map(|u| u.unit.as_deref()))
            // A red nothing names leaves no result to know the asked units by.
            .chain(
                asked
                    .filter(|_| spoils_all)
                    .map(|a| a.units.as_deref().unwrap_or(&a.listed))
                    .into_iter()
                    .flatten()
                    .map(String::as_str),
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
            if ran.drops(name, unit) {
                continue;
            }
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
            kept.millis = (!millis.is_empty())
                .then(|| millis.iter().sum())
                .or_else(|| outcome.unit_millis.get(unit).copied());
            // Green with no passed test: none at all, or only tests their source leaves out, is as much a proof.
            let proven = kept.status == Some(UnitStatus::Passed)
                || kept.status == Some(UnitStatus::Skipped)
                    && (answered.is_empty() && outcome.status == 0
                        || adapter::named(ran.adapters, name)
                            .is_some_and(|a| a.skips_are_static()));
            // Inputs that changed under the run, or that have no digest, leave the list incomplete.
            kept.complete = record.is_some_and(|r| r.complete)
                && kept.inputs_digest.is_some()
                && !rewritten
                && !ran.filtered
                && !whole_red
                && proven;
            // A red unit also spoils every list kept of it, as they stand now.
            let red_unit = matches!(
                kept.status,
                Some(UnitStatus::Failed | UnitStatus::Flaky | UnitStatus::Missing)
            );
            if red_unit || spoils_all {
                row.reds.extend(kept.fingerprint.clone());
                if let Some(checked) = &checked {
                    let own = proofs.iter().filter(|p| p.unit == unit);
                    row.reds.extend(red_as_of(checked, own));
                    // A red that left no result may still have inputs the adapter knows without one.
                    let adapter = adapter::named(ran.adapters, name);
                    if let (Some(context), Some(Inputs::Known(list))) = (
                        &context,
                        adapter.map(|a| a.inputs(ran.root, unit, ran.settings)),
                    ) {
                        let digest = spelled_out(ran, &list, &compiled)
                            .and_then(|list| checked.tree.digest(&list));
                        row.reds.extend(
                            digest.map(|digest| fingerprint::fingerprint(context, &digest)),
                        );
                    }
                }
            }
            answers.push(answer(ran.main, &kept));
            row.units.push(kept);
        }
        for record in records.iter().filter(|r| r.compile) {
            let mut kept = row_of(&record.unit, Some(record));
            kept.compile = true;
            kept.complete = record.complete && kept.inputs_digest.is_some();
            row.units.push(kept);
        }
        if let (true, Some(checked)) = (spoils_all, &checked) {
            // Everything this adapter ever proved, for a run of everything; else only what the run was to run.
            let run_to = proofs.iter().filter(|proof| match chosen {
                Some(chosen) => chosen.iter().any(|c| within(&proof.unit, c)),
                None => !ran.filtered,
            });
            row.reds.extend(red_as_of(checked, run_to));
        }
        row.tests.extend(
            outcome
                .results
                .iter()
                .filter(|r| !ran.drops(name, &r.test.suite))
                .cloned(),
        );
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
    answers
}
