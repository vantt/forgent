//! What a verify checks and in which order. The checks and the default order per language are pack data
//! (`domains/coding/checks.yaml`, embedded); the project's `verify.checks` overrides a default by name or adds a
//! check, and `verify.moments.land` says the order: ordered groups of check names.
//!
//! A project that writes no `verify.moments.land` keeps the older reading of `verify.checks`: a non-empty list is
//! the whole run, one check after the other, and an empty one is the pack's default order.

use crate::settings::{Moment, VerifyCheck};
use crate::test::toolchain::{project_languages, toolchains};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The pack's default checks, as shipped beside the binary.
const DEFAULTS: &str = include_str!("../../checks.yaml");

/// The checks a verify runs, group by group, and what it says beside them.
#[derive(Debug, Default, PartialEq)]
pub struct Ladder {
    /// Every check of a group runs; a group starts only when the one before is green.
    pub groups: Vec<Vec<VerifyCheck>>,
    /// Lint advice of the toolchains, only when the order is the pack's.
    pub proposals: Vec<String>,
    /// What the project's configuration leaves out.
    pub warnings: Vec<String>,
}

fn one_by_one(checks: Vec<VerifyCheck>) -> Vec<Vec<VerifyCheck>> {
    checks.into_iter().map(|check| vec![check]).collect()
}

fn names(value: &Value) -> Vec<String> {
    let list = value.as_array().into_iter().flatten();
    list.filter_map(|w| w.as_str().map(str::to_owned)).collect()
}

/// The default checks of `languages` and their land order, each language after the one before.
fn defaults(languages: &[&str]) -> (Vec<VerifyCheck>, Vec<Vec<String>>) {
    let data = fgos_yaml_doc::parse(
        DEFAULTS.as_bytes(),
        fgos_yaml_doc::Profile::Tool,
        "checks.yaml",
    )
    .and_then(|doc| doc.to_json())
    .expect("the embedded checks.yaml is valid");
    let (mut checks, mut land) = (Vec::new(), Vec::new());
    for language in languages {
        let of = &data["languages"][*language];
        for check in of["checks"].as_array().into_iter().flatten() {
            checks.push(VerifyCheck {
                name: check["name"].as_str().unwrap_or_default().to_owned(),
                run: names(&check["run"]),
            });
        }
        let groups = of["moments"]["land"].as_array().into_iter().flatten();
        land.extend(groups.map(names));
    }
    (checks, land)
}

/// The land run of the project at `root`: `declared` is its `verify.checks`, `land` its `verify.moments.land`.
/// Refused: a moment naming a check nobody declares, or a name `verify.checks` declares twice under a moment.
/// Nothing is written into the project.
pub fn ladder(
    root: &Path,
    declared: Vec<VerifyCheck>,
    land: Option<Moment>,
) -> Result<Ladder, String> {
    if land.is_none() && !declared.is_empty() {
        return Ok(Ladder {
            groups: one_by_one(declared),
            ..Ladder::default()
        });
    }
    let tcs = toolchains(&project_languages(root)?);
    let (mut catalogue, default_land) = defaults(&tcs.iter().map(|t| t.id()).collect::<Vec<_>>());
    let default_names: Vec<String> = catalogue.iter().map(|c| c.name.clone()).collect();
    let mut seen = BTreeSet::new();
    for check in &declared {
        if !seen.insert(check.name.as_str()) {
            return Err(format!(
                "verify.checks: \"{}\" is declared twice",
                check.name
            ));
        }
        match catalogue.iter_mut().find(|c| c.name == check.name) {
            Some(default) => default.run = check.run.clone(),
            None => catalogue.push(check.clone()),
        }
    }
    let own_order = matches!(land, Some(Moment::Groups(_)));
    let order = match land {
        Some(Moment::Groups(groups)) => groups,
        _ => default_land,
    };
    let groups = order
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|name| {
                    catalogue
                        .iter()
                        .find(|c| &c.name == name)
                        .cloned()
                        .ok_or_else(|| format!("verify.moments.land: no check is named \"{name}\""))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let run: BTreeSet<&str> = order.iter().flatten().map(String::as_str).collect();
    let mut warnings = Vec::new();
    for check in &declared {
        if !run.contains(check.name.as_str()) {
            warnings.push(format!("verify.checks: no moment runs \"{}\"", check.name));
        }
    }
    // A default the project declared and left out is named once, by the line above.
    let missing: Vec<String> = default_names
        .into_iter()
        .filter(|n| !run.contains(n.as_str()) && !declared.iter().any(|c| &c.name == n))
        .collect();
    if !missing.is_empty() {
        warnings.push(format!(
            "verify.moments.land: default checks that do not run: {}",
            missing.join(", ")
        ));
    }
    Ok(Ladder {
        groups,
        proposals: if own_order {
            Vec::new()
        } else {
            tcs.iter().filter_map(|t| t.lint_proposal(root)).collect()
        },
        warnings,
    })
}
