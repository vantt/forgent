//! The locate use case over the real `doc-locate` search space: the fixture corpus is indexed by the space's own
//! worker (in a thread here; a detached process in production) with the deterministic test embedder, so no model is
//! needed.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Duration;

use fgos_documentation::locate::locate;
use fgos_documentation::port::{IndexKind, LocateError, Query};
use fgos_documentation::scan::FsMentionScanner;
use fgos_documentation::space::{space, EmbedderChoice, LocateHome, SpaceLocator, WorkerLauncher};
use fgos_semantic_search::{
    index_options, run_worker, stop, worker_running, IndexHome, IndexOptions, SearchError,
    SearchScope, WorkerKind, WorkerRequest,
};

const READY_WAIT: Duration = Duration::from_secs(120);

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vault")
}

/// A project in a temporary directory whose corpus is `docs_root`; the model folder stays empty.
struct Project {
    state: tempfile::TempDir,
    docs_root: PathBuf,
}

impl Project {
    fn over(docs_root: PathBuf) -> Project {
        Project {
            state: tempfile::tempdir().unwrap(),
            docs_root,
        }
    }

    fn root(&self) -> PathBuf {
        self.state.path().join("project")
    }

    fn model_dir(&self) -> PathBuf {
        self.state.path().join("models")
    }

    fn open(&self, launcher: Option<&dyn WorkerLauncher>) -> Result<SpaceLocator, LocateError> {
        SpaceLocator::open(&LocateHome {
            project_root: &self.root(),
            docs_root: &self.docs_root,
            model_dir: &self.model_dir(),
            embedder: EmbedderChoice::Fake,
            launcher,
            read_lock: None,
            reader: false,
        })
    }

    fn open_reader(&self) -> Result<SpaceLocator, LocateError> {
        SpaceLocator::open(&LocateHome {
            project_root: &self.root(),
            docs_root: &self.docs_root,
            model_dir: &self.model_dir(),
            embedder: EmbedderChoice::Fake,
            launcher: None,
            read_lock: None,
            reader: true,
        })
    }

    fn scanner(&self) -> FsMentionScanner {
        FsMentionScanner::new(&self.docs_root)
    }
}

/// Runs the index worker in a thread of the test, as the host's launcher runs it in a detached process.
struct ThreadWorker {
    model_dir: PathBuf,
    workers: Mutex<Vec<JoinHandle<Result<u8, SearchError>>>>,
}

impl WorkerLauncher for ThreadWorker {
    fn start(&self, request: &WorkerRequest<'_>) -> std::io::Result<()> {
        let (space, root, models) = (
            request.space.clone(),
            request.project_root.to_path_buf(),
            self.model_dir.clone(),
        );
        self.workers
            .lock()
            .unwrap()
            .push(std::thread::spawn(move || {
                run_worker(
                    &space,
                    &IndexHome {
                        project_root: &root,
                        model_dir: &models,
                        embedder: EmbedderChoice::Fake,
                    },
                )
            }));
        Ok(())
    }
}

/// A launcher that refuses, as a host without a process door does.
struct NoStart;

impl WorkerLauncher for NoStart {
    fn start(&self, _request: &WorkerRequest<'_>) -> std::io::Result<()> {
        Err(std::io::Error::other("the test starts no process"))
    }
}

fn query(text: &str, area: &[&str]) -> Query {
    Query {
        parts: vec![text.to_owned()],
        area: area.iter().map(|a| (*a).to_owned()).collect(),
        question: Vec::new(),
        exact: Vec::new(),
    }
}

/// Owned here because the recall of `fgos doc locate` was measured with exactly these options before its index moved
/// into the search space; the space's own tests prove that a declaration reaches the index, not which values the
/// documentation door needs.
#[test]
fn the_doc_locate_space_runs_its_index_with_the_options_locate_was_measured_with() {
    assert_eq!(
        index_options(&space()),
        IndexOptions {
            worker: WorkerKind::External,
            worker_idle_s: 600,
            scope: SearchScope::Tree,
            check_before_each_question: false,
            threshold: None,
        }
    );
}

