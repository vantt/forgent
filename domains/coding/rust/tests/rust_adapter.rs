//! The Rust adapter: workspace crate graph over `cargo metadata --offline`, red cargo runs, compile cache,
//! JUnit runner and artifact-table checks.

use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapters::rust::{
    compile_cache_with, rust_reach, sccache_version, workspace_crates, Affected,
};
use fgos_coding::test::plan::PlanOutcome;
use fgos_coding::test::run::{
    run, ChildSpec, Hold, PressureSnapshot, RunArgs, RunPorts, Seat, RUN_METRICS_PATH,
};
use fgos_coding::test::toolchain::{toolchains, Toolchain};
use fgos_run_supervisor::machine_capacity::{inbox_dir, RunRecord};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static DIRS: AtomicUsize = AtomicUsize::new(0);

fn temp(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-rust-adapter-{label}-{}-{}",
        std::process::id(),
        DIRS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn member(root: &Path, dir: &str, name: &str, deps: &str) {
    write(
        root,
        &format!("{dir}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{deps}"),
    );
    write(root, &format!("{dir}/src/lib.rs"), "");
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn both() -> Vec<Box<dyn Toolchain>> {
    toolchains(&["rust".to_owned(), "node".to_owned()])
}

fn no_pressure() -> PressureSnapshot {
    PressureSnapshot::default()
}

fn take_inbox(root: &Path) -> Vec<RunRecord> {
    let Ok(entries) = fs::read_dir(inbox_dir(root)) else {
        return Vec::new();
    };
    entries
        .map(|entry| {
            let path = entry.unwrap().path();
            let record = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            fs::remove_file(path).unwrap();
            record
        })
        .collect()
}

fn settings() -> TestSettings {
    TestSettings {
        node_run: Some(strings(&["runner", "--flag"])),
        ..TestSettings::default()
    }
}

fn full_plan(tests: usize) -> PlanOutcome {
    let all: Vec<String> = (0..tests).map(|i| format!("test/t{i}.test.mjs")).collect();
    PlanOutcome {
        full: true,
        why: Some("no change against main: the trunk tip itself, so the whole suite".into()),
        all_tests: all,
        paths: vec![],
        map_sha: None,
        refreshed_entries: 0,
        selected: vec![],
        reasons: BTreeMap::new(),
        unmapped: vec![],
        untouched: 0,
        run: vec![],
        deferred: vec![],
        crates: None,
        rust_why: String::new(),
    }
}

fn light_plan(run: &[&str]) -> PlanOutcome {
    let mut plan = full_plan(3);
    plan.full = false;
    plan.why = None;
    plan.selected = strings(run);
    plan.run = strings(run);
    plan.reasons = run
        .iter()
        .map(|t| (t.to_string(), "the test file itself changed".to_owned()))
        .collect();
    plan.crates = Some(Affected {
        artifacts: strings(&["one"]),
        tests: strings(&["one"]),
    });
    plan
}

fn args(record: bool, rest: &[&str]) -> RunArgs {
    RunArgs {
        shared: false,
        base: "main".into(),
        only: None,
        record,
        rest: strings(rest),
        only_tests: Vec::new(),
        report: None,
    }
}

#[test]
fn a_fixture_workspace_reads_into_crates_with_deps_and_dev_deps() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-coding-cargo-ws-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/a\", \"crates/b\", \"tools/c\"]\n",
    );
    member(&root, "crates/a", "a", "");
    member(
        &root,
        "crates/b",
        "b",
        "[dependencies]\na = { path = \"../a\" }\n",
    );
    member(
        &root,
        "tools/c",
        "c",
        "[dev-dependencies]\na = { path = \"../../crates/a\" }\n",
    );
    write(&root, "crates/ws/Cargo.lock", "");

    let mut crates = workspace_crates(&root).expect("cargo metadata reads the fixture");
    crates.sort_by(|x, y| x.name.cmp(&y.name));
    let shape: Vec<(&str, &str, Vec<String>, Vec<String>)> = crates
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                c.dir.as_str(),
                c.deps.clone(),
                c.dev_deps.clone(),
            )
        })
        .collect();
    assert_eq!(
        shape,
        vec![
            ("a", "crates/a", vec![], vec![]),
            ("b", "crates/b", vec!["a".to_owned()], vec![]),
            ("c", "tools/c", vec![], vec!["a".to_owned()]),
        ]
    );

    let reach = rust_reach(
        &["crates/a/src/lib.rs".to_owned()],
        &root,
        &workspace_crates,
    );
    let affected = reach
        .crates
        .expect("a crate change is not the whole workspace");
    assert_eq!(affected.artifacts, ["a", "b"]);
    assert_eq!(affected.tests, ["a", "b", "c"]);
    assert_eq!(reach.why, "2 crate(s) rebuilt, 3 with tests to run");
    // A package root holding its own Cargo.lock is another workspace and reaches nothing.
    let other = rust_reach(
        &["crates/ws/src/main.rs".to_owned()],
        &root,
        &workspace_crates,
    );
    assert_eq!(other.crates.unwrap_or_default().tests, Vec::<String>::new());
    assert_eq!(other.why, "0 crate(s) rebuilt, 0 with tests to run");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_red_cargo_run_runs_every_binary_and_its_run_line_names_every_failed_target() {
    // No other test drives a red cargo child: the green tests cannot see whether the run line names red targets.
    let root = temp("cargo-red");
    write(&root, "Cargo.toml", "");
    let specs: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        specs.borrow_mut().push(spec.clone());
        if spec.program != "cargo" {
            return 0;
        }
        // The rerun of each named target stays red.
        let Some(copy) = &spec.stderr_copy else {
            return 101;
        };
        // What cargo writes to stderr when two binaries fail under --no-fail-fast.
        let stderr = "error: test failed, to rerun pass `-p one --lib`\n\
                      error: test failed, to rerun pass `-p one --test all`\n\
                      error: 2 targets failed:\n    `-p one --lib`\n    `-p one --test all`\n";
        fs::write(copy, stderr).unwrap();
        101
    };
    let queue = |seat: Seat| -> Result<Hold, String> {
        assert_ne!(seat, Seat::Suite, "a light run takes only a build seat");
        Ok(Box::new(()))
    };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    assert_eq!(
        run(&light_plan(&[]), &args(false, &[]), &settings(), &ports),
        Ok(101)
    );
    let cargo = specs.borrow()[0].clone();
    assert_eq!(cargo.program, "cargo");
    assert_eq!(cargo.args, ["test", "--no-fail-fast", "-p", "one"]);
    let line: Value = serde_json::from_str(
        fs::read_to_string(root.join(RUN_METRICS_PATH))
            .unwrap()
            .lines()
            .last()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(line["cargoStatus"], 101);
    // Facts that cannot be read are null, never 0, and a red cargo run is no standard run.
    assert_eq!(
        line["pressure"],
        serde_json::json!({"disk": null, "memory": null, "cpu": null})
    );
    assert_eq!(
        line["agents"],
        serde_json::json!({"start": null, "end": null})
    );
    let records = take_inbox(&root);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(
        (records[0].pressure.disk, records[0].agents.start),
        (None, None)
    );
    assert!(!records[0].standard);
    assert_eq!(
        line["cargoFailedTargets"],
        serde_json::json!(["-p one --lib", "-p one --test all"])
    );
    assert!(
        !cargo.stderr_copy.unwrap().exists(),
        "the stderr copy is scratch, removed after the run"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn recording_without_an_artifact_table_in_a_cargo_workspace_is_refused() {
    let root = temp("no-artifacts");
    write(&root, "Cargo.toml", "");
    let spawn = |_: &ChildSpec| -> i32 { panic!("no child may start") };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let refusal = run(
        &light_plan(&["test/t1.test.mjs"]),
        &args(true, &[]),
        &settings(),
        &ports,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "artifacts-undeclared");
    let _ = fs::remove_dir_all(&root);
}

/// The opt-in compile cache's gate: a missing or pre-0.21 sccache counts as absent; a usable one gets a user-only
/// cache directory, a server started without `SCCACHE_BASEDIRS` of its own (a base set on the server would win over
/// each build's own checkout, measured in phase 7), and a cargo env that strips the build's checkout.
#[cfg(unix)]
#[test]
fn the_compile_cache_needs_sccache_0_21_and_starts_a_user_only_server_without_bases() {
    assert_eq!(sccache_version("sccache 0.21.0\n"), Some([0, 21, 0]));
    assert_eq!(sccache_version("sccache 0.10.0"), Some([0, 10, 0]));
    assert_eq!(sccache_version("sccache 1.2.3-beta"), Some([1, 2, 3]));
    assert_eq!(sccache_version("sccache"), None);
    assert_eq!(sccache_version("sccache x.y"), None);

    let at = temp("sccache");
    let fake = |version: &str| {
        let bin = at.join(format!("sccache-{version}"));
        let log = at.join(format!("calls-{version}.txt"));
        let script = format!(
            "#!/bin/sh\necho \"$1 basedirs=${{SCCACHE_BASEDIRS-unset}} idle=$SCCACHE_IDLE_TIMEOUT\" >> {}\n\
             case \"$1\" in --version) echo \"sccache {version}\";; esac\nexit 0\n",
            log.display()
        );
        fgos_process::test_support::install_script(&bin, script.as_bytes());
        (bin, log)
    };
    let (root, main) = (at.join("wt"), at.join("main"));
    for old in ["0.20.9", "0.10.0"] {
        let (bin, log) = fake(old);
        let refused = compile_cache_with(&bin, &at.join("dir-old"), &root, &main).unwrap_err();
        assert!(refused.contains("older than 0.21.0"), "{refused}");
        assert_eq!(
            fs::read_to_string(&log).unwrap().lines().count(),
            1,
            "only --version ran"
        );
        assert!(!at.join("dir-old").exists());
    }

    let (bin, log) = fake("0.21.0");
    let dir = at.join("cache-dir");
    let cache = compile_cache_with(&bin, &dir, &root, &main).unwrap();
    assert_eq!(cache.version, "0.21.0");
    let env: BTreeMap<String, String> = cache.env.into_iter().collect();
    assert_eq!(env["RUSTC_WRAPPER"], bin.display().to_string());
    assert_eq!(env["CARGO_INCREMENTAL"], "0");
    assert_eq!(
        env["SCCACHE_BASEDIRS"],
        format!("{}:{}", root.display(), main.display())
    );
    assert_eq!(env["SCCACHE_DIR"], dir.join("cache").display().to_string());
    assert_eq!(
        env["SCCACHE_SERVER_UDS"],
        dir.join("server.sock").display().to_string()
    );
    assert_eq!(env["SCCACHE_IGNORE_SERVER_IO_ERROR"], "1");
    let idle: u64 = env["SCCACHE_IDLE_TIMEOUT"].parse().unwrap();
    assert!(idle > 0, "the server always exits when idle");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700,
        "the cache directory and its socket are the user's own"
    );
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        format!(
            "--version basedirs=unset idle=\n--start-server basedirs=unset idle={idle}\n\
             --show-stats basedirs=unset idle={idle}\n"
        )
    );
}

