//! What the space tests share: a project in a temporary directory, the profiles and packs an owner would hand in,
//! and a launcher that runs the worker of an external space in a thread of the test (a detached process in
//! production).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Duration;

use fgos_semantic_search::{
    run_worker, Corpus, EmbedderChoice, IndexHome, MirrorFile, Pack, SearchError, SpaceId,
    SpaceInputs, WorkerLauncher, WorkerRequest,
};
use tempfile::TempDir;

/// Long enough for a first index with the deterministic embedder on a loaded machine.
pub const READY_WAIT: Duration = Duration::from_secs(120);

/// A sentence, the same sentence with two words changed, and an unrelated one: the deterministic embedder scores
/// the first pair as "the same" and the third far from both.
pub const PIN: &str =
    "Never pin a provider, model, executor, or tier in a plan; dispatch resolves them when the unit runs.";
pub const UNRELATED: &str =
    "Write the changelog line before you open the pull request and keep it short.";

/// The profile of a rules-like corpus, as its owner hands it in: no threshold (the space declares it).
pub const RULE_PROFILE: &str = "profile: test-rules
format: 1
vault:
  packs: [ace]
  pack_files: [ace.yaml]
  writes: proposals
  include: [\"core/instructions/**\"]
  types:
    - {path: \"core/instructions/**\", type: rule}
";

pub const RULE_PACK: &str = "ace:
  description: Rule units.
  node_types:
    rule:
      description: One rule unit.
      roles: {id: id, id_scope: vault, lifecycle: lifecycle, valid_from: valid_from, valid_to: valid_to, replaced_by: superseded_by}
      lifecycle_classes: {draft: [draft], rejected: [rejected], live: [live], deprecated: [deprecated], replaced: [replaced], retracted: [retracted]}
      fields:
        id: {type: text}
        title: {type: text}
        depends_on: {link_to: [rule], list: true}
        superseded_by: {link_to: [rule]}
  edges:
    depends_on: {inverse: required_by, domain: [rule], range: [same]}
    required_by: {inverse: depends_on, domain: [rule], range: [same]}
    superseded_by: {override: true, inverse: supersedes, group: lifecycle, domain: [rule], range: [same], cardinality: one}
    supersedes: {override: true, inverse: superseded_by, group: lifecycle, domain: [rule], range: [same]}
  lifecycle_types: [rule]
";

/// The profile of the backlog rows, as its owner hands it in.
pub const ROW_PROFILE: &str = "profile: test-rows
format: 1
vault:
  packs: [backlog]
  pack_files: [backlog.yaml]
  writes: proposals
  include: [\"plans/backlog/**\"]
  types:
    - {path: \"plans/backlog/**\", type: row}
";

pub const ROW_PACK: &str = "backlog:
  description: Backlog rows.
  node_types:
    row:
      description: One backlog row.
      fields:
        id: {type: text}
        title: {type: text}
        status: {type: text}
";

/// A profile of a documentation corpus with two facets, in the shape the documentation owner renders.
pub const DOCS_PROFILE: &str = "profile: test-docs
version: 1
format: 1
vault:
  include: [\"**/*.md\"]
  exclude: [\"history/**\", \"*/history/**\", \"*/*/history/**\"]
  read: {body_edges: true}
  types: [{path: \"**\", type: document}]
  writes: none
facets:
  area:
    kind: locating
    required: true
    from: [{path: \"platform/{value}/**\", map: {\"git\": \"git\", \"runner\": \"runner\"}}, {default: platform}]
    home: \"platform/{value}/\"
    values:
      \"platform\": \"documents that govern every area\"
      \"git\": \"git\"
      \"runner\": \"runner\"
  question:
    kind: locating
    required: false
    from:
      - {path: \"*/*/{value}/**\", map: {\"decisions\": \"choice\", \"history\": \"past-state\"}}
      - {path: \"**/{value}\", map: {\"spec.md\": \"current-truth\", \"reading-map.md\": \"navigation\"}}
    values:
      \"current-truth\": \"current-truth\"
      \"choice\": \"choice\"
      \"navigation\": \"navigation\"
      \"past-state\": {description: \"past-state\", target: false}
";

pub fn space(id: &str) -> SpaceId {
    SpaceId::parse(id).unwrap()
}

/// A project root and a model directory, both temporary. The model directory stays empty: the deterministic
/// embedder reads no model.
pub struct Project {
    dir: TempDir,
}

impl Project {
    pub fn new() -> Project {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("project")).unwrap();
        Project { dir }
    }

    pub fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    pub fn model_dir(&self) -> PathBuf {
        self.dir.path().join("models")
    }

    /// The directory the crate keeps for the space `id`.
    pub fn space_dir(&self, id: &str) -> PathBuf {
        self.root().join(".fgos/runtime/search-spaces").join(id)
    }

    pub fn write(&self, rel: &str, text: &str) {
        let path = self.root().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn home(&self) -> OwnedHome {
        OwnedHome {
            project_root: self.root(),
            model_dir: self.model_dir(),
        }
    }

    /// A rule unit under `core/instructions/`.
    pub fn rule(&self, id: &str, body: &str, extra: &str) {
        self.write(
            &format!("core/instructions/{id}.md"),
            &format!(
                "---\nid: {id}\ntitle: Title of {id}\nlifecycle: live\nvalid_from: 2026-01-01\n{extra}---\n\n{body}\n"
            ),
        );
    }

    /// A small documentation corpus under `docs/`.
    pub fn docs(&self) -> PathBuf {
        for (path, text) in [
            (
                "docs/reading-map.md",
                "# Reading map\n\nWhere each document of the project lives.\n",
            ),
            (
                "docs/platform/git/spec.md",
                "# Git\n\n## Worktrees\n\nThe worktree remove verb refuses a worktree with undelivered work.\n",
            ),
            (
                "docs/platform/git/decisions/land-door.md",
                "# Land through one door\n\n## Decision\n\nBranches reach main only through the land door, which rebases and pushes in one step.\n",
            ),
            (
                "docs/platform/runner/spec.md",
                "# Runner\n\n## Dispatch\n\nThe runner dispatches each unit to an executor and reads its result.\n",
            ),
            (
                "docs/platform/runner/history/watch-daemon.md",
                "# Watch daemon\n\nThe runner once polled the backlog with a background watch daemon every minute.\n",
            ),
        ] {
            self.write(path, text);
        }
        self.root().join("docs")
    }
}

/// The owned form of [`IndexHome`], for a thread.
#[derive(Clone)]
pub struct OwnedHome {
    pub project_root: PathBuf,
    pub model_dir: PathBuf,
}

impl OwnedHome {
    pub fn fake(&self) -> IndexHome<'_> {
        IndexHome {
            project_root: &self.project_root,
            model_dir: &self.model_dir,
            embedder: EmbedderChoice::Fake,
        }
    }
}

/// One backlog row file.
pub fn row(id: &str, body: &str) -> (String, Vec<u8>) {
    (
        format!("plans/backlog/{id}.md"),
        format!("---\nid: {id}\ntitle: Row {id}\nstatus: proposed\n---\n\n{body}\n").into_bytes(),
    )
}

pub fn mirror(files: &[(String, Vec<u8>)]) -> Vec<MirrorFile<'_>> {
    files
        .iter()
        .map(|(path, bytes)| MirrorFile { path, bytes })
        .collect()
}

pub const ROW_PACKS: &[Pack<'static>] = &[Pack {
    file_name: "backlog.yaml",
    text: ROW_PACK,
}];

pub const RULE_PACKS: &[Pack<'static>] = &[Pack {
    file_name: "ace.yaml",
    text: RULE_PACK,
}];

/// The inputs of a space over `corpus` with the deterministic embedder and no launcher.
pub fn inputs<'a>(
    project_root: &'a Path,
    model_dir: &'a Path,
    corpus: Corpus<'a>,
    profile: &'a str,
    packs: &'a [Pack<'a>],
) -> SpaceInputs<'a> {
    SpaceInputs {
        project_root,
        corpus,
        profile,
        packs,
        model_dir,
        embedder: EmbedderChoice::Fake,
        launcher: None,
        read_lock: None,
    }
}

/// Runs the worker of an external space in a thread, as the host's launcher runs it in a detached process, and
/// records every request it heard.
pub struct ThreadLauncher {
    home: OwnedHome,
    pub requests: Mutex<Vec<(String, PathBuf, PathBuf)>>,
    workers: Mutex<Vec<JoinHandle<Result<u8, SearchError>>>>,
}

impl ThreadLauncher {
    pub fn new(project: &Project) -> ThreadLauncher {
        ThreadLauncher {
            home: project.home(),
            requests: Mutex::new(Vec::new()),
            workers: Mutex::new(Vec::new()),
        }
    }

    /// The exit codes of every worker this launcher started; call after the workers were stopped.
    pub fn join(&self) -> Vec<Result<u8, SearchError>> {
        let workers: Vec<_> = self.workers.lock().unwrap().drain(..).collect();
        workers.into_iter().map(|w| w.join().unwrap()).collect()
    }
}

impl WorkerLauncher for ThreadLauncher {
    fn start(&self, request: &WorkerRequest<'_>) -> std::io::Result<()> {
        self.requests.lock().unwrap().push((
            request.space.as_str().to_owned(),
            request.project_root.to_path_buf(),
            request.log.to_path_buf(),
        ));
        let (space, home) = (request.space.clone(), self.home.clone());
        self.workers
            .lock()
            .unwrap()
            .push(std::thread::spawn(move || run_worker(&space, &home.fake())));
        Ok(())
    }
}

/// A launcher that refuses, as a host without a process door does.
pub struct Refusing;

impl WorkerLauncher for Refusing {
    fn start(&self, _request: &WorkerRequest<'_>) -> std::io::Result<()> {
        Err(std::io::Error::other("the test starts no process"))
    }
}
