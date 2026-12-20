//! Owning proof of `PathDetectors` (spec section 8): the executor found on the `PATH` the caller
//! passes. Real directories with real files as the `PATH`.
use crate::common;

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use fgos_config::detect::{Detectors, PathDetectors};
use fgos_config::machine::context;
use fgos_config::snapshot::{snapshot, SessionClass, SnapshotRequest};
use fgos_yaml_doc::Segment;
use serde_json::{json, Value};

fn key(name: &str) -> Segment {
    Segment::Key(name.into())
}

/// A program `name` in `dir`: a script with `mode` where files carry mode bits, a file named `<name>.exe` where
/// an executable is told by its extension.
fn program(dir: &Path, name: &str, mode: u32) {
    fs::create_dir_all(dir).unwrap();
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    fs::write(dir.join(&file), "#!/bin/sh\n").unwrap();
    common::set_mode(&dir.join(file), mode);
}

/// A file `name` that cannot run: no execute bit where files carry mode bits, no executable extension elsewhere.
fn unfit(dir: &Path, name: &str) {
    fs::create_dir_all(dir).unwrap();
    if cfg!(windows) {
        fs::write(dir.join(format!("{name}.txt")), "text\n").unwrap();
    } else {
        program(dir, name, 0o644);
    }
}

fn path_of(dirs: &[&Path]) -> Option<OsString> {
    std::env::join_paths(dirs).ok()
}

fn found(path: Option<OsString>) -> Option<Value> {
    let executor = [key("runner"), key("executor")];
    PathDetectors { path }
        .detect(&executor, Path::new(""))
        .map(|v| v.to_json())
}

fn claude_template() -> Value {
    json!({"command": "claude", "args": ["-p", "{prompt}", "--model", "{model}", "--permission-mode", "acceptEdits"]})
}

#[test]
fn the_first_candidate_found_decides_and_only_claude_has_a_template() {
    let dir = common::temp("detect", "order");
    let (a, b) = (dir.join("a"), dir.join("b"));
    program(&b, "codex", 0o755);
    assert_eq!(
        found(path_of(&[&a, &b])),
        None,
        "codex alone is found but has no verified argv"
    );
    program(&a, "claude", 0o755);
    assert_eq!(found(path_of(&[&a, &b])), Some(claude_template()));
    // `claude` wins over `codex` wherever each one sits on the PATH.
    assert_eq!(found(path_of(&[&b, &a])), Some(claude_template()));
}

#[test]
fn the_template_is_the_claude_cli_invocation_of_the_runner_standard() {
    let ctx = context(&PathDetectors { path: None }).unwrap();
    let invocation = &ctx.standard.value()["runner"]["executors"]["claude"]["invocations"][0];
    let (command, args) = (&invocation["command"], &invocation["args"]);
    assert_eq!(json!({"command": command, "args": args}), claude_template());
}

#[test]
fn a_file_that_cannot_run_a_relative_entry_and_no_path_find_nothing() {
    let dir = common::temp("detect", "unfit");
    let (plain, real) = (dir.join("plain"), dir.join("real"));
    unfit(&plain, "claude");
    assert_eq!(found(path_of(&[&plain])), None, "not executable");
    fs::create_dir_all(plain.join("claude-dir")).unwrap();
    assert_eq!(found(Some("relative/bin".into())), None);
    program(&real, "claude", 0o755);
    let relative = path_of(&[Path::new("real"), &plain]);
    assert_eq!(
        found(relative),
        None,
        "a relative entry depends on the working directory"
    );
    assert_eq!(found(None), None);
    assert_eq!(found(Some(OsString::new())), None);
}

#[test]
fn only_the_default_executor_path_is_ever_detected() {
    let dir = common::temp("detect", "paths");
    program(&dir.join("bin"), "claude", 0o755);
    let detectors = PathDetectors {
        path: path_of(&[&dir.join("bin")]),
    };
    for path in [
        vec![key("runner")],
        vec![key("runner"), key("other")],
        vec![key("gateway"), key("executor")],
    ] {
        assert!(detectors.detect(&path, Path::new("")).is_none(), "{path:?}");
    }
}

