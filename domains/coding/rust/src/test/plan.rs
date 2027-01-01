//! `fgos coding test plan`: what a change selects and why. A base that does not resolve, or no change at all (the
//! trunk tip itself, which a release check and the nightly full run ask for), runs everything: an unexplained change
//! is never a smaller run. A run that compares a branch's failing tests in a tree without the change selects by the
//! tests that were red and, where those are not known, by the paths that change names.

use super::adapter::{self, Adapter, Choice, ReachRequest, Reached, Unit};
use super::changes::{collect_changed, Change};
use super::depmap::{self, DepMap};
use super::fingerprint::{self, Stand, WorkTree};
pub(crate) use super::select::holds_suite;
use super::select::{self, Changed, Facts, Why};
use super::store;
use crate::settings::TestSettings;
use fgos_host_runtime::verify_contract::TestIdentity;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How much of the project a plan chooses from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Scope {
    /// The changed tests and the tests of the package a changed file is in; `Affected` where no package is known.
    Own,
    #[default]
    Affected,
    All,
}

/// What a plan reads.
pub struct PlanInput<'a> {
    /// The checkout the change is in.
    pub root: &'a Path,
    /// The main checkout, whose store holds the lists.
    pub main: &'a Path,
    pub base: &'a str,
    pub scope: Scope,
    pub defer_over: f64,
    pub weights: &'a BTreeMap<String, f64>,
    /// The project's adapters.
    pub adapters: &'a [Box<dyn Adapter>],
    pub settings: &'a TestSettings,
    /// The units each adapter listed.
    pub listed: &'a BTreeMap<String, Vec<Unit>>,
    /// The paths of the change whose failing tests this run compares, when the caller names them: they select the
    /// tests where the checkout itself does not differ from the base.
    pub named_paths: Option<Vec<String>>,
    /// The names of the tests a comparison narrows to.
    pub only_names: &'a [String],
    /// The same tests by full identity, where the caller knows them: they say which adapter and unit holds each.
    pub only_ids: &'a [TestIdentity],
}

/// What one adapter runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdapterPlan {
    pub name: String,
    /// How many units of choice it has; 0 where they cannot be named.
    pub choices: usize,
    /// The units to run; `None`: all of them.
    pub units: Option<Vec<String>>,
    /// How what the change reaches was decided, or why everything runs.
    pub why: String,
    /// Why each chosen unit, deferred ones included, has to run.
    pub reasons: BTreeMap<String, String>,
    /// The units left out.
    pub left: Vec<String>,
    /// The chosen heavy units left to the full run.
    pub deferred: Vec<String>,
    /// How many were chosen because no list kept of them holds.
    pub want_of_list: usize,
}

/// A plan: everything with its reason, or the selection of each adapter.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanOutcome {
    /// The seconds from which a test reached only through a dependency was deferred.
    pub defer_over: f64,
    pub full: bool,
    pub why: Option<String>,
    pub all_tests: Vec<String>,
    pub paths: Vec<String>,
    pub adapters: Vec<AdapterPlan>,
    /// The changed paths no list, package or unit names.
    pub unlisted: Vec<String>,
    /// The units `all_tests` came from, by the adapter that listed them.
    pub listed: BTreeMap<String, Vec<Unit>>,
}

impl PlanOutcome {
    fn full(why: String, listed: &BTreeMap<String, Vec<Unit>>) -> Self {
        PlanOutcome {
            full: true,
            why: Some(why),
            all_tests: all_tests(listed),
            listed: listed.clone(),
            ..PlanOutcome::default()
        }
    }

    pub fn adapter(&self, name: &str) -> Option<&AdapterPlan> {
        self.adapters.iter().find(|a| a.name == name)
    }

    pub fn to_json(&self) -> Value {
        if self.full {
            return json!({"full": true, "why": self.why, "allTests": self.all_tests});
        }
        let adapters: serde_json::Map<String, Value> = self
            .adapters
            .iter()
            .map(|a| {
                let value = json!({
                    "choices": a.choices,
                    "units": a.units,
                    "why": a.why,
                    "reasons": a.reasons,
                    "left": a.left,
                    "deferred": a.deferred,
                });
                (a.name.clone(), value)
            })
            .collect();
        json!({
            "full": false,
            "paths": self.paths,
            "adapters": adapters,
            "unlisted": self.unlisted,
        })
    }
}

