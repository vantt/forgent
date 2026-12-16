//! The knowledge registry's lints (`knowledge::lints`): each lint over a view built by hand and the facts a caller
//! would gather, so every rule is judged without a repository or a docs tree.

use fgos_documentation::knowledge::lints::{findings, skeleton, Claim, Facts, Finding, Level};
use fgos_documentation::knowledge::view::{Doc, Lifecycle, Topic, TopicStatus, View};
use serde_json::{json, Value};

const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const NOW_MS: i64 = 400 * DAY_MS;

fn topic(view: &mut View, id: &str) {
    view.topics.insert(
        id.to_owned(),
        Topic {
            topic_id: id.to_owned(),
            status: TopicStatus::Active,
            ..Topic::default()
        },
    );
}

struct D<'a> {
    id: &'a str,
    topic: &'a str,
    role: &'a str,
    path: &'a str,
    lifecycle: Lifecycle,
    aliases: &'a [&'a str],
    sources: &'a [&'a str],
    updated: &'a str,
}

impl Default for D<'_> {
    fn default() -> Self {
        D {
            id: "t1:guide",
            topic: "t1",
            role: "guide",
            path: "docs/test/guide.md",
            lifecycle: Lifecycle::Active,
            aliases: &[],
            sources: &["cap-1"],
            updated: "day-399",
        }
    }
}

fn doc(view: &mut View, d: D) {
    let strings = |items: &[&str]| -> Vec<Value> { items.iter().map(|s| json!(s)).collect() };
    view.docs.insert(
        d.id.to_owned(),
        Doc {
            doc_id: d.id.to_owned(),
            topic_id: d.topic.to_owned(),
            role: d.role.to_owned(),
            doc_lifecycle: d.lifecycle,
            current_path: d.path.to_owned(),
            aliases: strings(d.aliases),
            source_capture_ids: strings(d.sources),
            updated_at: d.updated.to_owned(),
            ..Doc::default()
        },
    );
}

/// Facts with nothing wrong: every path committed and on disk, no claims, no captures, no inventory.
#[derive(Default)]
struct World {
    outside_repository: bool,
    uncommitted: Vec<&'static str>,
    off_disk: Vec<&'static str>,
    claims: Vec<Claim>,
    refused: Vec<String>,
    capture_paths: Vec<String>,
    inventory: Vec<String>,
    topic_max_docs: Option<usize>,
}

impl World {
    fn findings(&self, view: &View) -> Vec<Finding> {
        let committed = |path: &str| !self.uncommitted.contains(&path);
        // A test time is `day-<n>`; anything else is no time.
        let parse_time = |text: &str| {
            text.strip_prefix("day-")?
                .parse::<i64>()
                .ok()
                .map(|d| d * DAY_MS)
        };
        findings(
            view,
            &Facts {
                now_ms: NOW_MS,
                topic_max_docs: self.topic_max_docs.unwrap_or(10),
                parse_time: &parse_time,
                committed: (!self.outside_repository).then_some(&committed),
                on_disk: &|path| !self.off_disk.contains(&path),
                claims: &self.claims,
                refused: &self.refused,
                capture_paths: &self.capture_paths,
                inventory: &self.inventory,
            },
        )
    }

    fn lint(&self, view: &View, id: &str) -> Option<Finding> {
        self.findings(view).into_iter().find(|f| f.lint == id)
    }
}

fn one_doc() -> View {
    let mut view = View::default();
    topic(&mut view, "t1");
    doc(&mut view, D::default());
    view
}

#[test]
fn a_clean_registry_reports_only_the_underused_role_and_only_as_a_warning() {
    let found = World::default().findings(&one_doc());
    assert_eq!(
        found,
        vec![Finding {
            lint: "doc-role-underused",
            level: Level::Warn,
            items: vec!["guide".into()]
        }]
    );
    assert_eq!(
        serde_json::to_value(&found).unwrap(),
        json!([{ "lint": "doc-role-underused", "level": "warn", "items": ["guide"] }])
    );
}

#[test]
fn a_live_doc_whose_current_path_is_not_committed_fails_and_nothing_is_judged_outside_a_repository()
{
    let view = one_doc();
    let world = World {
        uncommitted: vec!["docs/test/guide.md"],
        ..World::default()
    };
    let found = world.lint(&view, "doc-current-path-missing").unwrap();
    assert_eq!(found.level, Level::Fail);
    assert_eq!(found.items, ["t1:guide (docs/test/guide.md)"]);
    assert_eq!(
        World::default().lint(&view, "doc-current-path-missing"),
        None
    );
    let outside = World {
        outside_repository: true,
        ..World::default()
    };
    assert_eq!(outside.lint(&view, "doc-current-path-missing"), None);
}