#[test]
fn a_junit_runner_is_counted_from_its_report_reruns_the_failed_names_once_and_leaves_doctests_to_cargo(
) {
    let root = temp("junit-runner");
    write(&root, "Cargo.toml", "[workspace]\n");
    let report = root.join("junit.xml");
    let settings = TestSettings {
        rust_junit: Some(fgos_coding::settings::JunitRunner {
            run: strings(&["fake-runner", "run"]),
            report: report.display().to_string(),
        }),
        ..TestSettings::default()
    };
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let mut call = vec![spec.program.clone()];
        call.extend(spec.args.clone());
        calls.borrow_mut().push(call);
        if spec.program != "fake-runner" {
            return 0;
        }
        let again = spec.args.iter().any(|a| a == "--exact");
        let red = if again { "" } else { "<failure/>" };
        fs::write(
            &report,
            format!("<testsuite><testcase name=\"m::t\">{red}</testcase></testsuite>"),
        )
        .unwrap();
        if again {
            0
        } else {
            100
        }
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    assert_eq!(
        run(&full_plan(0), &args(false, &[]), &settings, &ports),
        Ok(0),
        "green on the second run is flaky, not red"
    );
    assert_eq!(
        *calls.borrow(),
        [
            strings(&["fake-runner", "run", "--workspace"]),
            strings(&["fake-runner", "run", "--workspace", "--", "--exact", "m::t"]),
            strings(&["cargo", "test", "--no-fail-fast", "--doc", "--workspace"]),
        ]
    );
    let _ = fs::remove_dir_all(&root);
}
