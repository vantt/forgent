//! `fgos coding authority locate` as the pack's process, over the real model of this checkout: a Vietnamese and an
//! English description of the same work both rank the `durable-file` component first, in a `fgos.v1` envelope. In a
//! project that is not this repository the verb reads and writes `.fgos/authority/model/`: with no model `locate`
//! answers `inactive`, and the first `declare` an answered owner question approves creates the model; the answer is
//! the host's (`questions show`), here a stub host. The loader, the ranking rules and every refusal of `declare` are
//! owned by the crate's unit tests; this file proves the wiring of the binary over them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Every project gets its own folder: tests run in parallel threads of one process.
static PROJECTS: AtomicUsize = AtomicUsize::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn seed_model(project: &Path) {
    let model = Path::new("packages/component-authority/model");
    copy_dir(&repo_root().join(model), &project.join(model));
    // This project keeps its model in the tree, which its configuration says.
    fs::create_dir_all(project.join(".fgos")).unwrap();
    fs::write(
        project.join(".fgos/config.yaml"),
        "# @fgos:v1\nauthority:\n  modelDir: packages/component-authority/model\n",
    )
    .unwrap();
    // The contract file marks a root that holds the generated views' documents.
    let contract = Path::new("packages/component-authority/contracts/model.v1.json");
    fs::create_dir_all(project.join(contract).parent().unwrap()).unwrap();
    fs::copy(repo_root().join(contract), project.join(contract)).unwrap();
}

/// A fresh checkout has no `.fgos`: the verb needs a project, so the test builds one holding a copy of the real model.
fn temp_project() -> PathBuf {
    let project = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-locate-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(project.join(".fgos")).unwrap();
    seed_model(&project);
    project
}

/// Every file and directory under `dir` with its size and modification time.
fn listing(dir: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    let mut rows = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let meta = entry.metadata().unwrap();
        // NTFS refreshes a directory's modified time lazily, so it can move without the directory changing;
        // what a directory holds is compared through its entries, and only files carry a time.
        let modified = if meta.is_dir() {
            std::time::UNIX_EPOCH
        } else {
            meta.modified().unwrap()
        };
        rows.push((entry.path(), meta.len(), modified));
        if meta.is_dir() {
            rows.extend(listing(&entry.path()));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn authority_data(args: &[&str]) -> serde_json::Value {
    let project = temp_project();
    let data = authority_data_in(&project, args);
    let _ = fs::remove_dir_all(&project);
    data
}

/// Runs the verb in `project` and leaves the project in place.
fn authority_data_in(project: &Path, args: &[&str]) -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .arg("authority")
        .args(args)
        .arg("--json")
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(project)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "authority {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    envelope["data"].clone()
}

fn locate_first(sentence: &str) -> serde_json::Value {
    authority_data(&["locate", sentence])["matches"][0].clone()
}

#[test]
fn a_vietnamese_and_an_english_description_of_atomic_writes_both_rank_durable_file_first() {
    for sentence in ["ghi file nguyên tử", "atomic file write"] {
        let first = locate_first(sentence);
        assert_eq!(first["id"], "durable-file", "{sentence}: {first}");
        assert_eq!(first["kind"], "component", "{sentence}: {first}");
        assert_eq!(first["matchedOn"], "alias", "{sentence}: {first}");
        assert_eq!(first["layerings"]["hexagon"], "infra", "{first}");
        assert_eq!(first["layerings"]["stack"], "T0-native", "{first}");
        assert_eq!(first["layerings"]["orchestration-ring"], "none", "{first}");
        assert_eq!(first["layerings"]["domain-scope"], "core", "{first}");
    }
}

#[test]
fn locate_resolves_old_component_ids_to_successors_and_returns_all_four_layerings() {
    for (query, expected_id, expected_scope) in [
        ("execution-runner-top", "runner", "core"),
        ("herdr-web-dashboard", "fgos-gateway", "core"),
        ("host-invocation-routing", "host-runtime", "core"),
        ("coding-domain", "coding-domain", "domain"),
    ] {
        let first = locate_first(query);
        assert_eq!(first["id"], expected_id, "{query}: {first}");
        assert_eq!(first["kind"], "component", "{query}: {first}");
        let layerings = first["layerings"].as_object().expect("four layerings");
        for key in ["hexagon", "stack", "orchestration-ring", "domain-scope"] {
            assert!(
                layerings.get(key).and_then(|v| v.as_str()).is_some(),
                "{query} missing {key}: {first}"
            );
        }
        assert_eq!(
            layerings["domain-scope"], expected_scope,
            "{query}: {first}"
        );
    }
}

#[test]
fn authority_model_prints_the_loaded_model_with_door_slugs_and_writes_nothing() {
    let project = temp_project();
    let before = listing(&project);
    let data = authority_data_in(&project, &["model"]);
    let after = listing(&project);
    let _ = fs::remove_dir_all(&project);
    assert_eq!(before, after, "authority model changed the project");
    for key in ["layers", "components", "doors", "contracts"] {
        assert!(!data[key].is_null(), "missing {key}: {data}");
    }
    assert!(
        data["decisionKinds"].is_null(),
        "the model carries no decision kinds: {data}"
    );
    let slugs: Vec<&str> = data["doors"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|door| door["slug"].as_str())
        .collect();
    assert!(slugs.contains(&"yaml-parser-loads"), "{slugs:?}");
}

#[test]
fn a_project_that_is_not_fgos_is_active_through_the_model_directory_its_configuration_names() {
    let project = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-configured-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(project.join(".fgos")).unwrap();
    copy_dir(
        &repo_root().join("packages/component-authority/model"),
        &project.join("docs/architecture-model"),
    );
    let before = authority_data_in(&project, &["model"]);
    assert_eq!(
        before["authority"], "inactive",
        "no configuration, no model: {before}"
    );

    fs::write(
        project.join(".fgos/config.yaml"),
        "# @fgos:v1\nauthority:\n  modelDir: docs/architecture-model\n",
    )
    .unwrap();
    let after = authority_data_in(&project, &["model"]);
    let _ = fs::remove_dir_all(&project);
    assert!(
        after["authority"].is_null(),
        "the configured model is active: {after}"
    );
    assert!(!after["components"].is_null(), "{after}");
}

#[test]
fn authority_render_check_finds_every_view_of_this_repository_in_sync_with_the_model() {
    let root = repo_root();
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["authority", "render", "--check", "--json", "--dir"])
        .arg(&root)
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "authority render --check: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    assert_eq!(
        envelope["data"]["drift"],
        serde_json::json!([]),
        "{envelope}"
    );
}

