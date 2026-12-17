//! `fgos coding plan check`: the mechanical check of the plan contract (`core/skills/_shared/plan-contract.md`) over
//! named plans, the plan files a branch changed, or every plan. The rules are in `rules` (the fast-lane smallness
//! rules, the one copy, in `fast_lane`), the reading of a plan's text in `read`, and every read outside the plan
//! files behind the port in `port`. It never edits a plan.

pub mod fast_lane;
pub mod port;
pub mod read;
pub mod rules;

use crate::test::run::Refusal;
use port::PlanPort;
use rules::{Checker, Note, PlanResult};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Which plans a call judges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Plan directories, `plan.md` files or phase files, each meaning its plan directory.
    Paths(Vec<PathBuf>),
    /// The plan files changed since the merge base with this base.
    Diff(String),
    /// Every plan under the root's `plans/`.
    All,
}

/// One call of the verb.
#[derive(Debug, Clone)]
pub struct Request {
    /// The root the call acts on: `--diff` and `--all` read its `plans/`.
    pub root: PathBuf,
    pub selection: Selection,
    /// Judge the one named plan as if its status were this word.
    pub as_status: Option<String>,
    /// Judge the fast-lane rules alone, with no host call.
    pub only_fast_lane: bool,
    /// The text of `plan.md` read from `--input`, for `--only fast-lane`.
    pub input: Option<String>,
}

/// The answer: the envelope data, the text report and the exit status.
#[derive(Debug, Clone)]
pub struct Answer {
    pub data: Value,
    pub text: String,
    pub exit: i32,
}

/// The plan directory a named path means: the directory itself, or the directory of a `plan.md` or phase file.
fn plan_dir_of(path: &Path) -> PathBuf {
    if path.is_file() {
        path.parent().unwrap_or(path).to_path_buf()
    } else {
        path.to_path_buf()
    }
}

/// The plan directories a branch's changed paths name: `plans/<dir>/plan.md` and `plans/<dir>/phase-*.md`, for a
/// directory that still holds a `plan.md`.
pub fn changed_plan_dirs(root: &Path, changed: &[String]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = changed
        .iter()
        .filter_map(|path| {
            let (dir, file) = path.strip_prefix("plans/")?.split_once('/')?;
            let plan_file = file == "plan.md"
                || (file.starts_with("phase-") && file.ends_with(".md") && !file.contains('/'));
            let dir = root.join("plans").join(dir);
            (plan_file && dir.join("plan.md").is_file()).then_some(dir)
        })
        .collect();
    dirs.sort();
    dirs.dedup();
    dirs
}

fn note_json(notes: &[Note]) -> Value {
    json!(notes)
}

fn plan_json(r: &PlanResult) -> Value {
    json!({
        "dir": r.name(),
        "legacy": r.legacy,
        "ok": r.failing().is_empty(),
        "errors": note_json(r.failing()),
        "warnings": note_json(&r.warnings),
        "intent": r.intent,
    })
}

/// The text of plans judged one by one: each error, each warning, then `ok <dir>` for a plan that passes.
fn plans_text(results: &[PlanResult]) -> String {
    let mut text = String::new();
    for r in results {
        let name = r.name();
        for e in r.failing() {
            text.push_str(&format!("ERROR {name}: {}\n", e.line()));
        }
        for w in &r.warnings {
            text.push_str(&format!("WARN {name}: {}\n", w.line()));
        }
        if r.failing().is_empty() {
            text.push_str(&format!("ok {name}\n"));
        }
    }
    text
}

fn answer_of(results: &[PlanResult], errors: &[Note], warnings: &[Note], text: String) -> Answer {
    let ok = errors.is_empty() && results.iter().all(|r| r.failing().is_empty());
    Answer {
        data: json!({
            "ok": ok,
            "plans": results.iter().map(plan_json).collect::<Vec<_>>(),
            "errors": note_json(errors),
            "warnings": note_json(warnings),
        }),
        text,
        exit: i32::from(!ok),
    }
}

/// Runs one call over `port`.
pub fn run(request: &Request, port: &dyn PlanPort) -> Result<Answer, Refusal> {
    let checker = Checker::new(port, request.root.clone());
    let dirs = match &request.selection {
        Selection::All => return Ok(check_all(&checker, &request.root.join("plans"))),
        Selection::Diff(base) => {
            let changed =
                crate::test::changes::collect_changed(&request.root, base).map_err(|detail| {
                    Refusal {
                        code: "plan-base-unresolvable",
                        detail,
                    }
                })?;
            let paths: Vec<String> = changed.changes.into_iter().map(|c| c.path).collect();
            let dirs = changed_plan_dirs(&request.root, &paths);
            if dirs.is_empty() {
                return Ok(answer_of(
                    &[],
                    &[],
                    &[],
                    format!("plan check: no plan file changed since {base}\n"),
                ));
            }
            dirs
        }
        Selection::Paths(paths) => {
            let mut dirs: Vec<PathBuf> = Vec::new();
            for path in paths {
                let dir = plan_dir_of(path);
                if request.input.is_none() && !dir.join("plan.md").is_file() {
                    return Err(Refusal {
                        code: "plan-not-found",
                        detail: format!("{} holds no plan.md", dir.display()),
                    });
                }
                if !dirs.contains(&dir) {
                    dirs.push(dir);
                }
            }
            dirs
        }
    };
    if request.only_fast_lane {
        let dir = &dirs[0];
        return Ok(only_fast_lane(&checker, dir, request.input.as_deref()));
    }
    let results: Vec<PlanResult> = dirs
        .iter()
        .map(|dir| checker.check_one(dir, request.as_status.as_deref()))
        .collect();
    let text = plans_text(&results);
    Ok(answer_of(&results, &[], &[], text))
}

