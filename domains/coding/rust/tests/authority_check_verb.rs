//! `fgos coding authority check` as the pack's process, in a project that is not fgOS: its model sits at the
//! directory its configuration names, inside a real git repository with real commits. The rules, the three runs and
//! every refusal are owned by `authority_check_rules.rs`; this file proves the wiring: the tree at the base commit
//! and the model at it come from git, the backlog rows are the tracked row files, the plan rows come from stdin, and
//! the verdict is the exit status and the text a land gate logs.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static PROJECTS: AtomicUsize = AtomicUsize::new(0);

const LAYERS: &str = "\
layerings:
  - id: hexagon
    aliases: []
    questions: []
    meaning: where code stands against the outside world
    granularity: a path inside a component
    distinctFrom: nothing else
    values:
      - { name: entry, meaning: boundary }
      - { name: infra, meaning: adapters }
      - { name: use-case, meaning: ports and sequences }
    rules: [order-downward, port-wiring]
    source: declared
domains: []
coverage:
  roots: [src/]
  ignore: []
";

const DOOR: &str = "\
job: read a file
kind: door
severity: low
patterns: [readFileSync]
allowed: [src/adapter/fs.mjs]
debt: []
";

fn components(adapter_exceptions: &str) -> String {
    let row = |id: &str, path: &str, value: &str, exceptions: &str| {
        format!(
            "- id: {id}\n  canonical: {id}\n  aliases: []\n  meaning: m\n  summary: s\n  paths: [{path}]\n  \
             exceptions: {exceptions}\n  owns: []\n  mustNotOwn: []\n  spec: docs/spec.md\n  status: live\n  \
             hexagon: {value}\n"
        )
    };
    [
        row("app", "src/app/", "entry", "[]"),
        row("core", "src/core/", "use-case", "[]"),
        row("adapter", "src/adapter/", "infra", adapter_exceptions),
    ]
    .concat()
}

