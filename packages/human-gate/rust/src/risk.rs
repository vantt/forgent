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
