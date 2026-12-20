#![allow(dead_code)]
use fgos_event_store::{
    append::{self, AppendRequest, AppendResult, EventInput, Positions},
    layout::{Layout, StreamId},
    registry::{ConsumerContract, Registry},
};
use fgos_secrets::RedactionSet;
use serde_json::json;

/// [`append::append_masked_with_fs`] with an empty redaction set: the fault-injecting append of the harnesses,
/// whose payloads hold no declared secret.
pub fn append_with_fs(
    layout: &Layout,
    registry: &Registry,
    request: AppendRequest<'_>,
    fs: &dyn fgos_event_store::fsio::FileSystem,
) -> Result<AppendResult, fgos_event_store::errors::Error> {
    append::append_masked_with_fs(layout, registry, request, &RedactionSet::new(), fs)
}
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
pub struct Repo {
    pub root: PathBuf,
    pub layout: Layout,
    pub stream: StreamId,
    pub registry: Registry,
}
/// Names the binary that serves the holder-lock helper roles to every Git child the store borrows a lock for:
/// a test harness knows no roles, and a Windows borrow keeps its job through a second process that does.
pub fn use_driver_helper() {
    // Cargo puts the path in the environment of an integration test run; the driver binary itself includes this
    // file and never calls this, so the name is read when called, not at compile time.
    let driver = std::env::var("CARGO_BIN_EXE_fgos-event-store-file-driver")
        .expect("integration tests run with the file driver binary named by cargo");
    fgos_holder_lock::HelperExe::set_process_default(driver);
}
impl Repo {
    pub fn new() -> Self {
        use_driver_helper();
        let base = fs::canonicalize(std::env::temp_dir()).unwrap();
        let root = base.join(format!(
            "es-open-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        private_dir(&root);
        let mut git = Command::new("git");
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("GIT_") {
                git.env_remove(k);
            }
        }
        assert!(git
            .args(["init", "-q"])
            .arg(&root)
            .status()
            .unwrap()
            .success());
        // Git WAL writers refuse a workspace without the controller's activation fence.
        let fence = root.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let layout = Layout::from_common_dir(Some(&root.join(".git"))).unwrap();
        fs::create_dir_all(layout.root.join("locks")).unwrap();
        private_store_dirs(&layout.root);
        Self {
            root,
            layout,
            stream: StreamId::parse("project").unwrap(),
            registry: registry(),
        }
    }
    pub fn append(&self, n: usize) -> AppendResult {
        self.append_cursor(n, &Positions::new()).unwrap()
    }
    pub fn append_cursor(
        &self,
        n: usize,
        cursor: &Positions,
    ) -> Result<AppendResult, fgos_event_store::errors::Error> {
        append::append_masked(
            &self.layout,
            &self.registry,
            AppendRequest {
                stream: &self.stream,
                events: &inputs(n),
                cursor,
                writer: "writer-one",
                machine: "test-aa2345",
                held_ranks: &[60],
            },
            &RedactionSet::new(),
        )
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
pub fn registry() -> Registry {
    let mut r = Registry::default();
    let c:ConsumerContract=serde_json::from_value(json!({"v":1,"types":[{"type":"work.add","domain":"work","scope":"project","schemaVersion":1,"sealOnWrite":false}]})).unwrap();
    r.register(c).unwrap();
    r
}
pub fn inputs(n: usize) -> Vec<EventInput> {
    (0..n)
        .map(|i| EventInput {
            event_type: "work.add".into(),
            schema_version: 1,
            payload: json!({"id":i,"text":"🦀"}),
            ts: "2026-10-18T05:00:00.000Z".into(),
        })
        .collect()
}
pub fn batch(origin: &str, first: u64, n: usize) -> Vec<u8> {
    use fgos_event_store::envelope::{sha256, BatchCommit, Envelope, Scope};
    let mut bytes = Vec::new();
    for (i, input) in inputs(n).into_iter().enumerate() {
        let mut e = Envelope {
            v: 4,
            event_type: input.event_type,
            scope: Scope::Project,
            origin: origin.into(),
            stream: "project".into(),
            seq: first + i as u64,
            seen: Default::default(),
            ts: input.ts,
            src: "writer-one".into(),
            schema_version: 1,
            payload: input.payload,
            h: String::new(),
        };
        e.h = e.compute_hash().unwrap();
        bytes.extend(e.canonical_line().unwrap());
    }
    let m = BatchCommit {
        v: 4,
        kind: "batch-commit".into(),
        origin: origin.into(),
        stream: "project".into(),
        first_seq: first,
        last_seq: first + n as u64 - 1,
        count: n as u64,
        sha256: sha256(&bytes),
    };
    bytes.extend(m.canonical_line().unwrap());
    bytes
}

/// A directory only its owner may write: mode 0700 on Unix; on Windows a directory under the user's profile
/// already is (its access list comes from the profile).
pub fn private_dir(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// The directories a store requires private: the event root's parent and its `locks`. Where there is no mode the
/// store's own `prepare_directories` is the door that makes them so.
pub fn private_store_dirs(root: &std::path::Path) {
    #[cfg(unix)]
    {
        private_dir(root.parent().unwrap());
        private_dir(&root.join("locks"));
    }
    #[cfg(windows)]
    fgos_event_store::locks::prepare_directories(root).unwrap();
}
