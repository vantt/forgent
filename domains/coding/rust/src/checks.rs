//! What a verify checks and in which order. The checks and the default order per language are pack data
//! (`domains/coding/checks.yaml`, embedded); the project's `verify.checks` overrides a default by name or adds a
//! check, and `verify.moments.<moment>` says the order: ordered groups of check names. The caller names the moment;
//! the pack ships an order for each of `after-unit`, `after-phase`, `before-land` and `before-release`.
//!
//! A project that writes no `verify.moments.before-land` keeps the older reading of `verify.checks`: a non-empty list
//! is the whole run, one check after the other, and an empty one is the pack's default order.

use crate::settings::{Moment, VerifyCheck, BEFORE_LAND, LAND, MOMENTS};
use crate::test::adapter::{self, project_languages, registry};
use fgos_config::ladder::{catalogue_with, resolve, Keys, Resolved};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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

/// The moments a project's configuration offers: those of the pack and those it writes.
#[derive(Debug, Default)]
pub struct Moments<'a> {
    /// The moment the caller asked for.
    pub name: &'a str,
    /// Its order, `None` when the project writes none.
    pub order: Option<Moment>,
    /// The order is written under the old name `land`, so a refusal and a warning name that key.
    pub old_key: bool,
    /// The orders of the other moments it writes, so a check they run is not reported as run by none.
    pub others: Vec<Moment>,
}

impl<'a> Moments<'a> {
    /// `before-land` alone, as the project writes it.
    pub fn before_land(order: Option<Moment>) -> Self {
        Moments {
            name: BEFORE_LAND,
            order,
            old_key: false,
            others: Vec::new(),
        }
    }
}

/// The default checks of `languages` and their order at each moment, each language after the one before.
fn defaults(languages: &[&str]) -> (Vec<VerifyCheck>, BTreeMap<&'static str, Vec<Vec<String>>>) {
    let data = fgos_yaml_doc::parse(
        DEFAULTS.as_bytes(),
        fgos_yaml_doc::Profile::Tool,
        "checks.yaml",
    )
    .and_then(|doc| doc.to_json())
    .expect("the embedded checks.yaml is valid");
    let mut checks = Vec::new();
    let mut moments: BTreeMap<&str, Vec<Vec<String>>> =
        MOMENTS.iter().map(|moment| (*moment, Vec::new())).collect();
    for language in languages {
        let of = &data["languages"][*language];
        for check in of["checks"].as_array().into_iter().flatten() {
            checks.push(VerifyCheck {
                name: check["name"].as_str().unwrap_or_default().to_owned(),
                run: names(&check["run"]),
            });
        }
        for (moment, order) in &mut moments {
            let groups = of["moments"][*moment].as_array().into_iter().flatten();
            order.extend(groups.map(names));
        }
    }
    (checks, moments)
}

/// The run of one moment of the project at `root`: `declared` is its `verify.checks`.
/// Refused: a moment naming a check nobody declares, a name `verify.checks` declares twice under a moment, a moment
/// the pack does not ship with no order of its own. Nothing is written into the project.
pub fn ladder(
    root: &Path,
    declared: Vec<VerifyCheck>,
    moments: Moments<'_>,
) -> Result<Ladder, String> {
    let Moments {
        name,
        order,
        old_key,
        others,
    } = moments;
    if name == BEFORE_LAND && order.is_none() && !declared.is_empty() {
        return Ok(Ladder {
            groups: one_by_one(declared),
            ..Ladder::default()
        });
    }
    if !MOMENTS.contains(&name) && !matches!(order, Some(Moment::Groups(_))) {
        return Err(format!(
            "verify.moments.{name}: not a non-empty list of groups (the pack has a default order for {} only)",
            MOMENTS.join(", ")
        ));
    }
    // The default checks are per language: the adapters a project declares add none.
    let adapters = registry(&project_languages(root)?, &Default::default());
    let (defaults, default_orders) = defaults(&adapter::names(&adapters));
    let default_of = |moment: &str| default_orders.get(moment).cloned().unwrap_or_default();
    let keys = Keys {
        checks: "verify.checks",
        moment: &format!("verify.moments.{}", if old_key { LAND } else { name }),
    };
    let catalogue = catalogue_with(defaults.clone(), &declared, &keys)?;
    let own_order = matches!(order, Some(Moment::Groups(_)));
    let order = match order {
        Some(Moment::Groups(groups)) => groups,
        _ => default_of(name),
    };
    let run_elsewhere: BTreeSet<String> = others
        .iter()
        .flat_map(|other| match other {
            Moment::Groups(groups) => groups.clone(),
            Moment::Default => default_of(BEFORE_LAND),
        })
        .flatten()
        .collect();
    // A land order is warned about what it leaves out of the pack's land order, not about the other moments' checks.
    let land: BTreeSet<String> = default_of(BEFORE_LAND).into_iter().flatten().collect();
    let of_land: Vec<VerifyCheck> = defaults
        .iter()
        .filter(|check| land.contains(&check.name))
        .cloned()
        .collect();
    let Resolved { groups, warnings } = resolve(
        &of_land,
        &catalogue,
        &declared,
        &order,
        &run_elsewhere,
        &keys,
        name == BEFORE_LAND,
    )?;
    Ok(Ladder {
        groups,
        proposals: if own_order {
            Vec::new()
        } else {
            adapters
                .iter()
                .filter_map(|a| a.lint_proposal(root))
                .collect()
        },
        warnings,
    })
}
