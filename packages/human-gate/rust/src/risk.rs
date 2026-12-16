//! Risk from facts: the paths an action writes or deletes, matched against the path classes of the effective config
//! (`riskPaths.classes`). Never from words. Patterns match through `fgos-write-scope`, as frames do.

use crate::frame::{path_in, RiskClass};
use serde::{Deserialize, Serialize};

/// One class of `riskPaths.classes`: its name (the map key), its risk, whether the Iron Law applies to it, and its
/// path globs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathClass {
    #[serde(default)]
    pub name: String,
    pub risk: RiskClass,
    #[serde(default)]
    pub iron_law: bool,
    pub patterns: Vec<String>,
}

/// One path a class matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub class: String,
    pub path: String,
    /// The class has `ironLaw: true`.
    pub iron_law: bool,
}

/// The risk of a set of paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Risk {
    /// The highest risk of every class that matched a path; `low` when none matched.
    pub risk_class: RiskClass,
    pub matched: Vec<Match>,
    /// A class with `ironLaw: true` matched a path.
    pub iron_law: bool,
}

/// The value of `ironLaw.level` that lets a change the Iron Law covers through with a warning. Any other value, or
/// none, asks: the permissive level is the one that lets such a change land unproven, so it is never a fallback.
pub const IRON_LAW_WARN: &str = "warn";

/// What the Iron Law says of a change: a failing test must precede a change to a path of a class with
/// `ironLaw: true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IronLaw {
    /// No changed path is in such a class.
    Clear,
    /// The caller gave its word that the failing test came first.
    Acknowledged,
    /// The level is `warn`: the change goes on, and the caller is told.
    Warned,
    /// The change waits for the caller's word.
    Refused,
}

/// The Iron Law's verdict on a change of `risk` at the project's `ironLaw.level`, given whether the caller
/// acknowledged it. The caller's word is read first, then the level.
pub fn iron_law(risk: &Risk, level: Option<&str>, acknowledged: bool) -> IronLaw {
    if !risk.iron_law {
        IronLaw::Clear
    } else if acknowledged {
        IronLaw::Acknowledged
    } else if level == Some(IRON_LAW_WARN) {
        IronLaw::Warned
    } else {
        IronLaw::Refused
    }
}

impl Risk {
    /// What tripped the Iron Law, as every refusal and warning words it: the `ironLaw: true` classes that matched
    /// and the paths they matched.
    pub fn iron_law_matches(&self) -> String {
        let mut classes: Vec<&str> = Vec::new();
        let mut paths: Vec<&str> = Vec::new();
        for matched in self.matched.iter().filter(|m| m.iron_law) {
            if !classes.contains(&matched.class.as_str()) {
                classes.push(&matched.class);
            }
            if !paths.contains(&matched.path.as_str()) {
                paths.push(&matched.path);
            }
        }
        format!(
            "Matched classes: [{}]; matched paths: [{}].",
            classes.join(", "),
            paths.join(", ")
        )
    }
}

/// The risk of `paths` under `classes`. High wins over medium over low; an empty table is all `low`.
pub fn risk_of(paths: &[String], classes: &[PathClass]) -> Risk {
    let mut risk = Risk {
        risk_class: RiskClass::Low,
        matched: Vec::new(),
        iron_law: false,
    };
    for path in paths {
        for class in classes.iter().filter(|c| path_in(path, &c.patterns)) {
            risk.risk_class = risk.risk_class.max(class.risk);
            risk.iron_law |= class.iron_law;
            risk.matched.push(Match {
                class: class.name.clone(),
                path: path.clone(),
                iron_law: class.iron_law,
            });
        }
    }
    risk
}

/// Reads `riskPaths.classes` (a map of class name to class) from an effective config value, in key order. A class
/// switched off with `null`, or one that is malformed, is no class; an absent or malformed table is none.
pub fn classes_from_config(config: &serde_json::Value) -> Vec<PathClass> {
    let Some(table) = config["riskPaths"]["classes"].as_object() else {
        return Vec::new();
    };
    table
        .iter()
        .filter_map(|(name, value)| {
            let class: PathClass = serde_json::from_value(value.clone()).ok()?;
            Some(PathClass {
                name: name.clone(),
                ..class
            })
        })
        .collect()
}
