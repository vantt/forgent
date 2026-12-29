//! A fixture release that ships a stub coding pack, and the host verbs that read that pack: the backlog door checks a
//! plan before it is set `ready` with the check verb of the plan model the manifest declares (`planModel`, here
//! `plan check`, asked `--as ready`), and the land door reads the config key the pack's manifest names for its
//! generated files (`generatedFiles`) without starting it. The stub's answer is the test's;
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
- name: plan
  invoke: fgos coding plan check <dir>
  description: A fixture verb.
  subcommands:
    check:
      description: Check.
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
planModel:
  contract: plan-v1
  files: plans/*/plan.md
  check: plan check
"#;

/// The repository's own coding pack manifest, for a release whose plan model must be the one the repository declares.
pub(crate) const OWN_CODING_PACK: &str = include_str!("../../../domains/coding/pack.yaml");

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

pub(crate) struct Scene {
    pub(crate) root: PathBuf,
}

impl Scene {
    /// A git project with a store, and a release that ships the stub pack when `ships_pack`.
    pub(crate) fn new(ships_pack: bool) -> Self {
        Self::with_pack(ships_pack, PACK_YAML)
    }

    /// As `new`, with `pack_yaml` as the release's coding pack manifest.
    pub(crate) fn with_pack(ships_pack: bool, pack_yaml: &str) -> Self {
        let root = fgos_process::test_support::temp_dir().join(format!(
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
        fs::write(
            release.join("share/fgos/domains/coding/pack.yaml"),
            pack_yaml,
        )
        .unwrap();
        let pack_bin = release.join("bin/fgos-coding");
        fgos_process::test_support::install_script(&pack_bin, STUB_PACK.as_bytes());
        let mut files = vec![serde_json::json!({
            "path": "share/fgos/domains/coding/pack.yaml",
            "kind": "file",
            "digest": digest(pack_yaml.as_bytes()),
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

    /// The variables that make a host run from this scene's release.
    pub(crate) fn release_vars(&self) -> [(&'static str, PathBuf); 2] {
        [
            ("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release")),
            (
                "FGOS_ACTIVE_MANIFEST_PATH",
                self.root.join("release/manifest.json"),
            ),
        ]
    }

    pub(crate) fn host(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos"))
            .args(args)
            .current_dir(self.project())
            .env_remove("FGOS_CONFINED")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .env_remove("FGOS_HEAD_PERSONA")
            .env_remove("FGOS_HEAD_ROLE")
            .envs(self.release_vars())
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

fn git(dir: &std::path::Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

const FIVE_LINES: &str = "l1\nl2\nl3\nl4\nl5\n";

/// A project cloned from a bare remote whose config lists `gen.txt` under `verify.regenerate.files`, with a branch
/// `topic` and `main` that changed different lines of it, and a release whose coding pack manifest names that key
/// when `names_key`.
fn land_scene(names_key: bool) -> Scene {
    let pack_yaml = if names_key {
        format!("{PACK_YAML}generatedFiles: verify.regenerate.files\n")
    } else {
        PACK_YAML.to_owned()
    };
    let scene = Scene::with_pack(true, &pack_yaml);
    let project = scene.project();
    git(
        &scene.root,
        &[
            "init",
            "-q",
            "--bare",
            "--initial-branch=main",
            "remote.git",
        ],
    );
    let remote = scene.root.join("remote.git");
    git(
        &project,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    git(&project, &["checkout", "-q", "-b", "main"]);
    // The land merges in a candidate checkout, which needs an author.
    git(&project, &["config", "user.name", "t"]);
    git(&project, &["config", "user.email", "t@example.invalid"]);
    let locks = project.join(".git/fgos/events/locks");
    fs::create_dir_all(&locks).unwrap();
    for dir in [scene.root.join("state"), project.join(".git/fgos"), locks] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fgos_identity::machine::mint_here(&scene.root.join("state")).unwrap();
    // The fence an initialised project holds, kept out of the commits like every other local file.
    let fence = project.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    fs::write(
        project.join(".git/info/exclude"),
        ".fgos/locks/\n.fgos/runtime/\n.fgos/observe/\n",
    )
    .unwrap();
    fs::write(
        project.join(".fgos/project.json"),
        "{\"v\":1,\"projectId\":\"0123456789abcdef0123456789abcdef\",\"handle\":\"demo\",\"createdAt\":\"2026-01-01T00:00:00Z\"}\n",
    )
    .unwrap();
    fs::write(
        project.join(".fgos/config.yaml"),
        "# @fgos:v1\nverify:\n  regenerate:\n    run: \"true\"\n    files:\n    - gen.txt\n",
    )
    .unwrap();
    fs::write(project.join("gen.txt"), FIVE_LINES).unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "init"]);
    git(&project, &["push", "-q", "-u", "origin", "main"]);
    git(&project, &["remote", "set-head", "origin", "main"]);
    git(&project, &["checkout", "-q", "-b", "topic"]);
    fs::write(project.join("gen.txt"), "mine\nl2\nl3\nl4\nl5\n").unwrap();
    git(&project, &["commit", "-qam", "topic"]);
    git(&project, &["checkout", "-q", "main"]);
    fs::write(project.join("gen.txt"), "l1\nl2\nl3\nl4\ntheirs\n").unwrap();
    git(&project, &["commit", "-qam", "main"]);
    git(&project, &["push", "-q", "origin", "main"]);
    scene
}

#[test]
fn a_generated_file_both_sides_changed_lands_by_the_key_the_pack_manifest_names_and_starts_no_pack()
{
    // Why no existing test proves it: the land crate owns the overlap rule over a given list
    // (`packages/land/rust/tests/land.rs`); this is the host reading that list from the shipped pack's manifest.
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the land runs under the fgOS gate");
        return;
    }
    let scene = land_scene(true);
    let landed = data(&scene.host(&["land", "topic", "--json"]));
    let remote = scene.root.join("remote.git");
    assert_eq!(
        landed["mainSha"],
        git(&remote, &["rev-parse", "main"]),
        "{landed}"
    );
    assert_eq!(
        git(&remote, &["show", "main:gen.txt"]),
        "mine\nl2\nl3\nl4\ntheirs"
    );
    assert_eq!(scene.stub("argv"), None, "the land started the pack");

    // A pack that names no key adds no generated file: the same land is a base overlap.
    let unnamed = land_scene(false);
    let refused = unnamed.host(&["land", "topic", "--json"]);
    assert!(!refused.status.success());
    assert!(
        stderr(&refused).contains("land-base-overlap"),
        "{}",
        stderr(&refused)
    );
    assert_eq!(unnamed.stub("argv"), None, "the land started the pack");
}
