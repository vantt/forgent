//! Named checks run in ordered groups: the one reader of "a catalogue of named defaults, the project's additions
//! and overrides by name, a moment as ordered groups of names". `fgos coding verify` (`verify.checks`,
//! `verify.moments`) and the documentation write door (`docWriterDoor`) both read their configuration through it;
//! what a check is, the toolchain defaults and the running stay with the caller.
//!
//! Refused: a name no check carries, a name the project declares twice, a name listed twice in a moment. Warned: a
//! declared check that no moment runs.

use serde_json::Value;
use std::collections::BTreeSet;

/// A check the reader can find by its name.
pub trait Named {
    fn name(&self) -> &str;
}

/// The configuration keys the reader names in its refusals and warnings.
pub struct Keys<'a> {
    /// Where the project declares checks, e.g. `verify.checks`.
    pub checks: &'a str,
    /// Where the moment being resolved is written, e.g. `verify.moments.land`.
    pub moment: &'a str,
}

/// The checks of one moment in order, and what the reader says beside them.
#[derive(Debug, PartialEq)]
pub struct Resolved<T> {
    /// Every check of a group runs; a group starts only when the one before is green.
    pub groups: Vec<Vec<T>>,
    pub warnings: Vec<String>,
}

/// The catalogue with the project's `declared` checks laid over it (a name already there is replaced, any other is
/// added), refused when the project declares a name twice.
pub fn catalogue_with<T: Named + Clone>(
    mut catalogue: Vec<T>,
    declared: &[T],
    keys: &Keys<'_>,
) -> Result<Vec<T>, String> {
    let mut seen = BTreeSet::new();
    for check in declared {
        if !seen.insert(check.name()) {
            return Err(format!(
                "{}: \"{}\" is declared twice",
                keys.checks,
                check.name()
            ));
        }
        match catalogue.iter_mut().find(|c| c.name() == check.name()) {
            Some(found) => *found = check.clone(),
            None => catalogue.push(check.clone()),
        }
    }
    Ok(catalogue)
}

/// The groups of `order` as checks of `catalogue`; `run_elsewhere` holds the names the project's other moments run,
/// so a declared check they run is not reported as run by none. With `report_defaults_left_out`, a check of the
/// catalogue that is neither declared nor in `order` is named in one warning.
pub fn resolve<T: Named + Clone>(
    defaults: &[T],
    catalogue: &[T],
    declared: &[T],
    order: &[Vec<String>],
    run_elsewhere: &BTreeSet<String>,
    keys: &Keys<'_>,
    report_defaults_left_out: bool,
) -> Result<Resolved<T>, String> {
    let groups = order
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|name| {
                    catalogue
                        .iter()
                        .find(|c| c.name() == name)
                        .cloned()
                        .ok_or_else(|| format!("{}: no check is named \"{name}\"", keys.moment))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let run: BTreeSet<&str> = order.iter().flatten().map(String::as_str).collect();
    let mut warnings = Vec::new();
    for check in declared {
        if !run.contains(check.name()) && !run_elsewhere.contains(check.name()) {
            warnings.push(format!(
                "{}: no moment runs \"{}\"",
                keys.checks,
                check.name()
            ));
        }
    }
    // A default the project declared and left out is named once, by the line above.
    let missing: Vec<&str> = defaults
        .iter()
        .map(Named::name)
        .filter(|n| !run.contains(n) && !declared.iter().any(|c| c.name() == *n))
        .collect();
    if report_defaults_left_out && !missing.is_empty() {
        warnings.push(format!(
            "{}: default checks that do not run: {}",
            keys.moment,
            missing.join(", ")
        ));
    }
    Ok(Resolved { groups, warnings })
}

// ---- the documentation write door's configuration -------------------------------------------------------------

/// The moments of the door, in the order the key lists them.
pub const MOMENTS: [&str; 2] = ["write", "commit"];

/// A kind of change a door check looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppliesTo {
    NewFile,
    NewSection,
    Grown,
    Any,
}

/// What a failed door check does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnFail {
    Refuse,
    Return,
    Record,
}

/// One check of the documentation write door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorCheck {
    pub name: String,
    /// The project's command, a list of words with no shell; `None` for a built-in check.
    pub run: Option<Vec<String>>,
    pub applies_to: Vec<AppliesTo>,
    pub on_fail: OnFail,
    pub timeout_seconds: u64,
}

impl Named for DoorCheck {
    fn name(&self) -> &str {
        &self.name
    }
}

/// `docWriterDoor` as the door reads it: its moments as ordered groups of checks.
#[derive(Debug, PartialEq)]
pub struct DoorSettings {
    pub new_text_words: u64,
    pub write: Vec<Vec<DoorCheck>>,
    pub commit: Vec<Vec<DoorCheck>>,
    pub warnings: Vec<String>,
}

