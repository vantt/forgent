//! The two spaces whose worker is a thread of the caller (`rows`, a mirror corpus; `rules`, a tree corpus), over
//! the real index with the deterministic embedder: opening, the files of the space directory, the mirror, the
//! rebuild on a changed declaration, the two ways to ask, and the graph-only rule questions.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use fgos_semantic_search::{
    open, open_graph, reset, run_worker, start_worker, status, stop, worker_running, Ask, Corpus,
    EmbedderChoice, IndexState, Pack, ResetOutcome, SearchError, Session, WorkerStart, ROWS, RULES,
};

use crate::support::{
    inputs, mirror, row, space, Project, Refusing, PIN, READY_WAIT, ROW_PACK, ROW_PACKS,
    ROW_PROFILE, RULE_PACKS, RULE_PROFILE, UNRELATED,
};

/// Opens `rows` over `files` and waits for ready.
fn ready_rows(project: &Project, files: &[(String, Vec<u8>)]) -> Session {
    let (root, models) = (project.root(), project.model_dir());
    let listed = mirror(files);
    let session = open(
        &space(ROWS),
        &inputs(
            &root,
            &models,
            Corpus::Mirror(&listed),
            ROW_PROFILE,
            ROW_PACKS,
        ),
    )
    .unwrap();
    session.ensure_ready(READY_WAIT).unwrap();
    session
}

fn three_rows() -> Vec<(String, Vec<u8>)> {
    vec![row("CAND", PIN), row("P1", PIN), row("P2", UNRELATED)]
}

/// Three rows whose near pair (`CAND` and `P1`) shares a body long enough to keep the id and title from pulling
/// the deterministic embedder below the `rows` threshold.
fn three_near_rows() -> Vec<(String, Vec<u8>)> {
    let shared = format!("{PIN}\n\n{PIN}\n\n{PIN}");
    vec![
        row("CAND", &shared),
        row("P1", &shared),
        row("P2", UNRELATED),
    ]
}