fn all_tests(listed: &BTreeMap<String, Vec<Unit>>) -> Vec<String> {
    listed.values().flatten().map(|u| u.name.clone()).collect()
}

/// Whether `path` can select anything in this tree. A file below a directory the checkout does not have (its first two
/// segments) belongs to something only the other side of the comparison has, such as a new package.
fn in_this_tree(root: &Path, path: &str) -> bool {
    let mut parts = path.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(first), Some(second), Some(_)) => root.join(first).join(second).is_dir(),
        _ => true,
    }
}

/// The units of choice of one adapter; `None` when they cannot be named.
fn choices_of(input: &PlanInput<'_>, adapter: &dyn Adapter) -> Option<Vec<Choice>> {
    let listed = input.listed.get(adapter.name()).map(Vec::as_slice);
    adapter.choices(input.root, listed)
}

/// What one run of the selection over `changed` reads besides the units themselves.
struct Read {
    reached: Reached,
    tree: Option<WorkTree>,
    compiled: BTreeMap<String, Vec<String>>,
}

fn read(input: &PlanInput<'_>, merge_base: &str, changed: &[Changed]) -> Read {
    let compiled = store::or_said(input.main, store::compiled(input.main));
    let paths: Vec<String> = changed.iter().map(|c| c.path.clone()).collect();
    let reached = adapter::reach(
        input.adapters,
        &ReachRequest {
            root: input.root,
            paths: &paths,
            base: Some(merge_base),
            compiled: &compiled,
        },
    );
    let build_output: Vec<&str> = input
        .adapters
        .iter()
        .flat_map(|a| a.build_output().iter().copied())
        .collect();
    let tree =
        Stand::read(input.root).and_then(|stand| WorkTree::read(input.root, &stand, &build_output));
    Read {
        reached,
        tree,
        compiled,
    }
}

/// The lists kept of the units of `adapter`, by unit.
fn lists_of(main: &Path, adapter: &str) -> BTreeMap<String, Vec<store::KeptList>> {
    let mut out: BTreeMap<String, Vec<store::KeptList>> = BTreeMap::new();
    for list in store::or_said(main, store::lists(main, adapter)) {
        out.entry(list.unit.clone()).or_default().push(list);
    }
    out
}

/// The dependency map of the adapter `name`, where it has one.
fn map_of(input: &PlanInput<'_>, name: &str) -> Option<DepMap> {
    adapter::named(input.adapters, name).filter(|a| a.has_map())?;
    depmap::read(&input.main.join(depmap::DEP_MAP_PATH)).ok()
}

/// Why the dependency map cannot be read, where an adapter with units to choose needs one. No selection is made
/// without it: a list of a unit, however old, would otherwise leave that unit out.
fn map_unread(input: &PlanInput<'_>) -> Option<String> {
    let needed = input.adapters.iter().any(|a| {
        a.has_map() && choices_of(input, a.as_ref()).is_none_or(|choices| !choices.is_empty())
    });
    if !needed {
        return None;
    }
    depmap::read(&input.main.join(depmap::DEP_MAP_PATH)).err()
}

/// Why each unit of `choices` has to run.
fn affected(
    input: &PlanInput<'_>,
    adapter: &str,
    choices: &[Choice],
    changed: &[Changed],
    read: &Read,
) -> BTreeMap<String, Why> {
    let lists = lists_of(input.main, adapter);
    let red = store::or_said(input.main, store::reds(input.main, adapter));
    let surroundings = adapter::named(input.adapters, adapter)
        .and_then(|a| a.surroundings(input.root, input.settings))
        .zip(read.tree.as_ref())
        .and_then(|(identity, tree)| fingerprint::surroundings(tree, &identity));
    let map = map_of(input, adapter);
    let since: BTreeSet<Option<String>> = lists
        .values()
        .flatten()
        .map(|l| l.commit.clone())
        .chain(map.as_ref().map(|m| m.sha.clone()))
        .collect();
    let joined = adapter::named(input.adapters, adapter).map_or_else(BTreeMap::new, |a| {
        let paths: Vec<String> = changed.iter().map(|c| c.path.clone()).collect();
        let request = ReachRequest {
            root: input.root,
            paths: &paths,
            base: None,
            compiled: &read.compiled,
        };
        a.joined_since(&request, &since)
    });
    let facts = Facts {
        changed,
        reached: &read.reached,
        joined: &joined,
        tree: read.tree.as_ref(),
        lists: &lists,
        red: &red,
        surroundings: surroundings.as_deref(),
        covers_without_list: adapter::named(input.adapters, adapter)
            .is_some_and(|a| a.covers_without_list()),
        lists_on_request: adapter::named(input.adapters, adapter)
            .is_some_and(|a| a.lists_on_request()),
        map: map.as_ref(),
    };
    choices
        .iter()
        .filter_map(|choice| {
            select::why_chosen(adapter, choice, &facts).map(|why| (choice.name.clone(), why))
        })
        .collect()
}