fn git(project: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(project)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn write(project: &Path, file: &str, text: &str) {
    let path = project.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A project that is not fgOS: authority `active` through `authority.modelDir`, one commit holding an old
/// violation (`src/adapter/fs.mjs` reaches use-case through no port), a second one adding a new violating edge on that file.
fn project() -> PathBuf {
    let project = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-check-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(&project).unwrap();
    git(&project, &["init", "-q", "-b", "main"]);
    write(
        &project,
        ".fgos/config.yaml",
        "# @fgos:v1\nauthority:\n  modelDir: docs/architecture-model\n",
    );
    write(&project, "docs/architecture-model/layers.yaml", LAYERS);
    write(
        &project,
        "docs/architecture-model/components.yaml",
        &components("[]"),
    );
    write(&project, "docs/architecture-model/contracts.yaml", "[]\n");
    write(&project, "docs/architecture-model/doors/example.yaml", DOOR);
    write(&project, "src/app/main.mjs", "export const main = 1;\n");
    write(&project, "src/core/rule.mjs", "export const rule = 1;\n");
    write(&project, "src/core/other.mjs", "export const other = 2;\n");
    write(
        &project,
        "src/adapter/fs.mjs",
        "import { rule } from '../core/rule.mjs';\nexport const fs = rule;\n",
    );
    git(&project, &["add", "docs", "src"]);
    git(&project, &["commit", "-q", "-m", "base"]);
    write(
        &project,
        "src/adapter/fs.mjs",
        "import { rule } from '../core/rule.mjs';\nimport { other } from '../core/other.mjs';\nexport const fs = rule + other;\n",
    );
    git(
        &project,
        &["commit", "-qam", "adapter reaches another use-case file"],
    );
    project
}

fn run(project: &Path, args: &[&str], stdin: Option<&str>) -> Output {
    run_on(project, args, stdin, None)
}

/// [`run`] in a project whose fgOS host is `host`; `None` is a project with no host.
fn run_on(project: &Path, args: &[&str], stdin: Option<&str>, host: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos-coding"));
    command.env_remove("FGOS_HOST_BIN");
    if let Some(host) = host {
        command.env("FGOS_HOST_BIN", host);
    }
    let mut child = command
        .arg("authority")
        .arg("check")
        .args(args)
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        // The machine state a recording reads and writes stays inside the throwaway project (a linked checkout
        // of it, named `<project>.linked`, shares it).
        .env(
            "FGOS_STATE_HOME",
            project.with_extension("").join(".state-home"),
        )
        .current_dir(project)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(text) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

fn data(output: &Output) -> serde_json::Value {
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "not an envelope ({e}): {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    envelope["data"].clone()
}

fn statuses(report: &serde_json::Value, status: &str) -> Vec<String> {
    report["violations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["status"] == status)
        .map(|v| {
            format!(
                "{}/{} {} -> {}",
                v["layering"].as_str().unwrap(),
                v["rule"].as_str().unwrap(),
                v["from"].as_str().unwrap(),
                v["to"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn a_diff_adding_a_hexagon_violating_edge_fails_naming_rule_and_edge_while_the_old_violation_only_reports(
) {
    let project = project();
    let output = run(&project, &["--diff", "HEAD~1", "--json"], None);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = data(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(
        statuses(&report, "new"),
        ["hexagon/port-wiring src/adapter/fs.mjs -> src/core/other.mjs",]
    );
    assert_eq!(
        statuses(&report, "old"),
        ["hexagon/port-wiring src/adapter/fs.mjs -> src/core/rule.mjs",]
    );

    let text = run(&project, &["--diff", "HEAD~1"], None);
    assert_eq!(text.status.code(), Some(1));
    let text = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(
        text.contains("[hexagon/port-wiring] src/adapter/fs.mjs (infra) -> src/core/other.mjs (use-case) (new)"),
        "{text}"
    );

    // Touching the same file again, with no new edge, leaves only the old violations: reported, not refused.
    write(
        &project,
        "src/adapter/fs.mjs",
        "import { rule } from '../core/rule.mjs';\nimport { other } from '../core/other.mjs';\nexport const fs = rule + other + 1;\n",
    );
    let output = run(&project, &["--diff", "HEAD", "--json"], None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report = data(&output);
    assert!(statuses(&report, "new").is_empty());
    assert_eq!(statuses(&report, "old").len(), 2, "{report}");
    let _ = fs::remove_dir_all(&project);
}

#[test]
fn a_new_exception_line_without_a_backlog_row_fails_and_with_one_passes_and_prints_the_land_report_line(
) {
    let project = project();
    let with_reason = |reason: &str| {
        components(&format!(
            "[{{ path: src/adapter/fs.mjs, hexagon: use-case, reason: \"{reason}\" }}]"
        ))
    };
    let model = "docs/architecture-model/components.yaml";

    write(&project, model, &with_reason("a port wired by hand"));
    let output = run(&project, &["--diff", "HEAD", "--json"], None);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(data(&output)["problems"][0]["code"], "exception-no-row");

    write(&project, model, &with_reason("goes away with p-aaaaaaaaaa"));
    let output = run(&project, &["--diff", "HEAD", "--json"], None);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        data(&output)["problems"][0]["code"],
        "exception-row-unknown"
    );

    // A row the record holds counts with no file on the branch.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let host = project.with_extension("host.sh");
        write(
            &project,
            host.to_str().unwrap(),
            "#!/bin/sh\n[ \"$3\" = p-aaaaaaaaaa ] && { printf '%s' '{\"id\":\"p-aaaaaaaaaa\",\"status\":\"todo\"}'; exit 0; }\necho 'backlog: unknown-item' >&2\nexit 1\n",
        );
        fs::set_permissions(&host, fs::Permissions::from_mode(0o755)).unwrap();
        let output = run_on(&project, &["--diff", "HEAD", "--json"], None, Some(&host));
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let _ = fs::remove_file(&host);
    }

    write(
        &project,
        "plans/backlog/p-aaaaaaaaaa-drop-the-exception.md",
        "---\nid: p-aaaaaaaaaa\ntitle: Drop the exception\nstatus: proposed\npriority: P2\narea: core\ncreated: 2026-12-07\n---\n\n# Why\nthe adapter departs by hand\n# Done when\nthe exception is gone\n# Notes\n-\n",
    );
    git(&project, &["add", "plans"]);
    let output = run(&project, &["--diff", "HEAD"], None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        text.lines().any(|line| line
            == "land-report: exception src/adapter/fs.mjs hexagon=use-case (p-aaaaaaaaaa)"),
        "{text}"
    );

    // Once the line is committed it is at the base: the same run no longer sees a new line.
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "exception with its row"]);
    let output = run(&project, &["--diff", "HEAD~1", "--json"], None);
    assert_eq!(data(&output)["exceptions"].as_array().unwrap().len(), 1);
    let output = run(&project, &["--diff", "HEAD", "--json"], None);
    assert!(data(&output)["exceptions"].as_array().unwrap().is_empty());
    let _ = fs::remove_dir_all(&project);
}

#[test]
fn a_plan_read_from_stdin_is_judged_and_a_project_without_a_model_has_nothing_to_judge() {
    let project = project();
    let rows = r#"[{"path":"src/adapter/new.mjs","component":"adapter","uses":["src/core/rule.mjs"]},
                   {"path":"src/core/x.mjs","layerings":{"hexagon":"cellar"}}]"#;
    let output = run(&project, &["--plan", "--input", "-", "--json"], Some(rows));
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = data(&output);
    assert_eq!(report["mode"], "plan");
    assert_eq!(report["problems"][0]["code"], "unknown-value");
    assert_eq!(
        statuses(&report, "new")[0],
        "hexagon/port-wiring src/adapter/new.mjs -> src/core/rule.mjs"
    );

    let none = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-check-none-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&none);
    fs::create_dir_all(none.join(".fgos")).unwrap();
    git(&none, &["init", "-q", "-b", "main"]);
    let output = run(&none, &["--all", "--json"], None);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(data(&output)["authority"], "inactive");
    let _ = fs::remove_dir_all(&project);
    let _ = fs::remove_dir_all(&none);
}

#[test]
fn a_linked_worktree_without_a_fgos_directory_reads_the_configured_model_from_the_main_checkout_and_refuses_a_new_edge(
) {
    let project = project();
    let linked = project.with_extension("linked");
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().unwrap(),
        ],
    );
    // The worktree door strips `.fgos`: the project's config exists only in the main checkout.
    assert!(!linked.join(".fgos").exists());
    let dir = linked.to_str().unwrap();
    let output = run(&linked, &["--diff", "HEAD~1", "--dir", dir, "--json"], None);
    let _ = fs::remove_dir_all(&linked);
    let _ = fs::remove_dir_all(&project);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = data(&output);
    assert_eq!(report["authority"], "active", "{report}");
    assert!(
        !statuses(&report, "new").is_empty(),
        "the new edge is named: {report}"
    );
}

/// The store of a repository: a directory beside its objects, named by the store layout.
#[test]
fn a_whole_tree_run_fails_naming_a_status_the_code_contradicts_and_a_consumer_with_no_edge() {
    let project = project();
    // `core` is marked designed while files lie under its paths; `app` is named a consumer of a live contract
    // `core` provides, yet nothing under `src/app/` imports `src/core/` or names the contract path.
    let rows = components("[]");
    let at = rows.match_indices("status: live").nth(1).unwrap().0;
    let contradicted = format!(
        "{}status: designed{}",
        &rows[..at],
        &rows[at + "status: live".len()..]
    );
    write(
        &project,
        "docs/architecture-model/components.yaml",
        &contradicted,
    );
    write(
        &project,
        "docs/architecture-model/contracts.yaml",
        "- id: C1\n  canonical: C1\n  aliases: []\n  meaning: m\n  provider: adapter\n  consumers: [app]\n  \
         path: src/adapter/fs.mjs\n  evidence: []\n  status: live\n",
    );
    git(&project, &["add", "docs"]);
    git(
        &project,
        &["commit", "-q", "-m", "model contradicts the code"],
    );

    let output = run(&project, &["--all", "--json"], None);
    assert_eq!(output.status.code(), Some(1), "{}", data(&output));
    let report = data(&output);
    let problems: Vec<String> = report["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            format!(
                "{} {}",
                p["code"].as_str().unwrap(),
                p["detail"].as_str().unwrap()
            )
        })
        .collect();
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("code-without-live-status core:")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("consumer-without-edge C1: consumer app")),
        "{problems:?}"
    );
    let _ = fs::remove_dir_all(&project);
}

