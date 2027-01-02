//! The Rust adapter: workspace crate graph over `cargo metadata --offline`, red cargo runs, compile cache,
//! JUnit runner, artifact-table checks and the reds no named test explains.

use crate::support::{
    adapters, args, both, full_plan, light_plan, no_pressure, recording, settings, strings, temp,
};
use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapter::{Adapters, Choice, Inputs, Reached, RunOutcome, RunRequest};
use fgos_coding::test::adapters::rust::{
    compile_cache_with, rust_reach, rust_reach_from, sccache_version, strace_usable,
    workspace_crates, Crate,
};
use fgos_coding::test::changes::{collect_changed, Change};
use fgos_coding::test::outcome::Status;
use fgos_coding::test::run::{run, ChildSpec, Hold, RunPorts, Seat, RUN_METRICS_PATH};
use fgos_coding::test::seats::TestSeats;
use fgos_coding::test::select::{why_chosen, Changed, Facts};
use fgos_coding::test::store::{self, STORE_PATH};
use fgos_run_supervisor::machine_capacity::{inbox_dir, RunRecord};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
        seats: &TestSeats::off(),
        adapters: &both(),
    };
    assert_eq!(
        run(&light_plan(&[]), &args(&[]), &settings(), &ports),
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
fn a_red_cargo_run_writes_the_failing_names_with_their_binary_on_the_report_line() {
    // The run line names targets only; no other test reads the names the verify report gets.
    let root = temp("cargo-names");
    write(&root, "Cargo.toml", "");
    let spawn = |spec: &ChildSpec| {
        if spec.program != "cargo" {
            return 0;
        }
        if let Some(copy) = &spec.stderr_copy {
            fs::write(
                copy,
                "error: test failed, to rerun pass `-p one --test all`\n",
            )
            .unwrap();
        }
        if let Some(copy) = &spec.stdout_copy {
            fs::write(
                copy,
                "test m::red ... FAILED\ntest result: FAILED. 1 passed; 1 failed;\n",
            )
            .unwrap();
        }
        101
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let report = root.join("report");
    let mut asked = args(&[]);
    asked.report = Some(report.clone());
    assert_eq!(run(&light_plan(&[]), &asked, &settings(), &ports), Ok(101));
    let line: Value = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(line["testsRun"], 2);
    assert_eq!(
        line["failing"],
        serde_json::json!([{"adapter": "rust", "suite": "one::all", "classname": "", "name": "m::red"}])
    );
    assert_eq!(line["namesAreWholeFailure"], true);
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
        let refused = compile_cache_with(&bin, &at.join("dir-old"), &root, &main, 10).unwrap_err();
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
    let cache = compile_cache_with(&bin, &dir, &root, &main, 10).unwrap();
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
    if !lists_with_nextest() {
        return;
    }
    let root = listed_one("junit-runner");
    let report = root.join("junit.xml");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(&["cargo", "nextest", "run"]),
                report: "junit.xml".into(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let mut call = vec![spec.program.clone()];
        call.extend(spec.args.clone());
        calls.borrow_mut().push(call);
        if !spec.args.iter().any(|a| a == "nextest") {
            return 0;
        }
        let again = spec.args.iter().any(|a| a == "--exact");
        let red = if again { "" } else { "<failure/>" };
        fs::write(
            &report,
            format!(
                "<testsuite><testcase name=\"m::t\" classname=\"one\">{red}</testcase></testsuite>"
            ),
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    assert_eq!(
        run(&full_plan(0), &args(&[]), &settings, &ports),
        Ok(0),
        "green on the second run is flaky, not red"
    );
    // Nextest is handed the number of tests at once.
    let threads = format!(
        "--test-threads={}",
        TestSeats::off().wanted("rust", &settings)
    );
    assert_eq!(
        *calls.borrow(),
        [
            strings(&[
                "cargo",
                "nextest",
                "run",
                &threads,
                "--no-fail-fast",
                "--workspace"
            ]),
            strings(&[
                "cargo",
                "nextest",
                "run",
                &threads,
                "--no-fail-fast",
                "--workspace",
                "--",
                "--exact",
                "m::t"
            ]),
            strings(&["cargo", "test", "--no-fail-fast", "--doc", "--workspace"]),
        ]
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn outcomes_a_junit_runner_that_contradicts_its_report_is_not_green() {
    // Exit 0 over a failing case; a red whose second run exits 0 and ran nothing; a failure outside every case.
    let red = "<testcase name=\"m::t\"><failure/></testcase>";
    let hook = "<testcase name=\"m::t\"/><error message=\"after all\"/>";
    for (first, cases_first) in [(0, red), (100, red), (0, hook)] {
        let root = temp("junit-contradicts");
        write(&root, "Cargo.toml", "[workspace]\n");
        let report = root.join("junit.xml");
        let settings = TestSettings {
            tools: fgos_coding::settings::ToolSettings {
                rust_junit: Some(fgos_coding::settings::JunitRunner {
                    run: strings(&["fake-runner", "run"]),
                    report: report.display().to_string(),
                }),
                ..Default::default()
            },
            ..TestSettings::default()
        };
        let spawn = |spec: &ChildSpec| {
            if spec.program != "fake-runner" {
                return 0;
            }
            let rerun = spec.args.iter().any(|a| a == "--exact");
            let cases = if rerun { "" } else { cases_first };
            fs::write(&report, format!("<testsuite>{cases}</testsuite>")).unwrap();
            if rerun {
                0
            } else {
                first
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
            seats: &TestSeats::off(),
            adapters: &adapters(&["rust"]),
        };
        let status = run(&full_plan(0), &args(&[]), &settings, &ports).unwrap();
        assert_ne!(status, 0, "first exit {first}: {cases_first}");
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn result_store_a_rust_run_keeps_each_binary_list_and_what_each_crate_was_compiled_from() {
    if !traces() {
        return;
    }
    let (root, id) = fixture("kept");
    member(&root, "crates/base", &format!("{id}-base"), "");
    write(
        &root,
        "crates/base/src/lib.rs",
        "pub fn one() -> u8 { 1 }\n",
    );
    member(
        &root,
        "crates/top",
        &id,
        &format!("[dependencies]\n{id}-base = {{ path = \"../base\" }}\n"),
    );
    let lib = format!(
        "#[test]\nfn one() {{ assert_eq!({}_base::one(), 1); }}\n",
        id.replace('-', "_")
    );
    write(&root, "crates/top/src/lib.rs", &lib);
    // A lock file the run would write is an input that changed under it.
    let locked = std::process::Command::new(env!("CARGO"))
        .args(["generate-lockfile", "--offline", "-q"])
        .current_dir(&root)
        .status()
        .unwrap();
    assert!(locked.success());
    commit(&root);
    assert_eq!(run_real(&root, &TestSettings::default(), &[]).0, 0);
    let kept = store::kept(&root, Some("rust")).unwrap();
    let unit = kept.iter().find(|k| k.unit == id).unwrap();
    assert!(unit.complete && unit.fingerprint.is_some(), "{unit:?}");
    let inputs = unit.inputs.as_ref().unwrap();
    assert!(
        inputs.contains(&"crates/base/src/".to_owned()),
        "{inputs:?}"
    );
    let compiled = store::compiled(&root).unwrap();
    assert!(
        compiled[&format!("rust:{id}-base")].contains(&"crates/base/src/lib.rs".to_owned()),
        "{compiled:?}"
    );
}

/// Whether the machine has `cargo nextest`; says so when it does not.
fn lists_with_nextest() -> bool {
    let there = std::process::Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !there {
        eprintln!("this test needs cargo nextest; it proves nothing here");
    }
    there
}

#[test]
fn outcomes_a_built_rust_test_that_a_junit_report_does_not_answer_makes_the_run_red() {
    if !lists_with_nextest() {
        return;
    }
    let (root, id) = fixture("unanswered");
    member(&root, "crates/m", &id, "");
    write(
        &root,
        "crates/m/src/lib.rs",
        "#[test]\nfn one() {}\n#[test]\nfn two() {}\n#[test]\n#[ignore]\nfn off() {}\n",
    );
    write(&root, ".config/nextest.toml", NEXTEST_JUNIT);
    commit(&root);
    let report = root.join("junit.xml");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(&["cargo", "nextest", "run"]),
                report: report.display().to_string(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    // The report answers for `one` only, and the runner is green.
    let spawn = |spec: &ChildSpec| {
        if spec.args.iter().any(|a| a == "nextest") {
            let case = format!("<testcase name=\"one\" classname=\"{id}\"/>");
            fs::write(
                &report,
                format!("<testsuite name=\"{id}\">{case}</testsuite>"),
            )
            .unwrap();
        }
        0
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let line_file = root.join("report-line");
    let mut asked = args(&[]);
    asked.report = Some(line_file.clone());
    let status = run(&full_plan(0), &asked, &settings, &ports).unwrap();
    let line: Value = serde_json::from_str(&fs::read_to_string(&line_file).unwrap()).unwrap();
    assert_ne!(status, 0, "{line}");
    assert_eq!(
        line["missing"],
        serde_json::json!([{"adapter": "rust", "suite": id, "classname": "", "name": "two"}]),
        "{line}"
    );
}

#[test]
fn result_store_the_trace_runner_hashes_a_binary_once_a_run() {
    use std::os::unix::fs::PermissionsExt;
    if !traces() {
        return;
    }
    let dir = temp("runner-sums");
    fs::create_dir_all(dir.join("bin")).unwrap();
    let builds = dir.join("builds");
    fs::write(&builds, "abc\n").unwrap();
    fs::create_dir_all(dir.join("logs")).unwrap();
    let asked = dir.join("asked");
    // A `sha256sum` that counts its calls.
    let stub = format!("#!/bin/sh\necho x >>'{}'\necho 'abc  -'\n", asked.display());
    fs::write(dir.join("bin/sha256sum"), stub).unwrap();
    fs::set_permissions(dir.join("bin/sha256sum"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/test/adapters/rust/strace-runner.sh");
    // nextest starts a binary once for every test in it.
    for _ in 0..3 {
        let mut command = std::process::Command::new("bash");
        // What a traced run of this suite tells its own binaries is not what this one is told.
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("FGOS_STRACE_") {
                command.env_remove(name);
            }
        }
        let status = command
            .arg(&script)
            .arg("/bin/true")
            .envs([
                ("PATH", path.as_str()),
                ("FGOS_STRACE_UNTRACED_BUILDS", builds.to_str().unwrap()),
                ("FGOS_STRACE_LOG_DIR", dir.join("logs").to_str().unwrap()),
            ])
            .status()
            .unwrap();
        assert!(status.success());
    }
    assert_eq!(fs::read_to_string(&asked).unwrap(), "x\n");
    let _ = fs::remove_dir_all(&dir);
}

/// What a fake cargo or JUnit runner does on its first call and on the doctests.
struct Red {
    junit: bool,
    /// The declared JUnit runner may be nextest (an alias behind cargo, so nothing probes it), not another program.
    nextest: bool,
    first: i32,
    cargo_said: String,
    doctest: (i32, &'static str),
}

/// A crate `one` at a fresh root, holding the test `m::t`: what `cargo nextest list` answers for it.
fn listed_one(label: &str) -> PathBuf {
    let root = temp(label);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    member(&root, "crates/m", "one", "");
    write(
        &root,
        "crates/m/src/lib.rs",
        "mod m {\n    #[test]\n    fn t() {}\n}\n",
    );
    write(&root, ".config/nextest.toml", NEXTEST_JUNIT);
    root
}

/// The exit and the report line of one red run through the Rust adapter whose rerun of `m::t` is green.
fn line_of_red(red: Red) -> (i32, Value) {
    let root = match red.nextest {
        true => listed_one("cargo-listed"),
        false => {
            let root = temp("cargo-unexplained");
            write(&root, "Cargo.toml", "[workspace]\n");
            root
        }
    };
    let junit = root.join("junit.xml");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: red.junit.then(|| fgos_coding::settings::JunitRunner {
                run: if red.nextest {
                    strings(&["cargo", "nextest", "run"])
                } else {
                    strings(&["fake-runner", "run"])
                },
                report: junit.display().to_string(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let calls = RefCell::new(0);
    let spawn = |spec: &ChildSpec| {
        if spec.args.iter().any(|a| a == "--doc") {
            let (status, printed) = red.doctest;
            fs::write(spec.stdout_copy.as_ref().unwrap(), printed).unwrap();
            if status != 0 {
                let said = "error: test failed, to rerun pass `-p one --doc`";
                fs::write(spec.stderr_copy.as_ref().unwrap(), said).unwrap();
            }
            return status;
        }
        *calls.borrow_mut() += 1;
        let again = *calls.borrow() > 1;
        if red.junit {
            let failure = if again { "" } else { "<failure/>" };
            let case = format!("<testcase name=\"m::t\" classname=\"one\">{failure}</testcase>");
            fs::write(&junit, format!("<testsuite>{case}</testsuite>")).unwrap();
        } else if !again {
            fs::write(spec.stderr_copy.as_ref().unwrap(), &red.cargo_said).unwrap();
            let printed = "test m::t ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\n";
            fs::write(spec.stdout_copy.as_ref().unwrap(), printed).unwrap();
        }
        if again {
            0
        } else {
            red.first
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let report = root.join("report");
    let mut asked = args(&[]);
    asked.report = Some(report.clone());
    let status = run(&full_plan(0), &asked, &settings, &ports).unwrap();
    let line = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    let _ = fs::remove_dir_all(&root);
    (status, line)
}

#[test]
fn a_killed_child_or_an_unexplained_exit_stays_red_after_a_green_rerun_of_the_named_failures() {
    let target = "error: test failed, to rerun pass `-p one --lib`\n";
    let died = format!("{target}  process didn't exit successfully: `x` (signal: 6, SIGABRT)\n");
    let quiet = (0, "test result: ok. 1 passed;\n");
    let of = |junit, first, cargo_said: &str| {
        line_of_red(Red {
            junit,
            nextest: false,
            first,
            cargo_said: cargo_said.to_owned(),
            doctest: quiet,
        })
    };
    for (junit, first, said) in [
        (false, 137, target),
        (false, 101, died.as_str()),
        (true, 137, ""),
    ] {
        let (status, line) = of(junit, first, said);
        assert_eq!(status, first, "junit {junit}");
        assert_eq!(line["namesAreWholeFailure"], false, "{line}");
    }
    // The same run with an exit the named test explains is flaky, and green.
    let (status, line) = of(false, 101, target);
    assert_eq!(status, 0);
    // Libtest names no passing test, so what is missing is not known.
    assert_eq!(line["missingJudged"], false, "{line}");
}

#[test]
fn a_named_red_explains_any_exit_up_to_125_of_a_junit_runner_and_only_100_of_nextest() {
    if !lists_with_nextest() {
        return;
    }
    let of = |nextest, first| {
        line_of_red(Red {
            junit: true,
            nextest,
            first,
            cargo_said: String::new(),
            doctest: (0, "test result: ok. 1 passed;\n"),
        })
    };
    // Another runner than nextest gives no list of its tests, so a green second run clears nothing of it; the named
    // test is still the whole red of an exit up to 125.
    for first in [1, 125, 126, 137] {
        let (status, line) = of(false, first);
        assert_eq!(status, first);
        assert_eq!(line["namesAreWholeFailure"], false, "{line}");
    }
    assert_eq!(of(true, 100).0, 0);
    assert_eq!(of(true, 101).0, 101);
}

#[test]
fn red_doctests_do_not_replace_the_exit_code_of_a_runner_that_is_already_red() {
    let (status, _) = line_of_red(Red {
        junit: true,
        nextest: false,
        first: 137,
        cargo_said: String::new(),
        doctest: (
            101,
            "test src/lib.rs - a (line 1) ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\n",
        ),
    });
    assert_eq!(status, 137);
}

#[test]
fn a_flaky_junit_run_still_says_whether_its_red_doctests_are_named() {
    if !lists_with_nextest() {
        return;
    }
    let of = |printed| {
        line_of_red(Red {
            junit: true,
            nextest: true,
            first: 100,
            cargo_said: String::new(),
            doctest: (101, printed),
        })
    };
    let (status, line) =
        of("test src/lib.rs - a (line 1) ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\n");
    assert_eq!(status, 101);
    assert_eq!(line["namesAreWholeFailure"], true, "{line}");
    assert_eq!(line["failing"][0]["suite"], "one::doc");
    let (status, line) = of("test result: FAILED. 0 passed; 1 failed;\n");
    assert_eq!(status, 101);
    assert_eq!(line["namesAreWholeFailure"], false, "{line}");
}

fn git(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn commit(root: &Path) {
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
}

/// A workspace whose package names no other test or run shares, since they may share a build directory.
fn fixture(label: &str) -> (PathBuf, String) {
    let root = temp(label);
    let id = format!("fx-{label}-{}", std::process::id());
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    write(&root, ".gitignore", "target\n.fgos\n");
    (root, id)
}

/// A real child whose output reaches only the files the run asked for: the fixtures' own cargo reds, printed into
/// this suite's output, would read as reds of the run that tests this crate.
fn quiet_child(spec: &ChildSpec) -> i32 {
    let ChildSpec {
        program,
        args,
        env: variables,
        cwd,
        stdout_copy,
        stderr_copy,
        ..
    } = spec;
    let mut command = std::process::Command::new(program);
    command.args(args).current_dir(cwd);
    for (key, value) in variables {
        command.env(key, value);
    }
    let out = command.output().unwrap();
    for (copy, bytes) in [(stdout_copy, &out.stdout), (stderr_copy, &out.stderr)] {
        if let Some(path) = copy {
            fs::write(path, bytes).unwrap();
        }
    }
    out.status.code().unwrap_or(1)
}

/// Runs every crate of the fixture through the pack's own run with real children; answers the exit and the adapters
/// that recorded.
fn run_real(root: &Path, settings: &TestSettings, only: &[&str]) -> (i32, Adapters) {
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let recorded = adapters(&["rust"]);
    let ports = RunPorts {
        spawn: &quiet_child,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.to_path_buf(),
        main: root.to_path_buf(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters: &recorded,
    };
    let mut asked = args(&[]);
    asked.record = true;
    asked.only_tests = strings(only);
    let status = run(&full_plan(0), &asked, settings, &ports).unwrap();
    (status, recorded)
}

fn known(adapters: &Adapters, unit: &str, settings: &TestSettings) -> Option<Vec<String>> {
    match adapters[0].inputs(Path::new("."), unit, settings) {
        Inputs::Known(list) => Some(list),
        Inputs::Unknown => None,
    }
}

fn traced_already() -> bool {
    fs::read_to_string("/proc/self/status").is_ok_and(|status| {
        status
            .lines()
            .filter_map(|l| l.strip_prefix("TracerPid:"))
            .any(|pid| pid.trim() != "0")
    })
}

/// Says, in the test's own output, which of the two rules it proves here.
fn traces() -> bool {
    match strace_usable() {
        Ok(()) => true,
        Err(why) => {
            eprintln!("this test needs strace ({why}); it proves the rule without a trace");
            false
        }
    }
}

#[test]
fn select_inputs_a_change_of_what_a_test_embeds_reads_lists_or_starts_chooses_it() {
    let (root, id) = fixture("inputs");
    member(&root, "crates/lib", &format!("{id}-lib"), "");
    write(
        &root,
        "crates/lib/src/lib.rs",
        "pub const EMBEDDED: &str = include_str!(\"../../../shared/embedded.txt\");\n",
    );
    write(
        &root,
        "crates/lib/build.rs",
        "fn main() { println!(\"cargo:rerun-if-changed=../../shared/build-input.txt\"); }\n",
    );
    member(&root, "crates/tool", &format!("{id}-tool"), "");
    write(
        &root,
        "crates/tool/src/main.rs",
        "fn main() { print!(\"{}\", include_str!(\"../../../shared/in-binary.txt\")); }\n",
    );
    // An integration test of its own makes cargo build the program the other crate starts.
    write(
        &root,
        "crates/tool/tests/smoke.rs",
        "#[test]\nfn built() {}\n",
    );
    member(
        &root,
        "crates/user",
        &format!("{id}-user"),
        &format!("[dev-dependencies]\n{id}-lib = {{ path = \"../lib\" }}\n"),
    );
    let user = r#"use std::path::Path;
use std::process::Command;

#[test]
fn uses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(!LIB::EMBEDDED.is_empty());
    std::fs::read_to_string(root.join("data/read.txt")).unwrap();
    assert!(std::fs::read_dir(root.join("data/listed")).unwrap().count() > 0);
    assert!(!root.join("data/absent.txt").exists());
    let built = std::env::current_exe().unwrap();
    let tool = built.parent().unwrap().parent().unwrap().join("TOOL");
    assert!(Command::new(tool).output().unwrap().status.success());
    let git = Command::new("git").arg("ls-files").current_dir(root.join("tracked")).output();
    assert!(git.unwrap().status.success());
}
"#
    .replace("LIB", &format!("{id}-lib").replace('-', "_"))
    .replace("TOOL", &format!("{id}-tool"));
    write(&root, "crates/user/tests/all.rs", &user);
    for file in [
        "shared/embedded.txt",
        "shared/build-input.txt",
        "shared/in-binary.txt",
        "data/read.txt",
        "data/listed/one.txt",
        "tracked/one.txt",
        "docs/unlisted.txt",
    ] {
        write(&root, file, "x\n");
    }
    commit(&root);

    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 0);
    let unit = format!("{id}-user::all");
    if !traces() {
        assert_eq!(known(&recorded, &unit, &settings), None);
        return;
    }
    let list = known(&recorded, &unit, &settings).expect("a traced green binary has a list");
    for name in ["lib", "tool", "user"] {
        assert!(list.contains(&format!("rust:{id}-{name}")), "{list:?}");
    }
    let kept = BTreeMap::from([(
        unit.clone(),
        vec![store::KeptList {
            unit: unit.clone(),
            entries: list,
            inputs: None,
            digest: None,
            complete: true,
            surroundings: None,
            run: 1,
            commit: None,
        }],
    )]);
    let choice = Choice {
        name: unit.clone(),
        kept: vec![unit.clone()],
        unprovable: false,
    };
    // Whether the list names a changed path.
    let chooses = |changes: &[Change]| {
        let changed: Vec<Changed> = changes
            .iter()
            .map(|c| Changed {
                path: c.path.clone(),
                named: c.status != "M",
            })
            .collect();
        let facts = Facts {
            changed: &changed,
            reached: &Reached::default(),
            joined: &Default::default(),
            tree: None,
            lists: &kept,
            red: &Default::default(),
            surroundings: None,
            covers_without_list: true,
            lists_on_request: true,
            map: None,
        };
        why_chosen("rust", &choice, &facts).is_some_and(|why| why.text.starts_with("reads "))
    };
    for changed in [
        "shared/embedded.txt",
        "shared/build-input.txt",
        "shared/in-binary.txt",
        "data/read.txt",
        "data/absent.txt",
        "data/listed/two.txt",
        "crates/tool/src/main.rs",
    ] {
        assert!(
            chooses(&[Change::new(changed, "M", "committed")]),
            "{changed}"
        );
    }
    assert!(!chooses(&[Change::new(
        "docs/unlisted.txt",
        "M",
        "committed"
    )]));

    // Neither edit is committed: the change is read from the working tree.
    write(&root, "data/read.txt", "edited\n");
    assert!(chooses(&collect_changed(&root, "main").unwrap().changes));
    git(&root, &["checkout", "-q", "data/read.txt"]);
    write(&root, "tracked/new.txt", "x\n");
    assert!(chooses(&collect_changed(&root, "main").unwrap().changes));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_of_a_green_unfiltered_run_only_when_the_run_asks() {
    let (root, id) = fixture("records");
    member(&root, "crates/pure", &id, "");
    write(&root, "crates/pure/src/lib.rs", "#[test]\nfn adds() {}\n");
    let settings = TestSettings::default();

    // A run that does not ask keeps what each crate was compiled from, which its build alone says, and no list of
    // what a test read.
    let unasked = outcome_of(&root, &settings, false);
    assert_eq!(unasked.0.status, 0);
    assert_eq!(known(&unasked.1, &id, &settings), None);
    assert!(known(&unasked.1, &format!("rust:{id}"), &settings).is_some());

    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 0);
    let list = known(&recorded, &id, &settings).expect("a list from a recording run");
    assert!(
        list.contains(&"crates/pure/src/lib.rs".to_owned()),
        "{list:?}"
    );
    assert!(list.contains(&format!("rust:{id}")), "{list:?}");

    // A run narrowed to some tests is not a list of all the binary reads.
    let (_, filtered) = run_real(&root, &settings, &["adds"]);
    assert_eq!(known(&filtered, &id, &settings), None);

    // Declared globs add to a known list and never make an unknown one known.
    let mut declared = settings.clone();
    declared
        .adapters
        .get_mut("rust")
        .unwrap()
        .inputs
        .insert("*".to_owned(), strings(&["data/**"]));
    assert_eq!(known(&filtered, &id, &declared), None);
    let added = known(&recorded, &id, &declared).unwrap();
    for entry in ["data/**", "crates/pure/src/lib.rs"] {
        assert!(added.contains(&entry.to_owned()), "{entry}: {added:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn runtime_reads_of_a_binary_that_traces_itself_are_unknown_and_it_stays_green() {
    let (root, id) = fixture("traceme");
    member(&root, "crates/own", &id, "");
    // In a child of its own: a traced thread of the test process would wait for cargo to reap it.
    let traceme = r#"extern "C" {
    fn fork() -> i32;
    fn ptrace(request: i32, pid: i32, addr: usize, data: usize) -> i64;
    fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    fn _exit(status: i32) -> !;
}

#[test]
fn traces_itself() {
    let mut status = 0;
    unsafe {
        let child = fork();
        if child == 0 {
            _exit(i32::from(ptrace(0, 0, 0, 0) != 0));
        }
        assert_eq!(waitpid(child, &mut status, 0), child);
    }
    assert_eq!(status, 0);
}
"#;
    write(&root, "crates/own/tests/all.rs", traceme);
    write(&root, "crates/own/src/lib.rs", "#[test]\nfn adds() {}\n");
    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    // Under an outer trace the call fails whatever this run does.
    assert_eq!(status == 0, !traced_already());
    // Red under the trace and green without it, or never traced and calling a foreign function: unknown either way.
    assert_eq!(known(&recorded, &format!("{id}::all"), &settings), None);
    assert!(known(&recorded, &id, &settings).is_some());

    let mut listed = settings.clone();
    listed.tools.rust_untraced = vec![format!("{id}::lib::{}", id.replace('-', "_"))];
    let (_, recorded) = run_real(&root, &listed, &[]);
    assert_eq!(known(&recorded, &id, &listed).is_some(), !traces());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn runtime_reads_of_a_binary_red_with_and_without_the_trace_are_an_ordinary_red() {
    let (root, id) = fixture("alwaysred");
    member(&root, "crates/red", &id, "");
    write(
        &root,
        "crates/red/src/lib.rs",
        "#[test]\nfn fails() {\n    panic!();\n}\n",
    );
    let settings = TestSettings::default();
    // With the trace where there is one, then without: a project with its own runner is never traced.
    for untraceable in [false, true] {
        if untraceable {
            own_runner(&root);
        }
        let (status, recorded) = run_real(&root, &settings, &[]);
        assert_eq!(status, 101);
        assert_eq!(known(&recorded, &id, &settings), None, "{untraceable}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// A project with its own Cargo runner is never traced, so it gets the rule that holds without a trace.
#[test]
fn runtime_reads_without_a_trace_are_unknown_where_a_linked_crate_may_read_a_file() {
    let (root, id) = fixture("untraceable");
    write(
        &root,
        ".cargo/config.toml",
        "[target.'cfg(unix)']\nrunner = \"env\"\n",
    );
    member(&root, "crates/reader", &format!("{id}-reader"), "");
    write(
        &root,
        "crates/reader/src/lib.rs",
        "pub fn read(path: &str) -> bool {\n    std::fs::read(path).is_ok()\n}\n",
    );
    member(
        &root,
        "crates/user",
        &format!("{id}-user"),
        &format!("[dependencies]\n{id}-reader = {{ path = \"../reader\" }}\n"),
    );
    write(
        &root,
        "crates/user/tests/all.rs",
        "#[test]\nfn nothing() {}\n",
    );
    member(&root, "crates/pure", &format!("{id}-pure"), "");
    write(&root, "crates/pure/src/lib.rs", "#[test]\nfn adds() {}\n");
    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 0);
    assert_eq!(
        known(&recorded, &format!("{id}-user::all"), &settings),
        None
    );
    assert!(known(&recorded, &format!("{id}-pure"), &settings).is_some());
    let _ = fs::remove_dir_all(&root);
}

fn locked(packages: &[(&str, &str, &[&str])]) -> String {
    let mut out = String::new();
    for (name, version, deps) in packages {
        out.push_str(&format!(
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
        ));
        if !deps.is_empty() {
            out.push_str("dependencies = [\n");
            for dep in *deps {
                out.push_str(&format!(" \"{dep}\",\n"));
            }
            out.push_str("]\n");
        }
    }
    out
}

#[test]
fn rust_adapter_a_lock_that_only_relinks_or_a_file_of_no_crate_leaves_the_rest_of_the_workspace() {
    let krate = |name: &str, deps: &[&str]| Crate {
        name: name.to_owned(),
        dir: format!("crates/{name}"),
        deps: strings(deps),
        dev_deps: Vec::new(),
        lib: true,
        binaries: Vec::new(),
    };
    let graph = |_: &Path| {
        Ok(vec![
            krate("base", &[]),
            krate("middle", &["base"]),
            krate("top", &["middle"]),
            krate("apart", &[]),
        ])
    };
    let root = temp("lock");
    write(&root, "Cargo.toml", "[workspace]\n");
    let packages: [(&str, &str, &[&str]); 5] = [
        ("apart", "0.1.0", &[]),
        ("base", "0.1.0", &[]),
        ("external", "1.0.0", &[]),
        ("middle", "0.1.0", &["base"]),
        ("top", "0.1.0", &["middle"]),
    ];
    let before = locked(&packages);
    write(&root, "Cargo.lock", &before);
    commit(&root);
    let reach = |paths: &[&str], base| {
        rust_reach_from(&strings(paths), &root, &graph, base, &BTreeMap::new())
    };
    let tests = |paths: &[&str]| reach(paths, Some("main")).crates.map(|c| c.tests);

    // `middle` links one more package the lock already had.
    let mut relinked = packages;
    relinked[3].2 = &["base", "external"];
    write(&root, "Cargo.lock", &locked(&relinked));
    assert_eq!(tests(&["Cargo.lock"]), Some(strings(&["middle", "top"])));
    // The dependency reach of a lock needs no list to prove it; a file of no crate still does.
    assert!(!reach(&["Cargo.lock"], Some("main")).whole_without_lists);
    assert!(reach(&["crates/nobody/data.json"], Some("main")).whole_without_lists);
    assert!(!reach(&["crates/base/src/lib.rs"], Some("main")).whole_without_lists);
    assert_eq!(reach(&["Cargo.lock"], None).crates, None);

    let added = format!("{before}{}", locked(&[("more", "1.0.0", &[])]));
    for after in [before.replace("1.0.0", "1.1.0"), added] {
        write(&root, "Cargo.lock", &after);
        assert_eq!(tests(&["Cargo.lock"]), None, "{after}");
    }
    // A form this reader does not know shows nothing, so it reaches everything.
    let now = locked(&relinked);
    for after in [
        String::new(),
        "not a lock\n".to_owned(),
        format!("version = 9\n{now}"),
        format!("{now}\n[metadata]\n\"checksum external 1.0.0\" = \"0\"\n"),
        now.replace(
            "name = \"apart\"",
            "name = \"apart\"\nreplace = \"x 1.0.0\"",
        ),
        now.replace(" \"external\",\n]", " \"external\",\n"),
        now.replace(" \"external\",", " \"missing\","),
    ] {
        write(&root, "Cargo.lock", &after);
        assert_eq!(tests(&["Cargo.lock"]), None, "{after}");
    }
    write(&root, "Cargo.lock", &before);
    // A lock named as changed that this tree reads as before is another side's change.
    assert_eq!(tests(&["Cargo.lock"]), None);

    assert_eq!(tests(&["crates/README.md"]), Some(Vec::new()));
    assert_eq!(tests(&["crates/nobody/data.json"]), Some(Vec::new()));
    assert_eq!(tests(&["Cargo.toml"]), None);
    let _ = fs::remove_dir_all(&root);
}

/// Keeps every later run of `root` from being traced.
fn own_runner(root: &Path) {
    write(
        root,
        ".cargo/config.toml",
        "[target.'cfg(unix)']\nrunner = \"env\"\n",
    );
}

#[test]
fn runtime_reads_of_a_binary_that_aborts_only_under_the_trace_leave_it_green_on_the_second_run() {
    if !traces() {
        return;
    }
    let (root, id) = fixture("abort");
    member(&root, "crates/shy", &id, "");
    write(
        &root,
        "crates/shy/src/lib.rs",
        "#[test]\nfn shy() {\n    let status = std::fs::read_to_string(\"/proc/self/status\").unwrap();\n    \
         if !status.contains(\"TracerPid:\\t0\") {\n        std::process::abort();\n    }\n}\n",
    );
    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 0);
    assert_eq!(known(&recorded, &id, &settings), None);
    // The same compiled binary is remembered and run untraced the next time: green without a second run.
    let again = outcome_of(&root, &settings, true).0;
    assert_eq!(again.status, 0);
    assert!(
        again
            .results
            .iter()
            .any(|r| r.test.suite == id && r.status == Status::Passed),
        "{:?}",
        again.results
    );
    // No test is named for the death, yet the binary's green result must not read as proof. A first run is one
    // without that memory.
    // Green now, run plain: its reads are unknown, so nothing of it is ever taken for proof.
    assert_eq!(run_real(&root, &settings, &[]).0, 0);
    let kept = store::kept(&root, Some("rust")).unwrap();
    assert!(!kept.iter().any(|k| k.unit == id && k.complete), "{kept:?}");
    fs::remove_file(root.join(STORE_PATH)).unwrap();
    let outcome = outcome_of(&root, &settings, true).0;
    assert_eq!(outcome.status, 0);
    assert!(
        outcome
            .results
            .iter()
            .any(|r| r.test.suite == id && r.status == Status::Flaky),
        "{:?}",
        outcome.results
    );
    let _ = fs::remove_dir_all(&root);
}

/// What the Rust adapter itself answers for a run of every crate of `root`, and the adapter that ran it.
fn outcome_of(root: &Path, settings: &TestSettings, record: bool) -> (RunOutcome, Adapters) {
    let recorded = adapters(&["rust"]);
    let outcome = recorded[0]
        .run(&RunRequest {
            root,
            main: root,
            settings,
            units: None,
            listed: &[],
            only_tests: &[],
            rest: &[],
            queued: false,
            rerun_limit: 1,
            spawn: &quiet_child,
            pressure: &no_pressure,
            compile_cache: &|| None,
            seats: &TestSeats::off(),
            held: None,
            record,
            release_queue: None,
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.detail));
    (outcome, recorded)
}

#[test]
fn runtime_reads_of_git_are_known_only_for_a_listing_below_a_directory() {
    let (root, id) = fixture("git");
    member(&root, "crates/g", &id, "");
    write(&root, "data/one.txt", "x\n");
    write(&root, "docs/x.txt", "x\n");
    let commands: [(&str, &[&str]); 5] = [
        ("listing", &["-C", "data", "ls-files"]),
        ("show", &["show", "HEAD:docs/x.txt"]),
        (
            "tree",
            &["-C", "data", "ls-tree", "-r", "--full-tree", "HEAD"],
        ),
        ("diff", &["diff", "-C", "HEAD"]),
        ("log", &["-C", "data", "log", "--oneline"]),
    ];
    for (name, args) in commands {
        write(
            &root,
            &format!("crates/g/tests/{name}.rs"),
            &format!(
                "#[test]\nfn asks() {{\n    let root = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../..\");\n    \
                 let git = std::process::Command::new(\"git\").args({args:?}).current_dir(root).output();\n    \
                 assert!(git.unwrap().status.success());\n}}\n"
            ),
        );
    }
    commit(&root);
    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 0);
    for (name, _) in commands {
        let list = known(&recorded, &format!("{id}::{name}"), &settings);
        let listing = name == "listing" && traces();
        assert_eq!(list.is_some(), listing, "{name}: {list:?}");
        if let Some(list) = list {
            assert!(list.contains(&"data/".to_owned()), "{list:?}");
        }
    }
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn runtime_reads_are_traced_with_the_interrupt_signals_left_as_they_were() {
    let (root, id) = fixture("signals");
    member(&root, "crates/sig", &id, "");
    write(
        &root,
        "crates/sig/src/lib.rs",
        "#[test]\nfn interruptible() {\n    let status = std::fs::read_to_string(\"/proc/self/status\").unwrap();\n    \
         let ignored = status.lines().find_map(|l| l.strip_prefix(\"SigIgn:\")).unwrap();\n    \
         // SIGINT is 2 and SIGQUIT is 3.\n    \
         assert_eq!(u64::from_str_radix(ignored.trim(), 16).unwrap() & 0b110, 0);\n}\n",
    );
    if traces() {
        let settings = TestSettings::default();
        let (status, recorded) = run_real(&root, &settings, &[]);
        assert_eq!(status, 0);
        // A binary red under the trace and green on the plain second run would have no list.
        assert!(known(&recorded, &id, &settings).is_some());
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rust_adapter_a_test_target_with_its_own_harness_leaves_a_green_run_green() {
    let (root, id) = fixture("harness");
    member(&root, "crates/own", &id, "");
    write(
        &root,
        "crates/own/Cargo.toml",
        &format!(
            "[package]\nname = \"{id}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [[test]]\nname = \"own\"\nharness = false\n"
        ),
    );
    write(&root, "crates/own/src/lib.rs", "#[test]\nfn adds() {}\n");
    write(
        &root,
        "crates/own/tests/own.rs",
        "fn main() {\n    println!(\"test result: ok. 1 passed; 0 failed; 0 ignored;\");\n}\n",
    );
    let (status, _) = run_real(&root, &TestSettings::default(), &[]);
    assert_eq!(status, 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_of_each_crate_from_what_was_compiled_into_it() {
    let (root, id) = fixture("compiled");
    member(&root, "crates/lib", &id, "");
    write(
        &root,
        "crates/lib/src/lib.rs",
        "pub const EMBEDDED: &str = include_str!(\"../../../shared/embedded.txt\");\n\
         #[test]\nfn fails() {\n    panic!();\n}\n",
    );
    write(&root, "shared/embedded.txt", "x\n");
    let settings = TestSettings::default();
    // What a crate embeds is known from the build alone, so a red run does not lose it.
    let (status, recorded) = run_real(&root, &settings, &[]);
    assert_eq!(status, 101);
    let list = known(&recorded, &format!("rust:{id}"), &settings).expect("compile inputs");
    assert!(list.contains(&"shared/embedded.txt".to_owned()), "{list:?}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rust_adapter_a_run_removes_the_reports_that_ended_runs_left() {
    let (root, id) = fixture("leftovers");
    member(&root, "crates/pure", &id, "");
    write(&root, "crates/pure/src/lib.rs", "#[test]\nfn adds() {}\n");
    // No process has this id: it is over the largest one Linux gives.
    let left = [
        ".fgos/runtime/tmp/cargo-junit-4999999.xml",
        ".fgos/runtime/tmp/nextest-4999999/store.toml",
    ];
    let kept = format!(".fgos/runtime/tmp/cargo-junit-{}.xml", std::process::id());
    for file in left {
        write(&root, file, "x");
    }
    // Two days old: a fresh one may belong to a run in another process namespace.
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 60 * 60);
    for path in [left[0], left[1], ".fgos/runtime/tmp/nextest-4999999"] {
        fs::File::open(root.join(path))
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    let (status, _) = run_real(&root, &TestSettings::default(), &[]);
    assert_eq!(status, 0);
    assert!(!root.join(left[0]).exists());
    assert!(!root.join(".fgos/runtime/tmp/nextest-4999999").exists());
    assert!(
        root.join(kept).exists(),
        "the report of this run is for its caller"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rust_adapter_a_lock_that_relinks_the_root_package_reaches_it() {
    let graph = |_: &Path| {
        Ok(vec![Crate {
            name: "solo".to_owned(),
            dir: String::new(),
            deps: Vec::new(),
            dev_deps: Vec::new(),
            lib: true,
            binaries: Vec::new(),
        }])
    };
    let root = temp("rootlock");
    write(&root, "Cargo.toml", "[package]\n");
    let packages: [(&str, &str, &[&str]); 2] = [("external", "1.0.0", &[]), ("solo", "0.1.0", &[])];
    write(&root, "Cargo.lock", &locked(&packages));
    commit(&root);
    let mut relinked = packages;
    relinked[1].2 = &["external"];
    write(&root, "Cargo.lock", &locked(&relinked));
    let reach = rust_reach_from(
        &strings(&["Cargo.lock"]),
        &root,
        &graph,
        Some("main"),
        &BTreeMap::new(),
    );
    let reached = reach.crates.map(|c| c.tests);
    assert!(
        reached
            .as_ref()
            .is_none_or(|tests| tests.contains(&"solo".to_owned())),
        "{reached:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A committed fixture with one crate `id`, its `lib.rs`, a lock file, and `more` files.
fn locked_fixture(label: &str, lib: &str, more: &[(&str, &str)]) -> (PathBuf, String) {
    let (root, id) = fixture(label);
    member(&root, "crates/m", &id, "");
    write(&root, "crates/m/src/lib.rs", lib);
    for (path, text) in more {
        write(&root, path, text);
    }
    lock_and_commit(&root);
    (root, id)
}

fn lock_and_commit(root: &Path) {
    let lock = std::process::Command::new(env!("CARGO"))
        .args(["generate-lockfile", "--offline", "-q"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(lock.success());
    commit(root);
}

/// Whether a kept row of the binary `unit` after one green run holds a complete list, and that row.
fn kept_after_green(root: &Path, unit: &str, settings: &TestSettings) -> (bool, Vec<store::Kept>) {
    assert_eq!(run_real(root, settings, &[]).0, 0);
    let mut kept = store::kept(root, Some("rust")).unwrap();
    kept.retain(|k| k.unit == unit);
    (kept.iter().any(|k| k.complete), kept)
}

#[test]
fn result_store_a_declared_glob_never_makes_an_unknown_list_known() {
    if !traces() {
        return;
    }
    let lib = "#[test]\nfn t() { std::process::Command::new(\"git\").arg(\"status\")\
               .current_dir(env!(\"CARGO_MANIFEST_DIR\")).output().unwrap(); }\n";
    let (root, id) = locked_fixture("glob", lib, &[("notes.txt", "n\n")]);
    let mut settings = TestSettings::default();
    let rust = settings.adapters.entry("rust".to_owned()).or_default();
    rust.inputs.insert("*".to_owned(), strings(&["notes.txt"]));
    let (complete, rows) = kept_after_green(&root, &id, &settings);
    assert!(!complete, "{rows:?}");
}

#[test]
fn result_store_many_remembered_binaries_still_start_the_trace_runner() {
    if !traces() {
        return;
    }
    let (root, id) = locked_fixture("remembered", "#[test]\nfn t() {}\n", &[]);
    let run = store::RunRow {
        untraced: (0..3000)
            .map(|i| (id.clone(), format!("{i:064}")))
            .collect(),
        ..store::RunRow::default()
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    store::record(&root, &run, 14, now).unwrap();
    assert!(kept_after_green(&root, &id, &TestSettings::default()).0);
}

#[test]
fn result_store_a_path_dependency_outside_the_workspace_is_an_input() {
    if !traces() {
        return;
    }
    let (root, id) = fixture("vendored");
    let dep = format!("[dependencies]\n{id}-vend = {{ path = \"../../vend\" }}\n");
    member(&root, "crates/m", &id, &dep);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\nexclude = [\"vend\"]\n",
    );
    member(&root, "vend", &format!("{id}-vend"), "");
    write(&root, "vend/src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    let lib = format!(
        "#[test]\nfn t() {{ assert_eq!({}_vend::one(), 1); }}\n",
        id.replace('-', "_")
    );
    write(&root, "crates/m/src/lib.rs", &lib);
    lock_and_commit(&root);
    let (_, rows) = kept_after_green(&root, &id, &TestSettings::default());
    let vendored = "vend/src/lib.rs".to_owned();
    assert!(
        rows.iter()
            .any(|row| row.complete && row.list.contains(&vendored)),
        "{rows:?}"
    );
}

#[test]
fn result_store_a_test_that_reads_a_file_outside_the_project_has_no_complete_list() {
    if !traces() {
        return;
    }
    let outside = temp("outside").join("data");
    fs::write(&outside, "good").unwrap();
    let lib = format!(
        "#[test]\nfn t() {{ assert_eq!(std::fs::read_to_string({:?}).unwrap(), \"good\"); }}\n",
        outside.display().to_string()
    );
    let (root, id) = locked_fixture("beyond", &lib, &[]);
    std::thread::sleep(std::time::Duration::from_millis(50));
    let (complete, rows) = kept_after_green(&root, &id, &TestSettings::default());
    assert!(!complete, "{rows:?}");
}

/// A run with the JUnit runner `runner`, faked: a green report of one test `one` of the crate `id`.
fn one_of(root: &Path, id: &str, runner: &[&str]) -> (i32, Vec<String>, Vec<store::Kept>) {
    let report = root.join("junit.xml");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(runner),
                report: report.display().to_string(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let asked: RefCell<Vec<String>> = RefCell::default();
    let spawn = |spec: &ChildSpec| {
        if spec.args.iter().any(|a| a == "nextest") {
            asked.borrow_mut().extend(spec.args.clone());
            let case = format!("<testcase name=\"one\" classname=\"{id}\"/>");
            let xml = format!("<testsuite name=\"{id}\">{case}</testsuite>");
            fs::write(&report, xml).unwrap();
        }
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.to_path_buf(),
        main: root.to_path_buf(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let status = run(&full_plan(0), &args(&[]), &settings, &ports).unwrap();
    let asked = asked.borrow().clone();
    (status, asked, store::kept(root, Some("rust")).unwrap())
}

#[cfg(unix)]
#[test]
fn outcomes_nextest_is_never_left_to_stop_at_the_first_red() {
    let root = temp("no-fail-fast");
    write(&root, "Cargo.toml", "[workspace]\n");
    write(&root, ".config/nextest.toml", NEXTEST_JUNIT);
    // A stand-in the usability probe can start, so this needs no installed nextest.
    let shim = root.join("cargo-nextest");
    fgos_process::test_support::install_script(&shim, b"#!/bin/sh\nexit 0\n");
    let shim = shim.display().to_string();
    let runner = [
        shim.as_str(),
        "nextest",
        "run",
        "--fail-fast",
        "--max-fail=1",
    ];
    let (_, asked, _) = one_of(&root, "x", &runner);
    assert!(asked.iter().any(|a| a == "--no-fail-fast"), "{asked:?}");
    let stops = |a: &String| a == "--fail-fast" || a.starts_with("--max-fail");
    assert!(!asked.iter().any(stops), "{asked:?}");
}

#[test]
fn result_store_tests_the_runners_own_filter_leaves_out_leave_no_complete_list() {
    if !lists_with_nextest() || !traces() {
        return;
    }
    let lib = "#[test]\nfn one() {}\n#[test]\nfn two() {}\n";
    let junit = "[profile.default.junit]\npath = \"junit.xml\"\n";
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(&["cargo", "nextest", "run"]),
                report: "target/nextest/default/junit.xml".to_owned(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let config = ".config/nextest.toml".to_owned();
    let filter = "[profile.default]\ndefault-filter = \"not test(two)\"\n";
    for (label, filter, whole) in [("unfiltered", "", true), ("filtered", filter, false)] {
        let nextest = format!("{filter}{junit}");
        let (root, id) = locked_fixture(label, lib, &[(".config/nextest.toml", &nextest)]);
        let (complete, rows) = kept_after_green(&root, &id, &settings);
        assert_eq!(complete, whole, "{rows:?}");
        // The runner's configuration is an input of what it ran.
        let compiled = store::compiled(&root).unwrap();
        let group = &compiled[&format!("rust:{id}")];
        let kept = store::kept(&root, Some("rust")).unwrap();
        let named = |entries: &[String]| entries.contains(&config);
        assert!(
            named(group.as_slice()) || kept.iter().any(|k| k.inputs.as_deref().is_some_and(named)),
            "{kept:?}"
        );
    }
}

#[test]
fn result_store_a_cargo_profile_of_the_environment_is_part_of_the_fingerprint() {
    let (root, id) = locked_fixture("profile", "#[test]\nfn t() {}\n", &[]);
    write(
        &root,
        ".fgos/config.yaml",
        "startContext:\n  languages: [rust]\n",
    );
    let context = |debug: &str| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_fgos-coding"));
        command
            .args(["test", "run", "--record"])
            .current_dir(&root)
            .envs([
                ("FGOS_FULL_SUITE_QUEUE", "off"),
                ("CARGO_PROFILE_TEST_DEBUG", debug),
            ])
            .env_remove("FGOS_TEST_ONLY_NAMES");
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let kept = store::kept(&root, Some("rust")).unwrap();
        let row = kept.into_iter().rev().find(|k| k.unit == id).unwrap();
        row.context.unwrap()
    };
    assert_ne!(context("0"), context("1"));
}

/// The settings of a JUnit runner of these words.
fn junit_settings(runner: &[&str], report: &str) -> TestSettings {
    TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(runner),
                report: report.to_owned(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    }
}

#[test]
fn outcomes_a_green_second_run_clears_no_red_of_a_run_whose_test_list_is_not_known() {
    // Words that run nextest in ways its list cannot be taken: the run may have stopped at the first red.
    for runner in [
        &["env", "cargo", "nextest", "run"][..],
        &["cargo", "nextest", "r"],
    ] {
        let root = temp("cut-short");
        write(&root, "Cargo.toml", "[workspace]\n");
        write(&root, ".config/nextest.toml", NEXTEST_JUNIT);
        let report = root.join("junit.xml");
        let settings = junit_settings(runner, &report.display().to_string());
        let spawn = |spec: &ChildSpec| {
            if !spec.args.iter().any(|a| a == "nextest") {
                return 0;
            }
            let rerun = spec.args.iter().any(|a| a == "--exact");
            let failure = if rerun { "" } else { "<failure/>" };
            let case = format!("<testcase name=\"m::t\">{failure}</testcase>");
            fs::write(&report, format!("<testsuite>{case}</testsuite>")).unwrap();
            if rerun {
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
            seats: &TestSeats::off(),
            adapters: &adapters(&["rust"]),
        };
        let status = run(&full_plan(0), &args(&[]), &settings, &ports).unwrap();
        assert_ne!(status, 0, "{runner:?}");
        let _ = fs::remove_dir_all(&root);
    }
}

const NEXTEST_JUNIT: &str = "[profile.default.junit]\npath = \"junit.xml\"\n";

#[test]
fn outcomes_a_flaky_test_of_a_fully_listed_nextest_run_is_still_cleared() {
    if !lists_with_nextest() {
        return;
    }
    let lib = "#[test]\nfn once() {\n    let seen = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../.fgos/seen\");\n    \
               if !std::path::Path::new(seen).exists() {\n        std::fs::create_dir_all(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../.fgos\")).unwrap();\n        \
               std::fs::write(seen, \"\").unwrap();\n        panic!();\n    }\n}\n";
    let (root, _) = locked_fixture("once", lib, &[(".config/nextest.toml", NEXTEST_JUNIT)]);
    let settings = junit_settings(
        &["cargo", "nextest", "run"],
        "target/nextest/default/junit.xml",
    );
    assert_eq!(run_real(&root, &settings, &[]).0, 0);
}

#[test]
fn result_store_options_only_a_nextest_run_takes_do_not_stop_the_list() {
    if !lists_with_nextest() || !traces() {
        return;
    }
    let (root, id) = locked_fixture(
        "options",
        "#[test]\nfn one() {}\n",
        &[(".config/nextest.toml", NEXTEST_JUNIT)],
    );
    let runner = [
        "cargo",
        "nextest",
        "run",
        "--final-status-level",
        "all",
        "--no-tests",
        "pass",
    ];
    let settings = junit_settings(&runner, "target/nextest/default/junit.xml");
    let (complete, rows) = kept_after_green(&root, &id, &settings);
    assert!(complete, "{rows:?}");
}

#[test]
fn result_store_a_narrowed_run_that_dies_unnamed_spoils_only_the_units_it_ran() {
    if !traces() {
        return;
    }
    let (root, id) = fixture("asked");
    let (a, b) = (format!("{id}-a"), format!("{id}-b"));
    for (dir, name) in [("crates/a", &a), ("crates/b", &b)] {
        member(&root, dir, name, "");
        write(&root, &format!("{dir}/src/lib.rs"), "#[test]\nfn t() {}\n");
    }
    lock_and_commit(&root);
    assert_eq!(run_real(&root, &TestSettings::default(), &[]).0, 0);
    let mut plan = light_plan(&[]);
    plan.adapters[0].units = Some(vec![a.clone()]);
    let spawn = |_: &ChildSpec| 101;
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let status = run(&plan, &args(&[]), &TestSettings::default(), &ports).unwrap();
    assert_ne!(status, 0);
    let db = rusqlite::Connection::open(root.join(STORE_PATH)).unwrap();
    let spoiled = |unit: &str| -> i64 {
        db.query_row(
            "SELECT count(*) FROM units u JOIN reds r ON r.fingerprint = u.fingerprint WHERE u.unit = ?1",
            [unit],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert!(spoiled(&a) > 0);
    assert_eq!(spoiled(&b), 0);
}

#[test]
fn result_store_what_a_test_asks_of_the_machine_outside_the_project_leaves_no_complete_list() {
    if !traces() {
        return;
    }
    let outside = temp("machine").join("held");
    fs::create_dir_all(&outside).unwrap();
    let var = PathBuf::from(format!("/var/tmp/fgos-p07-{}", std::process::id()));
    fs::write(&var, "x").unwrap();
    let asks = [
        // Not there now, and it may be later.
        format!(
            "assert!(!std::path::Path::new({:?}).exists());",
            outside.join("flag")
        ),
        format!("std::fs::read_dir({outside:?}).unwrap().count();"),
        format!("std::fs::read({var:?}).unwrap();"),
        "let _ = std::fs::read(\"/etc/hostname\");".to_owned(),
    ];
    for (at, ask) in asks.iter().enumerate() {
        let lib = format!("#[test]\nfn t() {{ {ask} }}\n");
        let (root, id) = locked_fixture(&format!("asks{at}"), &lib, &[]);
        let (complete, rows) = kept_after_green(&root, &id, &TestSettings::default());
        assert!(!complete, "{ask}: {rows:?}");
    }
    let _ = fs::remove_file(&var);
}

/// The exit of a red run through a fully listed crate whose report answers only `m::t`, red first and green on the
/// second run.
fn listed_red(label: &str, lib: &str, runner: &[&str], only: &[&str]) -> i32 {
    let root = temp(label);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    member(&root, "crates/m", label, "");
    write(&root, "crates/m/src/lib.rs", lib);
    write(&root, ".config/nextest.toml", NEXTEST_JUNIT);
    let junit = root.join("junit.xml");
    let settings = junit_settings(runner, &junit.display().to_string());
    let calls = RefCell::new(0);
    let spawn = |spec: &ChildSpec| {
        if spec.args.iter().any(|a| a == "--doc") {
            return 0;
        }
        *calls.borrow_mut() += 1;
        let again = *calls.borrow() > 1;
        let failure = if again { "" } else { "<failure/>" };
        let case = format!("<testcase name=\"m::t\" classname=\"{label}\">{failure}</testcase>");
        fs::write(&junit, format!("<testsuite>{case}</testsuite>")).unwrap();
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let mut asked = args(&[]);
    asked.only_tests = strings(only);
    let status = run(&full_plan(0), &asked, &settings, &ports).unwrap();
    let _ = fs::remove_dir_all(&root);
    status
}

#[test]
fn outcomes_a_run_narrowed_by_name_clears_a_flaky_red_when_every_named_test_answered() {
    if !lists_with_nextest() {
        return;
    }
    let lib = "mod m {\n    #[test]\n    fn t() {}\n    #[test]\n    fn u() {}\n}\n";
    let runner = &["cargo", "nextest", "run"];
    assert_eq!(listed_red("narrowed-named", lib, runner, &["m::t"]), 0);
    assert_ne!(
        listed_red("narrowed-unrun", lib, runner, &["m::t", "m::u"]),
        0
    );
}

#[test]
fn outcomes_an_ignored_test_the_runner_is_told_to_run_must_answer_before_a_red_is_cleared() {
    if !lists_with_nextest() {
        return;
    }
    let lib = "mod m {\n    #[test]\n    fn t() {}\n    #[test]\n    #[ignore]\n    fn i() {}\n}\n";
    let runner = &["cargo", "nextest", "run", "--run-ignored", "all"];
    assert_ne!(listed_red("ignored-run", lib, runner, &[]), 0);
    let runner = &["cargo", "nextest", "run"];
    assert_eq!(listed_red("ignored-left", lib, runner, &[]), 0);
}

#[test]
fn a_binary_that_starts_itself_keeps_its_lists_and_those_of_the_others() {
    let (root, id) = fixture("selfstart");
    member(&root, "crates/own", &id, "");
    // The child prints its own summary inside the parent's output, and a test of the parent ends while it runs.
    let starts_itself = r#"use std::process::Command;

#[test]
fn starts_itself() {
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["child", "--exact", "--nocapture"])
        .env("FX_CHILD", "1")
        .status()
        .unwrap();
    assert!(!status.success(), "the child fails on purpose");
}

#[test]
fn child() {
    if std::env::var_os("FX_CHILD").is_some() {
        std::thread::sleep(std::time::Duration::from_millis(300));
        panic!("on purpose");
    }
}

#[test]
fn ends_meanwhile() {
    std::thread::sleep(std::time::Duration::from_millis(100));
}
"#;
    write(&root, "crates/own/tests/all.rs", starts_itself);
    write(
        &root,
        "crates/own/tests/other.rs",
        "#[test]\nfn other() {}\n",
    );
    write(&root, "crates/own/src/lib.rs", "#[test]\nfn adds() {}\n");
    let settings = TestSettings::default();
    let (status, recorded) = run_real(&root, &settings, &[]);
    // It is never a red of its own.
    assert_eq!(status, 0);
    // A run that records nothing keeps each binary's output apart all the same, so each result has its binary.
    let (unasked, _) = outcome_of(&root, &settings, false);
    assert_eq!(unasked.status, 0, "{:?}", unasked.unnamed);
    for (suite, name) in [
        (id.clone(), "adds"),
        (format!("{id}::all"), "ends_meanwhile"),
        (format!("{id}::other"), "other"),
    ] {
        assert!(
            unasked
                .results
                .iter()
                .any(|r| r.test.suite == suite && r.test.name == name),
            "{suite} {name}: {:?}",
            unasked.results
        );
    }
    if traces() {
        for unit in [id.clone(), format!("{id}::all"), format!("{id}::other")] {
            assert!(known(&recorded, &unit, &settings).is_some(), "{unit}");
        }
    }
    let _ = fs::remove_dir_all(&root);
}

/// Without a report of its own and with no way to keep the binaries' output apart, more summaries than binaries leave
/// no telling which binary printed none.
#[test]
fn outcomes_a_binary_without_a_summary_among_unmatched_ones_is_an_unnamed_red() {
    let root = listed_one("unmatched");
    // A runner of the project's own: nothing wraps the binaries.
    own_runner(&root);
    let spawn = |spec: &ChildSpec| {
        if let (Some(out), Some(err)) = (&spec.stdout_copy, &spec.stderr_copy) {
            fs::write(err, "     Running unittests src/lib.rs (deps/one-1a)\n").unwrap();
            let one = "running 1 test\ntest m::t ... ok\ntest result: ok. 1 passed; 0 failed;\n";
            fs::write(out, format!("{one}{one}")).unwrap();
        }
        0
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
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    let report = root.join("report");
    let mut asked = args(&[]);
    asked.report = Some(report.clone());
    let status = run(&full_plan(0), &asked, &TestSettings::default(), &ports).unwrap();
    assert_eq!(status, 1);
    let line: Value = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(line["namesAreWholeFailure"], false, "{line}");
    let _ = fs::remove_dir_all(&root);
}

/// Two binaries hold a test of one name; the second run shows only one of them passing.
#[test]
fn outcomes_a_second_run_marks_flaky_only_the_test_of_the_suite_it_showed_passing() {
    let root = temp("flaky-suite");
    write(&root, "Cargo.toml", "[workspace]\n");
    let report = root.join("junit.xml");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: strings(&["fake-runner", "run"]),
                report: report.display().to_string(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let spawn = |spec: &ChildSpec| {
        if spec.program != "fake-runner" {
            return 0;
        }
        let again = spec.args.iter().any(|a| a == "--exact");
        let case = |suite: &str, body: &str| {
            format!("<testcase name=\"t\" classname=\"{suite}\">{body}</testcase>")
        };
        let cases = if again {
            case("a", "")
        } else {
            case("a", "<failure/>") + &case("b", "<failure/>")
        };
        fs::write(&report, format!("<testsuite>{cases}</testsuite>")).unwrap();
        i32::from(!again)
    };
    let rust = adapters(&["rust"]);
    let outcome = rust[0]
        .run(&RunRequest {
            root: &root,
            main: &root,
            settings: &settings,
            units: None,
            listed: &[],
            only_tests: &[],
            rest: &[],
            queued: false,
            rerun_limit: 10,
            spawn: &spawn,
            pressure: &no_pressure,
            compile_cache: &|| None,
            seats: &TestSeats::off(),
            held: None,
            record: false,
            release_queue: None,
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.detail));
    let of = |suite: &str| {
        outcome
            .results
            .iter()
            .find(|r| r.test.suite == suite)
            .map(|r| r.status)
    };
    assert_eq!(of("a"), Some(Status::Flaky), "{:?}", outcome.results);
    assert_eq!(of("b"), Some(Status::Failed), "{:?}", outcome.results);
    assert_ne!(outcome.status, 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_machine_wide_queue_is_given_back_before_the_traces_of_a_recording_run_are_read() {
    if !traces() {
        return;
    }
    let (root, id) = fixture("queue");
    member(&root, "crates/pure", &id, "");
    write(&root, "crates/pure/src/lib.rs", "#[test]\nfn adds() {}\n");
    let mut settings = TestSettings::default();
    settings.adapters.get_mut("rust").unwrap().suite_sized_from = Some(1);
    // Whether the logs of the trace were still there when the queue was given back: reading them removes them.
    struct Held(PathBuf, std::rc::Rc<RefCell<Vec<bool>>>);
    impl Drop for Held {
        fn drop(&mut self) {
            let logs = fs::read_dir(&self.0).is_ok_and(|entries| {
                entries
                    .flatten()
                    .any(|e| e.file_name().to_string_lossy().starts_with("strace-"))
            });
            self.1.borrow_mut().push(logs);
        }
    }
    let unread = std::rc::Rc::new(RefCell::new(Vec::new()));
    let queue = |_: Seat| -> Result<Hold, String> {
        let held = Held(root.join(".fgos/runtime/tmp"), unread.clone());
        Ok(Box::new(held))
    };
    let ports = RunPorts {
        spawn: &quiet_child,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters: &adapters(&["rust"]),
    };
    assert_eq!(
        run(&full_plan(0), &recording(&[]), &settings, &ports),
        Ok(0)
    );
    assert_eq!(*unread.borrow(), [true]);
    let _ = fs::remove_dir_all(&root);
}
