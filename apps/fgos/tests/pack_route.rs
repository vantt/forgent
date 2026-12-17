//! The pack lane, host to pack: `fgos coding ...` over a fixture release that ships a stub pack. These are the
//! wiring proofs of the new boundary; the doors' own refusals are owned by `invocation_doors.rs` and `routing.rs`,
//! the manifest reader by `packages/host-runtime/rust/tests/packs.rs`, the pack rows by
//! `packages/session-host/rust/tests/permissions_packs.rs`, and the pack's own verbs by `domains/coding/rust/tests/`.
//! The fixture pack declares a permission row; no process proof reads it back yet, because `fgos can-i` outside a
//! head is refused by admission (backlog row p-24hbfnvlnd).
#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static SCENES: AtomicUsize = AtomicUsize::new(0);

/// Writes each argument on a line of `argv`, the host and state root it was given on the lines of `env`, and exits 7.
const STUB_PACK: &str = r#"#!/bin/sh
: > "$PACK_STUB_OUT/argv"
for a in "$@"; do printf '%s\n' "$a" >> "$PACK_STUB_OUT/argv"; done
printf '%s\n%s\n' "$FGOS_HOST_BIN" "$FGOS_STATE_ROOT" > "$PACK_STUB_OUT/env"
exit 7
"#;

const PACK_YAML: &str = r#"contract: domain-pack.v1
name: coding
version: 9.9.9
binary: fgos-coding
verbs:
- name: authority
  invoke: fgos coding authority <locate|check>
  description: A fixture verb.
  subcommands:
    locate:
      description: Locate.
      parameters:
        type: object
        properties:
          sentence: { type: string, description: The sentence. }
          limit: { type: integer, description: At most. }
    check:
      description: Check.
      parameters:
        type: object
        properties:
          all: { type: boolean, description: Everything. }
- name: verify
  invoke: fgos coding verify [--base <ref>]
  description: A fixture verb without sub-verbs.
  parameters:
    type: object
    properties:
      base: { type: string, description: The base. }
permissions:
  planner:
  - prefix: coding authority locate
    decision: allow
    read: true
"#;

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

struct Scene {
    root: PathBuf,
}

