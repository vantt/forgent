//! The space whose worker is a process the host starts (`doc-locate`), over the real index with the deterministic
//! embedder. The launcher of these tests runs the worker body in a thread; in production the host's process door
//! starts `fgos search-space run`.

use std::fs;
use std::time::Duration;

use fgos_semantic_search::{
    open, open_reader, reset, run_worker, start_worker, status, stop, worker_running, Corpus,
    IndexState, LocateRequest, ResetOutcome, SearchError, Session, SpaceInputs, Unreadable,
    WorkerStart, DOC_LOCATE,
};

use crate::support::{inputs, space, Project, Refusing, ThreadLauncher, DOCS_PROFILE, READY_WAIT};

const STOP_WAIT: Duration = Duration::from_secs(30);

/// Opens `doc-locate` over the project's docs with `launcher` and the given profile text.
fn open_docs(project: &Project, launcher: Option<&ThreadLauncher>, profile: &str) -> Session {
    let (root, models, docs) = (project.root(), project.model_dir(), project.docs());
    let given = SpaceInputs {
        launcher: launcher.map(|l| l as _),
        ..inputs(&root, &models, Corpus::Tree(&docs), profile, &[])
    };
    open(&space(DOC_LOCATE), &given).unwrap()
}

/// A test's `ReadLock`: the standard library's shared file lock.
struct StdShared;

impl fgos_semantic_search::ReadLock for StdShared {
    fn try_shared(&self, file: &fs::File) -> std::io::Result<fgos_semantic_search::SharedLock> {
        use fgos_semantic_search::SharedLock;
        match file.try_lock_shared() {
            Ok(()) => Ok(SharedLock::Held),
            Err(fs::TryLockError::WouldBlock) => Ok(SharedLock::Busy),
            Err(fs::TryLockError::Error(e)) => Err(e),
        }
    }
}

fn ask(parts: &[&str], area: &[&str]) -> LocateRequest {
    LocateRequest {
        parts: parts.iter().map(|p| (*p).to_owned()).collect(),
        region: if area.is_empty() {
            Vec::new()
        } else {
            vec![(
                "area".to_owned(),
                area.iter().map(|a| (*a).to_owned()).collect(),
            )]
        },
        top: 5,
    }
}

/// Stops the worker of the space and checks every worker thread ended cleanly.
fn stop_workers(project: &Project, launcher: &ThreadLauncher) {
    assert_eq!(
        stop(&space(DOC_LOCATE), &project.root(), STOP_WAIT),
        Ok(true)
    );
    assert_eq!(launcher.join(), [Ok(0)], "the worker exits 0 when stopped");
}

