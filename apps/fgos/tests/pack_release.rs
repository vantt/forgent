//! A fixture release that ships a stub coding pack, and the host verbs that ask that pack for an answer: the backlog
//! door checks a plan before it is set `ready` (`coding plan check --as ready`). The stub's answer is the test's;
//! the rules the real pack applies are owned by `domains/coding/rust/tests/plan_check.rs`, the pack lane's own
//! wiring by `pack_route.rs`, which builds its scene here.
#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static SCENES: AtomicUsize = AtomicUsize::new(0);

/// Writes each argument on a line of `argv`, the host and state root it was given on the lines of `env` and its
/// standard input to `stdin`; prints the test's `answer` and exits with the test's `code` (7 when none is set).
const STUB_PACK: &str = r#"#!/bin/sh
: > "$PACK_STUB_OUT/argv"
for a in "$@"; do printf '%s\n' "$a" >> "$PACK_STUB_OUT/argv"; done
printf '%s\n%s\n' "$FGOS_HOST_BIN" "$FGOS_STATE_ROOT" > "$PACK_STUB_OUT/env"
cat > "$PACK_STUB_OUT/stdin"
if [ -f "$PACK_STUB_OUT/answer" ]; then cat "$PACK_STUB_OUT/answer"; fi
exit "$(cat "$PACK_STUB_OUT/code" 2>/dev/null || echo 7)"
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

pub(crate) struct Scene {
    pub(crate) root: PathBuf,
}

impl Scene {
    /// A git project with a store, and a release that ships the stub pack when `ships_pack`.
    pub(crate) fn new(ships_pack: bool) -> Self {
        let root = std::env::temp_dir().join(format!(
            "fgos-pack-release-{}-{}",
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

    pub(crate) fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    pub(crate) fn host(&self, args: &[&str]) -> Output {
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
    pub(crate) fn stub(&self, name: &str) -> Option<Vec<String>> {
        let text = fs::read_to_string(self.root.join("out").join(name)).ok()?;
        Some(text.lines().map(str::to_owned).collect())
    }

    /// Makes the stub pack print `stdout` and exit with `code` from now on, and forgets what it wrote before.
    pub(crate) fn answer(&self, code: i32, stdout: &str) {
        let out = self.root.join("out");
        let _ = fs::remove_file(out.join("argv"));
        fs::write(out.join("answer"), stdout).unwrap();
        fs::write(out.join("code"), code.to_string()).unwrap();
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const PLAN: &str = "261217-0000-demo";

/// `--json` output of `coding plan check` for one plan with `errors`, as the pack prints it.
fn report(errors: &[&str]) -> String {
    let errors: Vec<_> = errors
        .iter()
        .map(|message| serde_json::json!({ "code": "rule", "message": message }))
        .collect();
    let data = serde_json::json!({
        "ok": errors.is_empty(),
        "plans": [{ "dir": PLAN, "legacy": false, "ok": errors.is_empty(), "errors": errors, "warnings": [] }],
    });
    serde_json::json!({ "contract": "fgos.v1", "data": data }).to_string()
}

/// A scene whose project holds the demo plan, on a machine with an id.
fn plan_scene(ships_pack: bool) -> Scene {
    let scene = Scene::new(ships_pack);
    // What an initialised project and machine hold before the first append: owner-only store directories and an id.
    let locks = scene.project().join(".git/fgos/events/locks");
    fs::create_dir_all(&locks).unwrap();
    for dir in [
        scene.root.join("state"),
        scene.project().join(".git/fgos"),
        locks,
    ] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fgos_identity::machine::mint_here(&scene.root.join("state")).unwrap();
    let dir = scene.project().join(format!("plans/{PLAN}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("plan.md"),
        "---\ntitle: demo\nstatus: draft\n---\n",
    )
    .unwrap();
    scene
}

fn set_ready(scene: &Scene, address: &str) -> Output {
    scene.host(&["backlog", "set", address, "--status", "ready", "--json"])
}

/// The `data` of a verb that answered.
fn data(output: &Output) -> serde_json::Value {
    assert!(output.status.success(), "{}", stderr(output));
    serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["data"].clone()
}

#[test]
fn a_plan_the_coding_pack_fails_is_refused_ready_naming_five_errors_and_writes_no_event() {
    let scene = plan_scene(true);
    let address = format!("plan:{PLAN}");
    scene.answer(1, &report(&["e1", "e2", "e3", "e4", "e5", "e6"]));
    let refused = set_ready(&scene, &address);
    assert!(!refused.status.success());
    let said = stderr(&refused);
    assert!(said.contains("plan-contract-failed"), "{said}");
    assert!(
        said.contains("e1; e2; e3; e4; e5 (and 1 more)") && !said.contains("e6"),
        "{said}"
    );
    let main = scene.project();
    let plan_dir = main.join(format!("plans/{PLAN}"));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "plan",
            "check",
            plan_dir.to_str().unwrap(),
            "--as",
            "ready",
            "--dir",
            main.to_str().unwrap(),
            "--json",
        ]
    );

    // A pack that answers no report refuses with what it said.
    scene.answer(4, "");
    let refused = set_ready(&scene, &address);
    assert!(
        stderr(&refused).contains("plan-contract-failed"),
        "{}",
        stderr(&refused)
    );

    // Nothing was written: the first accepted write is the passing one.
    scene.answer(0, &report(&[]));
    let answer = data(&set_ready(&scene, &address));
    assert_eq!(answer["versions"].as_array().unwrap().len(), 1, "{answer}");
    assert!(answer.get("planCheck").is_none(), "{answer}");
}

#[test]
fn a_phase_address_set_ready_asks_no_pack_and_a_release_without_the_pack_says_it_checked_nothing() {
    let scene = plan_scene(true);
    scene.answer(1, &report(&["never asked"]));
    data(&set_ready(&scene, &format!("plan:{PLAN}#phase-1")));
    assert_eq!(scene.stub("argv"), None, "a phase is not checked");

    let unshipped = plan_scene(false);
    let answer = data(&set_ready(&unshipped, &format!("plan:{PLAN}")));
    assert_eq!(answer["planCheck"], "not-shipped", "{answer}");
}