/// Every file under `dir`, relative, sorted; directories are not listed.
fn files_under(dir: &Path) -> Vec<String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                walk(&path, base, out);
            } else {
                out.push(
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

#[test]
fn a_thread_space_reaches_ready_and_scores_a_note_against_the_declared_threshold() {
    let project = Project::new();
    let session = ready_rows(&project, &three_near_rows());
    assert_eq!(session.space().as_str(), ROWS);
    assert_eq!(session.worker_start(), &WorkerStart::InProcess);
    assert_eq!(session.status().state, IndexState::Ready);
    let threshold = session.threshold().unwrap().value;
    assert_eq!(threshold, 0.956);

    // Asked by note: cosines, the measure the threshold is declared in. The same sentence is at or above it, an
    // unrelated row far below.
    let hits = session
        .query(Ask::Note("plans/backlog/CAND.md"), 50)
        .unwrap();
    let score = |id: &str| {
        hits.iter()
            .find(|h| h.path == format!("plans/backlog/{id}.md"))
            .map(|h| h.score)
    };
    assert!(score("P1").unwrap() >= threshold, "{hits:?}");
    assert!(score("P2").is_none_or(|s| s < threshold), "{hits:?}");
    let others: Vec<&str> = hits
        .iter()
        .map(|h| h.path.as_str())
        .filter(|p| *p != "plans/backlog/CAND.md")
        .collect();
    assert_eq!(others.first(), Some(&"plans/backlog/P1.md"), "best first");

    // Asked by text: a ranking of corpus paths; the limit cuts it.
    let ranked = session.query(Ask::Text(UNRELATED), 5).unwrap();
    assert_eq!(ranked[0].path, "plans/backlog/P2.md", "{ranked:?}");
    assert_eq!(session.query(Ask::Text(PIN), 1).unwrap().len(), 1);
}

#[test]
fn the_index_and_every_file_of_a_space_live_under_the_directory_derived_from_its_id() {
    let project = Project::new();
    drop(ready_rows(&project, &three_rows()));
    let spaces = project.root().join(".fgos/runtime/search-spaces");
    let dirs: Vec<String> = fs::read_dir(&spaces)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(dirs, ["rows"]);
    let dir = project.space_dir(ROWS);
    for file in [
        "profile.yaml",
        "backlog.yaml",
        "declaration.sha256",
        "graph.db",
        "search/search.db",
        "tree/plans/backlog/CAND.md",
        "tree/plans/backlog/P1.md",
    ] {
        assert!(dir.join(file).is_file(), "{file}");
    }
    let outside: Vec<String> = files_under(&project.root())
        .into_iter()
        .filter(|f| !f.starts_with(".fgos/runtime/search-spaces/rows/"))
        .collect();
    assert_eq!(
        outside,
        Vec::<String>::new(),
        "nothing is written outside the space directory"
    );
    assert!(
        !project.model_dir().exists(),
        "the deterministic embedder touches no model directory"
    );
}

#[test]
fn the_profile_carries_the_declared_threshold_and_profile_and_packs_are_written_only_when_changed()
{
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    let files = three_rows();
    let listed = mirror(&files);
    let given = inputs(
        &root,
        &models,
        Corpus::Mirror(&listed),
        ROW_PROFILE,
        ROW_PACKS,
    );
    drop(open_graph(&space(ROWS), &given).unwrap());
    let dir = project.space_dir(ROWS);
    let profile = fs::read_to_string(dir.join("profile.yaml")).unwrap();
    assert!(
        profile.starts_with(ROW_PROFILE),
        "the owner's text comes first"
    );
    assert!(
        profile.ends_with("audit:\n  implicit: {min: 0.956}\n"),
        "{profile}"
    );
    assert_eq!(
        fs::read_to_string(dir.join("backlog.yaml")).unwrap(),
        ROW_PACK
    );

    let stamp = |name: &str| fs::metadata(dir.join(name)).unwrap().modified().unwrap();
    let before = [
        "profile.yaml",
        "backlog.yaml",
        "declaration.sha256",
        "tree/plans/backlog/P1.md",
    ]
    .map(stamp);
    std::thread::sleep(Duration::from_millis(30));
    drop(open_graph(&space(ROWS), &given).unwrap());
    let after = [
        "profile.yaml",
        "backlog.yaml",
        "declaration.sha256",
        "tree/plans/backlog/P1.md",
    ]
    .map(stamp);
    assert_eq!(before, after, "an unchanged file is not written again");

    // A profile that declares the threshold itself is refused before anything is written.
    let other = Project::new();
    let (other_root, other_models) = (other.root(), other.model_dir());
    let own = format!("{ROW_PROFILE}audit:\n  implicit: {{min: 0.5}}\n");
    let refused = open_graph(
        &space(ROWS),
        &inputs(
            &other_root,
            &other_models,
            Corpus::Mirror(&listed),
            &own,
            ROW_PACKS,
        ),
    )
    .unwrap_err();
    assert!(
        refused.to_string().contains("[profile-declares-threshold]"),
        "{refused}"
    );
    assert!(!other.root().join(".fgos").exists());
}

#[test]
fn the_mirror_holds_exactly_the_files_handed_in_and_deletes_only_inside_its_own_tree() {
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    let sync = |files: &[(String, Vec<u8>)]| {
        let listed = mirror(files);
        open_graph(
            &space(ROWS),
            &inputs(
                &root,
                &models,
                Corpus::Mirror(&listed),
                ROW_PROFILE,
                ROW_PACKS,
            ),
        )
        .map(drop)
    };
    // Files that are not the mirror's: the project's own row, a file beside the tree, a file a link in the tree
    // points at.
    project.write("plans/backlog/REAL.md", "the project's own row\n");
    sync(&three_rows()).unwrap();
    let dir = project.space_dir(ROWS);
    let tree = dir.join("tree");
    fs::write(dir.join("beside.md"), "beside the tree\n").unwrap();
    let outside = project.root().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("kept.md"), "outside\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, tree.join("plans/backlog/link")).unwrap();
    fs::write(tree.join("plans/stray.md"), "not listed\n").unwrap();

    let listed = |tree: &Path| -> Vec<String> {
        files_under(tree)
            .into_iter()
            .filter(|f| !f.ends_with("/link"))
            .collect()
    };
    let p1 = tree.join("plans/backlog/P1.md");
    let p1_before = fs::metadata(&p1).unwrap().modified().unwrap();
    std::thread::sleep(Duration::from_millis(30));
    // P2 leaves the list, P1 stays unchanged, CAND changes, P9 is new and deeper.
    let mut next = vec![row("CAND", UNRELATED), row("P1", PIN)];
    next.push(("plans/backlog/deep/P9.md".to_owned(), b"deep\n".to_vec()));
    sync(&next).unwrap();
    assert_eq!(
        listed(&tree),
        [
            "plans/backlog/CAND.md",
            "plans/backlog/P1.md",
            "plans/backlog/deep/P9.md"
        ]
    );
    assert!(
        fs::symlink_metadata(tree.join("plans/backlog/link")).is_err(),
        "the link is removed as a name"
    );
    assert_eq!(
        fs::read(tree.join("plans/backlog/CAND.md")).unwrap(),
        next[0].1
    );
    assert_eq!(
        fs::metadata(&p1).unwrap().modified().unwrap(),
        p1_before,
        "an unchanged file is not rewritten"
    );
    assert_eq!(
        fs::read_to_string(outside.join("kept.md")).unwrap(),
        "outside\n"
    );
    assert_eq!(
        fs::read_to_string(dir.join("beside.md")).unwrap(),
        "beside the tree\n"
    );
    assert_eq!(
        fs::read_to_string(project.root().join("plans/backlog/REAL.md")).unwrap(),
        "the project's own row\n"
    );

    // A path that would leave the tree is refused before anything is written or deleted.
    for bad in ["../../beside.md", "/tmp/x.md", "plans/../../x.md"] {
        let escaped = vec![(bad.to_owned(), b"x".to_vec())];
        let refused = sync(&escaped).unwrap_err();
        assert!(
            refused.to_string().contains("[mirror-path]"),
            "{bad}: {refused}"
        );
    }
    assert_eq!(listed(&tree).len(), 3, "a refused list deletes nothing");
    assert_eq!(
        fs::read_to_string(dir.join("beside.md")).unwrap(),
        "beside the tree\n"
    );

    // The corpus handed in must be the kind the space declares.
    let wrong = open_graph(
        &space(ROWS),
        &inputs(&root, &models, Corpus::Tree(&root), ROW_PROFILE, ROW_PACKS),
    )
    .unwrap_err();
    assert!(
        matches!(wrong, SearchError::CorpusMismatch { .. }),
        "{wrong:?}"
    );
    assert!(wrong.to_string().contains("[corpus-mismatch]"));
}

#[test]
fn a_changed_pack_or_fixed_profile_rebuilds_the_index_and_an_unchanged_declaration_keeps_it() {
    let project = Project::new();
    let files = three_rows();
    drop(ready_rows(&project, &files));
    let dir = project.space_dir(ROWS);
    // A file of the test's own inside the index directory: it is gone exactly when the crate removed the index.
    let marker = dir.join("search/marker");
    let digest = || fs::read_to_string(dir.join("declaration.sha256")).unwrap();
    fs::write(&marker, "x").unwrap();
    let first = digest();

    drop(ready_rows(&project, &files));
    assert!(marker.exists(), "an unchanged declaration keeps the index");
    assert_eq!(digest(), first);

    let (root, models) = (project.root(), project.model_dir());
    let listed = mirror(&files);
    let pack = format!("{ROW_PACK}        area: {{type: text}}\n");
    let packs = [Pack {
        file_name: "backlog.yaml",
        text: &pack,
    }];
    let session = open(
        &space(ROWS),
        &inputs(&root, &models, Corpus::Mirror(&listed), ROW_PROFILE, &packs),
    )
    .unwrap();
    assert!(!marker.exists(), "a changed pack removes the index");
    assert_ne!(digest(), first);
    assert_eq!(fs::read_to_string(dir.join("backlog.yaml")).unwrap(), pack);
    session.ensure_ready(READY_WAIT).unwrap();
    let hits = session
        .query(Ask::Note("plans/backlog/CAND.md"), 50)
        .unwrap();
    assert!(
        hits.iter().any(|h| h.path == "plans/backlog/P1.md"),
        "the rebuilt index answers: {hits:?}"
    );
    drop(session);
    assert!(
        dir.join("tree/plans/backlog/P1.md").is_file(),
        "the mirror is kept"
    );

    // `rows` declares its profile fixed, so a changed profile is a changed declaration too.
    fs::write(&marker, "x").unwrap();
    let second = digest();
    let profile = format!("{ROW_PROFILE}# a comment\n");
    drop(
        open_graph(
            &space(ROWS),
            &inputs(&root, &models, Corpus::Mirror(&listed), &profile, &packs),
        )
        .unwrap(),
    );
    assert!(
        !marker.exists(),
        "a changed fixed profile removes the index"
    );
    assert_ne!(digest(), second);
}

#[test]
fn a_mirror_inside_a_git_repository_that_ignores_the_fgos_directory_still_returns_hits() {
    let project = Project::new();
    let root = project.root();
    // The index reads the ignore rules of the enclosing repository itself (the `.git` directory and the
    // `.gitignore` files), so a repository made by hand is one to it; `git init` is run when git is there.
    let made = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&root)
        .status()
        .is_ok_and(|s| s.success());
    if !made {
        fs::create_dir_all(root.join(".git")).unwrap();
    }
    assert!(root.join(".git").is_dir());
    fs::write(root.join(".gitignore"), ".fgos/\n").unwrap();

    let session = ready_rows(&project, &three_near_rows());
    let threshold = session.threshold().unwrap().value;
    let status = session.status();
    assert!(
        status.total > 0,
        "the ignored mirror was indexed: {status:?}"
    );
    let hits = session
        .query(Ask::Note("plans/backlog/CAND.md"), 50)
        .unwrap();
    let near = hits.iter().find(|h| h.path == "plans/backlog/P1.md");
    assert!(near.is_some_and(|h| h.score >= threshold), "{hits:?}");
}

/// The index answers a note it does not hold with no hits, which reads as "nothing is the same" (the way a verbatim
/// copy of a backlog row once passed the duplicate check). A question by note refuses instead.
#[test]
fn a_question_about_a_note_the_index_does_not_hold_is_refused_not_answered_with_no_hits() {
    let project = Project::new();
    let session = ready_rows(&project, &three_rows());
    let held = session
        .query(Ask::Note("plans/backlog/CAND.md"), 50)
        .unwrap();
    assert!(!held.is_empty());
    let refused = session
        .query(Ask::Note("plans/backlog/NOT-HANDED-IN.md"), 50)
        .unwrap_err();
    assert!(matches!(refused, SearchError::Incomplete(_)), "{refused:?}");
    assert!(
        refused.to_string().contains("[index-incomplete]"),
        "{refused}"
    );
}

/// An index recorded for another corpus root (the project directory moved) is refused by its worker on every
/// start without ever reporting itself broken, so a wait on it would only run out; `open` starts it over.
#[test]
fn an_index_recorded_for_another_corpus_root_starts_over_instead_of_being_waited_on() {
    let project = Project::new();
    let rows = three_near_rows();
    drop(ready_rows(&project, &rows));
    let owner = project
        .root()
        .join(".fgos/runtime/search-spaces/rows/search/owner.json");
    let recorded = fs::read_to_string(&owner).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&recorded).unwrap();
    json["vault"] = serde_json::json!("/elsewhere/tree");
    fs::write(&owner, json.to_string()).unwrap();

    let session = ready_rows(&project, &rows);
    let threshold = session.threshold().unwrap().value;
    let hits = session
        .query(Ask::Note("plans/backlog/CAND.md"), 50)
        .unwrap();
    assert!(
        hits.iter()
            .any(|h| h.path == "plans/backlog/P1.md" && h.score >= threshold),
        "{hits:?}"
    );
    let rebuilt = fs::read_to_string(&owner).unwrap();
    assert!(!rebuilt.contains("/elsewhere/tree"), "{rebuilt}");
}

