//! What a verify checks and in which order. The checks and the default order per language are pack data
//! (`domains/coding/checks.yaml`, embedded); the project's `verify.checks` overrides a default by name or adds a
//! check, and `verify.moments.<moment>` says the order: ordered groups of check names. The caller names the moment;
//! the pack ships an order for `land` only.
//!
//! A project that writes no `verify.moments.land` keeps the older reading of `verify.checks`: a non-empty list is
//! the whole run, one check after the other, and an empty one is the pack's default order.

use crate::settings::{Moment, VerifyCheck, LAND};
use crate::test::toolchain::{project_languages, toolchains};
use fgos_config::ladder::{catalogue_with, resolve, Keys, Resolved};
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

/// The moments a project's configuration offers: `land`, which always has an order, and those it writes.
#[derive(Debug, Default)]
pub struct Moments<'a> {
    /// The moment the caller asked for.
    pub name: &'a str,
    /// Its order, `None` when the project writes none.
    pub order: Option<Moment>,
    /// The orders of the other moments it writes, so a check they run is not reported as run by none.
    pub others: Vec<Moment>,
}

impl<'a> Moments<'a> {
    /// `land` alone, as the project writes it.
    pub fn land(order: Option<Moment>) -> Self {
        Moments {
            name: LAND,
            order,
            others: Vec::new(),
        }
    }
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
                reads: Vec::new(),
            });
        }
        let groups = of["moments"]["land"].as_array().into_iter().flatten();
        land.extend(groups.map(names));
    }
    (checks, land)
}

/// Whether `check` is the pack's own `tests` check, whose selector says what it reads.
pub fn is_pack_tests(check: &VerifyCheck) -> bool {
    let (checks, _) = defaults(&["rust"]);
    check.name == "tests"
        && checks
            .iter()
            .any(|d| d.name == "tests" && d.run == check.run)
}

/// The run of one moment of the project at `root`: `declared` is its `verify.checks`.
/// Refused: a moment naming a check nobody declares, a name `verify.checks` declares twice under a moment, a moment
/// other than `land` with no order of its own. Nothing is written into the project.
pub fn ladder(
    root: &Path,
    declared: Vec<VerifyCheck>,
    moments: Moments<'_>,
) -> Result<Ladder, String> {
    let Moments {
        name,
        order,
        others,
    } = moments;
    if name == LAND && order.is_none() && !declared.is_empty() {
        return Ok(Ladder {
            groups: one_by_one(declared),
            ..Ladder::default()
        });
    }
    if name != LAND && !matches!(order, Some(Moment::Groups(_))) {
        return Err(format!(
            "verify.moments.{name}: not a non-empty list of groups (the pack has a default order for {LAND} only)"
        ));
    }
    let tcs = toolchains(&project_languages(root)?);
    let (defaults, default_land) = defaults(&tcs.iter().map(|t| t.id()).collect::<Vec<_>>());
    let keys = Keys {
        checks: "verify.checks",
        moment: &format!("verify.moments.{name}"),
    };
    let catalogue = catalogue_with(defaults.clone(), &declared, &keys)?;
    let own_order = matches!(order, Some(Moment::Groups(_)));
    let order = match order {
        Some(Moment::Groups(groups)) => groups,
        _ => default_land.clone(),
    };
    let run_elsewhere: BTreeSet<String> = others
        .iter()
        .flat_map(|other| match other {
            Moment::Groups(groups) => groups.as_slice(),
            Moment::Default => default_land.as_slice(),
        })
        .flatten()
        .cloned()
        .collect();
    let Resolved { groups, warnings } = resolve(
        &defaults,
        &catalogue,
        &declared,
        &order,
        &run_elsewhere,
        &keys,
        name == LAND,
    )?;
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
