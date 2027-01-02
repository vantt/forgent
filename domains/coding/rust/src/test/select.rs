//! The selection rules: whether a unit of choice has to run and why, which heavy ones are deferred to the full run,
//! and what the recorded runs say.
//!
//! Lists are recorded only by a run that asks for it (the nightly full run), so a unit with no usable list (none kept,
//! not whole, or naming the whole checkout), or with one whose inputs moved on since, is chosen by the rule that needs no
//! list: the adapter's reach (for some the crate graph), or the project's dependency map. A kept list only adds to that,
//! and only a list that holds (usable and recorded with the inputs the checkout has now) leaves out what that rule
//! would choose.

use super::adapter::{Choice, Reached};
use super::adapters::run_line::SECONDS_KEYS;
use super::depmap::{self, DepMap};
use super::fingerprint::{Difference, WorkTree};
use super::store::KeptList;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A test selected only through a dependency whose recorded cost is at least this many CPU seconds is left to the
/// full run on main.
pub const DEFER_OVER_SECONDS: f64 = 20.0;

/// The entry of a list that names the content of every file, so any change is on it.
const EVERYTHING: &str = "**";

/// One changed path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub path: String,
    /// The name appeared or went, so the names of its directory changed.
    pub named: bool,
}

/// Why a unit has to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Why {
    pub text: String,
    /// Chosen through what it depends on alone, so a heavy one may wait for the full run.
    pub deferrable: bool,
    /// Chosen because no list kept of it holds.
    pub want_of_list: bool,
}

impl Why {
    fn new(text: impl Into<String>, deferrable: bool, want_of_list: bool) -> Why {
        Why {
            text: text.into(),
            deferrable,
            want_of_list,
        }
    }
}

/// What the choice of one adapter's units is made from.
pub struct Facts<'a> {
    pub changed: &'a [Changed],
    pub reached: &'a Reached,
    /// What the adapter joins to the change for a list, by the commit the list was recorded at.
    pub joined: &'a BTreeMap<Option<String>, Vec<String>>,
    /// The checkout's files; `None` when they cannot be read.
    pub tree: Option<&'a WorkTree>,
    /// The lists kept of the adapter's units, by unit.
    pub lists: &'a BTreeMap<String, Vec<KeptList>>,
    /// The newest run, of any branch, in which each unit was red.
    pub red: &'a BTreeMap<String, i64>,
    /// What the adapter's runs depend on beside their lists, as it stands now.
    pub surroundings: Option<&'a str>,
    /// The adapter's reach answers for a unit no list was kept of.
    pub covers_without_list: bool,
    /// The adapter's lists are recorded only by a run that asks for them.
    pub lists_on_request: bool,
    /// The dependency map, where the adapter has one and the project has recorded it.
    pub map: Option<&'a DepMap>,
}