#[test]
fn a_tree_corpus_inside_an_ignored_path_is_refused_by_name_instead_of_indexing_nothing() {
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".gitignore"), "generated/\n").unwrap();
    project.write("generated/model/core/instructions/a.md", "# a\n");
    let ignored = root.join("generated/model");
    let refused = open(
        &space(RULES),
        &inputs(
            &root,
            &models,
            Corpus::Tree(&ignored),
            RULE_PROFILE,
            RULE_PACKS,
        ),
    )
    .unwrap_err();
    assert!(
        refused.to_string().contains("[corpus-git-ignored]"),
        "{refused}"
    );

    // The project root itself is no ignored path, and a tree outside any repository is read as it is.
    project.rule("a", PIN, "");
    let session = open(
        &space(RULES),
        &inputs(
            &root,
            &models,
            Corpus::Tree(&root),
            RULE_PROFILE,
            RULE_PACKS,
        ),
    )
    .unwrap();
    session.ensure_ready(READY_WAIT).unwrap();
    assert!(session.status().total > 0);
}

#[test]
fn the_rules_space_searches_only_the_roots_its_profile_includes_and_two_spaces_never_mix() {
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    project.rule("pin-rule", PIN, "");
    project.rule("new-rule", PIN, "");
    project.rule("other-rule", UNRELATED, "");
    // The same sentence outside the rule roots: in the tree, not in the space.
    project.write("notes/pin-copy.md", &format!("# Copy\n\n{PIN}\n"));
    let rules = open(
        &space(RULES),
        &inputs(
            &root,
            &models,
            Corpus::Tree(&root),
            RULE_PROFILE,
            RULE_PACKS,
        ),
    )
    .unwrap();
    rules.ensure_ready(READY_WAIT).unwrap();
    let rows = ready_rows(&project, &three_rows());

    let rule_hits = rules
        .query(Ask::Note("core/instructions/new-rule.md"), 50)
        .unwrap();
    assert!(!rule_hits.is_empty());
    assert!(
        rule_hits
            .iter()
            .all(|h| h.path.starts_with("core/instructions/")),
        "{rule_hits:?}"
    );
    let near = rule_hits
        .iter()
        .find(|h| h.path == "core/instructions/pin-rule.md")
        .unwrap();
    assert!(
        near.score >= rules.threshold().unwrap().value,
        "{rule_hits:?}"
    );
    let far = rule_hits
        .iter()
        .find(|h| h.path == "core/instructions/other-rule.md");
    assert!(far.is_none_or(|h| h.score < 0.93), "{rule_hits:?}");

    let row_hits = rows.query(Ask::Text(PIN), 50).unwrap();
    assert!(!row_hits.is_empty());
    assert!(
        row_hits
            .iter()
            .all(|h| h.path.starts_with("plans/backlog/")),
        "{row_hits:?}"
    );
    assert_eq!(
        (rules.space().as_str(), rows.space().as_str()),
        (RULES, ROWS)
    );
}

