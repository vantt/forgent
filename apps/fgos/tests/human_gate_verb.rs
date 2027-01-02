//! `fgos gate` as a process over a real Store in a temporary repository: `ask` prints the `fgos questions answer`
//! command that approves it, then `show --pending`; that answer from under an agent CLI refuses `answer-not-owner` and
//! writes nothing; from a plain process it grants and `require` passes; `risk` reads the project's `riskPaths` classes. The rules are owned by the crate's tests
//! (`packages/human-gate/rust/tests/`); this file proves the binary wires them. Callers are real processes: the
//! owner runs as an orphaned background subshell, the agent under a copy of `/bin/sh` named `claude`.
#![cfg(target_os = "linux")]

use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000bb";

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

const SUBJECT: &str = r#"{"kind":"plan","ref":"work:tsk-gate","facts":{"writes":["docs/a.md"]}}"#;

/// The row the gate's subject names, recorded through the work-item door.
const ROW: &str = "---\nid: tsk-gate\ntitle: Write docs\nstatus: proposed\npriority: P2\narea: platform\ncreated: 2026-12-16\n---\n\n# Why\n\nd\n\n# Done when\n\nd\n";

const QUESTION: &str = r#"{"stage":"planning","headline":"Approve the plan of tsk-gate?","blocks":"materialize tsk-gate","parts":{"what":"the plan writes docs/a.md","cause":"the gate asks before a plan runs","options":[{"label":"approve","does":"d","gain":"g","harm":"h","cost":"c","recommended":true},{"label":"decline","does":"d","gain":"g","harm":"h","cost":"c"}],"recommendation":"approve","default":"the plan waits","scope":{"allows":"docs/a.md","forbids":"anything else"}}}"#;

