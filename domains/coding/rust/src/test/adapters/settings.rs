//! The settings of the built-in adapters under `verify.tests.<name>`, and what only their tools know of the machine's
//! settings.

use super::{node, rust};
use crate::settings::{relative, words};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Each built-in adapter with the units from which its run is suite-sized by default.
pub(crate) const BUILT_IN: [(&str, u64); 2] = [(node::ID, 100), (rust::ID, 6)];

/// The default test file globs, the config standard's.
pub const DEFAULT_NODE_FILES: &str = "test/**/*.test.mjs";

const WEIGHTS_KEY: &str = "verify.tests.node.weights";

/// The settings of the built-in adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSettings {
    /// Test binaries that are never traced.
    pub rust_untraced: Vec<String>,
    pub node_run: Option<Vec<String>>,
    pub node_files: Vec<String>,
    pub node_weights: Option<String>,
    pub rust_artifacts: BTreeMap<String, String>,
    /// The Rust test runner and the JUnit file it writes; `None` is `cargo test`, read from its own lines.
    pub rust_junit: Option<JunitRunner>,
}

/// A Rust runner that reports in a JUnit XML file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JunitRunner {
    pub run: Vec<String>,
    /// Relative to the project root: nextest writes under `<root>/target`, wherever cargo builds.
    pub report: String,
}

impl Default for ToolSettings {
    fn default() -> Self {
        ToolSettings {
            rust_untraced: Vec::new(),
            node_run: None,
            node_files: vec![DEFAULT_NODE_FILES.to_owned()],
            node_weights: None,
            rust_artifacts: BTreeMap::new(),
            rust_junit: None,
        }
    }
}

impl ToolSettings {
    /// The part of the test policy's JSON, the form the digest hashes, that these settings are.
    pub(crate) fn to_json(&self) -> Value {
        let mut out = json!({
            "node": {"run": self.node_run, "files": self.node_files, "weights": self.node_weights},
            "rust": {"artifacts": self.rust_artifacts},
        });
        if let Some(runner) = &self.rust_junit {
            out["rust"]["run"] = json!(runner.run);
            out["rust"]["report"] = json!(runner.report);
        }
        // Written only when set, so a project that sets none keeps the digest it had.
        if !self.rust_untraced.is_empty() {
            out["rust"]["untraced"] = json!(self.rust_untraced);
        }
        out
    }

    /// Reads them out of the project's `verify.tests`.
    pub(crate) fn read(&mut self, tests: &Value) -> Result<(), String> {
        let rust = &tests["rust"];
        if !rust["untraced"].is_null() {
            self.rust_untraced = rust["untraced"]
                .as_array()
                .and_then(|list| list.iter().map(|w| w.as_str().map(str::to_owned)).collect())
                .ok_or("verify.tests.rust.untraced: not a list of test binaries")?;
        }
        let node = &tests["node"];
        if !node["run"].is_null() {
            self.node_run = Some(words(&node["run"], "verify.tests.node.run")?);
        }
        if let Some(files) = node["files"].as_array() {
            self.node_files = files
                .iter()
                .map(|f| {
                    f.as_str()
                        .ok_or_else(|| "verify.tests.node.files: not a list of globs".to_owned())
                        .and_then(|f| relative(f, "verify.tests.node.files"))
                })
                .collect::<Result<_, _>>()?;
        }
        if let Some(weights) = node["weights"].as_str() {
            self.node_weights = Some(relative(weights, WEIGHTS_KEY)?);
        }
        if let Some(table) = rust["artifacts"].as_object() {
            for (name, package) in table {
                let package = package.as_str().ok_or_else(|| {
                    format!("verify.tests.rust.artifacts.{name}: not a package name")
                })?;
                self.rust_artifacts.insert(name.clone(), package.to_owned());
            }
        }
        match rust["results"].as_str() {
            None | Some("libtest") => {}
            Some("junit") => {
                let report = rust["report"]
                    .as_str()
                    .ok_or("verify.tests.rust.report: missing, and results is junit")?;
                self.rust_junit = Some(JunitRunner {
                    run: words(&rust["run"], "verify.tests.rust.run")?,
                    report: relative(report, "verify.tests.rust.report")?,
                });
            }
            Some(other) => {
                return Err(format!(
                    "verify.tests.rust.results: {other} is not libtest or junit"
                ))
            }
        }
        Ok(())
    }

    /// The file of the tests' CPU weights and the key that names it.
    pub(crate) fn weights(&self) -> Option<(&'static str, &str)> {
        self.node_weights.as_deref().map(|file| (WEIGHTS_KEY, file))
    }
}

/// Whether the machine's `verify.compileCache` allows a compile cache.
pub(crate) fn compile_cache_allowed(value: &Value) -> Result<bool, String> {
    match value.as_str() {
        None if value.is_null() => Ok(true),
        Some("sccache") => Ok(true),
        // YAML readers that take `off` as a boolean give false.
        Some("off") => Ok(false),
        _ => Err("verify.compileCache: not off or sccache".to_owned()),
    }
}