impl Scene {
    /// A git project with a store, and a release that ships the stub pack when `ships_pack`.
    fn new(ships_pack: bool) -> Self {
        let root = std::env::temp_dir().join(format!(
            "fgos-pack-route-{}-{}",
            std::process::id(),
            SCENES.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&root);
        for dir in [
            "project/.fgos",
            "state",
            "out",
            "release/bin",
            "release/share/fgos/domains/coding",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let root = fs::canonicalize(root).unwrap();
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(root.join("project"))
            .status()
            .unwrap();
        assert!(status.success());
        let release = root.join("release");
        let pack_yaml = release.join("share/fgos/domains/coding/pack.yaml");
        fs::write(&pack_yaml, PACK_YAML).unwrap();
        let pack_bin = release.join("bin/fgos-coding");
        fs::write(&pack_bin, STUB_PACK).unwrap();
        fs::set_permissions(&pack_bin, fs::Permissions::from_mode(0o755)).unwrap();
        let mut files = vec![serde_json::json!({
            "path": "share/fgos/domains/coding/pack.yaml",
            "kind": "file",
            "digest": digest(PACK_YAML.as_bytes()),
            "mode": "644",
            "class": "immutable-doc",
        })];
        let mut entries = serde_json::json!({ "fgos": "bin/fgos" });
        if ships_pack {
            files.push(serde_json::json!({
                "path": "bin/fgos-coding",
                "kind": "file",
                "digest": digest(STUB_PACK.as_bytes()),
                "mode": "755",
                "class": "native-host",
            }));
            entries["packs"] = serde_json::json!({ "coding": "bin/fgos-coding" });
        }
        let mut manifest = serde_json::json!({
            "schemaVersion": 2,
            "artifactDigest": "sha256:pending",
            "entries": entries,
            "components": { "payload": { "root": "share/fgos", "digest": "sha256:pending" } },
            "target": { "os": "linux", "arch": "x64" },
            "files": files,
        });
        let parsed =
            fgos_distribution::manifest::parse_manifest_str(&manifest.to_string()).unwrap();
        manifest["components"]["payload"]["digest"] = serde_json::json!(
            fgos_distribution::verify::content_payload_digest(&parsed, "share/fgos").unwrap()
        );
        manifest.as_object_mut().unwrap().remove("artifactDigest");
        let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
        manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
        fs::write(
            release.join("manifest.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn host(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos"))
            .args(args)
            .current_dir(self.project())
            .env_remove("FGOS_CONFINED")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .env_remove("FGOS_HEAD_PERSONA")
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .env(
                "FGOS_ACTIVE_MANIFEST_PATH",
                self.root.join("release/manifest.json"),
            )
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("PACK_STUB_OUT", self.root.join("out"))
            .output()
            .unwrap()
    }

    /// The lines the stub pack wrote to `name`; `None` when it never ran.
    fn stub(&self, name: &str) -> Option<Vec<String>> {
        let text = fs::read_to_string(self.root.join("out").join(name)).ok()?;
        Some(text.lines().map(str::to_owned).collect())
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_coding_prefix_execs_the_pack_named_by_the_manifest_with_the_rest_of_argv_the_root_and_the_pinned_state_root(
) {
    let scene = Scene::new(true);
    let output = scene.host(&[
        "coding",
        "authority",
        "locate",
        "atomic write",
        "--limit",
        "2",
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "authority",
            "locate",
            "atomic write",
            "--limit",
            "2",
            "--dir",
            scene.project().to_str().unwrap(),
        ]
    );
    let env = scene.stub("env").unwrap();
    assert_eq!(
        Path::new(&env[0]).canonicalize().unwrap(),
        Path::new(env!("CARGO_BIN_EXE_fgos"))
            .canonicalize()
            .unwrap(),
        "the pack calls back into the host that ran it"
    );
    assert_eq!(env[1], scene.root.join("state").to_str().unwrap());

    // A `--dir` the caller names is passed as given, never doubled.
    let dir = scene.project();
    let output = scene.host(&[
        "coding",
        "authority",
        "check",
        "--all",
        "--dir",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "authority",
            "check",
            "--all",
            "--dir",
            dir.to_str().unwrap()
        ]
    );
}

#[test]
fn a_pack_not_shipped_or_a_verb_sub_or_flag_the_pack_does_not_declare_is_refused_by_name_before_anything_runs(
) {
    let unshipped = Scene::new(false);
    let output = unshipped.host(&["coding", "authority", "locate", "x"]);
    assert_eq!(
        output.status.code(),
        Some(fgos_host_runtime::exit_codes::precondition())
    );
    assert!(
        stderr(&output).contains("pack-not-shipped"),
        "{}",
        stderr(&output)
    );

    let scene = Scene::new(true);
    for (args, said) in [
        (
            vec!["coding"],
            "coding requires a subcommand. Available: authority, verify",
        ),
        (
            vec!["coding", "nope"],
            "unknown coding subcommand \"nope\". Available: authority, verify",
        ),
        (
            vec!["coding", "authority", "nope"],
            "unknown coding authority subcommand \"nope\". Available: check, locate",
        ),
        (
            vec!["coding", "authority", "check", "--limit", "2"],
            "unknown flag \"--limit\" for \"fgos coding authority check\"",
        ),
        // The root door refuses an empty `--dir` for a pack verb as for any verb that is not lenient.
        (
            vec!["coding", "authority", "check", "--all", "--dir", ""],
            "dir",
        ),
    ] {
        let output = scene.host(&args);
        assert_eq!(
            output.status.code(),
            Some(fgos_host_runtime::exit_codes::validation()),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(said),
            "{args:?}: {}",
            stderr(&output)
        );
    }
    assert_eq!(unshipped.stub("argv"), None);
    assert_eq!(scene.stub("argv"), None, "no refused call reached the pack");
}

#[test]
fn the_resolved_root_is_passed_before_double_dash_so_runner_args_reach_the_pack_unchanged() {
    let scene = Scene::new(true);
    let output = scene.host(&[
        "coding",
        "verify",
        "--base",
        "main",
        "--",
        "--test-concurrency",
        "2",
        "--dir",
        "elsewhere",
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "verify",
            "--base",
            "main",
            "--dir",
            scene.project().to_str().unwrap(),
            "--",
            "--test-concurrency",
            "2",
            "--dir",
            "elsewhere",
        ]
    );
}

#[test]
fn a_pack_verb_without_sub_verbs_checks_its_own_parameters() {
    let scene = Scene::new(true);
    let output = scene.host(&["coding", "verify", "--nope", "x"]);
    assert_eq!(
        output.status.code(),
        Some(fgos_host_runtime::exit_codes::validation()),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("unknown flag \"--nope\""),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        scene.stub("argv"),
        None,
        "the refused call never reached the pack"
    );
}
