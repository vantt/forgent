//! Test selection integration tests (added in phase 8), and the guard that keeps the core of test selection and
//! verify free of any one language.

#[cfg(unix)]
use crate::declared_adapter::{said, Project};
#[cfg(unix)]
use crate::support::{both, git, keep_list, settings, strings, temp, write};
#[cfg(unix)]
use fgos_coding::test::adapter::Unit;
#[cfg(unix)]
use fgos_coding::test::depmap;
#[cfg(unix)]
use fgos_coding::test::fingerprint::{Stand, WorkTree};
#[cfg(unix)]
use fgos_coding::test::plan::{plan, PlanInput, PlanOutcome, Scope};
#[cfg(unix)]
use fgos_coding::test::store::{self, RunRow, UnitRow, UnitStatus};
#[cfg(unix)]
use fgos_host_runtime::verify_contract::TestIdentity;
#[cfg(unix)]
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

/// The names of languages and of their tools, as whole words of a source.
const WORDS: [&str; 18] = [
    "rust",
    "cargo",
    "rustc",
    "rustfmt",
    "clippy",
    "nextest",
    "libtest",
    "sccache",
    "node",
    "nodejs",
    "npm",
    "javascript",
    "typescript",
    "mjs",
    "cjs",
    "python",
    "pytest",
    "golang",
];

/// The lower-cased words of `text`, split at every mark, `_` and case boundary.
fn words(text: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut lower = false;
    for c in text.chars() {
        if !c.is_alphanumeric() || (lower && c.is_uppercase()) {
            out.push(String::new());
        }
        lower = c.is_lowercase();
        if c.is_alphanumeric() {
            out.last_mut().unwrap().extend(c.to_lowercase());
        }
    }
    out
}

/// Every source of the core, relative to `src/`: the test selection without its adapters, and the verify beside it.
fn core_sources(src: &Path) -> Vec<String> {
    let mut out: Vec<String> = [
        "branch_point.rs",
        "checks.rs",
        "cli.rs",
        "settings.rs",
        "verify.rs",
    ]
    .map(str::to_owned)
    .to_vec();
    for entry in fs::read_dir(src.join("test")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if entry.file_type().unwrap().is_file() {
            out.push(format!("test/{name}"));
        } else {
            assert_eq!(
                name, "adapters",
                "a new directory of the core: read it here"
            );
        }
    }
    out.sort();
    out
}

#[test]
fn core_is_language_neutral() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let named: Vec<String> = core_sources(&src)
        .into_iter()
        .filter(|file| {
            let text = fs::read_to_string(src.join(file)).unwrap();
            // A source's own unit tests are not the core.
            let code = text
                .split("#[cfg(test)]\nmod tests")
                .next()
                .unwrap_or_default();
            words(code).iter().any(|w| WORDS.contains(&w.as_str()))
        })
        .collect();
    assert!(
        named.is_empty(),
        "the core names a language or its tool: {named:?}"
    );
}

/// Three declared tests, each reading one file of its own.
#[cfg(unix)]
fn shell_project() -> Project {
    Project::new(
        "[sh, list.sh]",
        "[sh, run.sh, '{report}', '{parallel}', '{tests}']",
        "        inputs:\n          adds_numbers: [math.txt]\n          rejects_empty_input: [input.txt]\n          needs_network: ['net/**']\n",
    )
}

#[cfg(unix)]
fn plan_of(project: &Project, more: &[&str]) -> Value {
    let args: Vec<&str> = ["test", "plan", "--json"]
        .iter()
        .chain(more)
        .copied()
        .collect();
    let output = project.coding(&args);
    assert!(output.status.success(), "{}", said(&output));
    let envelope: Value = serde_json::from_slice(&output.stdout).unwrap();
    envelope["data"].clone()
}

#[cfg(unix)]
fn last_line(project: &Project) -> Value {
    let file = project.root.join(".fgos/runtime/test-affected-runs.jsonl");
    let text = fs::read_to_string(file).unwrap();
    serde_json::from_str(text.lines().last().unwrap()).unwrap()
}

#[cfg(unix)]
fn change(project: &Project, file: &str) {
    fs::write(project.root.join(file), "2\n").unwrap();
}

#[cfg(unix)]
#[test]
fn select_inputs_a_test_with_no_complete_list_runs_and_a_recorded_one_nothing_reached_is_left_out()
{
    let project = shell_project();
    change(&project, "notes.txt");
    let cold = plan_of(&project, &[]);
    assert_eq!(
        cold["adapters"]["shell"]["units"].as_array().unwrap().len(),
        3,
        "{cold}"
    );
    project.coding(&["test", "run"]);
    // The green test now has a complete list; the red and the skipped one never get one.
    let warm = plan_of(&project, &[]);
    assert_eq!(
        warm["adapters"]["shell"]["units"],
        serde_json::json!(["rejects_empty_input", "needs_network"]),
        "{warm}"
    );
    assert_eq!(
        warm["adapters"]["shell"]["left"],
        serde_json::json!(["adds_numbers"]),
        "{warm}"
    );
    assert_eq!(warm["unlisted"], serde_json::json!(["notes.txt"]), "{warm}");
    change(&project, "math.txt");
    let edited = plan_of(&project, &[]);
    let reason = edited["adapters"]["shell"]["reasons"]["adds_numbers"]
        .as_str()
        .unwrap();
    assert!(reason.contains("math.txt"), "{edited}");
}

