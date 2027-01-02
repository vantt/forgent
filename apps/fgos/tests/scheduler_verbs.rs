//! `fgos scheduler pulse|jobs` as processes: one pulse starts each due job of the table in its own detached process
//! and records it, a job whose lock is held is recorded skipped, `jobs` lists last run and next due, and a second pulse
//! inside the interval starts nothing. The pulse's rules (due, skip, order, duplicates) are owned by
//! `packages/scheduler/rust/tests`; this file proves the wiring of the binary over them.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000cc";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-scheduler-verbs-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home/.fgos")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let project = root.join("project");
        fs::create_dir_all(&project).unwrap();
        git(&root, &["init", "-q", "-b", "work", "project"]);
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::write(project.join("README.md"), "x\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.join("state"), project.join(".git/fgos"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        release(&root);
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    /// Three project jobs on a long interval, each writing a marker file; the built-in account probe is off.
    fn with_jobs(self) -> Self {
        let rows: Vec<String> = ["aa-one", "bb-two", "cc-held"]
            .iter()
            .map(|name| {
                format!(
                    "    - name: {name}\n      argv: [sh, -c, \"echo ran > {name}.marker\"]\n      intervalSec: 3600\n"
                )
            })
            .collect();
        let dir = self.project().join(".fgos");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("config.yaml"),
            format!(
                "dispatch:\n  probeAccount:\n    intervalSec: 0\nscheduler:\n  jobs:\n{}",
                rows.concat()
            ),
        )
        .unwrap();
        self
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(fgos_bin())
            .current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .args(args)
            .output()
            .unwrap()
    }

    fn data(&self, args: &[&str]) -> serde_json::Value {
        let out = self.run(args);
        let envelope: serde_json::Value =
            serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
        assert!(out.status.success(), "{args:?}: {out:?}");
        envelope["data"].clone()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A release with an empty payload: the verbs under test read no payload file.
fn release(root: &Path) {
    use sha2::{Digest, Sha256};
    let digest = |b: &[u8]| format!("sha256:{:x}", Sha256::digest(b));
    let release = root.join("release");
    fs::create_dir_all(&release).unwrap();
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "payload": { "root": ".", "digest": digest(b"[]") } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        release.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

fn names(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

/// The marker a started job writes into its working directory (the project root), waited for.
fn marker_appears(scene: &Scene, name: &str) -> bool {
    let path = scene.project().join(format!("{name}.marker"));
    (0..100).any(|_| {
        if path.exists() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        false
    })
}

#[test]
fn a_pulse_starts_each_due_job_once_skips_a_held_one_and_jobs_lists_the_runs() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("pulse").with_jobs();
    // The job's own lock, held as a job would hold it while it runs.
    std::env::set_var("FGOS_STATE_ROOT", scene.root.join("state"));
    let lock = fgos_holder_lock::Resource::new(
        "scheduler-job:cc-held",
        scene
            .project()
            .join(".fgos/locks/scheduler-job-cc-held.lock"),
    );
    std::fs::create_dir_all(scene.project().join(".fgos/locks")).unwrap();
    let _held = match fgos_holder_lock::acquire(
        &lock,
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Try,
        0,
    ) {
        fgos_holder_lock::Acquire::Acquired(handle) => handle,
        _ => panic!("the test could not take the job lock"),
    };

    let first = scene.data(&["scheduler", "pulse", "--json"]);
    let started = names(&first["started"]);
    assert!(started.contains(&"aa-one".to_owned()), "{first}");
    assert!(started.contains(&"bb-two".to_owned()), "{first}");
    assert_eq!(names(&first["skipped"]), ["cc-held"], "{first}");
    assert!(marker_appears(&scene, "aa-one") && marker_appears(&scene, "bb-two"));
    assert!(!scene.project().join("cc-held.marker").exists());

    let listed = scene.data(&["scheduler", "jobs", "--json"]);
    let job = |name: &str| {
        listed["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|j| j["name"] == name)
            .unwrap_or_else(|| panic!("{name} not listed: {listed}"))
            .clone()
    };
    let one = job("aa-one");
    let began = one["last"]["started"].as_u64().unwrap();
    assert_eq!(one["intervalSec"], 3600);
    assert_eq!(one["nextDue"].as_u64().unwrap(), began + 3600);
    assert!(
        job("cc-held")["last"].is_null(),
        "a skipped run is no last run: {listed}"
    );

    let second = scene.data(&["scheduler", "pulse", "--json"]);
    let again = names(&second["started"]);
    assert!(
        !again.contains(&"aa-one".to_owned()) && !again.contains(&"bb-two".to_owned()),
        "{second}"
    );
    assert_eq!(names(&second["skipped"]), ["cc-held"], "{second}");
}

// No other test reads the shipped built-in table for the measure job: the pulse test above adds project rows, and it
// skips under the fgOS gate.
#[test]
fn the_job_table_lists_the_measure_job_every_minute_and_switched_on() {
    let scene = Scene::new("measure");

    let listed = scene.data(&["scheduler", "jobs", "--json"]);

    let measure = listed["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|job| job["name"] == "measure")
        .unwrap_or_else(|| panic!("measure not listed: {listed}"));
    assert_eq!(measure["intervalSec"], 60, "{listed}");
    assert_eq!(measure["enabled"], true, "{listed}");
}

// No other test reads the shipped built-in table for the backlog print job, and it proves the two keys of its config
// section are the ones the row reads.
#[test]
fn the_job_table_lists_the_backlog_print_job_every_four_hours_until_switched_off() {
    let scene = Scene::new("print");
    let job = || {
        let listed = scene.data(&["scheduler", "jobs", "--json"]);
        listed["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|job| job["name"] == "backlog-print")
            .unwrap_or_else(|| panic!("backlog-print not listed: {listed}"))
            .clone()
    };

    assert_eq!(job()["intervalSec"], 14400);
    assert_eq!(job()["enabled"], true);

    fs::write(
        scene.project().join(".fgos/config.yaml"),
        "backlog:\n  print:\n    enabled: false\n",
    )
    .unwrap();
    assert_eq!(job()["enabled"], false);
}

// No other test proves the scheduler lists a backlog row's `notBefore` as a due entry: the pulse rules are owned by
// `packages/scheduler/rust/tests`, and the supervision test owns the question deadline. This proves the host reads
// the work-item record, raises one `due` event for a row whose `notBefore` has passed, answers a repeat as a
// duplicate, and raises nothing for a row whose instant is still ahead.
#[test]
fn a_backlog_row_whose_not_before_has_passed_raises_one_due_event_and_a_future_one_none() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("not-before");
    // The coding domain's compiled registry in the project: the real binary run here has no active release payload.
    let domain = scene.project().join("domains/coding");
    fs::create_dir_all(&domain).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding/compiled.json"),
        domain.join("compiled.json"),
    )
    .unwrap();
    let add = |title: &str| -> String {
        let input = scene.root.join(format!("{title}.json"));
        fs::write(
            &input,
            format!(
                r#"{{"title":"{title}","why":"a fixture row","doneWhen":"never","notes":"n","area":"platform"}}"#
            ),
        )
        .unwrap();
        let added = scene.data(&[
            "backlog",
            "add",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ]);
        added["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{added}"))
            .to_owned()
    };
    let past = add("past");
    let future = add("future");
    scene.data(&[
        "backlog",
        "set",
        &past,
        "--not-before",
        "2026-01-01T00:00:00Z",
        "--json",
    ]);
    scene.data(&[
        "backlog",
        "set",
        &future,
        "--not-before",
        "2999-01-01T00:00:00Z",
        "--json",
    ]);

    let first = scene.data(&["scheduler", "pulse", "--json"]);
    let raised = names(&first["raised"]);
    assert_eq!(
        raised,
        [format!("due:not-before:{past}:1767225600")],
        "{first}"
    );
    let second = scene.data(&["scheduler", "pulse", "--json"]);
    assert!(names(&second["raised"]).is_empty(), "{second}");
    assert_eq!(names(&second["duplicates"]), raised, "{second}");
}
