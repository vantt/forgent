//! Whole-path proof through the `fgos` binary when a Linux disk gets another device number: an event write, a
//! branch land and a worktree create keep working when the identity record carries the prior device number as an
//! alias, and an unrecorded mismatch refuses them until `fgos doctor --fix` repairs the record.
#![cfg(target_os = "linux")]

use fgos_event_store::{identity::StoreIdentity, layout::Layout};
use fgos_git::common_dir_identity;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000bc";
const PROJECT_ID: &str = "0123456789abcdef0123456789abcdef";
const QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"plan demo phase 1","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"keep both","does":"d","gain":"g","harm":"h","cost":"c"},{"label":"fold into one","does":"d","gain":"g","harm":"h","cost":"c","recommended":true}],"recommendation":"fold into one","default":"fold into one","scope":{"allows":"one store for this plan","forbids":"changing other plans"}}}"#;

fn git(dir: &Path, args: &[&str]) -> String {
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

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// The smallest release the host accepts as active: a manifest and no files.
fn release(root: &Path) {
    let dir = root.join("release");
    fs::create_dir_all(&dir).unwrap();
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
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

fn text(out: &Output) -> String {
    format!(
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The refusal of an unrecorded renumbering names the old value and the repair.
fn assert_refused_for_identity(out: &Output, old: &str) {
    assert!(!out.status.success(), "{}", text(out));
    let said = text(out);
    assert!(
        said.contains(old) && said.contains("git-common-dir-identity"),
        "{said}"
    );
}

/// Under the fgOS gate `land` and `worktree create` are sent to a head request socket, which this test does not
/// have: only those two steps are left out there.
fn outside_the_gate() -> bool {
    let confined = fgos_identity::confined_by_os() == Some(true);
    if confined {
        eprintln!("skip: the land and worktree create steps: running under the fgOS gate");
    }
    !confined
}

struct Scene {
    root: PathBuf,
}

impl Scene {
    /// A project clone of a bare remote with a private state root, this machine's identity and a topic branch.
    fn new(tag: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-renumbered-device-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        git(
            &root,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=main",
                "remote.git",
            ],
        );
        git(&root, &["clone", "-q", "remote.git", "project"]);
        let project = root.join("project");
        git(&project, &["checkout", "-q", "-b", "main"]);
        git(&project, &["config", "fgos.machineid", &format!("m-{tag}")]);
        git(&project, &["config", "user.name", "t"]);
        git(&project, &["config", "user.email", "t@example.invalid"]);

        fs::create_dir_all(project.join("plans/demo")).unwrap();
        fs::write(project.join("plans/demo/plan.md"), "plan\n").unwrap();
        fs::create_dir_all(project.join(".fgos")).unwrap();
        fs::write(
            project.join(".fgos/project.json"),
            format!(
                "{{\"v\":1,\"projectId\":\"{PROJECT_ID}\",\"handle\":\"demo\",\"createdAt\":\"2026-01-01T00:00:00Z\"}}\n"
            ),
        )
        .unwrap();
        fs::write(project.join("src.txt"), "base\n").unwrap();
        git(&project, &["add", "-f", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        git(&project, &["push", "-q", "-u", "origin", "main"]);
        git(&project, &["remote", "set-head", "origin", "main"]);
        git(&project, &["checkout", "-q", "-b", "topic"]);
        fs::write(project.join("topic.txt"), "topic\n").unwrap();
        git(&project, &["add", "topic.txt"]);
        git(&project, &["commit", "-qm", "topic"]);
        git(&project, &["checkout", "-q", "main"]);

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
        fgos_identity::signing::mint_key(&root.join("state")).unwrap();
        fs::write(project.join(".fgos/config.yaml"), "# @fgos:v1\n").unwrap();
        fs::write(
            project.join(".git/info/exclude"),
            "fgos/\n.fgos/config.yaml\n.fgos/locks/\n.fgos/runtime/\n.fgos/observe/\n.fgos/cache/\n.fgos/instructions/\n.fgos/assignments/\n",
        )
        .unwrap();
        release(&root);
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn common_dir(&self) -> PathBuf {
        self.project().join(".git")
    }

    fn remote_main_tip(&self) -> String {
        git(
            &self.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"],
        )
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(fgos_bin());
        cmd.current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .args(args)
            .stdin(Stdio::null());
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn data(&self, args: &[&str]) -> Value {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out));
        let parsed: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", text(&out)));
        parsed["data"].clone()
    }

    /// The event write of this proof: one owner question.
    fn ask_question_output(&self) -> Output {
        let mut child = self
            .command(&["questions", "ask", "--ref", "plan:demo", "--input", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(QUESTION.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    /// Writes an event and reads it back.
    fn writes_an_event(&self) {
        let out = self.ask_question_output();
        assert!(out.status.success(), "questions ask: {}", text(&out));
        let id = String::from_utf8(out.stdout).unwrap().trim().to_owned();
        let shown = self.data(&["questions", "show", &id, "--json"]);
        assert_eq!(shown["question"]["asked"]["id"], id, "{shown}");
    }

    fn worktree_create(&self, path: &Path) -> Output {
        self.run(&["worktree", "create", path.to_str().unwrap(), "--json"])
    }

    /// Lands the topic branch, where that can run, then creates a worktree.
    fn lands_and_creates_a_worktree(&self) {
        if !outside_the_gate() {
            return;
        }
        let landed = self.data(&["land", "topic", "--json"]);
        let tip = self.remote_main_tip();
        assert_eq!(landed["mainSha"], tip, "{landed}");
        assert_eq!(git(&self.project(), &["rev-parse", "refs/heads/main"]), tip);
        let checkout = self.root.join("worktree");
        let created = self.worktree_create(&checkout);
        assert!(created.status.success(), "{}", text(&created));
        assert!(checkout.join("src.txt").is_file());
    }

    /// Leaves a store and a journal written under another device number, with the record that holds that number
    /// as an alias. Answers the old name.
    fn renumber(&self) -> String {
        let common = self.common_dir();
        let old = format!("999999999:{}", fs::metadata(&common).unwrap().ino());
        let record = common_dir_identity::Record {
            v: 1,
            identity: common_dir_identity::of_path(&common).unwrap(),
            journal_identity: old.clone(),
            aliases: vec![old.clone()],
        };
        let record_path = self.record_path();
        fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();
        fs::set_permissions(&record_path, fs::Permissions::from_mode(0o600)).unwrap();

        // The first journal operation and the first event, so both carry a name.
        let mapped = self.data(&[
            "doctor",
            "--fix",
            "--only",
            "git-publication-refspecs",
            "--json",
        ]);
        assert_eq!(
            entry(&mapped["fixed"], "git-publication-refspecs")["changed"],
            true
        );
        self.writes_an_event();

        let layout = Layout::from_common_dir(Some(&common)).unwrap();
        let mut store = StoreIdentity::recorded(&layout).unwrap().unwrap();
        store.common_dir_dev_ino = old.clone();
        fs::write(layout.store(), serde_json::to_vec(&store).unwrap()).unwrap();
        assert_eq!(
            common_dir_identity::journal_names(&common).unwrap(),
            std::slice::from_ref(&old)
        );
        old
    }

    fn record_path(&self) -> PathBuf {
        self.common_dir().join("fgos/identity.json")
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The item of a doctor report list with this id.
fn entry<'a>(list: &'a Value, id: &str) -> &'a Value {
    list.as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap_or_else(|| panic!("no {id} in {list}"))
}

#[test]
fn a_repository_whose_disk_got_another_device_number_still_writes_an_event_lands_a_branch_and_creates_a_worktree(
) {
    let scene = Scene::new("alias");
    scene.renumber();

    scene.writes_an_event();
    scene.lands_and_creates_a_worktree();
}

#[test]
fn an_unrecorded_renumbered_repository_is_refused_until_doctor_fix_repairs_it_and_then_allows_all_three_operations(
) {
    let scene = Scene::new("unrecorded");
    let old = scene.renumber();
    fs::remove_file(scene.record_path()).unwrap();

    assert_refused_for_identity(&scene.ask_question_output(), &old);
    if outside_the_gate() {
        let refused = scene.root.join("worktree-unrepaired");
        // The checkout door passes on the refusal's code only, not its text.
        let created = scene.worktree_create(&refused);
        assert!(!created.status.success(), "{}", text(&created));
        assert!(
            text(&created).contains("repository-identity-changed"),
            "{}",
            text(&created)
        );
        assert!(!refused.exists());
        let before = scene.remote_main_tip();
        assert_refused_for_identity(&scene.run(&["land", "topic", "--json"]), &old);
        assert_eq!(scene.remote_main_tip(), before);
    }

    let fixed = scene.data(&[
        "doctor",
        "--fix",
        "--only",
        "git-common-dir-identity",
        "--json",
    ]);
    let fix = entry(&fixed["fixed"], "git-common-dir-identity");
    assert_eq!(fix["changed"], true, "{fixed}");
    let row = entry(&fixed["checks"], "git-common-dir-identity");
    assert_eq!(row["passed"], true, "{row}");

    scene.writes_an_event();
    scene.lands_and_creates_a_worktree();
}