#[test]
fn a_snapshot_names_the_detected_layer_for_an_executor_no_file_sets() {
    let dir = common::temp("detect", "snapshot");
    program(&dir.join("bin"), "claude", 0o755);
    let detectors = PathDetectors {
        path: path_of(&[&dir.join("bin")]),
    };
    let ctx = context(&detectors).unwrap();
    let project = dir.join("project");
    fs::create_dir_all(&project).unwrap();
    let req = SnapshotRequest {
        trusted_root: project.clone(),
        project_root: project,
        global_dir: dir.join("home/.fgos"),
        class: SessionClass::Unconfined,
    };
    let snap = snapshot(&ctx, &req).unwrap();
    assert_eq!(snap.value["runner"]["executor"], claude_template());
    let origin = snap
        .origins
        .iter()
        .find(|o| o.path == [key("runner"), key("executor"), key("command")]);
    assert_eq!(origin.map(|o| o.provenance.layer), Some("detected"));
}

#[test]
fn the_fingerprint_changes_exactly_when_the_answer_can() {
    let dir = common::temp("detect", "fingerprint");
    let bin = dir.join("bin");
    let print = |path: Option<OsString>| PathDetectors { path }.fingerprint(Path::new(""));
    let (empty, same) = (print(path_of(&[&bin])), print(path_of(&[&bin])));
    assert_eq!(empty, same);
    program(&bin, "claude", 0o755);
    assert_ne!(
        print(path_of(&[&bin])),
        empty,
        "the program appearing on the same PATH"
    );
    assert_ne!(
        print(path_of(&[&dir])),
        print(path_of(&[&bin])),
        "another PATH"
    );
}

fn languages(root: &Path) -> Option<Value> {
    let path = [key("startContext"), key("languages")];
    PathDetectors { path: None }
        .detect(&path, root)
        .map(|v| v.to_json())
}

#[test]
fn the_languages_of_a_project_are_the_ids_whose_marker_file_is_at_its_root() {
    let root = common::temp("detect", "languages");
    fs::create_dir_all(&root).unwrap();
    assert_eq!(languages(&root), Some(json!([])), "no marker");
    fs::write(root.join("Cargo.toml"), "").unwrap();
    assert_eq!(languages(&root), Some(json!(["rust"])));
    fs::write(root.join("package.json"), "").unwrap();
    assert_eq!(languages(&root), Some(json!(["node", "rust"])));
    assert_eq!(
        languages(Path::new("")),
        None,
        "the machine view has no project"
    );
    assert_eq!(languages(Path::new("relative")), None);
}

#[test]
fn a_project_value_wins_over_the_detected_languages_and_a_marker_changes_the_fingerprint() {
    let dir = common::temp("detect", "languages-snapshot");
    let project = dir.join("project");
    fs::create_dir_all(project.join(".fgos")).unwrap();
    fs::write(project.join("Cargo.toml"), "").unwrap();
    let detectors = PathDetectors { path: None };
    let ctx = context(&detectors).unwrap();
    let req = SnapshotRequest {
        trusted_root: project.clone(),
        project_root: project.clone(),
        global_dir: dir.join("home/.fgos"),
        class: SessionClass::Unconfined,
    };
    let snap = snapshot(&ctx, &req).unwrap();
    assert_eq!(snap.value["startContext"]["languages"], json!(["rust"]));
    let origin = snap
        .origins
        .iter()
        .find(|o| o.path.starts_with(&[key("startContext"), key("languages")]));
    assert_eq!(origin.map(|o| o.provenance.layer), Some("detected"));

    let before = detectors.fingerprint(&project);
    fs::write(project.join("package.json"), "").unwrap();
    assert_ne!(detectors.fingerprint(&project), before, "a marker appeared");

    fs::write(
        project.join(".fgos/config.yaml"),
        "# @fgos:v1\nstartContext:\n  languages:\n    - go\n",
    )
    .unwrap();
    let snap = snapshot(&ctx, &req).unwrap();
    assert_eq!(snap.value["startContext"]["languages"], json!(["go"]));
}