#[cfg(unix)]
#[test]
fn both_answers_are_in_the_metrics_with_a_reason_for_every_test_and_would_skip_runs_the_test_anyway(
) {
    let project = shell_project();
    change(&project, "math.txt");
    project.coding(&["test", "run"]);
    let first = last_line(&project);
    project.coding(&["test", "run"]);
    let line = last_line(&project);
    let reasoned = |line: &Value, key: &str| -> usize {
        line[key]["shell"]
            .as_object()
            .unwrap_or_else(|| panic!("{key}: {line}"))
            .values()
            .map(|units| units.as_array().unwrap().len())
            .sum()
    };
    assert_eq!(reasoned(&first, "reasons"), 3, "{first}");
    assert_eq!(reasoned(&line, "reasons"), 3, "{line}");
    // math.txt still differs from the base, so the test that reads it is chosen and runs again.
    let run = fs::read_to_string(project.root.join("runner.log")).unwrap();
    // Every test is chosen, which the runner is told as no names at all.
    assert!(run.lines().last().unwrap().ends_with("tests="), "{run}");
    assert_eq!(first["wouldSkip"]["units"], 0, "{first}");
    assert_eq!(line["wouldSkip"]["units"], 1, "{line}");
    assert!(line["sameInputReruns"].as_u64().unwrap() >= 1, "{line}");
    assert_eq!(line["contradictions"], 0, "{line}");
    assert!(reasoned(&line, "skipAnswers") >= 1, "{line}");
    let output = project.coding(&["test", "report", "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    for key in [
        "wouldSkipShare",
        "unitMillisP50",
        "sameInputReruns",
        "contradictions",
        "limits",
    ] {
        assert!(report["data"].get(key).is_some(), "{key}: {report}");
    }
}

#[cfg(unix)]
#[test]
fn the_release_checks_and_the_nightly_full_suite_run_everything_with_base_head() {
    let project = shell_project();
    project.coding(&["test", "run"]);
    let plan = plan_of(&project, &["--base", "HEAD"]);
    assert_eq!(plan["full"], true, "{plan}");
}

#[cfg(unix)]
#[test]
fn scope_all_runs_everything_and_scope_own_chooses_as_affected_where_no_package_is_known() {
    let project = shell_project();
    project.coding(&["test", "run"]);
    change(&project, "math.txt");
    assert_eq!(plan_of(&project, &["--scope", "all"])["full"], true);
    assert_eq!(
        plan_of(&project, &["--scope", "own"])["adapters"]["shell"]["units"],
        plan_of(&project, &[])["adapters"]["shell"]["units"]
    );
}

/// A repository on `main` of a cargo workspace with the crates `a` and `b`, one test each in Node form, and `assets/`
/// that no crate holds.
#[cfg(unix)]
fn workspace() -> PathBuf {
    let root = temp("selection");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/\n");
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n",
    );
    for name in ["a", "b"] {
        write(
            &root,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        write(&root, &format!("crates/{name}/src/lib.rs"), "\n");
    }
    for file in [
        "assets/page.txt",
        "data/one.txt",
        "notes.txt",
        "test/starts.test.mjs",
        "test/reads.test.mjs",
    ] {
        write(&root, file, "1\n");
    }
    commit(&root, "base");
    git(&root, &["checkout", "-q", "-b", "work"]);
    // A recorded map that names no dependency: what it chooses is a changed test file alone.
    map_of(
        &root,
        &[("test/starts.test.mjs", &[]), ("test/reads.test.mjs", &[])],
    );
    root
}

#[cfg(unix)]
fn commit(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
}

/// Every unit of the workspace kept: each crate's library, and the two tests.
#[cfg(unix)]
fn kept_workspace(root: &Path) {
    for name in ["a", "b"] {
        keep_list(root, "rust", name, &[&format!("crates/{name}/src/")], false);
    }
    keep_list(root, "node", "test/starts.test.mjs", &["rust:a"], false);
    keep_list(root, "node", "test/reads.test.mjs", &["data/"], false);
}

#[cfg(unix)]
fn planned(root: &Path, base: &str) -> PlanOutcome {
    scoped(root, base, Scope::Affected)
}

#[cfg(unix)]
fn scoped(root: &Path, base: &str, scope: Scope) -> PlanOutcome {
    let adapters = both();
    let mut settings = settings();
    settings.tools.node_files = strings(&["test/*.test.mjs"]);
    let listed: BTreeMap<String, Vec<Unit>> = adapters
        .iter()
        .filter_map(|a| Some((a.name().to_owned(), a.list(root, &settings).unwrap()?)))
        .collect();
    plan(&PlanInput {
        root,
        main: root,
        base,
        scope,
        defer_over: f64::INFINITY,
        weights: &BTreeMap::new(),
        adapters: &adapters,
        settings: &settings,
        listed: &listed,
        named_paths: None,
        only_names: &[],
        only_ids: &[],
    })
}

#[cfg(unix)]
fn chosen(plan: &PlanOutcome, adapter: &str) -> Vec<String> {
    plan.adapter(adapter).unwrap().units.clone().unwrap()
}

#[cfg(unix)]
#[test]
fn select_inputs_a_file_outside_every_crate_built_into_one_reaches_it_and_the_node_test_that_starts_it(
) {
    let root = workspace();
    kept_workspace(&root);
    keep_list(
        &root,
        "rust",
        "rust:a",
        &["crates/a/src/lib.rs", "assets/page.txt"],
        true,
    );
    write(&root, "assets/page.txt", "2\n");
    let plan = planned(&root, "main");
    assert_eq!(chosen(&plan, "rust"), ["a"], "{plan:?}");
    assert_eq!(chosen(&plan, "node"), ["test/starts.test.mjs"], "{plan:?}");
    assert!(plan.unlisted.is_empty(), "{plan:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_recorded_list_that_no_longer_holds_selects_by_what_it_names() {
    let root = workspace();
    kept_workspace(&root);
    // It arrives with the trunk, so it is no change of this branch, and no run has recorded since.
    git(&root, &["checkout", "-q", "main"]);
    write(&root, "data/two.txt", "2\n");
    commit(&root, "added elsewhere");
    git(&root, &["checkout", "-q", "-B", "work"]);
    write(&root, "notes.txt", "2\n");
    let plan = planned(&root, "main");
    assert!(chosen(&plan, "node").is_empty(), "{plan:?}");
    assert_eq!(plan.unlisted, ["notes.txt"]);
    // What the list names still chooses.
    write(&root, "data/one.txt", "3\n");
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/reads.test.mjs"]
    );
    // Every list ever kept counts: a later one takes nothing from an earlier one.
    write(&root, "data/one.txt", "1\n");
    keep_list(&root, "node", "test/reads.test.mjs", &["notes.txt"], false);
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/reads.test.mjs"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_an_import_newer_than_a_list_reaches_its_test_when_only_the_imported_module_changes(
) {
    let root = workspace();
    write(&root, "lib/a.mjs", "export const a = 1;\n");
    write(&root, "lib/b.mjs", "\n");
    commit(&root, "modules");
    // A full run records: one test imports nothing yet, the other starts b as a script.
    kept_workspace(&root);
    keep_list(&root, "node", "test/starts.test.mjs", &["lib/b.mjs"], false);
    // The trunk then gains both imports, and no run has recorded since.
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["merge", "-q", "work"]);
    write(&root, "lib/b.mjs", "import './a.mjs';\n");
    write(&root, "test/reads.test.mjs", "import '../lib/a.mjs';\n");
    commit(&root, "imports added elsewhere");
    git(&root, &["checkout", "-q", "-B", "work"]);
    write(&root, "lib/a.mjs", "export const a = 2;\n");
    let plan = planned(&root, "main");
    assert_eq!(
        chosen(&plan, "node"),
        ["test/reads.test.mjs", "test/starts.test.mjs"],
        "{plan:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_list_recorded_on_a_clean_tree_with_an_import_joins_no_importer_for_it() {
    let root = workspace();
    write(&root, "lib/a.mjs", "export const a = 1;\n");
    write(&root, "lib/b.mjs", "import './a.mjs';\n");
    commit(&root, "modules");
    kept_workspace(&root);
    keep_list(&root, "node", "test/starts.test.mjs", &["lib/b.mjs"], false);
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["merge", "-q", "work"]);
    git(&root, &["checkout", "-q", "work"]);
    write(&root, "lib/a.mjs", "export const a = 2;\n");
    let plan = planned(&root, "main");
    assert!(chosen(&plan, "node").is_empty(), "{plan:?}");
    // A list of a tree that was no commit says nothing of the edges it saw: every importer joins.
    keep_list(&root, "node", "test/starts.test.mjs", &["lib/b.mjs"], false);
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/starts.test.mjs"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_whole_checkout_listing_is_reached_by_new_names_and_its_content_by_any_change() {
    let root = workspace();
    kept_workspace(&root);
    keep_list(&root, "node", "test/starts.test.mjs", &["./"], false);
    keep_list(&root, "node", "test/reads.test.mjs", &["**/"], false);
    write(&root, "notes.txt", "2\n");
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/reads.test.mjs"]
    );
    write(&root, "new.txt", "n\n");
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/reads.test.mjs", "test/starts.test.mjs"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_crate_with_no_list_is_chosen_as_the_crate_graph_says() {
    let root = workspace();
    // No list recorded yet: a change that is no Rust source leaves every crate out.
    write(&root, "notes.txt", "2\n");
    let cold = planned(&root, "main");
    assert!(chosen(&cold, "rust").is_empty(), "{cold:?}");
    // A file of no crate reaches the whole workspace without a list, and no crate with lists that hold.
    write(&root, "notes.txt", "1\n");
    write(&root, "crates/nobody/data.json", "{}\n");
    assert_eq!(chosen(&planned(&root, "main"), "rust"), ["a", "b"]);
    kept_workspace(&root);
    let warm = planned(&root, "main");
    assert!(chosen(&warm, "rust").is_empty(), "{warm:?}");
    assert!(chosen(&warm, "node").is_empty(), "{warm:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_documentation_tests_or_a_binary_never_recorded_keep_no_list_from_proving_a_crate_unused(
) {
    let root = workspace();
    write(
        &root,
        "crates/a/src/lib.rs",
        "/// ```\n/// assert!(true);\n/// ```\npub fn f() {}\n",
    );
    write(&root, "crates/b/tests/extra.rs", "\n");
    commit(&root, "examples and a test binary");
    kept_workspace(&root);
    // Left to the crate rule: neither runs for a change that is no Rust source.
    write(&root, "notes.txt", "2\n");
    assert!(chosen(&planned(&root, "HEAD"), "rust").is_empty());
    write(&root, "crates/nobody/data.json", "{}\n");
    assert_eq!(chosen(&planned(&root, "HEAD"), "rust"), ["a", "b"]);
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_stale_node_list_that_uses_a_crate_is_reached_where_only_a_holding_list_narrows()
{
    let root = workspace();
    let uses = ["rust:a", "data/one.txt"];
    keep_list(&root, "rust", "a", &["crates/a/src/"], false);
    keep_list(&root, "node", "test/starts.test.mjs", &uses, false);
    write(&root, "crates/nobody/data.json", "{}\n");
    let held = planned(&root, "main");
    assert!(
        !chosen(&held, "node").contains(&"test/starts.test.mjs".to_owned()),
        "{held:?}"
    );
    write(&root, "data/one.txt", "moved on\n");
    git(&root, &["add", "data/one.txt"]);
    git(&root, &["commit", "-q", "-m", "moved on"]);
    git(&root, &["branch", "-f", "main", "HEAD"]);
    let stale = planned(&root, "main");
    assert!(
        chosen(&stale, "node").contains(&"test/starts.test.mjs".to_owned()),
        "{stale:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_comparison_runs_only_the_adapters_that_own_a_red_test_and_there_only_what_holds_it() {
    let root = workspace();
    kept_workspace(&root);
    let red = fgos_coding::test::outcome::TestResult::new(
        "rust",
        "b",
        "",
        "tests::boom",
        fgos_coding::test::outcome::Status::Failed,
    );
    let run = fgos_coding::test::store::RunRow {
        tests: vec![red],
        ..Default::default()
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    fgos_coding::test::store::record(&root, &run, 30, now).unwrap();
    let adapters = both();
    let listed = BTreeMap::from([(
        "node".to_owned(),
        vec![Unit {
            name: "test/reads.test.mjs".to_owned(),
            tests: None,
        }],
    )]);
    let out = plan(&PlanInput {
        root: &root,
        main: &root,
        base: "main",
        scope: Scope::Affected,
        defer_over: 20.0,
        weights: &BTreeMap::new(),
        adapters: &adapters,
        settings: &settings(),
        listed: &listed,
        named_paths: Some(strings(&["notes.txt"])),
        only_names: &strings(&["tests::boom"]),
        only_ids: &[],
    });
    assert_eq!(chosen(&out, "rust"), ["b"], "{out:?}");
    assert!(chosen(&out, "node").is_empty(), "{out:?}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compare_at_base_runs_only_the_language_that_holds_a_red_test() {
    let root = workspace();
    kept_workspace(&root);
    let adapters = both();
    let listed = BTreeMap::from([(
        "node".to_owned(),
        vec![Unit {
            name: "test/reads.test.mjs".to_owned(),
            tests: None,
        }],
    )]);
    // No kept result names the test: its identity alone says where it is.
    let out = plan(&PlanInput {
        root: &root,
        main: &root,
        base: "main",
        scope: Scope::Affected,
        defer_over: 20.0,
        weights: &BTreeMap::new(),
        adapters: &adapters,
        settings: &settings(),
        listed: &listed,
        named_paths: Some(strings(&["notes.txt"])),
        only_names: &strings(&["tests::boom"]),
        only_ids: &[TestIdentity {
            adapter: "rust".to_owned(),
            suite: "b".to_owned(),
            classname: String::new(),
            name: "tests::boom".to_owned(),
        }],
    });
    assert_eq!(chosen(&out, "rust"), ["b"], "{out:?}");
    assert!(chosen(&out, "node").is_empty(), "{out:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_whole_run_names_each_red_the_selection_against_the_last_green_one_would_have_left_out() {
    let project = shell_project();
    // The red test turns green for the first whole run.
    let red = fs::read_to_string(project.root.join("run.sh")).unwrap();
    fs::write(
        project.root.join("run.sh"),
        red.replace("rejects_empty_input)", "none)"),
    )
    .unwrap();
    project.git(&["commit", "-q", "-am", "green"]);
    project.coding(&["test", "run", "--scope", "all"]);
    assert_eq!(last_line(&project)["green"], true);
    fs::write(project.root.join("run.sh"), &red).unwrap();
    fs::write(project.root.join("math.txt"), "2\n").unwrap();
    project.git(&[
        "commit",
        "-q",
        "-am",
        "red again, outside every declared input",
    ]);
    keep_list(
        &project.root,
        "shell",
        "rejects_empty_input",
        &["input.txt"],
        false,
    );
    let output = project.coding(&["test", "run", "--scope", "all"]);
    let line = last_line(&project);
    assert_eq!(
        line["missedReds"],
        serde_json::json!([{"adapter": "shell", "unit": "rejects_empty_input"}]),
        "{line}\n{}",
        said(&output)
    );
}

#[cfg(unix)]
#[test]
fn scope_own_runs_the_tests_of_the_changed_package_and_not_those_that_only_use_it() {
    let root = workspace();
    kept_workspace(&root);
    write(&root, "crates/a/src/lib.rs", "pub fn f() {}\n");
    assert_eq!(
        chosen(&planned(&root, "main"), "node"),
        ["test/starts.test.mjs"]
    );
    let own = scoped(&root, "main", Scope::Own);
    assert_eq!(chosen(&own, "rust"), ["a"], "{own:?}");
    assert!(chosen(&own, "node").is_empty(), "{own:?}");
    let _ = fs::remove_dir_all(&root);
}

/// The plan of the workspace against `main` with the two Node tests costing 30 CPU seconds each.
#[cfg(unix)]
fn weighted(root: &Path, defer_over: f64) -> PlanOutcome {
    let adapters = both();
    let mut settings = settings();
    settings.tools.node_files = strings(&["test/*.test.mjs"]);
    let listed: BTreeMap<String, Vec<Unit>> = adapters
        .iter()
        .filter_map(|a| Some((a.name().to_owned(), a.list(root, &settings).unwrap()?)))
        .collect();
    let weights = BTreeMap::from([
        ("test/starts.test.mjs".to_owned(), 30.0),
        ("test/reads.test.mjs".to_owned(), 30.0),
    ]);
    plan(&PlanInput {
        root,
        main: root,
        base: "main",
        scope: Scope::Affected,
        defer_over,
        weights: &weights,
        adapters: &adapters,
        settings: &settings,
        listed: &listed,
        named_paths: None,
        only_names: &[],
        only_ids: &[],
    })
}

/// The dependency map of the workspace, as a recorded run writes it.
#[cfg(unix)]
fn map_of(root: &Path, entries: &[(&str, &[&str])]) {
    let run = depmap::Recorded {
        passed: entries
            .iter()
            .map(|(unit, deps)| (unit.to_string(), strings(deps)))
            .collect(),
        ..depmap::Recorded::default()
    };
    let stored = depmap::merge(&depmap::DepMap::default(), &run, "T0", None);
    depmap::write_atomic(&root.join(depmap::DEP_MAP_PATH), &stored).unwrap();
}

#[cfg(unix)]
#[test]
fn a_test_with_no_usable_list_is_chosen_and_deferred_as_the_dependency_map_says() {
    let (starts, reads) = ("test/starts.test.mjs", "test/reads.test.mjs");
    let incomplete = |root: &Path| {
        let run = RunRow {
            units: vec![UnitRow {
                adapter: "node".to_owned(),
                unit: starts.to_owned(),
                list: Some(strings(&["elsewhere/"])),
                ..UnitRow::default()
            }],
            ..RunRow::default()
        };
        let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
        store::record(root, &run, 30, now).unwrap();
    };
    // No list, a list of everything, and one that was never complete.
    let everything = |root: &Path| keep_list(root, "node", starts, &["**"], false);
    let none = |_: &Path| {};
    let lists: [&dyn Fn(&Path); 3] = [&none, &everything, &incomplete];
    for list in lists {
        let root = workspace();
        map_of(&root, &[(starts, &["rust:a"]), (reads, &["data/"])]);
        list(&root);
        write(&root, "notes.txt", "2\n");
        let quiet = weighted(&root, 20.0);
        assert!(chosen(&quiet, "node").is_empty(), "{quiet:?}");
        write(&root, "crates/a/src/lib.rs", "pub fn f() {}\n");
        write(&root, "data/one.txt", "2\n");
        let plan = weighted(&root, 20.0);
        let node = plan.adapter("node").unwrap();
        assert_eq!(node.deferred, [reads, starts], "{plan:?}");
        let _ = fs::remove_dir_all(&root);
    }
    // A test the map has not seen runs, however heavy.
    let root = workspace();
    map_of(&root, &[(reads, &["data/"])]);
    write(&root, "notes.txt", "2\n");
    let plan = weighted(&root, 20.0);
    assert_eq!(chosen(&plan, "node"), [starts], "{plan:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_narrow_list_that_holds_leaves_out_what_the_map_names_and_a_list_adds_what_it_does_not() {
    let reads = "test/reads.test.mjs";
    let root = workspace();
    map_of(
        &root,
        &[("test/starts.test.mjs", &["rust:a"]), (reads, &["data/"])],
    );
    keep_list(&root, "node", reads, &["notes.txt"], false);
    write(&root, "data/one.txt", "2\n");
    let plan = planned(&root, "main");
    assert!(chosen(&plan, "node").is_empty(), "{plan:?}");
    // The list no longer holds: the map chooses again, and what the list names is added to it.
    write(&root, "data/one.txt", "1\n");
    write(&root, "notes.txt", "2\n");
    assert_eq!(chosen(&planned(&root, "main"), "node"), [reads]);
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_map_that_cannot_be_read_runs_everything_however_many_lists_are_kept() {
    let root = workspace();
    kept_workspace(&root);
    write(&root, "notes.txt", "2\n");
    assert!(!weighted(&root, 20.0).full);
    let path = root.join(depmap::DEP_MAP_PATH);
    for stored in [None, Some("{"), Some("{\"version\": 99}")] {
        let _ = fs::remove_file(&path);
        if let Some(text) = stored {
            fs::write(&path, text).unwrap();
        }
        let plan = weighted(&root, 20.0);
        assert!(plan.full && plan.adapters.is_empty(), "{stored:?} {plan:?}");
        let why = plan.why.unwrap();
        assert!(why.contains("dependency map"), "{why}");
    }
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_crate_with_a_list_of_everything_is_chosen_as_the_crate_graph_says() {
    let root = workspace();
    keep_list(&root, "rust", "a", &["**"], false);
    write(&root, "notes.txt", "2\n");
    let plan = planned(&root, "main");
    assert!(chosen(&plan, "rust").is_empty(), "{plan:?}");
    let _ = fs::remove_dir_all(&root);
}

/// Keeps one more result of a unit, as a run that ended that way does.
#[cfg(unix)]
fn ran(root: &Path, adapter: &str, unit: &str, status: UnitStatus) {
    let run = RunRow {
        units: vec![UnitRow {
            adapter: adapter.to_owned(),
            unit: unit.to_owned(),
            status: Some(status),
            ..UnitRow::default()
        }],
        ..RunRow::default()
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    store::record(root, &run, 30, now).unwrap();
}

#[cfg(unix)]
#[test]
fn a_heavy_unit_waits_only_while_it_was_last_green() {
    let root = workspace();
    kept_workspace(&root);
    write(&root, "crates/a/src/lib.rs", "pub fn f() {}\n");
    let heavy = "test/starts.test.mjs";
    let waits = weighted(&root, 20.0);
    assert_eq!(
        waits.adapter("node").unwrap().deferred,
        [heavy],
        "{waits:?}"
    );
    // A limit of nothing defers nothing.
    assert_eq!(chosen(&weighted(&root, 0.0), "node"), [heavy]);
    ran(&root, "node", heavy, UnitStatus::Failed);
    assert_eq!(chosen(&weighted(&root, 20.0), "node"), [heavy]);
    keep_list(&root, "node", heavy, &["rust:a"], false);
    assert!(chosen(&weighted(&root, 20.0), "node").is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_list_kept_of_a_suite_of_a_crate_that_is_no_choice_still_names_a_change() {
    let root = workspace();
    kept_workspace(&root);
    keep_list(&root, "rust", "a::needs_a_feature", &["data/"], false);
    write(&root, "data/one.txt", "2\n");
    let plan = planned(&root, "main");
    assert_eq!(chosen(&plan, "rust"), ["a"], "{plan:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn select_inputs_a_list_recorded_in_other_surroundings_does_not_hold() {
    let project = shell_project();
    project.coding(&["test", "run"]);
    change(&project, "notes.txt");
    let left = |project: &Project| plan_of(project, &[])["adapters"]["shell"]["left"].clone();
    assert_eq!(left(&project), serde_json::json!(["adds_numbers"]));
    // The runner script is in no test's inputs.
    let script = fs::read_to_string(project.root.join("run.sh")).unwrap();
    fs::write(project.root.join("run.sh"), script + "\n# changed\n").unwrap();
    assert_eq!(left(&project), serde_json::json!([]));
}

#[cfg(unix)]
#[test]
fn a_comparison_knows_an_escaped_or_leaf_name_and_asks_the_owners_before_it_runs_everything() {
    let root = workspace();
    kept_workspace(&root);
    let failed = fgos_coding::test::outcome::Status::Failed;
    let red = |suite: &str, name: &str| {
        fgos_coding::test::outcome::TestResult::new("rust", suite, "", name, failed)
    };
    let run = RunRow {
        tests: vec![red("a", "parses (x) # one"), red("b", "outer::leaf")],
        ..RunRow::default()
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    store::record(&root, &run, 30, now).unwrap();
    let compared = |names: &[&str], paths: &[&str]| {
        let adapters = both();
        plan(&PlanInput {
            root: &root,
            main: &root,
            base: "main",
            scope: Scope::Affected,
            defer_over: 20.0,
            weights: &BTreeMap::new(),
            adapters: &adapters,
            settings: &settings(),
            listed: &BTreeMap::new(),
            named_paths: Some(strings(paths)),
            only_names: &strings(names),
            only_ids: &[],
        })
    };
    let escaped = compared(&[r"parses (x) \# one"], &["notes.txt"]);
    assert_eq!(chosen(&escaped, "rust"), ["a"], "{escaped:?}");
    // A crate only the branch has would widen to everything, were the owner not known.
    let leaf = compared(&["leaf"], &["crates/new/src/lib.rs"]);
    assert!(!leaf.full, "{leaf:?}");
    assert_eq!(chosen(&leaf, "rust"), ["b"], "{leaf:?}");
    // An owner not known: the paths the branch changed choose here as they did there.
    let _ = fs::remove_dir_all(root.join(".fgos"));
    map_of(&root, &[]);
    let unknown = compared(&["who"], &["crates/b/src/lib.rs"]);
    assert_eq!(chosen(&unknown, "rust"), ["b"], "{unknown:?}");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_unit_that_was_red_runs_until_it_is_green_with_the_inputs_it_has_now() {
    let root = workspace();
    kept_workspace(&root);
    let heavy = "test/starts.test.mjs";
    write(&root, "notes.txt", "2\n");
    assert!(chosen(&weighted(&root, 20.0), "node").is_empty());
    ran(&root, "node", heavy, UnitStatus::Failed);
    // Its list still holds, and nothing reaches it.
    assert_eq!(chosen(&weighted(&root, 20.0), "node"), [heavy]);
    // Green elsewhere, with other inputs, says nothing of this checkout.
    ran(&root, "node", heavy, UnitStatus::Passed);
    assert_eq!(chosen(&weighted(&root, 20.0), "node"), [heavy]);
    keep_list(&root, "node", heavy, &["rust:a"], false);
    assert!(chosen(&weighted(&root, 20.0), "node").is_empty());
    let _ = fs::remove_dir_all(&root);
}

/// A lock of the named packages, each with the packages it links.
#[cfg(unix)]
fn lock_of(packages: &[(&str, &str, &[&str])]) -> String {
    let mut out = "version = 4\n".to_owned();
    for (name, version, deps) in packages {
        out += &format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n");
        if !deps.is_empty() {
            let deps: String = deps.iter().map(|d| format!(" \"{d}\",\n")).collect();
            out += &format!("dependencies = [\n{deps}]\n");
        }
    }
    out
}

/// [`workspace`] with a committed lock, and every unit kept with the list a run stores: a crate's group spelled out
/// by the adapter, beside the group itself.
#[cfg(unix)]
fn locked_workspace(packages: &[(&str, &str, &[&str])]) -> PathBuf {
    let root = workspace();
    git(&root, &["checkout", "-q", "main"]);
    write(&root, "Cargo.lock", &lock_of(packages));
    commit(&root, "lock");
    git(&root, &["checkout", "-q", "-B", "work"]);
    root
}

#[cfg(unix)]
fn keep_spelled_out(root: &Path) {
    let adapters = both();
    let rust = adapters.iter().find(|a| a.name() == "rust").unwrap();
    let compiled: BTreeMap<String, Vec<String>> = ["a", "b"]
        .map(|n| (format!("rust:{n}"), vec![format!("crates/{n}/src/lib.rs")]))
        .into();
    for (adapter, unit, group) in [
        ("rust", "a", "a"),
        ("rust", "b", "b"),
        ("node", "test/starts.test.mjs", "a"),
        ("node", "test/reads.test.mjs", "b"),
    ] {
        let mut list = vec![format!("rust:{group}")];
        list.extend(rust.expand(root, group, &compiled).unwrap());
        let list: Vec<&str> = list.iter().map(String::as_str).collect();
        keep_list(root, adapter, unit, &list, false);
    }
}

#[cfg(unix)]
#[test]
fn rust_adapter_a_changed_lock_selects_in_the_plan_only_what_the_dependency_reach_says() {
    let packages: [(&str, &str, &[&str]); 4] = [
        ("a", "0.1.0", &[]),
        ("b", "0.1.0", &[]),
        ("external", "1.0.0", &[]),
        ("other", "1.0.0", &[]),
    ];
    let relinked = |at: usize| {
        let mut out = packages;
        out[at].2 = &["other"];
        lock_of(&out)
    };
    let mut upgraded = packages;
    upgraded[2].1 = "1.1.0";
    let root = locked_workspace(&packages);
    let picked = |lock: &str| {
        write(&root, "Cargo.lock", lock);
        let plan = planned(&root, "main");
        (chosen(&plan, "rust"), chosen(&plan, "node"))
    };
    let none = || (Vec::new(), Vec::new());
    let of_a = || (strings(&["a"]), strings(&["test/starts.test.mjs"]));
    let both_tests = || strings(&["test/reads.test.mjs", "test/starts.test.mjs"]);

    // No list kept yet: only the reach of the lock speaks, and no node test has a list to name a crate.
    assert_eq!(picked(&relinked(2)), none(), "a link no crate reaches");
    assert_eq!(picked(&relinked(0)).0, ["a"], "a relinked crate");

    write(&root, "Cargo.lock", &lock_of(&packages));
    keep_spelled_out(&root);
    assert_eq!(picked(&relinked(2)), none(), "a link no crate reaches");
    assert_eq!(picked(&relinked(0)), of_a(), "a relinked crate");

    for doubt in [
        lock_of(&upgraded),
        "not a lock\n".to_owned(),
        lock_of(&packages).replace("version = 4", "version = 9"),
    ] {
        let (rust, node) = picked(&doubt);
        assert_eq!(
            (rust, node),
            (strings(&["a", "b"]), both_tests()),
            "{doubt}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn rust_adapter_a_crate_at_the_workspace_root_is_chosen_for_a_change_of_its_files() {
    let root = temp("selection-root-crate");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/\n");
    write(
        &root,
        "Cargo.toml",
        "[package]\nname = \"solo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    for file in ["src/lib.rs", "tests/t.rs", "data/read-by-a-test.txt"] {
        write(&root, file, "\n");
    }
    commit(&root, "base");
    git(&root, &["checkout", "-q", "-b", "work"]);
    for file in ["src/lib.rs", "tests/t.rs", "data/read-by-a-test.txt"] {
        write(&root, file, "// changed\n");
        assert_eq!(chosen(&planned(&root, "main"), "rust"), ["solo"], "{file}");
        write(&root, file, "\n");
    }
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn rust_adapter_a_crate_at_the_workspace_root_only_adds_to_what_member_crates_select() {
    let root = temp("selection-root-members");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/\n");
    let package = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
    };
    write(
        &root,
        "Cargo.toml",
        &format!(
            "{}[workspace]\nmembers = [\"crates/a\", \"packages/p/rust\", \"packages/q/rust\"]\n",
            package("solo")
        ),
    );
    write(&root, "src/lib.rs", "\n");
    for (dir, manifest) in [
        ("crates/a", package("a")),
        ("packages/p/rust", package("p")),
        (
            "packages/q/rust",
            package("q") + "[dependencies]\np = { path = \"../../p/rust\" }\n",
        ),
    ] {
        write(&root, &format!("{dir}/Cargo.toml"), &manifest);
        write(&root, &format!("{dir}/src/lib.rs"), "\n");
    }
    commit(&root, "base");
    git(&root, &["checkout", "-q", "-b", "work"]);
    for (file, expected) in [
        // Beside a member crate, in its package: that crate and what links it, and the root.
        ("packages/p/contracts/x.json", &["p", "q", "solo"][..]),
        // Under a folder of crates and of none of them: any of them may embed it.
        ("crates/shared/x.json", &["a", "p", "q", "solo"][..]),
        // In a member crate: nothing is added.
        ("packages/p/rust/src/lib.rs", &["p", "q"][..]),
    ] {
        let before = fs::read_to_string(root.join(file)).ok();
        write(&root, file, "// changed\n");
        assert_eq!(chosen(&planned(&root, "main"), "rust"), expected, "{file}");
        match before {
            Some(text) => write(&root, file, &text),
            None => fs::remove_file(root.join(file)).unwrap(),
        }
    }
    let _ = fs::remove_dir_all(&root);
}

/// Keeps a run in which `unit` of `adapter` was red.
#[cfg(unix)]
fn keep_red(root: &Path, adapter: &str, unit: &str) {
    let row = UnitRow {
        adapter: adapter.to_owned(),
        unit: unit.to_owned(),
        status: Some(UnitStatus::Failed),
        ..UnitRow::default()
    };
    let run = RunRow {
        units: vec![row],
        ..RunRow::default()
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    store::record(root, &run, 30, now).unwrap();
}

#[cfg(unix)]
#[test]
fn rust_adapter_a_green_on_another_lock_is_no_proof_of_the_same_inputs() {
    let old: [(&str, &str, &[&str]); 3] = [
        ("a", "0.1.0", &[]),
        ("b", "0.1.0", &[]),
        ("external", "1.0.0", &[]),
    ];
    let mut new = old;
    new[2].1 = "1.1.0";
    let root = locked_workspace(&new);
    let adapters = both();
    let rust = adapters.iter().find(|a| a.name() == "rust").unwrap();
    let compiled = BTreeMap::from([("rust:a".to_owned(), Vec::new())]);
    let inputs = rust.expand(&root, "a", &compiled).unwrap();
    let digest = || {
        let stand = Stand::read(&root).unwrap();
        WorkTree::read(&root, &stand, &[])
            .unwrap()
            .digest(&inputs)
            .unwrap()
    };
    let on_new = digest();
    write(&root, "Cargo.lock", &lock_of(&old));
    assert_ne!(digest(), on_new, "the fingerprint of the same sources");

    // Red on the new lock, then green on the old one, as another branch would have it.
    keep_red(&root, "rust", "a");
    keep_red(&root, "node", "test/starts.test.mjs");
    keep_spelled_out(&root);
    write(&root, "Cargo.lock", &lock_of(&new));
    write(&root, "notes.txt", "2\n");
    let plan = planned(&root, "main");
    assert_eq!(chosen(&plan, "rust"), ["a"], "{plan:?}");
    assert_eq!(chosen(&plan, "node"), ["test/starts.test.mjs"], "{plan:?}");

    // Green on the lock it was red with.
    keep_spelled_out(&root);
    let plan = planned(&root, "main");
    assert!(chosen(&plan, "rust").is_empty(), "{plan:?}");
    assert!(chosen(&plan, "node").is_empty(), "{plan:?}");
    let _ = fs::remove_dir_all(&root);
}