fn event_dir(project: &Path) -> PathBuf {
    project
        .join(String::from_utf8(vec![b'.', b'g', b'i', b't']).unwrap())
        .join("fgos/events")
}

#[test]
fn recording_a_whole_tree_run_appends_one_score_event_to_the_projects_store_and_a_rise_leaves_the_run_green(
) {
    let project = project();
    // The private directories a first append expects, as `fgos doctor --fix` leaves them.
    let locks = event_dir(&project).join("locks");
    fs::create_dir_all(&locks).unwrap();
    fs::create_dir_all(project.join(".state-home")).unwrap();
    #[cfg(unix)]
    for dir in [
        project.join(".state-home"),
        event_dir(&project).parent().unwrap().to_path_buf(),
        locks,
    ] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::write(project.join(".state-home/machine-id"), "alpha-aaaaaa\n").unwrap();
    let store = event_dir(&project).join("store.json");
    assert!(!store.exists());

    let first = run(&project, &["--all", "--record", "--json"], None);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );
    let first = data(&first);
    assert_eq!(first["score"]["recorded"], "authority.score-measured");
    assert_eq!(first["score"]["firstMeasure"], true);
    assert!(
        store.exists(),
        "the event landed in the project's own store"
    );

    // A new edge from the adapter to use-case adds violations; the second run reports what rose and stays green.
    write(
        &project,
        "src/adapter/more.mjs",
        "import { rule } from '../core/rule.mjs';\nexport const more = rule;\n",
    );
    git(&project, &["add", "src"]);
    git(&project, &["commit", "-qm", "another violating edge"]);
    let second = run(&project, &["--all", "--record"], None);
    assert_eq!(second.status.code(), Some(0));
    let text = String::from_utf8_lossy(&second.stdout).into_owned();
    assert!(text.contains("counts that rose"), "{text}");
    assert!(text.contains("component adapter: "), "{text}");

    let third = data(&run(&project, &["--all", "--record", "--json"], None));
    assert_eq!(third["score"]["firstMeasure"], false);
    assert_eq!(third["score"]["rises"], serde_json::json!([]));

    // A linked checkout of the project (where a release check runs) records into the project's store: it sees the
    // scores recorded from the project and the next run from the project sees the one recorded here.
    let linked = project.with_extension("linked");
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().unwrap(),
        ],
    );
    // The release door gives a check checkout the tip's committed .fgos; this project keeps its config untracked.
    fs::create_dir_all(linked.join(".fgos")).unwrap();
    fs::copy(
        project.join(".fgos/config.yaml"),
        linked.join(".fgos/config.yaml"),
    )
    .unwrap();
    let from_linked = data(&run(&linked, &["--all", "--record", "--json"], None));
    assert_eq!(from_linked["score"]["firstMeasure"], false, "{from_linked}");
    assert!(
        linked.join(".git").is_file(),
        "the linked checkout has no store of its own"
    );

    // Without --record nothing is written and the run keeps its own verdict.
    let before = fs::read_dir(event_dir(&project)).unwrap().count();
    assert_eq!(run(&project, &["--all"], None).status.code(), Some(0));
    assert_eq!(fs::read_dir(event_dir(&project)).unwrap().count(), before);
    let _ = fs::remove_dir_all(&linked);
    let _ = fs::remove_dir_all(&project);
}