/// Why each unit of the `own` scope has to run: itself changed, its package holds a changed file, or what
/// [`affected`] answers for the files no package is known of.
fn own(
    input: &PlanInput<'_>,
    adapter: &dyn Adapter,
    choices: &[Choice],
    changed: &[Changed],
    unowned: &[Changed],
    read_unowned: Option<&Read>,
) -> BTreeMap<String, Why> {
    let mut out = read_unowned.map_or_else(BTreeMap::new, |read| {
        affected(input, adapter.name(), choices, unowned, read)
    });
    let chosen = |text: String| Why {
        text,
        deferrable: false,
        want_of_list: false,
    };
    for change in changed {
        let packaged = adapter.package_units(input.root, &change.path);
        for choice in choices {
            if choice.name == change.path {
                out.insert(
                    choice.name.clone(),
                    chosen("the test file itself changed".into()),
                );
            } else if packaged.as_ref().is_some_and(|p| p.contains(&choice.name)) {
                let why = format!("{} is in its package", change.path);
                out.insert(choice.name.clone(), chosen(why));
            }
        }
    }
    out
}

/// The changed paths that are no unit and in no package.
fn unowned(input: &PlanInput<'_>, changed: &[Changed]) -> Vec<Changed> {
    let units: BTreeSet<String> = all_tests(input.listed).into_iter().collect();
    changed
        .iter()
        .filter(|c| !units.contains(&c.path))
        .filter(|c| {
            input
                .adapters
                .iter()
                .all(|a| a.package_units(input.root, &c.path).is_none())
        })
        .cloned()
        .collect()
}

/// The changed paths nothing names: no unit, package, importer, compiled file or kept list.
fn unlisted(input: &PlanInput<'_>, changed: &[Changed], read: &Read) -> Vec<String> {
    let lists: Vec<store::KeptList> = input
        .adapters
        .iter()
        .flat_map(|a| store::or_said(input.main, store::lists(input.main, a.name())))
        .collect();
    let named = |change: &Changed| {
        let touched =
            |entry: &String| fingerprint::Difference::of(&change.path, change.named).touches(entry);
        read.compiled.values().flatten().any(touched)
            || lists.iter().any(|l| {
                l.entries
                    .iter()
                    .chain(l.inputs.iter().flatten())
                    .any(touched)
            })
    };
    let mapped: Vec<String> = input
        .adapters
        .iter()
        .filter_map(|a| map_of(input, a.name()))
        .flat_map(|map| map.tests.into_values().flatten())
        .collect();
    unowned(input, changed)
        .iter()
        .filter(|c| {
            !mapped
                .iter()
                .any(|dep| depmap::hit(dep, [&c.path].into_iter()).is_some())
        })
        .filter(|c| !read.reached.files.contains(&c.path) && !named(c))
        .map(|c| c.path.clone())
        .collect()
}

