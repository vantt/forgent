//! Parse every portfolio file in the worktree into the store's view, render it back and diff it against the file:
//! nothing differs. The backlog files also keep their bytes where they are already in today's layout.

use std::fs;
use std::path::{Path, PathBuf};

use fgos_work_item::model::event::{Intent, Links};
use fgos_work_item::model::view::View;
use fgos_work_item::render::frontmatter::{entries, split};
use fgos_work_item::render::{
    artifact_fields_of_text, diff, item_fields_of_text, prose_of, render_artifact,
    render_item_over, Field, Scope,
};

use crate::render::support::*;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn files(dir: &str, name: Option<&str>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root().join(dir)).unwrap().flatten() {
        let path = entry.path();
        match name {
            None if path.extension().is_some_and(|e| e == "md") => out.push(path),
            Some(n) if path.join(n).is_file() => out.push(path.join(n)),
            _ => {}
        }
    }
    out.sort();
    out
}

fn str_of(fields: &fgos_work_item::render::Fields, key: &str) -> Option<String> {
    match fields.get(key) {
        Some(Field::Str(s)) => Some(s.clone()),
        Some(Field::Int(i)) => Some(i.to_string()),
        Some(Field::Bool(b)) => Some(b.to_string()),
        _ => None,
    }
}

fn list_of(fields: &fgos_work_item::render::Fields, key: &str) -> Vec<String> {
    match fields.get(key) {
        Some(Field::List(l)) => l.clone(),
        _ => Vec::new(),
    }
}

/// The view of one item file: each fact the file carries becomes a fact of the item.
fn view_of_item_file(text: &str) -> View {
    let f = item_fields_of_text(text).unwrap();
    let need = |k: &str| str_of(&f, k).unwrap_or_else(|| panic!("no {k}"));
    let mut c = created(&need("id"), &need("title"), &need("status"));
    // A file written before P1-P3 were retired names one; it reads as none.
    c.priority = str_of(&f, "priority").unwrap_or_default();
    c.area = need("area");
    c.created = need("created");
    c.status_c = str_of(&f, "statusC");
    if let Some(v) = str_of(&f, "domain") {
        c.domain = v;
    }
    if let Some(v) = str_of(&f, "workType") {
        c.work_type = v;
    }
    c.workflow = str_of(&f, "workflow");
    c.workflow_digest = str_of(&f, "workflowDigest");
    c.goal = str_of(&f, "goal");
    c.goal_rank = str_of(&f, "goalRank").and_then(|v| v.parse().ok());
    c.reviewed = str_of(&f, "reviewed");
    c.active = str_of(&f, "active").map(|v| v == "true");
    c.ceiling = str_of(&f, "ceiling");
    c.park_reason = str_of(&f, "parkReason");
    c.not_before = str_of(&f, "notBefore");
    c.waiting_on = str_of(&f, "waitingOn");
    c.created_by = str_of(&f, "createdBy");
    c.links = Some(Links {
        source: list_of(&f, "source"),
        depends_on: list_of(&f, "dependsOn"),
        discovered_from: str_of(&f, "discoveredFrom"),
        parent: str_of(&f, "parent"),
        merged_into: str_of(&f, "mergedInto"),
        ..Default::default()
    });
    let mut view = item_view(c);
    // A theme is set by the goal-list event and an intent by the owner, not by the creation event, so both join the
    // view here.
    for item in view.items.values_mut() {
        item.strategic_theme = str_of(&f, "strategicTheme");
        item.intent = str_of(&f, "intent").map(|word| Intent {
            word,
            by: item.created_by.clone().unwrap_or_default(),
        });
    }
    view
}

