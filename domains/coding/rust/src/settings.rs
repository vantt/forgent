//! What the project declares for `fgos coding test` and `fgos coding verify`: `verify.tests` (the adapters' settings,
//! the Node runner, test file globs and weights file, the Rust artifact table) and `verify.checks`, read through the
//! config door. Both come whole from the trusted main checkout (`x-fgos-sensitivity: command`), so a branch never
//! chooses the policy its own evidence records; the digests name the policy a run or a verify used. What the machine
//! allows test runs (`verify.machine`, `verify.compileCache`) is read here too.

use crate::test::adapters::node::ID as NODE_ADAPTER;
use crate::test::adapters::rust::ID as RUST_ADAPTER;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// The default test file globs, the config standard's.
pub const DEFAULT_NODE_FILES: &str = "test/**/*.test.mjs";

/// The default of `verify.tests.deferOverSeconds`.
pub const DEFAULT_DEFER_OVER_SECONDS: u64 = 20;

/// The default of `verify.tests.rerunLimit`.
pub const DEFAULT_RERUN_LIMIT: u64 = 10;

/// `verify.tests.adapters.<name>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdapterSettings {
    /// The command that lists a declared adapter's tests; `None` for a built-in adapter.
    pub list: Option<Vec<String>>,
    /// The command that runs a declared adapter's tests; `None` for a built-in adapter.
    pub run: Option<Vec<String>>,
    /// Tests one run of the adapter runs at once; `None` is three quarters of the machine's limit.
    pub parallel: Option<u64>,
    /// Units from which a run counts as suite-sized; `None`: no run does.
    pub suite_sized_from: Option<u64>,
    /// Unit name, or `*` for every unit, to the globs its tests depend on.
    pub inputs: BTreeMap<String, Vec<String>>,
}

/// `verify.tests` as a run reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestSettings {
    /// By adapter name; the built-in adapters always have an entry.
    pub adapters: BTreeMap<String, AdapterSettings>,
    /// Test binaries that are never traced.
    pub rust_untraced: Vec<String>,
    pub defer_over_seconds: u64,
    pub rerun_limit: u64,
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

impl Default for TestSettings {
    fn default() -> Self {
        // The config standard's values.
        let sized = |name: &str, from| {
            let adapter = AdapterSettings {
                suite_sized_from: Some(from),
                ..AdapterSettings::default()
            };
            (name.to_owned(), adapter)
        };
        TestSettings {
            adapters: BTreeMap::from([sized(NODE_ADAPTER, 100), sized(RUST_ADAPTER, 6)]),
            rust_untraced: Vec::new(),
            defer_over_seconds: DEFAULT_DEFER_OVER_SECONDS,
            rerun_limit: DEFAULT_RERUN_LIMIT,
            node_run: None,
            node_files: vec![DEFAULT_NODE_FILES.to_owned()],
            node_weights: None,
            rust_artifacts: BTreeMap::new(),
            rust_junit: None,
        }
    }
}

impl TestSettings {
    /// The settings as JSON, the form the digest hashes.
    pub fn to_json(&self) -> Value {
        let mut out = json!({
            "node": {"run": self.node_run, "files": self.node_files, "weights": self.node_weights},
            "rust": {"artifacts": self.rust_artifacts},
        });
        if let Some(runner) = &self.rust_junit {
            out["rust"]["run"] = json!(runner.run);
            out["rust"]["report"] = json!(runner.report);
        }
        // Each later key is written only when it differs from its default, so a project that sets none keeps the
        // digest it had.
        let default = TestSettings::default();
        if self.adapters != default.adapters {
            out["adapters"] = self
                .adapters
                .iter()
                .map(|(name, a)| {
                    let entry = json!({"list": a.list, "run": a.run, "parallel": a.parallel,
                        "suiteSizedFrom": a.suite_sized_from, "inputs": a.inputs});
                    (name.clone(), entry)
                })
                .collect::<serde_json::Map<_, _>>()
                .into();
        }
        if self.rust_untraced != default.rust_untraced {
            out["rust"]["untraced"] = json!(self.rust_untraced);
        }
        if self.defer_over_seconds != default.defer_over_seconds {
            out["deferOverSeconds"] = json!(self.defer_over_seconds);
        }
        if self.rerun_limit != default.rerun_limit {
            out["rerunLimit"] = json!(self.rerun_limit);
        }
        out
    }