#[test]
fn a_path_shaped_source_must_be_the_docs_own_current_or_alias_path_or_resolve_to_it() {
    let mut view = View::default();
    topic(&mut view, "t1");
    doc(
        &mut view,
        D {
            aliases: &["docs/test/guide-old.md"],
            sources: &[
                "docs/test/guide.md",
                "docs/test/guide-old.md",
                "tsk-123",
                "docs/gone/nowhere.md",
            ],
            ..D::default()
        },
    );
    let found = World::default()
        .lint(&view, "doc-source-unreachable")
        .unwrap();
    assert_eq!(found.level, Level::Fail);
    assert_eq!(
        found.items,
        ["t1:guide: source 'docs/gone/nowhere.md' not reachable through its own current or alias paths"]
    );
}

#[test]
fn conservation_counts_unresolvable_captures_docs_without_a_source_and_inventory_rows_repeated_or_lost(
) {
    let mut view = View::default();
    topic(&mut view, "t1");
    doc(
        &mut view,
        D {
            sources: &[],
            aliases: &["docs/old/moved.md"],
            ..D::default()
        },
    );
    let world = World {
        capture_paths: vec!["docs/test/guide.md".into(), "docs/lost/a.md".into()],
        inventory: vec![
            "docs/old/twice.md".into(),
            "docs/old/twice.md".into(),
            "docs/old/moved.md".into(),
            "docs/old/still-here.md".into(),
            "docs/old/gone.md".into(),
        ],
        off_disk: vec!["docs/old/moved.md", "docs/old/gone.md"],
        ..World::default()
    };
    let found = world.lint(&view, "doc-source-conservation").unwrap();
    assert_eq!(found.level, Level::Fail);
    assert_eq!(
        found.items,
        [
            "1 outcome source capture(s) unresolvable",
            "t1:guide: target document has no source (empty sourceCaptureIds)",
            "inventory source 'docs/old/twice.md' appears 2 times, not exactly once",
            "1 inventory source(s) lost (neither on disk nor reachable through the registry): docs/old/gone.md",
        ]
    );
}

#[test]
fn a_superseded_doc_is_dead_to_the_current_path_reachability_and_conservation_lints() {
    let mut view = View::default();
    topic(&mut view, "t1");
    doc(
        &mut view,
        D {
            lifecycle: Lifecycle::Superseded,
            sources: &[],
            ..D::default()
        },
    );
    doc(
        &mut view,
        D {
            id: "t1:old",
            role: "old",
            path: "docs/test/old.md",
            lifecycle: Lifecycle::Superseded,
            sources: &["docs/gone/nowhere.md"],
            ..D::default()
        },
    );
    let world = World {
        uncommitted: vec!["docs/test/guide.md", "docs/test/old.md"],
        ..World::default()
    };
    let lints: Vec<&str> = world.findings(&view).iter().map(|f| f.lint).collect();
    assert_eq!(lints, ["doc-role-underused"]);
}

#[test]
fn an_alias_is_broken_when_two_docs_claim_it_or_it_is_another_docs_current_path() {
    let mut view = View::default();
    topic(&mut view, "t1");
    doc(
        &mut view,
        D {
            aliases: &["docs/old/shared.md", "docs/test/other.md"],
            ..D::default()
        },
    );
    doc(
        &mut view,
        D {
            id: "t1:other",
            role: "other",
            path: "docs/test/other.md",
            aliases: &["docs/old/shared.md"],
            ..D::default()
        },
    );
    doc(
        &mut view,
        D {
            id: "t1:retired",
            role: "retired",
            path: "docs/test/retired.md",
            lifecycle: Lifecycle::Retired,
            aliases: &["docs/old/shared.md"],
            ..D::default()
        },
    );
    let found = World::default().lint(&view, "doc-alias-broken").unwrap();
    assert_eq!(found.level, Level::Fail);
    assert_eq!(
        found.items,
        [
            "docs/old/shared.md: claimed by 2 docs (t1:guide, t1:other)",
            "docs/test/other.md: alias of t1:guide but also the currentPath of t1:other",
        ]
    );
}