#[test]
fn an_external_space_starts_its_worker_through_the_launcher_reaches_ready_and_answers_locate() {
    let project = Project::new();
    let launcher = ThreadLauncher::new(&project);
    let session = open_docs(&project, Some(&launcher), DOCS_PROFILE);
    assert_eq!(session.worker_start(), &WorkerStart::Started);
    assert_eq!(
        *launcher.requests.lock().unwrap(),
        [(
            DOC_LOCATE.to_owned(),
            project.root(),
            project.space_dir(DOC_LOCATE).join("worker.log")
        )],
        "the launcher hears the space, the project and a log file inside the space directory"
    );
    session.ensure_ready(READY_WAIT).unwrap();

    let reply = session
        .locate(&ask(
            &["the land door rebases and pushes branches to main"],
            &[],
        ))
        .unwrap();
    assert_eq!(reply.status.state, IndexState::Ready);
    assert!(reply.groups.is_none(), "one part carries no group hint");
    let top = &reply.parts[0].candidates[0];
    assert_eq!(
        top.path, "platform/git/decisions/land-door.md",
        "paths are relative to the corpus"
    );
    assert_eq!(top.rank, 1);
    assert_eq!(top.title, "land-door");
    assert_eq!(top.section.last().map(String::as_str), Some("Decision"));
    assert!(
        top.excerpt
            .as_deref()
            .is_some_and(|e| e.contains("land door")),
        "{top:?}"
    );
    assert_eq!(top.facets.get("area").map(String::as_str), Some("git"));
    assert_eq!(
        top.facets.get("question").map(String::as_str),
        Some("choice")
    );
    assert!(
        !top.outside_region,
        "no region guessed, so nothing is outside it"
    );

    let guessed = session
        .locate(&ask(
            &["the runner dispatches each unit to an executor"],
            &["git"],
        ))
        .unwrap();
    let runner = guessed.parts[0]
        .candidates
        .iter()
        .find(|c| c.path == "platform/runner/spec.md")
        .expect("the runner spec is a candidate");
    assert!(
        runner.outside_region,
        "a runner document lies outside the guessed git area"
    );
    let place = guessed.parts[0]
        .places
        .iter()
        .find(|p| p.facet == "area")
        .expect("an area place");
    assert!(
        place
            .home
            .as_deref()
            .is_some_and(|h| h.starts_with("platform/")),
        "{place:?}"
    );
    assert!(place.candidates > 0);

    let two = session
        .locate(&ask(&["worktree remove verb", "land door"], &[]))
        .unwrap();
    assert_eq!(two.parts.len(), 2);
    assert!(
        two.groups.is_some(),
        "a question with two parts carries a group hint"
    );

    // A document the profile excludes is never a candidate, even for a draft only it matches.
    let past = session
        .locate(&ask(
            &["the runner once polled the backlog with a background watch daemon every minute"],
            &[],
        ))
        .unwrap();
    assert!(
        past.parts[0]
            .candidates
            .iter()
            .all(|c| !c.path.contains("/history/")),
        "{:?}",
        past.parts[0].candidates
    );

    // A region facet the profile does not declare is a wrong question; a value no document carries is not judged
    // here (the owner checks its values) and puts every candidate outside the region.
    let mut wrong = ask(&["land door"], &[]);
    wrong.region = vec![("no-such-facet".to_owned(), vec!["x".to_owned()])];
    let unknown = session.locate(&wrong).unwrap_err();
    assert!(
        matches!(&unknown, SearchError::Invalid(why) if why.contains("no-such-facet")),
        "{unknown:?}"
    );
    let nowhere = session
        .locate(&ask(&["land door"], &["no-such-area"]))
        .unwrap();
    assert!(nowhere.parts[0].candidates.iter().all(|c| c.outside_region));

    // A gold set written in repository paths is measured on corpus paths and reported in repository paths.
    let gold = "cases:\n  - id: land\n    text: \"the land door rebases and pushes branches to main\"\n    expect:\n      - {path: docs/platform/git/decisions/land-door.md, section: [\"Decision\"]}\n";
    let measured = session.locate_eval(gold, "docs/").unwrap();
    assert_eq!(measured["cases"], 1, "{measured}");
    assert_eq!(measured["recall@3"], 1.0, "{measured}");
    assert_eq!(
        measured["results"][0]["top"][0], "docs/platform/git/decisions/land-door.md",
        "{measured}"
    );
    let unreadable = session.locate_eval("cases: 7\n", "docs/").unwrap_err();
    assert!(
        matches!(unreadable, SearchError::Invalid(_)),
        "{unreadable:?}"
    );

    drop(session);
    stop_workers(&project, &launcher);
}

