//! Parse every portfolio file in the worktree into the store's view, render it back and diff it against the file:
//! nothing differs. The backlog files also keep their bytes where they are already in today's layout.

use std::fs;
use std::path::{Path, PathBuf};

use fgos_work_item::model::event::Links;
use fgos_work_item::model::view::View;
use fgos_work_item::render::frontmatter::{entries, split};
use fgos_work_item::render::{
    artifact_fields_of_text, diff, item_fields_of_text, prose_of, render_artifact, render_item,
    Field, Scope,
};

use crate::support::*;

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
    c.priority = need("priority");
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
    });
    item_view(c)
}

#[test]
fn every_backlog_file_parses_renders_and_diffs_empty() {
    let paths = files("plans/backlog", None);
    assert!(paths.len() > 100, "found {} backlog files", paths.len());
    let mut same_bytes = 0;
    for path in &paths {
        let text = fs::read_to_string(path).unwrap();
        let view = view_of_item_file(&text);
        let id = view.items.keys().next().unwrap().clone();
        let rendered = render_item(&view, &id, prose_of(&text).unwrap()).unwrap();
        let changes = diff(Scope::Item, &rendered.text, &text).unwrap();
        assert!(changes.is_empty(), "{}: {changes:?}", path.display());
        assert_eq!(prose_of(&rendered.text).unwrap(), prose_of(&text).unwrap());
        same_bytes += usize::from(rendered.text == text);
    }
    // A file already in today's layout comes back byte for byte: nothing churns.
    assert!(
        same_bytes * 10 >= paths.len() * 9,
        "{same_bytes} of {} backlog files keep their bytes",
        paths.len()
    );
}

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
    if let Some(holder) = holder {
        let host = str_of(&f, "host").unwrap_or_default();
        events.push(claim(
            address,
            &holder,
            &host,
            str_of(&f, "base").as_deref(),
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