/// `--only fast-lane`: the fast-lane rules of one plan alone, over `input` or its `plan.md`.
fn only_fast_lane(checker: &Checker<'_>, dir: &Path, input: Option<&str>) -> Answer {
    let file = dir.join("plan.md");
    let mut result = PlanResult {
        dir: dir.to_path_buf(),
        legacy: false,
        unparseable: false,
        status: None,
        errors: Vec::new(),
        legacy_errors: Vec::new(),
        warnings: Vec::new(),
        intent: read::Intent::default(),
    };
    let text = match input {
        Some(text) => Ok(text.to_owned()),
        None => std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display())),
    };
    match text.and_then(|text| read::read_frontmatter(&text, &file.to_string_lossy())) {
        Err(why) => result.errors.push(Note::new("frontmatter", why)),
        Ok((meta, body)) => {
            if meta.get("lane").and_then(Value::as_str) == Some("fast") {
                let plans_root = dir.parent().unwrap_or(dir);
                result.errors = checker.fast_lane(dir, &meta, &body, plans_root);
            }
        }
    }
    let results = [result];
    let text = plans_text(&results);
    answer_of(&results, &[], &[], text)
}

/// `--all`: every plan, the run's errors, the overlaps of active plans and a summary line.
fn check_all(checker: &Checker<'_>, plans_root: &Path) -> Answer {
    let all = checker.check_all(plans_root);
    let (legacy, marked): (Vec<&PlanResult>, Vec<&PlanResult>) =
        all.results.iter().partition(|r| r.legacy);
    let failing: Vec<&&PlanResult> = marked.iter().filter(|r| !r.failing().is_empty()).collect();
    let failing_legacy: Vec<&&PlanResult> =
        legacy.iter().filter(|r| !r.failing().is_empty()).collect();
    let mut text = String::new();
    for e in &all.errors {
        text.push_str(&format!("ERROR {}\n", e.line()));
    }
    for r in &failing {
        for e in r.failing() {
            text.push_str(&format!("ERROR {}: {}\n", r.name(), e.line()));
        }
    }
    for r in &marked {
        for w in &r.warnings {
            text.push_str(&format!("WARN {}: {}\n", r.name(), w.line()));
        }
    }
    let overlaps: Vec<Note> = all
        .overlaps
        .iter()
        .map(|(a, b, shared)| {
            Note::new(
                "overlap",
                format!("active plans {a} and {b} share {}", shared.join(", ")),
            )
        })
        .collect();
    for w in &overlaps {
        text.push_str(&format!("WARN {}\n", w.message));
    }
    for r in &failing_legacy {
        for e in r.failing() {
            text.push_str(&format!("ERROR {}: {}\n", r.name(), e.line()));
        }
    }
    let mut by_status: Vec<(String, usize)> = Vec::new();
    for r in &legacy {
        let status = match &r.status {
            Some(s) => rules::resolve_legacy_status(s).map_or_else(|| s.clone(), str::to_owned),
            None if r.unparseable => "unreadable".to_owned(),
            None => "missing".to_owned(),
        };
        match by_status.iter_mut().find(|(s, _)| *s == status) {
            Some((_, n)) => *n += 1,
            None => by_status.push((status, 1)),
        }
    }
    let statuses = if by_status.is_empty() {
        "none".to_owned()
    } else {
        by_status
            .iter()
            .map(|(s, n)| format!("{s} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let broken = legacy.iter().filter(|r| r.unparseable).count();
    text.push_str(&format!(
        "plans {}: under contract {} (failing {}), legacy {}{} ({broken} with frontmatter that is not valid YAML; {} {statuses})\n",
        all.results.len(),
        marked.len(),
        failing.len(),
        legacy.len(),
        if failing_legacy.is_empty() {
            String::new()
        } else {
            format!(" (failing {})", failing_legacy.len())
        },
        if failing_legacy.is_empty() {
            "by status"
        } else {
            "would migrate to"
        },
    ));
    answer_of(&all.results, &all.errors, &overlaps, text)
}