#[test]
fn the_lifecycle_calls_see_stop_and_reset_the_worker_of_an_external_space_and_delete_nothing() {
    let project = Project::new();
    let (root, home) = (project.root(), project.home());
    let docs = space(DOC_LOCATE);
    let launcher = ThreadLauncher::new(&project);
    let session = open_docs(&project, Some(&launcher), DOCS_PROFILE);
    session.ensure_ready(READY_WAIT).unwrap();
    drop(session);

    // With no session open, the calls need only the space id and the project root.
    assert!(worker_running(&docs, &root));
    let seen = status(&docs, &home.fake(), Some(READY_WAIT));
    assert_eq!(seen.state, IndexState::Ready, "{seen:?}");
    assert!(
        seen.worker_running && seen.total > 0 && seen.pending == 0,
        "{seen:?}"
    );
    assert_eq!(
        reset(&docs, &root, Duration::from_millis(200)),
        Ok(ResetOutcome::Busy)
    );

    // A second opener finds the worker and starts none; so does the lifecycle door.
    let again = open_docs(&project, Some(&launcher), DOCS_PROFILE);
    assert_eq!(again.worker_start(), &WorkerStart::AlreadyRunning);
    drop(again);
    assert_eq!(
        start_worker(&docs, &root, &launcher),
        Ok(WorkerStart::AlreadyRunning)
    );
    assert_eq!(launcher.requests.lock().unwrap().len(), 1);

    stop_workers(&project, &launcher);
    assert!(!worker_running(&docs, &root));
    assert_eq!(
        stop(&docs, &root, STOP_WAIT),
        Ok(false),
        "nothing left to stop"
    );
    assert_eq!(
        reset(&docs, &root, Duration::from_secs(5)),
        Ok(ResetOutcome::Reset { notes: 0 })
    );
    let dir = project.space_dir(DOC_LOCATE);
    assert!(dir.join("search/search.db").is_file() && dir.join("graph.db").is_file());
    let after = status(&docs, &home.fake(), None);
    assert!(!after.worker_running, "{after:?}");
    assert!(after.total > 0, "the index is still there: {after:?}");

    // The lifecycle door can start the worker again without the owner's profile or corpus.
    assert_eq!(
        start_worker(&docs, &root, &launcher),
        Ok(WorkerStart::Started)
    );
    assert!(worker_running(&docs, &root));
    stop_workers(&project, &launcher);
}

#[test]
fn a_changed_rendered_profile_keeps_the_index_of_the_space() {
    let project = Project::new();
    let launcher = ThreadLauncher::new(&project);
    let session = open_docs(&project, Some(&launcher), DOCS_PROFILE);
    session.ensure_ready(READY_WAIT).unwrap();
    drop(session);
    let dir = project.space_dir(DOC_LOCATE);
    let marker = dir.join("search/marker");
    fs::write(&marker, "x").unwrap();
    let digest = fs::read_to_string(dir.join("declaration.sha256")).unwrap();

    // The documentation owner renders its profile from the corpus; a new area changes the text.
    let rendered = DOCS_PROFILE.replace(
        "      \"runner\": \"runner\"\n",
        "      \"runner\": \"runner\"\n      \"observe\": \"observe\"\n",
    );
    assert_ne!(rendered, DOCS_PROFILE);
    let session = open_docs(&project, Some(&launcher), &rendered);
    assert_eq!(session.worker_start(), &WorkerStart::AlreadyRunning);
    assert!(marker.exists(), "the index is reconciled, not started over");
    assert_eq!(
        fs::read_to_string(dir.join("declaration.sha256")).unwrap(),
        digest
    );
    assert_eq!(
        fs::read_to_string(dir.join("profile.yaml")).unwrap(),
        rendered,
        "no threshold is appended"
    );
    session.ensure_ready(READY_WAIT).unwrap();
    drop(session);
    stop_workers(&project, &launcher);
}