fn seeded_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    seed_model(dir);
    for file in [
        "docs/platform/component-boundary.md",
        "docs/platform/README.md",
        "docs/platform/governance.md",
        "docs/platform/system-overview/spec.md",
        "docs/platform/observe/spec.md",
        "docs/platform/workflow/spec.md",
        "docs/platform/architecture-map.md",
    ] {
        let target = dir.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(repo_root().join(file), target).unwrap();
    }
}

/// A seeded project committed in a main checkout `<base>/main`, with a linked worktree `<base>/wt` on its own branch.
fn seeded_main_and_linked_worktree() -> (PathBuf, PathBuf) {
    let base = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-wt-test-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let main = base.join("main");
    let wt = base.join("wt");

    seeded_repo(&main);

    let git = |args: &[&str], cwd: &Path| {
        let out = Command::new("git")
            .args(args)
            .current_dir(cwd)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };

    git(&["init", "-q", "-b", "main"], &main);
    git(&["add", "."], &main);
    git(
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-m",
            "init",
        ],
        &main,
    );
    git(
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "wt-branch",
            wt.to_str().unwrap(),
        ],
        &main,
    );
    (main, wt)
}

#[test]
fn a_linked_worktree_without_its_own_project_config_reads_the_model_its_main_checkout_configures() {
    // The worktree door strips `.fgos` from a linked worktree, and a later command recreates `.fgos/runtime/` there.
    // No other test proves the model is then still read from the main checkout's configuration instead of the
    // standard `.fgos/authority/model` (row p-yncm5wec4t: `rule-owner-unknown`, `model file missing`).
    let (_main, wt) = seeded_main_and_linked_worktree();
    fs::remove_file(wt.join(".fgos/config.yaml")).unwrap();
    fs::create_dir_all(wt.join(".fgos/runtime")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["authority", "render", "--check", "--json", "--dir"])
        .arg(&wt)
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(&wt)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "authority render --check in a stripped worktree: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        envelope["data"]["drift"],
        serde_json::json!([]),
        "{envelope}"
    );
    // `locate` and `model` reach the model through the same door as `render`.
    let located = authority_data_in(&wt, &["locate", "atomic file write"]);
    assert_ne!(located["authority"], "inactive", "{located}");
    assert_eq!(located["matches"][0]["id"], "durable-file", "{located}");
    let model = authority_data_in(&wt, &["model"]);
    assert_ne!(model["authority"], "inactive", "{model}");
    let ids: Vec<&str> = model["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["id"].as_str())
        .collect();
    assert!(ids.contains(&"durable-file"), "{ids:?}");
    let _ = fs::remove_dir_all(wt.parent().unwrap());
}