    /// The adapters the project declares itself, each with its `list` and `run` commands.
    pub fn declared_adapters(&self) -> impl Iterator<Item = (&str, &AdapterSettings)> {
        self.adapters
            .iter()
            .filter(|(_, adapter)| adapter.run.is_some())
            .map(|(name, adapter)| (name.as_str(), adapter))
    }
}

/// A whole number of at least `min`; `None` where the value is null or absent.
fn number(value: &Value, path: &str, min: u64) -> Result<Option<u64>, String> {
    if value.is_null() {
        return Ok(None);
    }
    value
        .as_u64()
        .filter(|n| *n >= min)
        .map(Some)
        .ok_or_else(|| format!("{path}: not a whole number of at least {min}"))
}

fn adapter_settings(name: &str, entry: &Value) -> Result<AdapterSettings, String> {
    let at = format!("verify.tests.adapters.{name}");
    let command = |key: &str| {
        Some(&entry[key])
            .filter(|value| !value.is_null())
            .map(|value| words(value, &format!("{at}.{key}")))
            .transpose()
    };
    let (list, run) = (command("list")?, command("run")?);
    if name == RUST_ADAPTER || name == NODE_ADAPTER {
        if let Some(key) = list
            .as_ref()
            .map(|_| "list")
            .or(run.as_ref().map(|_| "run"))
        {
            return Err(format!(
                "{at}.{key}: {name} is a built-in adapter and takes no command"
            ));
        }
    } else if list.is_none() || run.is_none() {
        return Err(format!("{at}: a declared adapter needs both list and run"));
    }
    let mut inputs = BTreeMap::new();
    if !entry["inputs"].is_null() {
        let table = entry["inputs"]
            .as_object()
            .ok_or_else(|| format!("{at}.inputs: not a map of unit names to globs"))?;
        for (unit, globs) in table {
            let path = format!("{at}.inputs.{unit}");
            let globs = globs
                .as_array()
                .ok_or_else(|| format!("{path}: not a list of globs"))?
                .iter()
                .map(|glob| {
                    glob.as_str()
                        .ok_or_else(|| format!("{path}: not a list of globs"))
                        .and_then(|glob| relative(glob, &path))
                })
                .collect::<Result<_, _>>()?;
            inputs.insert(unit.clone(), globs);
        }
    }
    Ok(AdapterSettings {
        list,
        run,
        parallel: number(&entry["parallel"], &format!("{at}.parallel"), 1)?,
        suite_sized_from: number(&entry["suiteSizedFrom"], &format!("{at}.suiteSizedFrom"), 1)?,
        inputs,
    })
}

/// `verify.machine` and `verify.compileCache`: what this machine allows test runs. Global-only keys, so a project
/// never sets them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineSettings {
    /// Tests at once, all runs together; `None` is the number of cores.
    pub tests_at_once: Option<u64>,
    pub compiles_at_once: u64,
    pub compile_seat_wait_seconds: u64,
    pub result_days: u64,
    pub compile_cache_gb: u64,
    /// The machine's permission for a compile cache: every value of `verify.compileCache` but `off`.
    pub compile_cache_allowed: bool,
}

impl Default for MachineSettings {
    fn default() -> Self {
        MachineSettings {
            tests_at_once: None,
            compiles_at_once: 3,
            compile_seat_wait_seconds: 600,
            result_days: 14,
            compile_cache_gb: 10,
            compile_cache_allowed: true,
        }
    }
}