impl Facts<'_> {
    /// Whether the change rebuilds what the group `entry` (`<adapter>:<name>`) stands for.
    fn rebuilds(&self, entry: &str) -> bool {
        let Some((adapter, group)) = entry.split_once(':') else {
            return false;
        };
        if self.reached.unknown.iter().any(|name| name == adapter) {
            return true;
        }
        let answer = self.reached.units.iter().find(|(name, ..)| name == adapter);
        match answer {
            None => false,
            Some((_, None, _)) => true,
            Some((_, Some(units), _)) => match group {
                "workspace" => !units.artifacts.is_empty(),
                group => units.artifacts.iter().any(|name| name == group),
            },
        }
    }

    /// Whether `list` does not hold and the change is one whose narrowed reach only a holding list can prove.
    fn rebuilds_unproven(&self, entry: &str, list: &KeptList) -> bool {
        entry.split_once(':').is_some_and(|(adapter, _)| {
            self.reached
                .whole_without_lists
                .iter()
                .any(|name| name == adapter)
        }) && !self.holds(list)
    }

    /// The files that reach the change through a link `list` may not hold.
    fn joined_for(&self, list: &KeptList) -> &[String] {
        self.joined.get(&list.commit).map_or(&[], Vec::as_slice)
    }

    /// The first path `list` names of the changed ones and of those joined to them.
    fn named_in(&self, list: &KeptList) -> Option<String> {
        // An entry naming everything says nothing where another rule can choose the unit.
        let falls_back = self.covers_without_list || self.map.is_some();
        for entry in list.entries.iter().chain(list.inputs.iter().flatten()) {
            if falls_back && entry == EVERYTHING {
                continue;
            }
            if self.rebuilds(entry) || self.rebuilds_unproven(entry, list) {
                return Some(format!("uses {entry}, which the change rebuilds"));
            }
            let hit = self
                .changed
                .iter()
                .find(|c| Difference::of(&c.path, c.named).touches(entry));
            if let Some(change) = hit {
                return Some(format!("reads {entry}, changed: {}", change.path));
            }
            let joined = self
                .joined_for(list)
                .iter()
                .find(|path| Difference::of(path, false).touches(entry));
            if let Some(path) = joined {
                return Some(format!("reads {entry}, which reaches a change: {path}"));
            }
        }
        None
    }

    /// Whether every part of `choice` once ran green with all it read known.
    fn proven(&self, choice: &Choice) -> bool {
        choice.kept.iter().all(|unit| {
            self.lists
                .get(unit)
                .is_some_and(|lists| lists.iter().any(|list| list.complete))
        })
    }

    /// Whether `choice` has a list that holds for each of its parts, so nothing but what those name can reach it.
    fn held(&self, choice: &Choice) -> bool {
        !choice.unprovable
            && choice.kept.iter().all(|unit| {
                self.lists
                    .get(unit)
                    .is_some_and(|lists| lists.iter().any(|list| self.holds(list)))
            })
    }

    /// Whether `choice` has, for each of its parts, a list that holds and does not name everything.
    fn narrowly_held(&self, choice: &Choice) -> bool {
        !choice.unprovable
            && choice.kept.iter().all(|unit| {
                self.lists.get(unit).is_some_and(|lists| {
                    lists.iter().any(|list| {
                        let mut named = list.entries.iter().chain(list.inputs.iter().flatten());
                        named.all(|entry| entry != EVERYTHING) && self.holds(list)
                    })
                })
            })
    }

    /// Why the map chooses the unit of choice `name`, one without a list that can leave it out; `None` when what it
    /// touched is not changed.
    fn mapped(&self, map: &DepMap, name: &str) -> Option<Why> {
        let Some(deps) = map.tests.get(name) else {
            return Some(Why::new("not in the dependency map", false, true));
        };
        let joined = self.joined.get(&map.sha).map_or(&[][..], Vec::as_slice);
        if self.reached.files.iter().chain(joined).any(|f| f == name) {
            return Some(Why::new("imports a changed module", true, true));
        }
        let paths = || {
            let changed = self.changed.iter().map(|c| &c.path);
            changed.chain(&self.reached.files).chain(joined)
        };
        deps.iter().find_map(|dep| {
            // A group the change rebuilds, and one only a holding list could show it does not.
            let unproven = dep.split_once(':').is_some_and(|(adapter, _)| {
                self.reached
                    .whole_without_lists
                    .iter()
                    .any(|n| n == adapter)
            });
            if self.rebuilds(dep) || unproven {
                let text = format!("uses {dep}, which the change rebuilds");
                return Some(Why::new(text, true, true));
            }
            depmap::hit(dep, paths()).map(|path| {
                let text = format!("reads {dep}, changed: {path}");
                Why::new(text, true, true)
            })
        })
    }

    /// Whether `unit`, one with a list kept of it, was red and no later run was green with what it reads now.
    fn is_red(&self, unit: &str) -> bool {
        self.red.get(unit).is_some_and(|at| {
            self.lists
                .get(unit)
                .is_some_and(|lists| !lists.iter().any(|list| list.run > *at && self.holds(list)))
        })
    }

    fn holds(&self, list: &KeptList) -> bool {
        list.complete
            && list.surroundings.is_some()
            && list.surroundings.as_deref() == self.surroundings
            && self
                .tree
                .zip(list.inputs.as_ref())
                .zip(list.digest.as_ref())
                .is_some_and(|((tree, inputs), digest)| {
                    tree.digest(inputs).as_ref() == Some(digest)
                })
    }
}