#[test]
fn a_ready_index_answers_with_repository_paths_axes_and_the_region_flag() {
    let p = Project::over(fixture());
    let launcher = ThreadWorker {
        model_dir: p.model_dir(),
        workers: Mutex::new(Vec::new()),
    };
    // Opening the locator starts the worker through the launcher, as production does.
    let locator = p.open(Some(&launcher)).unwrap();
    assert!(worker_running(&space(), &p.root()));
    let ready = locator.ensure_ready(READY_WAIT);
    assert_eq!(
        ready.kind,
        IndexKind::Ready,
        "the fixture index never became ready: {}",
        ready.action
    );

    let answer = locate(
        || Ok(&locator),
        &p.scanner(),
        &query("the land door rebases and pushes branches to main", &[]),
    )
    .unwrap();
    assert!(!answer.partial);
    assert_eq!(answer.state, IndexKind::Ready);
    assert_eq!(answer.action, None);
    let top = &answer.parts[0].candidates[0];
    assert_eq!(top.path, "docs/platform/git/decisions/land-door.md");
    assert_eq!(top.rank, 1);
    assert_eq!(
        top.title, "land-door",
        "the index titles a document by its file name"
    );
    assert_eq!(top.section.last().map(String::as_str), Some("Decision"));
    assert_eq!(top.axes.get("area").map(String::as_str), Some("git"));
    assert_eq!(top.axes.get("question").map(String::as_str), Some("choice"));
    assert!(
        !top.outside_region,
        "no region guessed, so nothing is outside it"
    );
    assert!(answer.parts[0]
        .candidates
        .iter()
        .all(|c| c.path.starts_with("docs/")));

    let guessed = locate(
        || Ok(&locator),
        &p.scanner(),
        &query("the runner dispatches each unit to an executor", &["git"]),
    )
    .unwrap();
    let runner = guessed.parts[0]
        .candidates
        .iter()
        .find(|c| c.path == "docs/platform/runner/spec.md")
        .expect("the runner spec is a candidate");
    assert!(
        runner.outside_region,
        "a runner document lies outside the guessed git area"
    );
    assert_eq!(
        runner.axes.get("question").map(String::as_str),
        Some("current-truth")
    );
    let place = guessed.parts[0]
        .places
        .iter()
        .find(|pl| pl.axis == "area")
        .expect("an area place");
    assert!(place
        .home
        .as_deref()
        .is_some_and(|h| h.starts_with("docs/")));

    let two = locate(
        || Ok(&locator),
        &p.scanner(),
        &Query {
            parts: vec!["worktree remove verb".into(), "land door".into()],
            ..Query::default()
        },
    )
    .unwrap();
    assert_eq!(two.parts.len(), 2);
    assert!(
        two.group.is_some(),
        "a call with two parts carries a group hint"
    );

    // A history document, or a reference note about another project, is never a candidate, even for a draft that
    // only it matches.
    for (draft, folder) in [
        (
            "the runner once polled the backlog with a background watch daemon every minute",
            "/history/",
        ),
        (
            "the other project's pollers read a queue of chores in the greenhouse every hour",
            "docs/distillery/",
        ),
    ] {
        let answer = locate(|| Ok(&locator), &p.scanner(), &query(draft, &[])).unwrap();
        assert!(
            answer.parts[0]
                .candidates
                .iter()
                .all(|c| !c.path.contains(folder)),
            "{folder}: {:?}",
            answer.parts[0].candidates
        );
    }

    // A gold set written in repository paths is measured on corpus paths and reported back in repository paths.
    let measured = locator
        .eval(
            "cases:\n  - id: land\n    text: \"the land door rebases and pushes branches to main\"\n    expect:\n      - {path: docs/platform/git/decisions/land-door.md, section: [\"Decision\"]}\n",
        )
        .unwrap();
    assert_eq!(measured["recall@3"], 1.0, "{measured}");
    assert_eq!(
        measured["results"][0]["top"][0], "docs/platform/git/decisions/land-door.md",
        "{measured}"
    );

    drop(locator);
    assert_eq!(stop(&space(), &p.root(), Duration::from_secs(30)), Ok(true));
    let exits: Vec<_> = launcher.workers.lock().unwrap().drain(..).collect();
    assert_eq!(exits.len(), 1, "one worker for the whole test");
    for worker in exits {
        assert_eq!(worker.join().unwrap(), Ok(0));
    }
}

#[test]
fn with_no_worker_and_no_index_the_answer_is_partial_and_empty() {
    let p = Project::over(fixture());
    let answer = locate(
        || p.open(Some(&NoStart)),
        &p.scanner(),
        &query("the runner dispatches each unit", &[]),
    )
    .unwrap();
    assert!(answer.partial);
    assert_eq!(answer.state, IndexKind::Starting);
    assert!(answer.parts.iter().all(|part| part.candidates.is_empty()));
    let action = answer.action.unwrap();
    assert!(
        action.contains("did not start"),
        "the launcher's refusal is named: {action}"
    );
}

