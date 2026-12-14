//! Risk from facts: the paths an action writes or deletes, matched against the path classes of the effective config
//! (`riskPaths.classes`). Never from words. Patterns match through `fgos-write-scope`, as frames do.

use crate::frame::{path_in, RiskClass};
use serde::{Deserialize, Serialize};

/// One class of `riskPaths.classes`: a name, its risk, whether the Iron Law applies to it, and its path globs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathClass {
    pub name: String,
    pub risk: RiskClass,
    #[serde(default)]
    pub iron_law: bool,
    pub paths: Vec<String>,
}

/// One path a class matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Match {
    pub class: String,
    pub path: String,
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
        for class in classes.iter().filter(|c| path_in(path, &c.paths)) {
            risk.risk_class = risk.risk_class.max(class.risk);
            risk.iron_law |= class.iron_law;
            risk.matched.push(Match {
                class: class.name.clone(),
                path: path.clone(),
            });
        }
    }
    risk
}

/// Reads `riskPaths.classes` from an effective config value; absent or malformed reads as no class.
pub fn classes_from_config(config: &serde_json::Value) -> Vec<PathClass> {
    serde_json::from_value(config["riskPaths"]["classes"].clone()).unwrap_or_default()
}