/// Why the unit of choice `choice` of `adapter` has to run; `None` when it can be left out.
pub fn why_chosen(adapter: &str, choice: &Choice, facts: &Facts<'_>) -> Option<Why> {
    if facts.changed.iter().any(|c| c.path == choice.name) {
        return Some(Why::new("the test file itself changed", false, false));
    }
    if let Some(unit) = choice.kept.iter().find(|unit| facts.is_red(unit)) {
        let text = format!("{unit} was red and has not passed with these inputs since");
        return Some(Why::new(text, false, false));
    }
    let kept = || {
        // Every list kept of a suite of it: also of one that no build of this checkout names.
        facts
            .lists
            .iter()
            .filter(|(unit, _)| holds_suite(choice, unit))
            .flat_map(|(_, lists)| lists)
    };
    // Where a map exists it stands for the lists that cannot leave the unit out.
    let map = facts.map.filter(|_| !facts.narrowly_held(choice));
    if let Some(why) = map.and_then(|map| facts.mapped(map, &choice.name)) {
        return Some(why);
    }
    if facts.reached.files.contains(&choice.name)
        || kept().any(|list| facts.joined_for(list).contains(&choice.name))
    {
        return Some(Why::new(
            "imports a changed module",
            facts.proven(choice),
            false,
        ));
    }
    let of = |unit: &String| facts.lists.get(unit).map_or(&[][..], Vec::as_slice);
    // The first path a kept list of it names says more than the adapter's answer for the whole change.
    let named = kept().find_map(|list| facts.named_in(list));
    let answer = facts
        .reached
        .units
        .iter()
        .find(|(name, ..)| name == adapter);
    if let Some((_, units, why)) = answer {
        if units
            .as_ref()
            .is_none_or(|u| u.tests.contains(&choice.name))
        {
            let text = named.unwrap_or_else(|| format!("the change reaches it ({why})"));
            return Some(Why::new(text, false, false));
        }
    }
    let unproven = facts
        .reached
        .whole_without_lists
        .iter()
        .any(|name| name == adapter)
        && !facts.held(choice);
    if unproven {
        let text = "a change to the workspace or to a file of no crate, and no list of it holds to show it is not used";
        return Some(Why::new(text, false, true));
    }
    if let Some(text) = named {
        // Beside what the map chooses, a list adds a unit that waits like any chosen through what it depends on.
        let deferrable = map.is_some() || facts.proven(choice);
        return Some(Why::new(text, deferrable, false));
    }
    if facts.covers_without_list || map.is_some() {
        return None;
    }
    for unit in &choice.kept {
        if !of(unit).iter().any(|list| list.complete) {
            return Some(Why::new(
                format!("no complete list of {unit} is kept"),
                false,
                true,
            ));
        }
        if !facts.lists_on_request && !of(unit).iter().any(|list| facts.holds(list)) {
            return Some(Why::new(
                format!("no complete list of {unit} was recorded with these inputs and tools"),
                false,
                true,
            ));
        }
    }
    None
}

/// Whether the choice `choice` holds the suite `suite`.
pub(crate) fn holds_suite(choice: &Choice, suite: &str) -> bool {
    choice.kept.iter().any(|kept| kept == suite)
        || suite
            .strip_prefix(&choice.name)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// Splits the chosen units into the ones to run now and the heavy ones left to the full run: only one chosen through
/// what it depends on waits.
pub fn defer_heavy(
    selected: &[String],
    deferrable: &dyn Fn(&str) -> bool,
    weights: &BTreeMap<String, f64>,
    defer_over: f64,
) -> (Vec<String>, Vec<String>) {
    selected.iter().cloned().partition(|unit| {
        !deferrable(unit)
            || defer_over <= 0.0
            || weights.get(unit).copied().unwrap_or(0.0) < defer_over
    })
}

/// What a fingerprint does not see, stated beside the numbers on skipping.
pub const LIMITS: [&str; 6] = [
    "environment variables other than those an adapter names",
    "a declared adapter's programs other than those of its list and run commands",
    "files outside the project, but for the traced test binaries",
    "a test that aborts only under the trace",
    "a change made outside the project while a run goes on",
    "outside the project, even for a traced test binary: a file that appears later where none was found on a search path or under /tmp, the exempt /etc files, whether a directory exists, and a path through /proc",
];

/// `sorted[min(len - 1, ceil(q * len) - 1)]`, none for an empty list.
fn quantile(sorted: &[f64], q: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let at = ((q * sorted.len() as f64).ceil() as usize).saturating_sub(1);
    Some(sorted[at.min(sorted.len() - 1)])
}

fn round(n: Option<f64>, digits: i32) -> Value {
    match n {
        None => Value::Null,
        Some(n) => {
            let scale = 10f64.powi(digits);
            json!((n * scale).round() / scale)
        }
    }
}

/// Every `/…` run of a full run's reason replaced by `<path>`, then the text before the first `:`.
fn reason_kind(why: &str) -> String {
    let mut out = String::new();
    let mut chars = why.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '/'
            && chars
                .peek()
                .is_some_and(|n| !n.is_whitespace() && *n != ':')
        {
            while chars
                .peek()
                .is_some_and(|n| !n.is_whitespace() && *n != ':')
            {
                chars.next();
            }
            out.push_str("<path>");
        } else {
            out.push(c);
        }
    }
    out.split(':').next().unwrap_or_default().to_owned()
}