/// The checks that cannot be switched off, with the moment that must run each.
const REQUIRED: [(&str, &str); 2] = [
    ("candidates-reviewed", "write"),
    ("target-matches", "commit"),
];

/// The built-in checks that judge by likeness: they return or record, they never refuse a commit.
const LIKENESS: [&str; 2] = ["search-again", "near-copy"];

/// The built-in checks: name, kinds of change, failure, time limit in seconds.
fn built_in() -> Vec<DoorCheck> {
    use AppliesTo::{Any, Grown, NewFile, NewSection};
    use OnFail::{Record, Refuse};
    let row = |name: &str, applies_to: &[AppliesTo], on_fail, timeout_seconds| DoorCheck {
        name: name.to_owned(),
        run: None,
        applies_to: applies_to.to_vec(),
        on_fail,
        timeout_seconds,
    };
    vec![
        row("search-complete", &[Any], Record, 5),
        row("candidates-reviewed", &[Any], Refuse, 5),
        row("target-writable", &[Any], Refuse, 5),
        row("new-file-admitted", &[NewFile], Refuse, 5),
        row("links", &[Any], Refuse, 10),
        row("target-matches", &[NewFile, NewSection], Refuse, 5),
        row("promised-edits", &[Any], Refuse, 5),
        row("search-again", &[NewFile, NewSection, Grown], Record, 10),
        row("near-copy", &[NewFile, NewSection, Grown], Record, 10),
    ]
}

fn words(value: &Value, path: &str) -> Result<Vec<String>, String> {
    value
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(|w| w.as_str().map(str::to_owned)).collect())
        .ok_or_else(|| format!("{path}: not a non-empty list of words"))
}

fn declared_check(value: &Value, path: &str) -> Result<DoorCheck, String> {
    let name = value["name"]
        .as_str()
        .filter(|n| !n.trim().is_empty())
        .ok_or_else(|| format!("{path}.name: missing"))?
        .to_owned();
    let applies_to = value["appliesTo"]
        .as_array()
        .filter(|list| !list.is_empty())
        .ok_or_else(|| format!("{path}.appliesTo: not a non-empty list"))?
        .iter()
        .map(|kind| match kind.as_str() {
            Some("new-file") => Ok(AppliesTo::NewFile),
            Some("new-section") => Ok(AppliesTo::NewSection),
            Some("grown") => Ok(AppliesTo::Grown),
            Some("any") => Ok(AppliesTo::Any),
            _ => Err(format!("{path}.appliesTo: unknown kind of change")),
        })
        .collect::<Result<_, _>>()?;
    let on_fail = match value["onFail"].as_str() {
        Some("refuse") => OnFail::Refuse,
        Some("return") => OnFail::Return,
        Some("record") => OnFail::Record,
        _ => return Err(format!("{path}.onFail: not refuse, return or record")),
    };
    let timeout_seconds = value["timeoutSeconds"]
        .as_u64()
        .filter(|s| (1..=10).contains(s))
        .ok_or_else(|| format!("{path}.timeoutSeconds: not a whole number from 1 to 10"))?;
    let run = match value.get("run").filter(|run| !run.is_null()) {
        Some(run) => Some(words(run, &format!("{path}.run"))?),
        None => None,
    };
    Ok(DoorCheck {
        name,
        run,
        applies_to,
        on_fail,
        timeout_seconds,
    })
}