#[test]
fn mentions_come_from_the_files_on_disk_even_with_no_index_and_skip_excluded_folders() {
    let corpus = tempfile::tempdir().unwrap();
    let write = |name: &str, body: &str| {
        let file = corpus.path().join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, body).unwrap();
    };
    write(
        "platform/git/spec.md",
        "# Git\n\n## Land\n\nthe `fgos land` verb\n",
    );
    write(
        "platform/git/history/old.md",
        "# Old\n\nthe `fgos land` verb\n",
    );
    let p = Project::over(corpus.path().to_path_buf());
    let locator = p.open(None).unwrap();
    // A file that lands after the locator opened is still found: the scan reads disk, not the index.
    write(
        "platform/runner/spec.md",
        "# Runner\n\ncalls fgos land; a.b (c)\n",
    );
    let ask = Query {
        parts: vec!["the write door runs `fgos land` first".into()],
        exact: vec!["a.b (c)".into()],
        ..Query::default()
    };
    let answer = locate(|| Ok(&locator), &p.scanner(), &ask).unwrap();
    assert!(answer.partial);
    let part = &answer.parts[0];
    assert!(part.candidates.is_empty());
    assert_eq!(part.mentions[0].term, "a.b (c)", "exact strings come first");
    let land = &part.mentions[1];
    assert_eq!((land.term.as_str(), land.total), ("fgos land", 2));
    let found: Vec<&str> = land.sections.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(
        found,
        ["docs/platform/git/spec.md", "docs/platform/runner/spec.md"],
        "the history folder is excluded"
    );
    assert!(land.sections.iter().all(|s| s.missed_by_search));
    assert_eq!(part.mentions[0].sections[0].line, 3);
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(
        json["parts"][0]["mentions"][0]["sections"][0]["missedBySearch"],
        true
    );
}

#[test]
fn ten_terms_scan_this_repository_docs_within_a_generous_bound() {
    use fgos_documentation::port::MentionScanner;
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs");
    let terms: Vec<String> = [
        "fgos land",
        "fgos worktree",
        "locate",
        "L10",
        "D-ADR0035",
        "hexagonal",
        "write door",
        "fgos doc locate",
        "mention",
        "RUL104",
    ]
    .iter()
    .map(|t| (*t).to_owned())
    .collect();
    let started = std::time::Instant::now();
    let found = FsMentionScanner::new(&docs).scan(&terms).unwrap();
    let took = started.elapsed();
    eprintln!("ten-term scan over docs/: {took:?}");
    assert_eq!(found.len(), 10);
    assert!(took < Duration::from_secs(30), "took {took:?}");
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn a_reader_with_no_index_answers_partial_and_names_where_to_build_it_and_a_built_one_says_how_old_it_is(
) {
    let corpus = tempfile::tempdir().unwrap();
    copy_tree(&fixture(), corpus.path());
    let p = Project::over(corpus.path().to_path_buf());
    let draft = query("the land door rebases and pushes branches to main", &[]);

    let none = locate(|| p.open_reader(), &p.scanner(), &draft).unwrap();
    assert!(none.partial);
    assert_eq!(none.state, IndexKind::Starting);
    let action = none.action.unwrap();
    assert!(
        action.contains("fgos doc locate") && action.contains("main checkout"),
        "{action}"
    );
    assert_eq!((none.index_updated_ms, none.stale_documents), (None, None));
    assert!(!p.root().join(".fgos").exists(), "a reader builds nothing");

    let launcher = ThreadWorker {
        model_dir: p.model_dir(),
        workers: Mutex::new(Vec::new()),
    };
    let builder = p.open(Some(&launcher)).unwrap();
    assert_eq!(builder.ensure_ready(READY_WAIT).kind, IndexKind::Ready);
    drop(builder);
    assert_eq!(stop(&space(), &p.root(), Duration::from_secs(30)), Ok(true));
    for worker in launcher.workers.lock().unwrap().drain(..) {
        assert_eq!(worker.join().unwrap(), Ok(0));
    }

    let reader = p.open_reader().unwrap();
    assert_eq!(reader.ensure_ready(READY_WAIT).kind, IndexKind::Ready);
    let fresh = locate(|| Ok(&reader), &p.scanner(), &draft).unwrap();
    assert!(!fresh.partial);
    assert_eq!(
        fresh.parts[0].candidates[0].path,
        "docs/platform/git/decisions/land-door.md"
    );
    assert!(fresh.index_updated_ms.is_some());
    assert_eq!(fresh.stale_documents, Some(0));

    let changed = corpus.path().join("platform/git/spec.md");
    std::fs::File::options()
        .write(true)
        .open(&changed)
        .unwrap()
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(60))
        .unwrap();
    let stale = locate(|| Ok(&reader), &p.scanner(), &draft).unwrap();
    assert_eq!(
        stale.stale_documents,
        Some(1),
        "one corpus file changed since the index was written"
    );
}
