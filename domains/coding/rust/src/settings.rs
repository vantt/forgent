//! What the project declares for `fgos coding test` and `fgos coding verify`: `verify.tests` (the Node runner, test
//! file globs and weights file, the Rust artifact table) and `verify.checks`, read through the config door. Both come
//! whole from the trusted main checkout (`x-fgos-sensitivity: command`), so a branch never chooses the policy its
//! own evidence records; the digests name the policy a run or a verify used.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// The default test file globs, the config standard's.
pub const DEFAULT_NODE_FILES: &str = "test/**/*.test.mjs";

/// `verify.tests` as a run reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestSettings {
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
    /// Relative to the cargo target directory.
    pub report: String,
}

impl Default for TestSettings {
    fn default() -> Self {
        TestSettings {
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
        out
    }
}

/// One entry of `verify.checks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyCheck {
    pub name: String,
    pub run: Vec<String>,
    /// The path globs the check reads, for `verify.reuse`; empty: everything.
    pub reads: Vec<String>,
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

/// Whether `verify.reuse` is on.
pub fn reuse(root: &Path) -> Result<bool, String> {
    Ok(effective(root, "verify.reuse")?.is_some_and(|value| value == true))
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
                reads: match &check["reads"] {
                    Value::Null => Vec::new(),
                    globs => words(globs, &format!("{path}.reads"))?
                        .iter()
                        .map(|glob| relative(glob, &format!("{path}.reads")))
                        .collect::<Result<_, _>>()?,
                },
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
    let check = |c: &VerifyCheck| {
        let mut out = json!({"name": c.name, "run": c.run});
        // Absent stays absent: a policy that declares no reads keeps the digest it always had.
        if !c.reads.is_empty() {
            out["reads"] = json!(c.reads);
        }
        out
    };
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
        assert!(!reuse(&root).unwrap());
        let _ = std::fs::remove_dir_all(&root);

        let root = project(
            "# @fgos:v1\nverify:\n  branchPoint:\n    cacheEnv: [TOOL_CACHE]\n  reuse: true\n  checks:\n    - name: fmt\n      run: [cargo, fmt, --check]\n      reads: [\"src/**\"]\n  tests:\n    node:\n      run: [node, run.mjs]\n      weights: w.json\n    rust:\n      artifacts: {fgos: fgos}\n",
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
        assert!(reuse(&root).unwrap());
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
                run: vec!["cargo".into(), "fmt".into(), "--check".into()],
                reads: vec!["src/**".into()]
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