/// A repository with one commit, a work-item record holding the row `tsk-gate`, two `riskPaths` classes, a private state root with
/// a machine id, and what an initialised project holds before its first append.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-gate-verb-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let project = root.join("project");
        fs::create_dir_all(project.join("docs")).unwrap();
        git(&root, &["init", "-q", "-b", "work", "project"]);
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::write(project.join("docs/a.md"), "a\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        fs::create_dir_all(project.join(".fgos")).unwrap();
        fs::write(
            project.join(".fgos/config.yaml"),
            "riskPaths:\n  classes:\n    migrations:\n      risk: high\n      patterns: [\"**/migrations/**\"]\n    ci:\n      risk: medium\n      patterns: [\".github/workflows/**\"]\n",
        )
        .unwrap();
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            for dir in [root.join("state"), project.join(".git/fgos"), locks] {
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        fs::write(root.join("subject.json"), SUBJECT).unwrap();
        fs::write(root.join("row.md"), ROW).unwrap();
        // The coding domain's compiled registry, as a project that keeps its own domains has it: the row opens there.
        fs::create_dir_all(project.join("domains/coding")).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding/compiled.json"),
            project.join("domains/coding/compiled.json"),
        )
        .unwrap();
        let scene = Self { root };
        let row = scene.run(
            &[
                "backlog",
                "import",
                scene.root.join("row.md").to_str().unwrap(),
                "--json",
            ],
            b"",
        );
        assert_eq!(
            row.code, 0,
            "the row is recorded: {} {}",
            row.stdout, row.stderr
        );
        scene
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn command(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION);
        command
    }

    /// A call from this test process, whose ancestry is whatever ran the tests.
    fn run(&self, args: &[&str], stdin: &[u8]) -> Answer {
        let mut child = self
            .command(&fgos_bin())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin);
        answer(child.wait_with_output().unwrap())
    }

    /// A call from under a process the kernel names `claude`: a copy of the shell, which runs fgos as its child.
    fn run_under_agent(&self, args: &[&str]) -> Answer {
        let agent = self.root.join("claude");
        fgos_process::test_support::install_executable(
            &fs::canonicalize("/bin/sh").unwrap(),
            &agent,
        );
        let out = self
            .command(&agent)
            .arg("-c")
            .arg(r#""$@""#)
            .arg("claude")
            .arg(fgos_bin())
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        answer(out)
    }

    /// A call as the owner at a terminal.
    fn run_as_owner(&self, args: &[&str]) -> Answer {
        answer(run_orphaned(
            self.command(Path::new("sh")),
            &self.root,
            &fgos_bin(),
            args,
        ))
    }

    fn subject_path(&self) -> String {
        self.root.join("subject.json").display().to_string()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// `bin args` as the owner at a terminal calls it: from an orphaned background subshell of `sh`, so no agent CLI is
/// among its ancestors, whatever runs the tests. `sh` carries the call's environment; `scratch` takes its output.
pub(crate) fn run_orphaned(mut sh: Command, scratch: &Path, bin: &Path, args: &[&str]) -> Output {
    use std::os::unix::process::ExitStatusExt;
    let (out, err, rc) = (
        scratch.join("owner.out"),
        scratch.join("owner.err"),
        scratch.join("owner.rc"),
    );
    for file in [&out, &err, &rc] {
        let _ = fs::remove_file(file);
    }
    let script =
        r#"( sleep 1; "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC" ) < /dev/null > /dev/null 2>&1 &"#;
    let status = sh
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(bin)
        .args(args)
        .env("OUT", &out)
        .env("ERR", &err)
        .env("RC", &rc)
        .status()
        .unwrap();
    assert!(status.success());
    let until = Instant::now() + Duration::from_secs(60);
    while !rc.exists() || fs::read_to_string(&rc).unwrap().trim().is_empty() {
        assert!(Instant::now() < until, "the owner's call never finished");
        std::thread::sleep(Duration::from_millis(100));
    }
    let code: i32 = fs::read_to_string(&rc).unwrap().trim().parse().unwrap();
    Output {
        status: std::process::ExitStatus::from_raw(code << 8),
        stdout: fs::read(&out).unwrap(),
        stderr: fs::read(&err).unwrap(),
    }
}

struct Answer {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Answer {
    fn data(&self) -> Value {
        let envelope: Value = serde_json::from_str(&self.stdout)
            .unwrap_or_else(|e| panic!("not JSON ({e}): {}\n{}", self.stdout, self.stderr));
        envelope["data"].clone()
    }
}

fn answer(out: Output) -> Answer {
    Answer {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

#[test]
fn an_ask_waits_until_the_owner_answers_it_through_the_questions_door_and_an_agent_cannot() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("grant");
    let subject = scene.subject_path();
    let stdin = format!(r#"{{"subject":{SUBJECT},"input":{QUESTION}}}"#);
    let asked = scene.run(
        &["gate", "ask", "--subject", "-", "--input", "-"],
        stdin.as_bytes(),
    );
    assert_eq!(asked.code, 0, "ask: {}{}", asked.stdout, asked.stderr);
    let id = asked.stdout.lines().next().unwrap().trim().to_owned();
    // The ask names the one verb that answers it, with the approving option's label.
    assert!(
        asked
            .stdout
            .contains(&format!("fgos questions answer {id} --option \"approve\"")),
        "{}",
        asked.stdout
    );

    let pending = scene.run(&["gate", "show", "--pending", "--json"], b"");
    assert_eq!(pending.code, 0, "{}", pending.stderr);
    assert_eq!(
        pending.data()["subjects"][0]["pending"][0]["askId"],
        id.as_str()
    );

    let required = scene.run(&["gate", "require", "--subject", &subject, "--json"], b"");
    assert_eq!(
        required.code, 3,
        "consent-missing is a conflict: {}",
        required.stderr
    );
    assert!(
        required.stderr.contains("[consent-missing]") && required.stderr.contains(&id),
        "{}",
        required.stderr
    );

    let approve = ["questions", "answer", &id, "--option", "approve", "--json"];
    let agent = scene.run_under_agent(&approve);
    assert_ne!(agent.code, 0);
    assert!(
        agent.stderr.contains("[on-word-of-required]"),
        "{}{}",
        agent.stdout,
        agent.stderr
    );
    let still = scene.run(&["gate", "show", "--pending", "--json"], b"");
    assert_eq!(
        still.data()["subjects"][0]["pending"][0]["askId"],
        id.as_str(),
        "the agent wrote nothing"
    );

    let owner = scene.run_as_owner(&approve);
    assert_eq!(
        owner.code, 0,
        "owner answer: {}{}",
        owner.stdout, owner.stderr
    );
    let required = scene.run(&["gate", "require", "--subject", &subject, "--json"], b"");
    assert_eq!(required.code, 0, "require: {}", required.stderr);
    assert_eq!(required.data()["grant"]["askId"], id.as_str());
    assert_eq!(required.data()["grant"]["source"], "answer");
}

#[test]
fn risk_reads_the_project_risk_paths_classes() {
    let scene = Scene::new("risk");
    let out = scene.run(
        &["gate", "risk", "--paths", "-", "--json"],
        br#"["db/migrations/001.sql", ".github/workflows/ci.yml", "docs/a.md"]"#,
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    let data = out.data();
    assert_eq!(data["riskClass"], "high");
    assert_eq!(data["matched"].as_array().unwrap().len(), 2);
}