#[test]
fn authority_render_in_linked_worktree_with_dir_main_renders_the_worktree_and_leaves_main_unchanged(
) {
    let (main, wt) = seeded_main_and_linked_worktree();

    // Initial render in main so main is completely in sync with the model
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["authority", "render", "--json", "--dir"])
        .arg(&main)
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(&main)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "initial render on main: {output:?}"
    );

    // Record main's component-boundary.md bytes
    let main_file = main.join("docs/platform/component-boundary.md");
    let main_bytes_before = fs::read(&main_file).unwrap();

    // Hand-edit component-boundary.md in wt
    let wt_file = wt.join("docs/platform/component-boundary.md");
    let marker = "<!-- generated:component-authority:component-boundary -->";
    let wt_content_before = fs::read_to_string(&wt_file).unwrap();
    assert!(
        wt_content_before.contains(marker),
        "marker not found in wt view file"
    );
    let tampered = wt_content_before.replace(marker, &format!("{marker}\nHAND EDITED ROW\n"));
    assert_ne!(tampered, wt_content_before);
    fs::write(&wt_file, &tampered).unwrap();

    // Run fgos coding authority render --json --dir <main> with cwd inside wt
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["authority", "render", "--json", "--dir"])
        .arg(&main)
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(&wt)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "authority render in wt: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    let data = &envelope["data"];
    assert_eq!(
        data["root"],
        fgos_git::plain_path(&wt.canonicalize().unwrap())
            .to_str()
            .unwrap(),
        "{data}"
    );

    let written = data["written"].as_array().expect("written is an array");
    assert!(
        written.iter().any(|entry| {
            entry["view"] == "component-boundary"
                && entry["file"] == "docs/platform/component-boundary.md"
        }),
        "written must name component-boundary: {data}"
    );

    // wt view was re-rendered (tampered content is gone)
    let wt_content_after = fs::read_to_string(&wt_file).unwrap();
    assert!(
        !wt_content_after.contains("HAND EDITED ROW"),
        "wt was not re-rendered"
    );
    assert_eq!(wt_content_after, wt_content_before);

    // main view is byte-identical
    let main_bytes_after = fs::read(&main_file).unwrap();
    assert_eq!(
        main_bytes_after, main_bytes_before,
        "main file was modified"
    );

    let _ = fs::remove_dir_all(main.parent().unwrap());
}

