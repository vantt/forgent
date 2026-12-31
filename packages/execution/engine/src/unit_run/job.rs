//! A tool's job as a seat (OS-D15). A job binding (`transport: "job"`, bound by `fgos_execution::bind`) names an argv;
//! the seat runs it through the process door in the unit's worktree, bounded by the job's `timeoutSec`, and its end
//! becomes the seat's Run Result. The unit run then judges, commits and settles the seat exactly as it does an agent
//! seat; a job takes no account lease and leaves no assignment run directory.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use super::verify::{run_argv, Verdict};

/// The bound a job with no `timeoutSec` runs under: the run timeout ceiling (four hours).
const JOB_TIMEOUT_CEILING_SEC: u64 = 4 * 3600;

/// Whether a binding is a tool's job.
pub fn is_job(bound: &Value) -> bool {
    bound.get("transport").and_then(Value::as_str) == Some("job") && bound.get("job").is_some()
}

/// Run the job a binding names in `worktree` and answer its Run Result: the exit code and the output's tail and
/// digest under `job`, and a classification whose failure code says why a job did not pass (`job-exit`,
/// `job-timeout`, `job-not-started`).
pub fn run_job(bound: &Value, worktree: &Path) -> Value {
    let job = &bound["job"];
    let argv: Vec<String> = job["argv"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|arg| arg.as_str().map(str::to_string))
        .collect();
    let timeout_sec = job["timeoutSec"]
        .as_u64()
        .unwrap_or(JOB_TIMEOUT_CEILING_SEC);
    let ended = run_argv(&argv, worktree, Duration::from_secs(timeout_sec));
    let failure = match ended.verdict {
        Verdict::Pass => None,
        Verdict::Findings => Some("job-exit"),
        Verdict::Infrastructure("timeout") => Some("job-timeout"),
        Verdict::Infrastructure(_) => Some("job-not-started"),
    };
    let mut classification = match failure {
        None => json!({
            "execution": { "status": "completed", "exitCode": ended.status },
            "assessment": { "verdict": "pass" },
            "confidence": { "level": "verified" },
            "policy": { "disposition": "allow" },
            "failure": null,
        }),
        Some(code) => json!({
            "execution": { "status": "failed", "exitCode": ended.status },
            "assessment": { "verdict": "not-applicable" },
            "confidence": { "level": "failed" },
            "policy": { "disposition": "allow" },
            "failure": { "family": "unknown", "code": code },
        }),
    };
    let outcome = fgos_run_result::derive_outcome(&classification);
    classification["outcome"] = json!({ "category": outcome.category, "reason": outcome.reason });
    json!({
        "runId": null,
        "classification": classification,
        "job": {
            "executor": bound["executor"],
            "invocation": bound["invocation"],
            "argv": argv,
            "exitCode": ended.status,
            "how": ended.how,
            "tail": ended.tail,
            "outputDigest": ended.output_digest,
            "durationMs": ended.duration_ms,
        },
    })
}

#[cfg(all(test, unix))]
mod build_directory_tests {
    use super::run_job;
    use serde_json::json;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const SCENE: &str = "FGOS_TEST_BUILD_DIRECTORY_SCENE";
    const NAME: &str =
        "unit_run::job::build_directory_tests::a_tool_job_in_a_worktree_runs_that_worktrees_code";

    fn run(cwd: &Path, program: &str, args: &[&str]) -> String {
        let out = Command::new(program)
            .args(args)
            .current_dir(cwd)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{program} {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// A linked worktree holding a program that prints a function only this tree has, once the program of the
    /// `other` tree is running too.
    fn tree(main: &Path, name: &str, other: &str) -> PathBuf {
        let path = format!("../main-worktrees/{name}");
        run(main, "git", &["worktree", "add", "-q", "-b", name, &path]);
        let tree = main.parent().unwrap().join("main-worktrees").join(name);
        std::fs::create_dir_all(tree.join("src")).unwrap();
        std::fs::write(
            tree.join("Cargo.toml"),
            "[package]\nname = \"tiny\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(
            tree.join("src/lib.rs"),
            format!("pub fn only_{name}() -> &'static str {{ \"{name}\" }}\n"),
        )
        .unwrap();
        std::fs::write(
            tree.join("src/main.rs"),
            format!(
                "fn main() {{\n\
                 std::fs::write(\"../{name}.running\", \"\").unwrap();\n\
                 for _ in 0..1200 {{\n\
                 if std::path::Path::new(\"../{other}.running\").exists() {{\n\
                 return println!(\"{{}}\", tiny::only_{name}());\n\
                 }}\n\
                 std::thread::sleep(std::time::Duration::from_millis(100));\n\
                 }}\n\
                 panic!(\"ran alone\");\n\
                 }}\n"
            ),
        )
        .unwrap();
        tree
    }

    // No other test proves this: the job's environment over a caller's shared directory, with real cargo. The scene
    // runs in a process of its own because the shared directory is named in the caller's environment.
    #[test]
    fn a_tool_job_in_a_worktree_runs_that_worktrees_code() {
        let Some(root) = std::env::var_os(SCENE).map(PathBuf::from) else {
            let root = fgos_process::test_support::temp_dir()
                .join(format!("fgos-build-directory-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("main")).unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args([NAME, "--exact", "--nocapture"])
                .env(SCENE, &root)
                .env("CARGO_TARGET_DIR", root.join("shared"))
                .status()
                .unwrap();
            assert!(status.success());
            let _ = std::fs::remove_dir_all(&root);
            return;
        };
        let main = root.join("main");
        run(&main, "git", &["init", "-q", "-b", "main"]);
        run(
            &main,
            "git",
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "one",
            ],
        );
        // B is written before A is built, so B's sources are older than everything A leaves in a shared directory.
        let b = tree(&main, "b", "a");
        let a = tree(&main, "a", "b");
        run(&a, "cargo", &["build", "-q", "--offline"]);
        let job = |at: &Path| {
            run_job(
                &json!({ "job": { "argv": ["cargo", "run", "-q", "--offline"] } }),
                at,
            )
        };
        let (of_a, of_b) = std::thread::scope(|scope| {
            let of_a = scope.spawn(|| job(&a));
            let of_b = job(&b);
            (of_a.join().unwrap(), of_b)
        });
        for (ran, name) in [(of_a, "a"), (of_b, "b")] {
            assert_eq!(ran["job"]["exitCode"], 0, "{ran}");
            assert!(ran["job"]["tail"].as_str().unwrap().contains(name), "{ran}");
        }
        assert!(root.join("main-worktrees/targets/b").is_dir());
    }
}