#[test]
fn two_active_docs_in_one_slot_and_a_topic_over_its_limit_fail() {
    let mut view = one_doc();
    doc(
        &mut view,
        D {
            id: "t1:guide-2",
            path: "docs/test/guide-2.md",
            ..D::default()
        },
    );
    let world = World {
        topic_max_docs: Some(1),
        ..World::default()
    };
    assert_eq!(
        world.lint(&view, "doc-active-duplicate").unwrap().items,
        ["t1:guide"]
    );
    assert_eq!(
        world.lint(&view, "doc-topic-oversized").unwrap().items,
        ["t1 (2 docs)"]
    );
    assert_eq!(World::default().lint(&view, "doc-topic-oversized"), None);
    assert_eq!(world.lint(&view, "doc-role-underused"), None);
}

#[test]
fn a_provisional_doc_untouched_for_over_thirty_days_is_a_warning_and_an_unreadable_time_is_named() {
    let mut view = View::default();
    topic(&mut view, "t1");
    let provisional = |id, updated| D {
        id,
        role: id,
        lifecycle: Lifecycle::Provisional,
        updated,
        ..D::default()
    };
    doc(&mut view, provisional("aged", "day-369"));
    doc(&mut view, provisional("fresh", "day-370"));
    doc(&mut view, provisional("odd", "last tuesday"));
    doc(&mut view, provisional("unstamped", ""));
    doc(
        &mut view,
        D {
            id: "active",
            role: "active",
            updated: "day-1",
            ..D::default()
        },
    );
    let found = World::default()
        .lint(&view, "doc-provisional-aged")
        .unwrap();
    assert_eq!(found.level, Level::Warn);
    assert_eq!(
        found.items,
        ["aged", "odd (updatedAt \"last tuesday\" is not a time)"]
    );
}

#[test]
fn docs_claiming_one_subject_are_near_duplicates_whatever_the_case_diacritics_or_punctuation() {
    assert_eq!(
        skeleton("  Đường-dẫn: Tài_Liệu (v2)!  "),
        "duong dan tai lieu v2"
    );
    let claim = |path: &str, subject: &str| Claim {
        path: path.to_owned(),
        authoritative_for: subject.to_owned(),
    };
    let world = World {
        claims: vec![
            claim("docs/a.md", "Worktree Reclaim"),
            claim("docs/b.md", "worktree-reclaim!"),
            claim("docs/c.md", "Something else"),
            claim("docs/d.md", "   "),
            claim("docs/e.md", ""),
        ],
        refused: vec!["docs/bad.md: flow sequence unterminated (line 2, column 1)".into()],
        ..World::default()
    };
    let view = one_doc();
    let near = world.lint(&view, "doc-near-duplicate").unwrap();
    assert_eq!(near.level, Level::Fail);
    assert_eq!(near.items, ["docs/a.md ~ docs/b.md"]);
    let refused = world.lint(&view, "doc-frontmatter-refused").unwrap();
    assert_eq!(refused.level, Level::Fail);
    assert_eq!(refused.items, world.refused);
}

#[test]
fn findings_come_in_one_fixed_order() {
    let mut view = one_doc();
    doc(
        &mut view,
        D {
            id: "t1:draft",
            role: "guide",
            path: "docs/test/draft.md",
            lifecycle: Lifecycle::Provisional,
            aliases: &["docs/test/guide.md"],
            sources: &["docs/gone/nowhere.md"],
            updated: "day-1",
            ..D::default()
        },
    );
    doc(
        &mut view,
        D {
            id: "t1:guide-2",
            role: "guide",
            path: "docs/test/guide-2.md",
            sources: &[],
            ..D::default()
        },
    );
    doc(
        &mut view,
        D {
            id: "t1:lonely",
            role: "lonely",
            path: "docs/test/lonely.md",
            ..D::default()
        },
    );
    let world = World {
        uncommitted: vec!["docs/test/draft.md"],
        claims: vec![
            Claim {
                path: "docs/a.md".into(),
                authoritative_for: "x".into(),
            },
            Claim {
                path: "docs/b.md".into(),
                authoritative_for: "X".into(),
            },
        ],
        refused: vec!["docs/bad.md: refused".into()],
        topic_max_docs: Some(3),
        ..World::default()
    };
    let lints: Vec<&str> = world.findings(&view).iter().map(|f| f.lint).collect();
    assert_eq!(
        lints,
        [
            "doc-alias-broken",
            "doc-active-duplicate",
            "doc-current-path-missing",
            "doc-source-unreachable",
            "doc-near-duplicate",
            "doc-frontmatter-refused",
            "doc-provisional-aged",
            "doc-topic-oversized",
            "doc-role-underused",
            "doc-source-conservation",
        ]
    );
}