#[test]
fn authority_declare_update_changes_a_component_row_and_rerenders_the_views() {
    let project = fgos_process::test_support::temp_dir().join(format!(
        "fgos-authority-update-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&project);
    seeded_repo(&project);
    fs::create_dir_all(project.join(".fgos")).unwrap();
    // Updates revalidate the full row, including its existing source paths.
    fs::create_dir_all(project.join("packages/durable-file/rust")).unwrap();
    authority_data_in(&project, &["render"]);
    let view_file = project.join("docs/platform/component-boundary.md");
    let before = fs::read_to_string(&view_file).unwrap();
    assert!(before.contains("| `durable-file` | — | infra | T0-native | none | live |"));

    let data = authority_data_in(
        &project,
        &[
            "declare",
            "--kind",
            "component",
            "--update",
            "--row",
            r#"{"id":"durable-file","status":"designed"}"#,
        ],
    );
    assert_eq!(data["declared"]["id"], "durable-file", "{data}");
    assert_eq!(data["declared"]["row"]["status"], "designed", "{data}");
    let written = data["views"]["written"].as_array().expect("views.written");
    assert!(
        written
            .iter()
            .any(|entry| entry["view"] == "component-boundary"),
        "the declare must re-render component-boundary: {data}"
    );

    let after = fs::read_to_string(&view_file).unwrap();
    assert_ne!(before, after, "the update must change the rendered view");
    assert!(after.contains("| `durable-file` | — | infra | T0-native | none | designed |"));
    let check = authority_data_in(&project, &["render", "--check"]);
    assert_eq!(check["drift"], serde_json::json!([]), "{check}");
    let _ = fs::remove_dir_all(&project);
}

/// A project that is not this repository, in its own Git repository. The owner's answer is read from the host
/// (`questions show <id> --dir <root> --json`): here a stub host that prints the question its own `questions/`
/// directory holds, so each case says what the host answers without a question store.
#[cfg(unix)]
mod project_without_a_model {
    use super::*;
    use std::process::Output;

    /// `questions show <id> ...`: the envelope `<own dir>/questions/<id>.json`, or the host's unknown-id refusal.
    const HOST_STUB: &str = r#"#!/bin/sh
dir=$(dirname "$0")
if [ "$1" = questions ] && [ "$2" = show ] && [ -f "$dir/questions/$3.json" ]; then
  cat "$dir/questions/$3.json"
  exit 0
fi
if [ "$1" = backlog ] && [ "$2" = show ] && [ -f "$dir/items/$3.json" ]; then
  cat "$dir/items/$3.json"
  exit 0
fi
if [ "$1" = backlog ] && [ "$2" = show ]; then
  echo "fgos: error: no item $3 [unknown-item]" >&2
  exit 4
fi
if [ "$1" = convention ] && [ "$2" = path ]; then
  prev=""
  for a in "$@"; do
    if [ "$prev" = --type ]; then
      case "$a" in
        ds-*-*-*) echo "fgos: error: a type needs an id [missing-id]" >&2; exit 2 ;;
      esac
    fi
    prev="$a"
  done
  echo '{"contract":"fgos.v1","data":{"path":"plans/discussions/ds-x-x/DISCUSSION.md"}}'
  exit 0
fi
echo "fgos: error: no question has the id $3 [question-unknown]" >&2
exit 4
"#;

    const DIGEST: &str = "1111111111111111111111111111111111111111111111111111111111111111";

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

    /// A stub host at `bin` answering each `(id, state, answered)` question.
    fn host(bin: &Path, questions: &[(&str, &str, bool)]) {
        let dir = bin.parent().unwrap();
        let _ = fs::remove_dir_all(dir.join("questions"));
        fs::create_dir_all(dir.join("questions")).unwrap();
        fgos_process::test_support::install_script(bin, HOST_STUB.as_bytes());
        for (id, state, answered) in questions {
            let answer = if *answered {
                serde_json::json!({ "option": "A" })
            } else {
                serde_json::Value::Null
            };
            let envelope = serde_json::json!({
                "contract": "fgos.v1",
                "data": { "question": { "id": id, "state": state, "answer": answer } },
            });
            fs::write(
                dir.join(format!("questions/{id}.json")),
                envelope.to_string(),
            )
            .unwrap();
        }
    }

    struct Scene {
        root: PathBuf,
    }

    impl Scene {
        fn new() -> Self {
            let root = fgos_process::test_support::temp_dir().join(format!(
                "fgos-coding-authority-project-{}-{}",
                std::process::id(),
                PROJECTS.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("state")).unwrap();
            fs::create_dir_all(root.join("home")).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let project = root.join("project");
            fs::create_dir_all(project.join("plans/p")).unwrap();
            git(&root, &["init", "-q", "-b", "work", "project"]);
            fs::write(project.join("plans/p/plan.md"), "plan\n").unwrap();
            git(&project, &["add", "."]);
            git(&project, &["commit", "-q", "-m", "init"]);
            fs::create_dir_all(project.join(".fgos")).unwrap();
            Self { root }
        }

        fn project(&self) -> PathBuf {
            self.root.join("project")
        }

        fn model(&self) -> PathBuf {
            self.project().join(".fgos/authority/model")
        }

        /// The host that started the pack (`FGOS_HOST_BIN`).
        fn caller_host(&self) -> PathBuf {
            self.root.join("caller/fgos")
        }

        /// Activates a release whose host is a stub, as `fgctl` records an activation.
        fn activate(&self, questions: &[(&str, &str, bool)]) {
            let release = self.root.join(format!("state/releases/sha256:{DIGEST}"));
            host(&release.join("bin/fgos"), questions);
            let installation = self.project().join(".fgos/installation");
            fs::create_dir_all(&installation).unwrap();
            fs::write(
                installation.join("activation.json"),
                serde_json::json!({
                    "status": "ready",
                    "artifactDigest": format!("sha256:{DIGEST}"),
                })
                .to_string(),
            )
            .unwrap();
        }

        /// Runs the pack; `FGOS_HOST_BIN` names the caller's host once the case has made one.
        fn run(&self, args: &[&str]) -> Output {
            let mut command = Command::new(env!("CARGO_BIN_EXE_fgos-coding"));
            command
                .current_dir(self.project())
                .env_clear()
                .env("HOME", self.root.join("home"))
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("FGOS_STATE_ROOT", self.root.join("state"));
            if self.caller_host().exists() {
                command.env("FGOS_HOST_BIN", self.caller_host());
            }
            command.args(args).output().unwrap()
        }

        fn data(&self, args: &[&str]) -> serde_json::Value {
            let mut all = vec!["authority"];
            all.extend_from_slice(args);
            all.push("--json");
            let out = self.run(&all);
            assert!(
                out.status.success(),
                "{all:?}: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            let envelope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
            envelope["data"].clone()
        }

        fn declare(&self, row: &str, approved_by: Option<&str>) -> Output {
            let mut args = vec!["authority", "declare", "--kind", "component", "--row", row];
            if let Some(question) = approved_by {
                args.extend(["--approved-by", question]);
            }
            self.run(&args)
        }
    }

    impl Drop for Scene {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    const ROW: &str = r#"{"id":"billing","canonical":"billing","aliases":["invoicing"],"meaning":"charges customers","summary":"Charges customers for usage.","paths":["plans/"],"owns":[],"mustNotOwn":[],"spec":"plans/p/plan.md","status":"designed"}"#;

    fn refused_as_not_answered(out: &Output, why: &str) {
        assert!(!out.status.success(), "{why}: {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("approval-not-answered"),
            "{why}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn locate_answers_inactive_and_an_approved_declare_creates_the_model_under_dot_fgos() {
        let scene = Scene::new();
        host(
            &scene.caller_host(),
            &[
                ("q-open", "open", false),
                ("q-defaulted", "defaulted", false),
                ("q-cancelled", "cancelled", false),
                ("q-acked", "acked", true),
            ],
        );

        let inactive = scene.data(&["locate", "billing"]);
        assert_eq!(inactive["authority"], "inactive", "{inactive}");
        assert_eq!(scene.data(&["model"])["authority"], "inactive");

        assert!(!scene.declare(ROW, None).status.success());
        // `show` prints an acked default as `defaulted`: no approval, like an open, a cancelled or an unknown one.
        for (question, why) in [
            ("q-open", "an open question approves nothing"),
            (
                "q-defaulted",
                "a defaulted question approves nothing, even after ack",
            ),
            ("q-cancelled", "a cancelled question approves nothing"),
            ("q-none", "an unknown question approves nothing"),
        ] {
            refused_as_not_answered(&scene.declare(ROW, Some(question)), why);
        }
        assert!(
            !scene.project().join(".fgos/authority").exists(),
            "a refused declare created a model"
        );

        // An acked question that carries an answer is answered.
        let declared = scene.data(&[
            "declare",
            "--kind",
            "component",
            "--row",
            ROW,
            "--approved-by",
            "q-acked",
        ]);
        assert_eq!(declared["declared"]["id"], "billing", "{declared}");
        assert_eq!(declared["declared"]["createdModel"], true, "{declared}");
        assert!(declared.get("views").is_none(), "{declared}");
        assert!(
            !scene.project().join("packages").exists(),
            "the model of another project must not land under packages/"
        );
        let model = fgos_coding::authority::Model::load_dir(&scene.model())
            .expect("the five created files load and validate");
        assert_eq!(model.components.len(), 1);
        assert!(model.contracts.is_empty() && model.doors.is_empty());

        let found = scene.data(&["locate", "invoicing"]);
        assert_eq!(found["matches"][0]["id"], "billing", "{found}");
        assert_ne!(found["authority"], "inactive", "{found}");
    }

    // New with the pack (the owner answer is read from the host, no longer from the question store in-process): the
    // host asked is the project's activated one, never a caller-set `FGOS_HOST_BIN`, and without either the call is
    // refused by name.
    #[test]
    fn a_declare_asks_the_activated_host_for_the_answer_and_never_a_caller_set_host_when_an_activation_exists(
    ) {
        let scene = Scene::new();
        let missing = scene.declare(ROW, Some("q-1"));
        assert!(!missing.status.success());
        assert!(
            String::from_utf8_lossy(&missing.stderr).contains("host-missing"),
            "{}",
            String::from_utf8_lossy(&missing.stderr)
        );

        // The caller's host says answered, the activated release's host says open: the activated one decides.
        host(&scene.caller_host(), &[("q-1", "answered", true)]);
        scene.activate(&[("q-1", "open", false)]);
        refused_as_not_answered(
            &scene.declare(ROW, Some("q-1")),
            "the caller-set host never stands in for the activated one",
        );

        scene.activate(&[("q-1", "answered", true)]);
        let declared = scene.declare(ROW, Some("q-1"));
        assert!(
            declared.status.success(),
            "{}",
            String::from_utf8_lossy(&declared.stderr)
        );
    }

    /// A settled discussion `ds-abcdefghij-billing` with decision D1; the work-item record keys its status under
    /// `key` (the short id or the full directory name). `declare` is approved by `discussion:<id>#<decision>`
    /// whichever form of the id is given and however the record is keyed; an unknown decision is still refused.
    #[test]
    fn a_declare_approved_by_a_settled_discussion_accepts_the_short_id_and_the_full_directory_name_for_either_record_key(
    ) {
        for key in ["ds-abcdefghij", "ds-abcdefghij-billing"] {
            let scene = Scene::new();
            host(&scene.caller_host(), &[]);
            let host_dir = scene.caller_host().parent().unwrap().to_path_buf();
            fs::create_dir_all(host_dir.join("items")).unwrap();
            fs::write(
                host_dir.join(format!("items/discussion:{key}.json")),
                r#"{"contract":"fgos.v1","data":{"status":"settled"}}"#,
            )
            .unwrap();
            let dir = scene
                .project()
                .join("plans/discussions/ds-abcdefghij-billing");
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("DISCUSSION.md"),
                "---\nid: ds-abcdefghij\n---\n# t\n\n## 4. Quyết định đã chốt\n\n| ID | Decision |\n|----|----|\n| D1 | yes |\n",
            )
            .unwrap();
            for given in ["ds-abcdefghij", "ds-abcdefghij-billing"] {
                let approved = format!("discussion:{given}#D1");
                let out = scene.declare(ROW, Some(&approved));
                assert!(
                    out.status.success(),
                    "{approved} with the record under {key}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
                let _ = fs::remove_dir_all(scene.project().join(".fgos/authority"));
            }
            refused_as_not_answered(
                &scene.declare(ROW, Some("discussion:ds-abcdefghij-billing#D9")),
                "a decision the discussion does not hold approves nothing",
            );
        }
    }

    // The stub hosts above print the `fgos.v1` envelope; a verb forwarded through a confined head's request socket
    // prints the bare data. No other test reads an owner answer or a discussion status in that shape.
    #[test]
    fn an_owner_answer_and_a_settled_discussion_read_the_same_from_the_bare_answer_a_confined_head_gets(
    ) {
        let scene = Scene::new();
        host(&scene.caller_host(), &[]);
        let host_dir = scene.caller_host().parent().unwrap().to_path_buf();
        for (id, bare) in [
            ("q-open", r#"{"question":{"state":"open"}}"#),
            (
                "q-answered",
                r#"{"question":{"state":"answered","answer":{"option":"A"}}}"#,
            ),
        ] {
            fs::write(host_dir.join(format!("questions/{id}.json")), bare).unwrap();
        }
        fs::create_dir_all(host_dir.join("items")).unwrap();
        fs::write(
            host_dir.join("items/discussion:ds-abcdefghij.json"),
            r#"{"address":"discussion:ds-abcdefghij","status":"settled"}"#,
        )
        .unwrap();
        let dir = scene
            .project()
            .join("plans/discussions/ds-abcdefghij-billing");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("DISCUSSION.md"),
            "## 4. Quyết định đã chốt\n\n| ID | Decision |\n|----|----|\n| D1 | yes |\n",
        )
        .unwrap();

        refused_as_not_answered(
            &scene.declare(ROW, Some("q-open")),
            "an open question approves nothing in either shape",
        );
        for approved in ["q-answered", "discussion:ds-abcdefghij#D1"] {
            let out = scene.declare(ROW, Some(approved));
            assert!(
                out.status.success(),
                "{approved}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            fs::remove_dir_all(scene.project().join(".fgos/authority")).unwrap();
        }
    }
}