/// What the run metrics lines say: runs, the share run full and why, wall median and p90, the median selected share,
/// the deferred files in total, and of skipping proven tests: the share of the time it would have saved, the runs
/// over the same inputs and those that answered otherwise.
pub fn summarize_runs(entries: &[Value]) -> Value {
    let full: Vec<&Value> = entries.iter().filter(|e| e["mode"] == "full").collect();
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for entry in &full {
        let kind = reason_kind(entry["why"].as_str().unwrap_or("unknown"));
        match kinds.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, count)) => *count += 1,
            None => kinds.push((kind, 1)),
        }
    }
    kinds.sort_by_key(|kind| std::cmp::Reverse(kind.1));
    let seconds = |v: &Value| v.as_f64().unwrap_or(0.0);
    let mut walls: Vec<f64> = entries
        .iter()
        .map(|e| SECONDS_KEYS.iter().map(|key| seconds(&e[*key])).sum())
        .collect();
    walls.sort_by(f64::total_cmp);
    let mut shares: Vec<f64> = entries
        .iter()
        .filter(|e| e["mode"] == "selected" && e["counts"]["all"].as_f64().unwrap_or(0.0) > 0.0)
        .map(|e| seconds(&e["counts"]["selected"]) / seconds(&e["counts"]["all"]))
        .collect();
    shares.sort_by(f64::total_cmp);
    let total = |key: &dyn Fn(&Value) -> &Value| -> u64 {
        entries.iter().filter_map(|e| key(e).as_u64()).sum()
    };
    let saved = total(&|e| &e["wouldSkip"]["millis"]);
    let timed = total(&|e| &e["wouldSkip"]["totalMillis"]);
    let share = (timed > 0).then(|| saved as f64 / timed as f64);
    json!({
        "wouldSkipShare": round(share, 3),
        "sameInputReruns": total(&|e| &e["sameInputReruns"]),
        "contradictions": total(&|e| &e["contradictions"]),
        "limits": LIMITS,
        "runs": entries.len(),
        "fullShare": if entries.is_empty() { Value::Null } else { round(Some(full.len() as f64 / entries.len() as f64), 3) },
        "fullReasons": kinds.iter().map(|(why, count)| json!({"why": why, "count": count})).collect::<Vec<_>>(),
        "wallMedian": round(quantile(&walls, 0.5), 1),
        "wallP90": round(quantile(&walls, 0.9), 1),
        "selectedShareMedian": round(quantile(&shares, 0.5), 3),
        "deferredTotal": entries.iter().map(|e| e["counts"]["deferred"].as_u64().unwrap_or(0)).sum::<u64>(),
    })
}

/// The lines of a JSONL file that parse; a torn line is skipped, an absent file has none.
pub fn read_json_lines(path: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavy_unit_waits_only_when_it_was_chosen_through_what_it_depends_on() {
        let chosen = ["light", "heavy-dependent", "heavy-edited"].map(str::to_owned);
        let weights = [
            ("light", 1.0),
            ("heavy-dependent", 30.0),
            ("heavy-edited", 30.0),
        ]
        .map(|(k, v)| (k.to_owned(), v))
        .into_iter()
        .collect();
        let (run, deferred) = defer_heavy(&chosen, &|unit| unit != "heavy-edited", &weights, 20.0);
        assert_eq!(run, ["light", "heavy-edited"]);
        assert_eq!(deferred, ["heavy-dependent"]);
    }

    #[test]
    fn run_metrics_are_summarised() {
        let entries = vec![
            json!({"mode": "full", "why": "no readable dependency map at /a/b.json: ENOENT", "nodeSeconds": 10, "cargoSeconds": 5, "counts": {"all": 10, "selected": 10, "deferred": 0}}),
            json!({"mode": "selected", "nodeSeconds": 2, "cargoSeconds": null, "counts": {"all": 10, "selected": 2, "deferred": 3}}),
            json!({"mode": "selected", "nodeSeconds": 4, "counts": {"all": 10, "selected": 5, "deferred": 1}}),
        ];
        let s = summarize_runs(&entries);
        assert_eq!(s["runs"], 3);
        assert_eq!(s["fullShare"].as_f64(), Some(0.333));
        assert_eq!(
            s["fullReasons"],
            json!([{"why": "no readable dependency map at <path>", "count": 1}])
        );
        assert_eq!(s["wallMedian"].as_f64(), Some(4.0));
        assert_eq!(s["wallP90"].as_f64(), Some(15.0));
        assert_eq!(s["selectedShareMedian"].as_f64(), Some(0.2));
        assert_eq!(s["deferredTotal"], 4);
        assert_eq!(summarize_runs(&[])["fullShare"], Value::Null);
    }
}
