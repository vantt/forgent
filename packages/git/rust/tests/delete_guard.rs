//! The main-checkout delete guard over its recorded vectors (`contracts/delete-guard-vectors.v1.json`): each case
//! runs in a fresh main checkout, linked worktree and plain directory, and every refusal must also pass the keyword
//! prefilter the hook rows run before they start the guard (a refused command the prefilter skips is a wipe the
//! guard never sees).
#![cfg(unix)]

use fgos_git::delete_guard::{delete_guard_refusal, judge_delete_command, DeleteGuardCall};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

fn contract(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(name);
    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
}

/// A fresh layout: a main checkout, a linked worktree registered in it, a plain directory and a missing path.
struct Layout {
    base: PathBuf,
}

impl Layout {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = fgos_process::test_support::temp_dir().join(format!(
            "fgos-delete-guard-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let base = fs::canonicalize(&dir).unwrap();
        let layout = Self { base };
        let main = layout.main();
        for sub in [
            ".fgos/runtime",
            ".claude",
            "target",
            "node_modules",
            "src",
            ".git/worktrees/harden-x",
        ] {
            fs::create_dir_all(main.join(sub)).unwrap();
        }
        let worktree = layout.worktree();
        fs::create_dir_all(worktree.join(".fgos")).unwrap();
        let admin = main.join(".git/worktrees/harden-x");
        fs::write(
            worktree.join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .unwrap();
        fs::write(admin.join("commondir"), "../..\n").unwrap();
        fs::write(
            admin.join("gitdir"),
            format!("{}\n", worktree.join(".git").display()),
        )
        .unwrap();
        fs::create_dir_all(layout.base.join("scratch")).unwrap();
        layout
    }

    fn main(&self) -> PathBuf {
        self.base.join("projects/forgent")
    }

    fn worktree(&self) -> PathBuf {
        self.base.join("projects/forgent-worktrees/harden-x")
    }

    fn fill(&self, text: &str) -> String {
        text.replace("{main}", &self.main().display().to_string())
            .replace("{worktree}", &self.worktree().display().to_string())
            .replace("{plain}", &self.base.join("scratch").display().to_string())
            .replace(
                "{missing}",
                &self
                    .base
                    .join("projects/forgent-worktrees/never-created")
                    .display()
                    .to_string(),
            )
            .replace("{base}", &self.base.display().to_string())
    }
}

impl Drop for Layout {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// The prefilter the hook rows render: substrings anywhere, words only at the start of a word.
fn prefilter_matches(prefilter: &Value, command: &str, traps: bool) -> bool {
    let list = |key: &str| -> Vec<String> {
        prefilter[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };
    let mut substrings = list("substrings");
    if traps {
        substrings.extend(list("trapSubstrings"));
    }
    if substrings.iter().any(|s| command.contains(s.as_str())) {
        return true;
    }
    list("words").iter().any(|word| {
        command.match_indices(word.as_str()).any(|(at, _)| {
            command[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_ascii_alphanumeric())
        })
    })
}

#[test]
fn every_recorded_case_gets_its_verdict_and_every_refusal_passes_the_prefilter() {
    let vectors = contract("packages/git/contracts/delete-guard-vectors.v1.json");
    let prefilter = contract("packages/distribution/contracts/delete-guard-prefilter.v1.json");
    let cases = vectors["cases"].as_array().unwrap();
    assert!(cases.len() > 100, "the vectors hold the recorded cases");
    for case in cases {
        let layout = Layout::new();
        let text = |key: &str| case[key].as_str().map(|s| layout.fill(s));
        for dir in case["dirs"].as_array().into_iter().flatten() {
            fs::create_dir_all(layout.fill(dir.as_str().unwrap())).unwrap();
        }
        for file in case["files"].as_array().into_iter().flatten() {
            fs::write(layout.fill(file.as_str().unwrap()), "").unwrap();
        }
        let command = text("command").unwrap();
        let cwd = PathBuf::from(text("cwd").unwrap());
        let home = text("home").unwrap_or_else(|| "/nonexistent-home".to_owned());
        let verdict = judge_delete_command(&DeleteGuardCall {
            command: &command,
            cwd: Some(&cwd),
            home: Some(&home),
            project_dir: None,
            cli: case["cli"].as_str(),
            shell: case["shell"].as_str(),
        });
        let label = format!("{}: {command:?}", case["name"].as_str().unwrap());
        assert_eq!(
            verdict.blocked,
            case["blocked"].as_bool().unwrap(),
            "{label} -> {verdict:?}"
        );
        assert_eq!(verdict.blocked, !verdict.reasons.is_empty(), "{label}");
        let joined = verdict.reasons.join("\n");
        for needle in case["reasonIncludes"].as_array().into_iter().flatten() {
            assert!(
                joined.contains(needle.as_str().unwrap()),
                "{label}: {joined}"
            );
        }
        if verdict.blocked {
            let traps = case["cli"].as_str() == Some("codex");
            assert!(
                prefilter_matches(&prefilter, &command, traps),
                "the prefilter would skip a refused command: {label}"
            );
        }
    }
}

#[test]
fn a_mass_delete_refusal_names_the_safe_doors_and_a_trap_refusal_only_its_hint() {
    let mass =
        delete_guard_refusal(&["rm -r x would delete inside the main checkout /p".to_owned()]);
    assert!(mass.contains("fgos worktree remove <path> --delivered-to <ref> --discard-ignored"));
    assert!(mass.contains("git -C <linked-worktree>") && mass.contains("Safe doors"));
    let trap = delete_guard_refusal(&["word-splitting trap: use an array".to_owned()]);
    assert_eq!(
        trap,
        "BLOCKED by the fgOS main-checkout delete guard: word-splitting trap: use an array."
    );
}
