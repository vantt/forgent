//! `fgos plan-lint` as a process: the one wiring proof of the verb (moved from `test/cli/plan-lint.test.mjs`). What
//! the lint finds is owned by `packages/execution/rust/tests/plan_lint.rs`; the path rules by the wiring module's unit
//! tests. This proves the call reaches the lint over the project's runner config and the machine's tool probe, and
//! answers with the right exit status in both outputs.
#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A project whose machine declares a tool for `impact-analysis` that is not installed, and a project pattern.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(name: &str) -> Self {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-plan-lint-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["project/.fgos", "home/.fgos"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let config = |runner: &str| format!("# @fgos:v1\n\n{{ \"runner\": {runner} }}\n");
        fs::write(
            root.join("project/.fgos/config.yaml"),
            config(r#"{ "patterns": { "seatBinding": { "schema": 1 }, "custom-pattern": { "loop": "solo", "promise": "test" } } }"#),
        )
        .unwrap();
        fs::write(
            root.join("home/.fgos/config.yaml"),
            config(r#"{ "executor": { "command": "true", "args": [] }, "executors": { "gone-graph": { "kind": "tool", "for": ["impact-analysis"], "invocations": [{ "via": "cli", "command": "fgos-no-such-tool-binary", "args": [] }] } } }"#),
        )
        .unwrap();
        Self { root }
    }

    fn write(&self, name: &str, text: &str) -> String {
        fs::write(self.root.join("project").join(name), text).unwrap();
        name.to_string()
    }

    fn lint(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos"))
            .arg("plan-lint")
            .args(args)
            .current_dir(self.root.join("project"))
            .env("HOME", self.root.join("home"))
            .env("USERPROFILE", self.root.join("home"))
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .output()
            .unwrap()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn data(output: &Output) -> Value {
    let envelope: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&output.stdout)));
    assert_eq!(envelope["contract"], "fgos.v1");
    envelope["data"].clone()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn plan_lint_answers_a_plan_and_a_phase_with_the_exit_status_of_its_findings() {
    let scene = Scene::new("cli");

    let missing = scene.lint(&[]);
    assert_eq!(missing.status.code(), Some(2), "{}", text(&missing.stderr));
    assert!(text(&missing.stderr).contains("requires a <path>"));
    let absent = scene.lint(&["no-such-plan.md"]);
    assert_eq!(absent.status.code(), Some(2));
    assert!(text(&absent.stderr).contains("is not an existing file"));

    let clean = scene.write(
        "plan.md",
        "- unit: apply the fix\n  capability: code:implement\n",
    );
    let answer = scene.lint(&[&clean, "--json"]);
    assert_eq!(answer.status.code(), Some(0), "{}", text(&answer.stderr));
    let answer = data(&answer);
    assert_eq!(answer["ok"], true);
    assert!(answer["path"].as_str().unwrap().ends_with("plan.md"));
    assert!(answer["units"][0]["description"]
        .as_str()
        .is_some_and(|d| !d.is_empty()));
    let readable = scene.lint(&[&clean]);
    assert!(text(&readable.stdout).contains("OK -- no hard findings"));

    let unserved = scene.write(
        "tool.md",
        "- unit: blast radius\n  capability: impact-analysis\n",
    );
    let failed = scene.lint(&[&unserved]);
    assert_eq!(failed.status.code(), Some(1), "{}", text(&failed.stderr));
    assert!(text(&failed.stdout).contains("HARD capability.tool-unserved"));

    scene.write(
        "phase-01-test.md",
        "## Units\n- unit: u-custom\n  capability: code:implement\n  objective: \"Test custom\"\n  pattern: custom-pattern\n",
    );
    let phase = scene.lint(&[".", "--phase", "1", "--json"]);
    assert_eq!(phase.status.code(), Some(0), "{}", text(&phase.stderr));
    let phase = data(&phase);
    assert_eq!(phase["findings"], serde_json::json!([]));
    assert!(Path::new(phase["path"].as_str().unwrap()).ends_with("phase-01-test.md"));
}