#[test]
fn with_no_worker_an_external_space_is_absent_then_not_ready_and_a_refusing_launcher_is_named() {
    let project = Project::new();
    let (root, models, home) = (project.root(), project.model_dir(), project.home());
    let docs = space(DOC_LOCATE);
    assert_eq!(
        status(&docs, &home.fake(), Some(READY_WAIT)).state,
        IndexState::Absent
    );
    assert_eq!(
        run_worker(&docs, &home.fake()),
        Err(SearchError::NeverOpened(docs.clone()))
    );
    assert_eq!(
        start_worker(&docs, &root, &Refusing),
        Err(SearchError::NeverOpened(docs.clone()))
    );

    let session = open_docs(&project, None, DOCS_PROFILE);
    assert_eq!(session.worker_start(), &WorkerStart::NoLauncher);
    let waited = session
        .ensure_ready(Duration::from_millis(300))
        .unwrap_err();
    let SearchError::NotReady {
        status: reached, ..
    } = &waited
    else {
        panic!("{waited:?}");
    };
    assert_ne!(reached.state, IndexState::Ready);
    assert!(!reached.worker_running);
    let located = session
        .locate(&LocateRequest {
            parts: vec!["the runner dispatches each unit".to_owned()],
            region: Vec::new(),
            top: 5,
        })
        .unwrap_err();
    assert!(
        matches!(located, SearchError::NotReady { .. }),
        "no index, no candidates: {located:?}"
    );
    drop(session);

    let corpus = root.join("docs");
    let given = SpaceInputs {
        launcher: Some(&Refusing),
        ..inputs(&root, &models, Corpus::Tree(&corpus), DOCS_PROFILE, &[])
    };
    let session = open(&docs, &given).unwrap();
    assert_eq!(
        session.worker_start(),
        &WorkerStart::Failed("the test starts no process".to_owned())
    );
    assert!(
        fs::read_dir(root.join("docs")).is_ok(),
        "the corpus is only read"
    );
    assert!(
        !root.join("docs/.pkm").exists() && !root.join("docs/.fgos").exists(),
        "nothing is written into the corpus"
    );
}

/// The files of the space directory a reader must leave as they were, with their bytes.
fn kept_files(project: &Project) -> Vec<(String, Vec<u8>)> {
    let dir = project.space_dir(DOC_LOCATE);
    [
        "search/search.db",
        "graph.db",
        "profile.yaml",
        "declaration.sha256",
        "corpus-root",
    ]
    .iter()
    .map(|name| ((*name).to_owned(), fs::read(dir.join(name)).unwrap()))
    .collect()
}

/// Builds the index of the project's docs with a worker, waits for it and stops the worker, so nothing writes the
/// index afterwards.
fn built_index(project: &Project) {
    let launcher = ThreadLauncher::new(project);
    let session = open_docs(project, Some(&launcher), DOCS_PROFILE);
    session.ensure_ready(READY_WAIT).unwrap();
    drop(session);
    stop_workers(project, &launcher);
}

/// The tests that count the private copies of this process take turns: the copies are named by the process.
static COPY_COUNT: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn private_copies() -> usize {
    let prefix = format!("fgos-search-reader-{}-", std::process::id());
    fs::read_dir(std::env::temp_dir())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(&prefix)
        })
        .count()
}

#[cfg(unix)]
/// Gives a directory a mode for the test and puts the old one back when dropped, so the temporary tree can go.
struct Mode(std::path::PathBuf, std::fs::Permissions);

#[cfg(unix)]
impl Mode {
    fn set(path: std::path::PathBuf, mode: u32) -> Mode {
        use std::os::unix::fs::PermissionsExt;
        let old = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        Mode(path, old)
    }
}

#[cfg(unix)]
impl Drop for Mode {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, self.1.clone());
    }
}

#[test]
fn a_reader_answers_from_a_ready_index_it_never_writes_and_leaves_no_private_copy_behind() {
    let _turn = COPY_COUNT.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    built_index(&project);
    let before = kept_files(&project);
    let (root, models, docs) = (project.root(), project.model_dir(), project.docs());
    let given = inputs(&root, &models, Corpus::Tree(&docs), DOCS_PROFILE, &[]);

    let reader = open_reader(&space(DOC_LOCATE), &given).unwrap();
    assert_eq!(reader.worker_start(), &WorkerStart::NoLauncher);
    reader.ensure_ready(READY_WAIT).unwrap();
    let reply = reader
        .locate(&ask(
            &["the land door rebases and pushes branches to main"],
            &[],
        ))
        .unwrap();
    assert_eq!(
        reply.parts[0].candidates[0].path,
        "platform/git/decisions/land-door.md"
    );
    assert!(reader.index_updated_at().is_some());
    assert_eq!(
        private_copies(),
        1,
        "the session works on its own graph copy"
    );
    drop(reader);

    assert_eq!(private_copies(), 0, "the copy goes when the session closes");
    assert_eq!(
        kept_files(&project),
        before,
        "a reader writes none of the index files"
    );
    assert!(
        !worker_running(&space(DOC_LOCATE), &root),
        "a reader starts no worker"
    );
}