#[test]
fn a_graph_only_session_answers_in_force_and_findings_and_opens_no_search() {
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    project.rule("live-rule", "A rule in force.", "");
    project.rule(
        "ended-rule",
        "A rule that ended.",
        "superseded_by: \"[[live-rule]]\"\nvalid_to: 2026-06-01\n",
    );
    project.rule(
        "dangling-rule",
        "A rule with a broken link.",
        "depends_on: [\"[[no-such-rule]]\"]\n",
    );
    let session = open_graph(
        &space(RULES),
        &inputs(
            &root,
            &models,
            Corpus::Tree(&root),
            RULE_PROFILE,
            RULE_PACKS,
        ),
    )
    .unwrap();

    let in_force = session.in_force("rule", "2026-11-26").unwrap();
    assert_eq!(
        in_force.paths,
        [
            "core/instructions/dangling-rule.md",
            "core/instructions/live-rule.md"
        ]
    );
    assert_eq!(in_force.ended, 1);
    assert_eq!(
        in_force.accounted(),
        3,
        "every file is accounted for: {in_force:?}"
    );
    let earlier = session.in_force("rule", "2026-03-01").unwrap();
    assert_eq!(
        earlier.paths.len(),
        3,
        "before its end the ended rule is in force"
    );

    let findings = session.findings().unwrap();
    let dangling = findings
        .iter()
        .find(|f| f.note.as_deref() == Some("core/instructions/dangling-rule.md"))
        .unwrap_or_else(|| panic!("{findings:?}"));
    assert_eq!(dangling.rule, "R3");
    assert!(
        dangling
            .detail
            .as_deref()
            .is_some_and(|d| d.contains("depends_on")),
        "{dangling:?}"
    );

    // A file that lands after the session opened is seen by the next question.
    project.rule("late-rule", "A rule added later.", "");
    assert_eq!(
        session.in_force("rule", "2026-11-26").unwrap().paths.len(),
        3
    );

    // No search: no model, no search index, and the search questions say so.
    assert!(!project.space_dir(RULES).join("search").exists());
    assert_eq!(
        session.query(Ask::Text("x"), 1).unwrap_err(),
        SearchError::NoSearch
    );
    assert_eq!(
        session.ensure_ready(Duration::ZERO).unwrap_err(),
        SearchError::NoSearch
    );
    assert_eq!(session.status().state, IndexState::Broken);
}