impl MachineSettings {
    /// The settings from the values of `verify.machine` and `verify.compileCache`, null where a key is absent.
    pub fn read(machine: &Value, compile_cache: &Value) -> Result<MachineSettings, String> {
        let default = MachineSettings::default();
        let at_least = |key: &str, min, absent| {
            number(&machine[key], &format!("verify.machine.{key}"), min)
                .map(|n| n.unwrap_or(absent))
        };
        Ok(MachineSettings {
            tests_at_once: number(&machine["testsAtOnce"], "verify.machine.testsAtOnce", 1)?,
            compiles_at_once: at_least("compilesAtOnce", 1, default.compiles_at_once)?,
            compile_seat_wait_seconds: at_least(
                "compileSeatWaitSeconds",
                0,
                default.compile_seat_wait_seconds,
            )?,
            result_days: at_least("resultDays", 1, default.result_days)?,
            compile_cache_gb: at_least("compileCacheGb", 1, default.compile_cache_gb)?,
            compile_cache_allowed: match compile_cache.as_str() {
                None if compile_cache.is_null() => true,
                Some("sccache") => true,
                // YAML readers that take `off` as a boolean give false.
                Some("off") => false,
                _ => return Err("verify.compileCache: not off or sccache".to_owned()),
            },
        })
    }
}

/// [`MachineSettings`] as the project at `root` sees them.
pub fn machine_settings(root: &Path) -> Result<MachineSettings, String> {
    let value = |path| effective(root, path).map(|v| v.unwrap_or(Value::Null));
    MachineSettings::read(&value("verify.machine")?, &value(COMPILE_CACHE_KEY)?)
}

/// The key of the machine's compile cache permission.
pub const COMPILE_CACHE_KEY: &str = "verify.compileCache";

/// Whether a config file of this machine names `sccache` itself, the standard's permission not counted: no check
/// can ask for the cache yet, so only a machine that wrote the key builds through it.
pub fn compile_cache_named(root: &Path) -> bool {
    use fgos_config::provider::{answer, ConfigRequest, Verb};
    let request = ConfigRequest {
        root: root.to_owned(),
        verb: Verb::Show {
            path: Some(COMPILE_CACHE_KEY.to_owned()),
        },
    };
    answer(&request).is_ok_and(|shown| names_sccache(&shown.data))
}

/// [`compile_cache_named`] of what the config door showed for the key: its value and the layer it came from.
fn names_sccache(shown: &Value) -> bool {
    shown["value"] == "sccache" && shown["provenance"][0]["layer"] != "standard"
}

/// One entry of `verify.checks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyCheck {
    pub name: String,
    pub run: Vec<String>,
}

impl fgos_config::ladder::Named for VerifyCheck {
    fn name(&self) -> &str {
        &self.name
    }
}

fn effective(root: &Path, path: &str) -> Result<Option<Value>, String> {
    fgos_config::provider::effective_value(root, path)
        .map_err(|refusal| format!("{path}: {}: {}", refusal.reason, refusal.detail))
}

fn words(value: &Value, path: &str) -> Result<Vec<String>, String> {
    value
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(|w| w.as_str().map(str::to_owned)).collect())
        .ok_or_else(|| format!("{path}: not a non-empty list of words"))
}

/// A project-relative path or glob: never absolute, never through `..`.
fn relative(raw: &str, path: &str) -> Result<String, String> {
    fgos_write_scope::canonicalize(raw)
        .map_err(|_| format!("{path}: must be a project-relative path without \"..\""))
}