#[cfg(unix)]
#[test]
fn a_space_directory_that_cannot_be_written_is_read_as_it_is_and_starts_no_worker() {
    let _turn = COPY_COUNT.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    built_index(&project);
    let before = kept_files(&project);
    let launcher = ThreadLauncher::new(&project);
    let _locked = Mode::set(project.space_dir(DOC_LOCATE), 0o500);

    let session = open_docs(&project, Some(&launcher), DOCS_PROFILE);
    session.ensure_ready(READY_WAIT).unwrap();
    let reply = session
        .locate(&ask(
            &["the land door rebases and pushes branches to main"],
            &[],
        ))
        .unwrap();
    assert_eq!(reply.status.state, IndexState::Ready);
    assert!(!reply.parts[0].candidates.is_empty());
    assert!(
        launcher.requests.lock().unwrap().is_empty(),
        "no worker was asked for"
    );
    drop(session);
    assert_eq!(kept_files(&project), before);
}

#[test]
fn a_reader_with_no_index_or_another_declaration_or_a_busy_graph_says_so_and_writes_nothing() {
    let _turn = COPY_COUNT.lock().unwrap_or_else(|e| e.into_inner());
    let project = Project::new();
    let (root, models, docs) = (project.root(), project.model_dir(), project.docs());
    let given = inputs(&root, &models, Corpus::Tree(&docs), DOCS_PROFILE, &[]);
    let why = |result: Result<Session, SearchError>| match result {
        Err(SearchError::Unreadable { why, .. }) => why,
        other => panic!("expected an unreadable index, got {other:?}"),
    };

    assert_eq!(
        why(open_reader(&space(DOC_LOCATE), &given)),
        Unreadable::NotBuilt
    );
    assert!(!root.join(".fgos").exists(), "nothing was created");
    // Windows has no directory mode that refuses a new entry.
    #[cfg(unix)]
    {
        let _locked = Mode::set(root.clone(), 0o500);
        assert_eq!(why(open(&space(DOC_LOCATE), &given)), Unreadable::NotBuilt);
    }
    assert!(
        !root.join(".fgos").exists(),
        "a read-only project gets no space directory"
    );

    built_index(&project);
    let before = kept_files(&project);
    let packs = [fgos_semantic_search::Pack {
        file_name: "other.yaml",
        text: "x",
    }];
    let other = inputs(&root, &models, Corpus::Tree(&docs), DOCS_PROFILE, &packs);
    assert!(matches!(
        why(open_reader(&space(DOC_LOCATE), &other)),
        Unreadable::OtherDeclaration(_)
    ));
    let elsewhere = project.root().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let moved = inputs(&root, &models, Corpus::Tree(&elsewhere), DOCS_PROFILE, &[]);
    assert!(matches!(
        why(open_reader(&space(DOC_LOCATE), &moved)),
        Unreadable::OtherDeclaration(_)
    ));

    let lock = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(project.space_dir(DOC_LOCATE).join("graph.db.lock"))
        .unwrap();
    lock.lock().unwrap();
    let guarded = SpaceInputs {
        read_lock: Some(&StdShared),
        ..given
    };
    assert_eq!(
        why(open_reader(&space(DOC_LOCATE), &guarded)),
        Unreadable::Busy
    );
    assert_eq!(private_copies(), 0, "a refused open leaves no copy");
    drop(lock);
    assert_eq!(kept_files(&project), before);
}