#[test]
fn every_backlog_file_parses_renders_and_diffs_empty() {
    let paths = files("plans/backlog", None);
    assert!(paths.len() > 100, "found {} backlog files", paths.len());
    let mut churned = Vec::new();
    for path in &paths {
        let text = fs::read_to_string(path).unwrap();
        let view = view_of_item_file(&text);
        let id = view.items.keys().next().unwrap().clone();
        let rendered = render_item_over(&view, &id, &text).unwrap();
        let changes = diff(Scope::Item, &rendered.text, &text).unwrap();
        assert!(changes.is_empty(), "{}: {changes:?}", path.display());
        assert_eq!(prose_of(&rendered.text).unwrap(), prose_of(&text).unwrap());
        if rendered.text != text {
            churned.push(path.file_name().unwrap().to_string_lossy().to_string());
        }
    }
    // A render over a file keeps every byte the view agrees with: only the files named in
    // `BACKLOG_FILES_THAT_CHURN` may come back different.
    let unexpected: Vec<&String> = churned
        .iter()
        .filter(|name| !BACKLOG_FILES_THAT_CHURN.iter().any(|(n, _)| n == name))
        .collect();
    assert!(
        unexpected.is_empty(),
        "backlog files that churn: {unexpected:?}"
    );
}

/// Backlog files a render over is allowed to change, each with the reason. Empty when every file is already
/// in the layout the render writes.
const BACKLOG_FILES_THAT_CHURN: &[(&str, &str)] = &[];

/// The artifact events a plan or discussion file implies: its status, claim facts and phase statuses.
fn view_of_artifact_file(address: &str, scope: Scope, text: &str) -> View {
    let f = artifact_fields_of_text(scope, text).unwrap();
    let mut events = Vec::new();
    let mut n = 0;
    let mut key = || {
        n += 1;
        format!("k{n}")
    };
    if let Some(status) = str_of(&f, "status") {
        events.push(artifact_status(address, &status, &key()));
    }
    let holder = str_of(
        &f,
        if scope == Scope::Plan {
            "lead"
        } else {
            "planner"
        },
    );
    let host = str_of(&f, "host");
    let base = str_of(&f, "base");
    if holder.is_some() || host.is_some() || base.is_some() {
        events.push(claim(
            address,
            &holder.unwrap_or_default(),
            &host.unwrap_or_default(),
            base.as_deref(),
            &key(),
        ));
    }
    for (name, field) in &f {
        if let (Some(id), Field::Str(status)) = (name.strip_prefix("phase:"), field) {
            events.push(artifact_status(
                &format!("{address}#phase-{id}"),
                status,
                &key(),
            ));
        }
    }
    view_of(events)
}

fn round_trip_artifacts(paths: Vec<PathBuf>, scope: Scope, address_of: impl Fn(&Path) -> String) {
    assert!(!paths.is_empty());
    let mut with_status = 0;
    for path in &paths {
        let text = fs::read_to_string(path).unwrap();
        if split(&text).is_none() {
            continue;
        }
        let address = address_of(path);
        let view = view_of_artifact_file(&address, scope, &text);
        let rendered = render_artifact(&view, &address, &text).unwrap();
        let changes = diff(scope, &rendered, &text).unwrap();
        assert!(changes.is_empty(), "{}: {changes:?}", path.display());
        // A render of an unchanged file changes no byte the view agrees with.
        assert_eq!(rendered, text, "{}", path.display());
        with_status += usize::from(
            entries(split(&text).unwrap().front)
                .iter()
                .any(|e| e.key == "status"),
        );
    }
    assert!(with_status > 0);
}

fn dir_name(path: &Path) -> String {
    path.parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string()
}

#[test]
fn every_plan_file_renders_back_unchanged_and_diffs_empty() {
    let paths: Vec<PathBuf> = files("plans", Some("plan.md"));
    round_trip_artifacts(paths, Scope::Plan, |p| format!("plan:{}", dir_name(p)));
}

#[test]
fn every_discussion_file_renders_back_unchanged_and_diffs_empty() {
    let paths = files("plans/discussions", Some("DISCUSSION.md"));
    round_trip_artifacts(paths, Scope::Discussion, |p| {
        format!("discussion:{}", dir_name(p))
    });
}