/// A test name without the reporter's `\#` and `\\` escapes.
fn unescaped(printed: &str) -> String {
    let mut out = String::new();
    let mut chars = printed.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next @ ('#' | '\\')) if c == '\\' => {
                out.push(next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// Whether the two names may be of one test: either may be the leaf of the other.
fn same_test(one: &str, other: &str) -> bool {
    let (one, other) = (unescaped(one), unescaped(other));
    let leaf_of = |leaf: &str, whole: &str| {
        whole
            .strip_suffix(leaf)
            .is_some_and(|above| above.ends_with("::") || above.ends_with(" > "))
    };
    one == other || leaf_of(&one, &other) || leaf_of(&other, &one)
}

/// The units that hold the tests a comparison names, by adapter; `None` when a name's owner is not known.
fn owners(input: &PlanInput<'_>) -> Option<BTreeMap<String, BTreeSet<String>>> {
    if !input.only_ids.is_empty() {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for test in input.only_ids {
            // A test of an adapter this tree does not have cannot be placed.
            adapter::named(input.adapters, &test.adapter)?;
            out.entry(test.adapter.clone())
                .or_default()
                .insert(test.suite.clone());
        }
        return Some(out);
    }
    if input.only_names.is_empty() {
        return None;
    }
    let known = store::or_said(input.main, store::red_owners(input.main));
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in input.only_names {
        let mut found = false;
        for (_, suites) in known.iter().filter(|(kept, _)| same_test(kept, name)) {
            for (adapter, suite) in suites {
                found = true;
                out.entry(adapter.clone())
                    .or_default()
                    .insert(suite.clone());
            }
        }
        if !found {
            return None;
        }
    }
    Some(out)
}

/// One adapter's part of the plan from why each of its chosen units runs.
fn adapter_plan(
    input: &PlanInput<'_>,
    name: &str,
    why: String,
    choices: Option<&[Choice]>,
    chosen: BTreeMap<String, Why>,
) -> AdapterPlan {
    let Some(choices) = choices else {
        return AdapterPlan {
            name: name.to_owned(),
            why: "what the change reaches is unknown".to_owned(),
            ..AdapterPlan::default()
        };
    };
    let (units, left): (Vec<String>, Vec<String>) = choices
        .iter()
        .map(|c| c.name.clone())
        .partition(|unit| chosen.contains_key(unit));
    let (run, deferred) = select::defer_heavy(
        &units,
        &|unit| chosen[unit].deferrable,
        input.weights,
        input.defer_over,
    );
    AdapterPlan {
        name: name.to_owned(),
        choices: choices.len(),
        units: Some(run),
        why,
        want_of_list: chosen.values().filter(|w| w.want_of_list).count(),
        reasons: chosen.into_iter().map(|(unit, w)| (unit, w.text)).collect(),
        left,
        deferred,
    }
}

/// The plan of the change in `input.root` against `input.base`.
pub fn plan(input: &PlanInput<'_>) -> PlanOutcome {
    if input.scope == Scope::All {
        return PlanOutcome::full("--scope all".to_owned(), input.listed);
    }
    let (merge_base, mut changes) = match collect_changed(input.root, input.base) {
        Ok(collected) => (collected.merge_base, collected.changes),
        Err(why) => return PlanOutcome::full(why, input.listed),
    };
    let named = input.named_paths.as_deref().unwrap_or_default();
    // A comparison runs only the adapters that own a red test, and there only the units that hold one.
    if let Some(owners) = owners(input) {
        let mut out = PlanOutcome {
            defer_over: input.defer_over,
            all_tests: all_tests(input.listed),
            paths: match changes.is_empty() {
                true => named.to_vec(),
                false => changes.iter().map(|c| c.path.clone()).collect(),
            },
            listed: input.listed.clone(),
            ..PlanOutcome::default()
        };
        for adapter in input.adapters {
            let choices = choices_of(input, adapter.as_ref());
            let suites = owners.get(adapter.name());
            let chosen = choices
                .iter()
                .flatten()
                .filter(|c| suites.is_some_and(|s| s.iter().any(|s| holds_suite(c, s))))
                .map(|c| {
                    let why = Why {
                        text: "it holds a test that was red on the branch".to_owned(),
                        deferrable: false,
                        want_of_list: false,
                    };
                    (c.name.clone(), why)
                })
                .collect();
            // Units that cannot be named run whole, and only for an adapter that owns a red.
            let choices = match (&choices, suites) {
                (None, None) => Some(Vec::new()),
                _ => choices,
            };
            let why = "the tests that were red".to_owned();
            out.adapters.push(adapter_plan(
                input,
                adapter.name(),
                why,
                choices.as_deref(),
                chosen,
            ));
        }
        return out;
    }
    // The tree being compared holds no change of its own: the paths named select.
    let compares = changes.is_empty() && !named.is_empty();
    if compares {
        let absent: Vec<String> = named
            .iter()
            .filter(|path| !in_this_tree(input.root, path))
            .cloned()
            .collect();
        if let Some(why) = input
            .adapters
            .iter()
            .find_map(|a| a.unplaced(input.root, named, &absent))
        {
            return PlanOutcome::full(format!("{why}, so the whole suite"), input.listed);
        }
        changes = named
            .iter()
            .filter(|path| in_this_tree(input.root, path))
            .map(|path| Change::new(path, "M", "named"))
            .collect();
    } else if changes.is_empty() {
        return PlanOutcome::full(
            format!(
                "no change against {}: the trunk tip itself, so the whole suite",
                input.base
            ),
            input.listed,
        );
    }
    if let Some(why) = map_unread(input) {
        return PlanOutcome::full(why, input.listed);
    }
    let mut seen = BTreeSet::new();
    let changed: Vec<Changed> = changes
        .iter()
        .filter(|c| seen.insert(c.path.clone()))
        .map(|c| Changed {
            path: c.path.clone(),
            named: c.status != "M",
        })
        .collect();
    let mut out = PlanOutcome {
        defer_over: input.defer_over,
        all_tests: all_tests(input.listed),
        paths: changed.iter().map(|c| c.path.clone()).collect(),
        listed: input.listed.clone(),
        ..PlanOutcome::default()
    };
    let all = read(input, &merge_base, &changed);
    let own_rest = (input.scope == Scope::Own).then(|| unowned(input, &changed));
    let read_rest = own_rest
        .as_ref()
        .filter(|rest| !rest.is_empty())
        .map(|rest| read(input, &merge_base, rest));
    for adapter in input.adapters {
        let name = adapter.name();
        let choices = choices_of(input, adapter.as_ref());
        if choices.as_ref().is_some_and(Vec::is_empty) {
            continue;
        }
        let unknown = all.reached.unknown.iter().any(|n| n == name);
        let why = all
            .reached
            .units
            .iter()
            .find(|(n, ..)| n == name)
            .map(|(.., why)| why.clone())
            .unwrap_or_default();
        let choices = choices.filter(|_| !unknown);
        let chosen = match (&choices, &own_rest) {
            (None, _) => BTreeMap::new(),
            (Some(choices), Some(rest)) => own(
                input,
                adapter.as_ref(),
                choices,
                &changed,
                rest,
                read_rest.as_ref(),
            ),
            (Some(choices), None) => affected(input, name, choices, &changed, &all),
        };
        out.adapters
            .push(adapter_plan(input, name, why, choices.as_deref(), chosen));
    }
    out.unlisted = unlisted(input, &changed, &all);
    out
}

/// The plan as text.
pub fn render_text(plan: &PlanOutcome) -> String {
    if plan.full {
        return format!("full run: {}\n", plan.why.as_deref().unwrap_or_default());
    }
    let mut out = format!("changed paths: {}\n", plan.paths.len());
    for adapter in &plan.adapters {
        let name = &adapter.name;
        let why = match adapter.why.as_str() {
            "" => String::new(),
            why => format!(" ({why})"),
        };
        let Some(units) = &adapter.units else {
            out.push_str(&format!("{name}: every unit{why}\n"));
            continue;
        };
        out.push_str(&format!(
            "{name}: {} of {} to run{why}\n",
            units.len(),
            adapter.choices
        ));
        if !adapter.deferred.is_empty() {
            out.push_str(&format!(
                "  deferred (each costs at least {} s of CPU in the suite baseline): {}\n",
                plan.defer_over,
                adapter.deferred.join(", ")
            ));
        }
        for (unit, why) in adapter.reasons.iter().take(40) {
            out.push_str(&format!("  {unit}  <- {why}\n"));
        }
        if adapter.reasons.len() > 40 {
            out.push_str(&format!("  ... and {} more\n", adapter.reasons.len() - 40));
        }
    }
    for path in &plan.unlisted {
        out.push_str(&format!("nothing lists this path: {path}\n"));
    }
    out
}