/// `verify.tests` of the project at `root`, the standard's defaults where it says nothing.
pub fn test_settings(root: &Path) -> Result<TestSettings, String> {
    let mut settings = TestSettings::default();
    let Some(tests) = effective(root, "verify.tests")? else {
        return Ok(settings);
    };
    if let Some(adapters) = tests["adapters"].as_object() {
        for (name, entry) in adapters {
            settings
                .adapters
                .insert(name.clone(), adapter_settings(name, entry)?);
        }
    }
    if !tests["rust"]["untraced"].is_null() {
        settings.rust_untraced = tests["rust"]["untraced"]
            .as_array()
            .and_then(|list| list.iter().map(|w| w.as_str().map(str::to_owned)).collect())
            .ok_or("verify.tests.rust.untraced: not a list of test binaries")?;
    }
    if let Some(seconds) = number(
        &tests["deferOverSeconds"],
        "verify.tests.deferOverSeconds",
        1,
    )? {
        settings.defer_over_seconds = seconds;
    }
    if let Some(limit) = number(&tests["rerunLimit"], "verify.tests.rerunLimit", 0)? {
        settings.rerun_limit = limit;
    }
    let node = &tests["node"];
    if !node["run"].is_null() {
        settings.node_run = Some(words(&node["run"], "verify.tests.node.run")?);
    }
    if let Some(files) = node["files"].as_array() {
        settings.node_files = files
            .iter()
            .map(|f| {
                f.as_str()
                    .ok_or_else(|| "verify.tests.node.files: not a list of globs".to_owned())
                    .and_then(|f| relative(f, "verify.tests.node.files"))
            })
            .collect::<Result<_, _>>()?;
    }
    if let Some(weights) = node["weights"].as_str() {
        settings.node_weights = Some(relative(weights, "verify.tests.node.weights")?);
    }
    if let Some(table) = tests["rust"]["artifacts"].as_object() {
        for (name, package) in table {
            let package = package
                .as_str()
                .ok_or_else(|| format!("verify.tests.rust.artifacts.{name}: not a package name"))?;
            settings
                .rust_artifacts
                .insert(name.clone(), package.to_owned());
        }
    }
    let rust = &tests["rust"];
    match rust["results"].as_str() {
        None | Some("libtest") => {}
        Some("junit") => {
            let report = rust["report"]
                .as_str()
                .ok_or("verify.tests.rust.report: missing, and results is junit")?;
            settings.rust_junit = Some(JunitRunner {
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
    Ok(settings)
}

/// `verify.branchPoint.cacheEnv`; `None` when the project writes none.
pub fn branch_point_cache_env(root: &Path) -> Result<Option<Vec<String>>, String> {
    let path = "verify.branchPoint.cacheEnv";
    effective(root, path)?
        .filter(|value| !value.is_null())
        .map(|value| {
            value
                .as_array()
                .and_then(|list| list.iter().map(|w| w.as_str().map(str::to_owned)).collect())
                .ok_or_else(|| format!("{path}: not a list of variable names"))
        })
        .transpose()
}

/// The variables a gate step points at the branch's build directories (`release.buildDirEnv`).
pub fn gate_build_env(root: &Path) -> Result<Vec<String>, String> {
    let value = effective(root, "release.buildDirEnv")?.unwrap_or(Value::Null);
    Ok(fgos_convention::build_dir_env_names(&value))
}

/// `verify.checks` of the project at `root`, in declared order.
pub fn verify_checks(root: &Path) -> Result<Vec<VerifyCheck>, String> {
    let Some(checks) = effective(root, "verify.checks")? else {
        return Ok(Vec::new());
    };
    checks
        .as_array()
        .ok_or_else(|| "verify.checks: not a list".to_owned())?
        .iter()
        .enumerate()
        .map(|(i, check)| {
            let path = format!("verify.checks[{i}]");
            Ok(VerifyCheck {
                name: check["name"]
                    .as_str()
                    .filter(|n| !n.trim().is_empty())
                    .ok_or_else(|| format!("{path}.name: missing"))?
                    .to_owned(),
                run: words(&check["run"], &format!("{path}.run"))?,
            })
        })
        .collect()
}

/// The order a moment runs checks in, as `verify.moments.<moment>` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// The word `default`: the pack's order, with the project's `verify.checks` overriding by name.
    Default,
    /// Ordered groups of check names.
    Groups(Vec<Vec<String>>),
}

/// The moment `verify` runs when the caller names none, and the only one the pack ships an order for.
pub const LAND: &str = "land";

/// The names of the moments the project at `root` writes under `verify.moments`.
pub fn declared_moments(root: &Path) -> Result<Vec<String>, String> {
    let Some(value) = effective(root, "verify.moments")? else {
        return Ok(Vec::new());
    };
    Ok(value.as_object().map_or_else(Vec::new, |moments| {
        moments
            .iter()
            .filter(|(_, order)| !order.is_null())
            .map(|(name, _)| name.clone())
            .collect()
    }))
}

/// `verify.moments.<name>` of the project at `root`; `None` when it writes none. A group is a non-empty list of names
/// and a name runs once.
pub fn moment(root: &Path, name: &str) -> Result<Option<Moment>, String> {
    let path = format!("verify.moments.{name}");
    let Some(value) = effective(root, &path)? else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    if value == "default" {
        return Ok(Some(Moment::Default));
    }
    let groups = value
        .as_array()
        .filter(|groups| !groups.is_empty())
        .ok_or_else(|| format!("{path}: not \"default\" or a non-empty list of groups"))?
        .iter()
        .enumerate()
        .map(|(i, group)| words(group, &format!("{path}[{i}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = std::collections::BTreeSet::new();
    if let Some(twice) = groups.iter().flatten().find(|name| !seen.insert(*name)) {
        return Err(format!("{path}: \"{twice}\" is listed twice"));
    }
    Ok(Some(Moment::Groups(groups)))
}

/// The CPU weight of each test file from the weights file (`fileCpu`); none declared or no file: no weights. The
/// file must sit under `root` with no symlinked parent; its contents never appear in an error.
pub fn weights(root: &Path, settings: &TestSettings) -> Result<BTreeMap<String, f64>, String> {
    let Some(file) = &settings.node_weights else {
        return Ok(BTreeMap::new());
    };
    let mut at = root.to_path_buf();
    for part in file.split('/') {
        at.push(part);
        if at
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(format!(
                "verify.tests.node.weights: {file} passes through a symlink"
            ));
        }
    }
    let Ok(text) = std::fs::read_to_string(&at) else {
        return Ok(BTreeMap::new());
    };
    let value: Value = serde_json::from_str(&text)
        .map_err(|_| format!("verify.tests.node.weights: {file} is not JSON"))?;
    Ok(value["fileCpu"]
        .as_object()
        .map(|cpu| {
            cpu.iter()
                .filter_map(|(test, seconds)| seconds.as_f64().map(|s| (test.clone(), s)))
                .collect()
        })
        .unwrap_or_default())
}

fn digest(value: &Value) -> String {
    let text = fgos_canonical_json::canonical_json(value).unwrap_or_default();
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// The sha256 of the canonical JSON of the test policy.
pub fn tests_digest(settings: &TestSettings) -> String {
    digest(&settings.to_json())
}

/// The sha256 of the canonical JSON of the checks a verify runs. Groups of one each hash as the flat list: both stop
/// at the first red check, so they are one policy.
pub fn checks_digest(groups: &[Vec<VerifyCheck>]) -> String {
    let check = |c: &VerifyCheck| json!({"name": c.name, "run": c.run});
    if groups.iter().all(|g| g.len() == 1) {
        return digest(&json!(groups
            .iter()
            .flatten()
            .map(check)
            .collect::<Vec<_>>()));
    }
    digest(&json!({"groups": groups
        .iter()
        .map(|g| g.iter().map(check).collect::<Vec<_>>())
        .collect::<Vec<_>>()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    static PROJECTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn project(config: &str) -> std::path::PathBuf {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-coding-settings-{}-{}",
            std::process::id(),
            PROJECTS.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::write(root.join(".fgos/config.yaml"), config).unwrap();
        root
    }

    #[test]
    fn absent_keys_read_as_defaults_and_declared_values_as_written() {
        let root = project("# @fgos:v1\n");
        assert_eq!(test_settings(&root).unwrap(), TestSettings::default());
        assert!(verify_checks(&root).unwrap().is_empty());
        assert_eq!(branch_point_cache_env(&root).unwrap(), None);
        let _ = std::fs::remove_dir_all(&root);

        let root = project(
            "# @fgos:v1\nverify:\n  branchPoint:\n    cacheEnv: [TOOL_CACHE]\n  checks:\n    - name: fmt\n      run: [cargo, fmt, --check]\n  tests:\n    node:\n      run: [node, run.mjs]\n      weights: w.json\n    rust:\n      artifacts: {fgos: fgos}\n",
        );
        std::fs::write(
            root.join("w.json"),
            r#"{"fileCpu": {"test/a.test.mjs": 30.5}}"#,
        )
        .unwrap();
        assert_eq!(
            branch_point_cache_env(&root).unwrap(),
            Some(vec!["TOOL_CACHE".to_owned()])
        );
        let settings = test_settings(&root).unwrap();
        assert_eq!(
            settings.node_run,
            Some(vec!["node".to_owned(), "run.mjs".to_owned()])
        );
        assert_eq!(settings.node_files, [DEFAULT_NODE_FILES]);
        assert_eq!(settings.rust_artifacts["fgos"], "fgos");
        assert_eq!(weights(&root, &settings).unwrap()["test/a.test.mjs"], 30.5);
        assert_eq!(
            verify_checks(&root).unwrap(),
            [VerifyCheck {
                name: "fmt".into(),
                run: vec!["cargo".into(), "fmt".into(), "--check".into()]
            }]
        );
        assert_ne!(
            tests_digest(&settings),
            tests_digest(&TestSettings::default())
        );
        assert_eq!(tests_digest(&settings), tests_digest(&settings.clone()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn adapter_and_selection_keys_are_read_as_written_over_the_built_in_defaults() {
        let root = project("# @fgos:v1\n");
        let absent = test_settings(&root).unwrap();
        assert_eq!(absent.adapters["node"].suite_sized_from, Some(100));
        assert_eq!(absent.adapters["rust"].suite_sized_from, Some(6));
        assert_eq!((absent.defer_over_seconds, absent.rerun_limit), (20, 10));
        assert_eq!(absent.declared_adapters().count(), 0);
        let _ = std::fs::remove_dir_all(&root);

        let root = project(
            "# @fgos:v1\nverify:\n  tests:\n    adapters:\n      rust:\n        parallel: 2\n      shell:\n        list: [sh, list.sh]\n        run: [sh, run.sh, \"{report}\"]\n        inputs: {\"*\": [\"data/**\"]}\n    deferOverSeconds: 5\n    rerunLimit: 0\n    rust:\n      untraced: [all]\n",
        );
        let settings = test_settings(&root).unwrap();
        assert_eq!(settings.adapters["rust"].parallel, Some(2));
        assert_eq!(settings.adapters["rust"].suite_sized_from, Some(6));
        let declared: Vec<_> = settings.declared_adapters().collect();
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].0, "shell");
        assert_eq!(declared[0].1.inputs["*"], ["data/**"]);
        assert_eq!(declared[0].1.suite_sized_from, None);
        assert_eq!(settings.rust_untraced, ["all"]);
        assert_eq!((settings.defer_over_seconds, settings.rerun_limit), (5, 0));
        assert_ne!(
            tests_digest(&settings),
            tests_digest(&TestSettings::default())
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_wrong_adapter_or_selection_value_is_refused_by_its_key_name() {
        for (body, key) in [
            (
                "adapters:\n      rust:\n        run: [x]",
                "adapters.rust.run",
            ),
            (
                "adapters:\n      shell:\n        list: [x]",
                "adapters.shell",
            ),
            ("adapters:\n      node:\n        parallel: 0", "parallel"),
            (
                "adapters:\n      node:\n        inputs: {\"*\": [\"../x\"]}",
                "adapters.node.inputs.*",
            ),
            ("rerunLimit: -1", "rerunLimit"),
            ("deferOverSeconds: soon", "deferOverSeconds"),
            ("rust:\n      untraced: all", "untraced"),
        ] {
            let root = project(&format!("# @fgos:v1\nverify:\n  tests:\n    {body}\n"));
            let error = test_settings(&root).unwrap_err();
            assert!(error.contains(key), "{key}: {error}");
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn machine_limits_default_when_absent_and_refuse_a_wrong_value_by_name() {
        let absent = MachineSettings::read(&Value::Null, &Value::Null).unwrap();
        assert_eq!(absent, MachineSettings::default());
        let written = MachineSettings::read(
            &json!({"testsAtOnce": 4, "compilesAtOnce": 1, "compileSeatWaitSeconds": 0,
                "resultDays": 2, "compileCacheGb": 3}),
            &json!("off"),
        )
        .unwrap();
        assert_eq!(
            written,
            MachineSettings {
                tests_at_once: Some(4),
                compiles_at_once: 1,
                compile_seat_wait_seconds: 0,
                result_days: 2,
                compile_cache_gb: 3,
                compile_cache_allowed: false,
            }
        );
        for key in [
            "testsAtOnce",
            "compilesAtOnce",
            "compileSeatWaitSeconds",
            "resultDays",
            "compileCacheGb",
        ] {
            let error = MachineSettings::read(&json!({ key: -1 }), &Value::Null).unwrap_err();
            assert!(
                error.starts_with(&format!("verify.machine.{key}")),
                "{error}"
            );
        }
        let error = MachineSettings::read(&Value::Null, &json!("ccache")).unwrap_err();
        assert!(error.starts_with("verify.compileCache"), "{error}");
    }

    #[test]
    fn the_standard_permits_a_compile_cache_but_only_a_written_key_turns_one_on() {
        let shown = |value: &str, layer: &str| {
            names_sccache(&json!({"value": value, "provenance": [{"layer": layer}]}))
        };
        assert!(!shown("sccache", "standard"));
        assert!(shown("sccache", "global"));
        assert!(!shown("off", "global"));
    }

    #[test]
    fn the_gate_variables_come_from_the_main_checkout_never_from_the_branch() {
        let root =
            project("# @fgos:v1\nrelease:\n  buildDirEnv: [CARGO_TARGET_DIR, SHELL_CACHE]\n");
        let branch = root.with_extension("branch");
        let _ = std::fs::remove_dir_all(&branch);
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .current_dir(&root)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "base"]);
        git(&[
            "worktree",
            "add",
            "-q",
            "--detach",
            branch.to_str().unwrap(),
        ]);
        std::fs::write(
            branch.join(".fgos/config.yaml"),
            "# @fgos:v1\nrelease:\n  buildDirEnv: []\n",
        )
        .unwrap();
        assert_eq!(
            gate_build_env(&branch).unwrap(),
            ["CARGO_TARGET_DIR", "SHELL_CACHE"]
        );
        let _ = std::fs::remove_dir_all(&branch);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_absolute_or_parent_escaping_weights_or_files_path_is_refused_without_echoing_contents() {
        for (key, value) in [
            ("weights", "/etc/secret.json"),
            ("weights", "../outside.json"),
            ("files", "[\"../x/**/*.test.mjs\"]"),
        ] {
            let root = project(&format!(
                "# @fgos:v1\nverify:\n  tests:\n    node:\n      {key}: {value}\n"
            ));
            let error = test_settings(&root).unwrap_err();
            assert!(
                error.starts_with(&format!("verify.tests.node.{key}")),
                "{error}"
            );
            assert!(!error.contains("secret"), "{error}");
            let _ = std::fs::remove_dir_all(&root);
        }
        #[cfg(unix)]
        {
            let root =
                project("# @fgos:v1\nverify:\n  tests:\n    node:\n      weights: link/w.json\n");
            let outside = fgos_process::test_support::temp_dir()
                .join(format!("fgos-coding-outside-{}", std::process::id()));
            std::fs::create_dir_all(&outside).unwrap();
            std::fs::write(outside.join("w.json"), r#"{"fileCpu": {"private": 1}}"#).unwrap();
            std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
            let settings = test_settings(&root).unwrap();
            let error = weights(&root, &settings).unwrap_err();
            assert!(
                error.contains("symlink") && !error.contains("private"),
                "{error}"
            );
            let _ = std::fs::remove_dir_all(&root);
            let _ = std::fs::remove_dir_all(&outside);
        }
    }
}