#[test]
fn without_the_embedding_model_the_wait_gives_up_at_once_and_names_the_model() {
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    let files = three_rows();
    let listed = mirror(&files);
    let mut given = inputs(
        &root,
        &models,
        Corpus::Mirror(&listed),
        ROW_PROFILE,
        ROW_PACKS,
    );
    given.embedder = EmbedderChoice::Model;
    let session = open(&space(ROWS), &given).unwrap();
    let started = Instant::now();
    let refused = session.ensure_ready(READY_WAIT).unwrap_err();
    assert!(
        started.elapsed() < READY_WAIT / 2,
        "a missing model is not waited out"
    );
    let SearchError::NotReady { status, .. } = &refused else {
        panic!("{refused:?}");
    };
    assert_eq!(status.state, IndexState::ModelMissing);
    assert_eq!(
        refused.to_string(),
        "the embedding model is missing or incomplete"
    );
    let asked = session
        .query(Ask::Note("plans/backlog/CAND.md"), 5)
        .unwrap_err();
    assert!(matches!(asked, SearchError::NotReady { .. }), "{asked:?}");
}

#[test]
fn the_lifecycle_calls_of_a_thread_space_refuse_a_worker_process_and_report_its_index() {
    let project = Project::new();
    let home = project.home();
    let rows = space(ROWS);
    assert_eq!(status(&rows, &home.fake(), None).state, IndexState::Absent);
    assert_eq!(
        reset(&rows, &home.project_root, Duration::from_secs(1)),
        Ok(ResetOutcome::NoIndex)
    );
    assert_eq!(
        stop(&rows, &home.project_root, Duration::from_secs(1)),
        Ok(false)
    );
    assert!(!worker_running(&rows, &home.project_root));
    assert_eq!(
        run_worker(&rows, &home.fake()),
        Err(SearchError::NotExternal(rows.clone()))
    );
    assert_eq!(
        start_worker(&rows, &home.project_root, &Refusing),
        Err(SearchError::NotExternal(rows.clone()))
    );

    let session = ready_rows(&project, &three_rows());
    assert!(
        worker_running(&rows, &home.project_root),
        "the session's thread holds the index"
    );
    let seen = status(&rows, &home.fake(), None);
    assert_eq!(seen.state, IndexState::Ready, "{seen:?}");
    assert!(seen.total > 0 && seen.indexed == seen.total, "{seen:?}");
    assert_eq!(
        reset(&rows, &home.project_root, Duration::from_millis(200)),
        Ok(ResetOutcome::Busy),
        "a reset never touches an index a worker holds"
    );
    drop(session);
    assert!(
        !worker_running(&rows, &home.project_root),
        "dropping the session stops its worker"
    );
    assert_eq!(
        reset(&rows, &home.project_root, Duration::from_secs(5)),
        Ok(ResetOutcome::Reset { notes: 0 })
    );
    assert!(
        project.space_dir(ROWS).join("search/search.db").is_file(),
        "a reset deletes nothing"
    );
}