fn moment_order(moments: &Value, name: &str) -> Result<Vec<Vec<String>>, String> {
    let path = format!("docWriterDoor.moments.{name}");
    let groups = moments[name]
        .as_array()
        .filter(|groups| !groups.is_empty())
        .ok_or_else(|| format!("{path}: not a non-empty list of groups"))?;
    let order = groups
        .iter()
        .enumerate()
        .map(|(i, group)| words(group, &format!("{path}[{i}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    if let Some(twice) = order.iter().flatten().find(|name| !seen.insert(*name)) {
        return Err(format!("{path}: \"{twice}\" is listed twice"));
    }
    Ok(order)
}

/// The door's settings from the value of the section `docWriterDoor` (the standard under the project's own).
/// Refused by name: `door-check-required` (a moment leaves out `candidates-reviewed` or `target-matches`, or an
/// entry turns their `onFail` down), `likeness-cannot-refuse` (a check that judges by likeness set to `refuse`),
/// `unknown-check` (an entry with no `run` whose name is no built-in check), a name no check carries, a name
/// declared twice.
pub fn door_settings_from(section: &Value) -> Result<DoorSettings, String> {
    let new_text_words = section["newTextWords"]
        .as_u64()
        .filter(|w| *w > 0)
        .ok_or("docWriterDoor.newTextWords: not a positive whole number")?;
    let declared = section["checks"]
        .as_array()
        .map_or(Ok(Vec::new()), |list| {
            list.iter()
                .enumerate()
                .map(|(i, check)| declared_check(check, &format!("docWriterDoor.checks[{i}]")))
                .collect::<Result<Vec<_>, _>>()
        })?;
    let defaults = built_in();
    for check in &declared {
        if check.run.is_none() && !defaults.iter().any(|d| d.name == check.name) {
            return Err(format!(
                "docWriterDoor.checks: unknown-check: \"{}\" has no run and is no built-in check",
                check.name
            ));
        }
        if check.on_fail == OnFail::Refuse && LIKENESS.contains(&check.name.as_str()) {
            return Err(format!(
                "docWriterDoor.checks: likeness-cannot-refuse: \"{}\" judges by likeness and cannot refuse",
                check.name
            ));
        }
        if check.on_fail != OnFail::Refuse && REQUIRED.iter().any(|(n, _)| *n == check.name) {
            return Err(format!(
                "docWriterDoor.checks: door-check-required: \"{}\" must stay at refuse",
                check.name
            ));
        }
    }
    let catalogue = catalogue_with(
        defaults.clone(),
        &declared,
        &Keys {
            checks: "docWriterDoor.checks",
            moment: "docWriterDoor.moments",
        },
    )?;
    let moments = &section["moments"];
    let orders = MOMENTS
        .iter()
        .map(|name| moment_order(moments, name))
        .collect::<Result<Vec<_>, _>>()?;
    for (required, moment) in REQUIRED {
        let at = MOMENTS
            .iter()
            .position(|m| *m == moment)
            .unwrap_or_default();
        if !orders[at].iter().flatten().any(|n| n == required) {
            return Err(format!(
                "docWriterDoor.moments.{moment}: door-check-required: \"{required}\" is left out"
            ));
        }
    }
    let mut warnings = Vec::new();
    let mut resolved = Vec::new();
    for (at, name) in MOMENTS.iter().enumerate() {
        let elsewhere: BTreeSet<String> = orders
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .flat_map(|(_, order)| order.iter().flatten().cloned())
            .collect();
        let moment_key = format!("docWriterDoor.moments.{name}");
        let one = resolve(
            &defaults,
            &catalogue,
            &declared,
            &orders[at],
            &elsewhere,
            &Keys {
                checks: "docWriterDoor.checks",
                moment: &moment_key,
            },
            false,
        )?;
        for warning in one.warnings {
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
        resolved.push(one.groups);
    }
    let commit = resolved.pop().unwrap_or_default();
    let write = resolved.pop().unwrap_or_default();
    Ok(DoorSettings {
        new_text_words,
        write,
        commit,
        warnings,
    })
}

/// The door's settings of the project at `root`: the whole section, read from the trusted main checkout.
#[cfg(feature = "host-provider")]
pub fn door_settings(root: &std::path::Path) -> Result<DoorSettings, String> {
    let section = crate::provider::effective_value(root, "docWriterDoor")
        .map_err(|refusal| format!("docWriterDoor: {}: {}", refusal.reason, refusal.detail))?
        .ok_or("docWriterDoor: no value in any layer")?;
    door_settings_from(&section)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[cfg(feature = "host-provider")]
    use std::path::{Path, PathBuf};
    #[cfg(feature = "host-provider")]
    use std::process::Command;

    #[cfg(feature = "host-provider")]
    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    #[cfg(feature = "host-provider")]
    fn project(name: &str, config: &str) -> PathBuf {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ladder-{name}-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        std::fs::write(root.join(".fgos/config.yaml"), config).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "init"]);
        root
    }

    fn names(groups: &[Vec<DoorCheck>]) -> Vec<Vec<&str>> {
        groups
            .iter()
            .map(|g| g.iter().map(|c| c.name.as_str()).collect())
            .collect()
    }

    fn section(over: Value) -> Value {
        let mut base = json!({
            "newTextWords": 40,
            "checks": [],
            "moments": {
                "write": [["search-complete", "candidates-reviewed", "target-writable", "new-file-admitted"]],
                "commit": [["links", "target-matches", "promised-edits"], ["search-again", "near-copy"]],
            },
        });
        for (key, value) in over.as_object().unwrap() {
            base[key] = value.clone();
        }
        base
    }

    fn own_check(name: &str) -> Value {
        json!({"name": name, "run": ["scripts/check.sh"], "appliesTo": ["grown"], "onFail": "return", "timeoutSeconds": 3})
    }

    #[cfg(feature = "host-provider")]
    #[test]
    fn the_standard_section_reads_as_the_nine_default_checks_in_two_moments() {
        let root = project("standard", "# @fgos:v1\n");
        let settings = door_settings(&root).unwrap();
        assert_eq!(settings.new_text_words, 40);
        assert_eq!(
            names(&settings.write),
            [[
                "search-complete",
                "candidates-reviewed",
                "target-writable",
                "new-file-admitted"
            ]]
        );
        assert_eq!(
            names(&settings.commit),
            [
                vec!["links", "target-matches", "promised-edits"],
                vec!["search-again", "near-copy"]
            ]
        );
        assert!(settings.warnings.is_empty());
        let likeness: Vec<_> = settings
            .commit
            .iter()
            .flatten()
            .filter(|c| LIKENESS.contains(&c.name.as_str()))
            .map(|c| c.on_fail)
            .collect();
        assert_eq!(likeness, [OnFail::Record, OnFail::Record]);
    }

    #[test]
    fn a_project_adds_overrides_and_drops_a_check_by_configuration_alone() {
        let mut links = own_check("links");
        links["onFail"] = json!("return");
        let settings = door_settings_from(&section(json!({
            "checks": [own_check("house-style"), links],
            "moments": {
                "write": [["search-complete", "candidates-reviewed", "target-writable", "new-file-admitted"]],
                "commit": [["links", "target-matches"], ["house-style", "search-again"]],
            },
        })))
        .unwrap();
        // Added: the project's check runs where the moment puts it, with its own command.
        let added = &settings.commit[1][0];
        assert_eq!(
            added.run.as_deref(),
            Some(&["scripts/check.sh".to_owned()][..])
        );
        // Overridden: a built-in name takes the project's entry.
        assert_eq!(settings.commit[0][0].on_fail, OnFail::Return);
        // Dropped: promised-edits and near-copy are out of the moment, and nothing says so as a fault.
        let all: Vec<_> = settings
            .commit
            .iter()
            .flatten()
            .map(|c| c.name.as_str())
            .collect();
        assert!(!all.contains(&"promised-edits") && !all.contains(&"near-copy"));
        assert!(settings.warnings.is_empty());
    }

    #[test]
    fn a_declared_check_no_moment_runs_is_warned_about_once() {
        let settings =
            door_settings_from(&section(json!({"checks": [own_check("idle")]}))).unwrap();
        assert_eq!(
            settings.warnings,
            ["docWriterDoor.checks: no moment runs \"idle\""]
        );
    }

    #[test]
    fn a_configuration_the_door_cannot_run_is_refused_by_name() {
        let refused = |value: Value, code: &str| {
            let error = door_settings_from(&value).unwrap_err();
            assert!(error.contains(code), "{code}: {error}");
        };
        let without = |moment: &str, names: Value| {
            let mut value = section(json!({}));
            value["moments"][moment] = names;
            value
        };
        refused(
            without("write", json!([["search-complete", "target-writable"]])),
            "door-check-required",
        );
        refused(
            without("commit", json!([["links", "promised-edits"]])),
            "door-check-required",
        );
        let mut turned_down = json!({"name": "target-matches", "appliesTo": ["any"], "onFail": "record", "timeoutSeconds": 5});
        refused(
            section(json!({"checks": [turned_down.clone()]})),
            "door-check-required",
        );
        turned_down["name"] = json!("near-copy");
        turned_down["onFail"] = json!("refuse");
        refused(
            section(json!({"checks": [turned_down]})),
            "likeness-cannot-refuse",
        );
        refused(
            section(
                json!({"checks": [{"name": "mystery", "appliesTo": ["any"], "onFail": "record", "timeoutSeconds": 1}]}),
            ),
            "unknown-check",
        );
        refused(
            section(json!({"checks": [own_check("twice"), own_check("twice")]})),
            "declared twice",
        );
        refused(
            without("commit", json!([["links", "target-matches", "nobody"]])),
            "no check is named \"nobody\"",
        );
        refused(
            without("commit", json!([["links", "target-matches"], ["links"]])),
            "listed twice",
        );
        let mut slow = own_check("slow");
        slow["timeoutSeconds"] = json!(11);
        refused(section(json!({"checks": [slow]})), "timeoutSeconds");
    }

    #[cfg(feature = "host-provider")]
    #[test]
    fn a_branchs_own_configuration_changes_nothing_for_that_branch() {
        let main = project("branch", "# @fgos:v1\n");
        let branch = main
            .parent()
            .unwrap()
            .join(format!("fgos-ladder-branch-wt-{}", std::process::id()));
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "work",
                branch.to_str().unwrap(),
            ],
        );
        std::fs::write(
            branch.join(".fgos/config.yaml"),
            "# @fgos:v1\ndocWriterDoor:\n  newTextWords: 1\n  moments:\n    commit:\n      - [links]\n",
        )
        .unwrap();
        // The branch's own file is not the one the door reads: main's is.
        assert_eq!(
            door_settings(&branch).unwrap(),
            door_settings(&main).unwrap()
        );
    }
}
