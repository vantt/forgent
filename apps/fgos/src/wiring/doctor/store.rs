//! The Store rows of `fgos doctor` and the fix of its lock directories. Every fact comes from
//! `fgos-store-open`; this file only turns them into the sentences a
//! row says. One setup context is built per run, a failure included: when no repository is available every row
//! reports the one remembered error instead of recomputing the setup per row.

use super::{Rows, Run};
use crate::wiring::{events::resolve_message, store_host};
use fgos_config::store::StoreConfig;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome, RowResult};
use fgos_git::RepoHandle;
use fgos_store_open::{Layout, Resolved};
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

pub const ROW_IDS: &[&str] = &[
    "store-open-root",
    "store-machine-id",
    "store-legacy-layout",
    "store-incidents",
];
pub const FIX_IDS: &[&str] = &["store-lock-dirs"];

pub const GROUP: Rows = Rows {
    rows: ROW_IDS,
    fixes: FIX_IDS,
    judge: judge_rows,
    fix: run_fixes,
};

/// The group's rows over one run: the store's setup context is built once for all of them.
fn judge_rows(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let run = Run::new(root);
    ids.iter()
        .map(|id| {
            timed(|| RowOutcome::Judged(judge(&run, id).expect("the group asked for its own row")))
        })
        .collect()
}

fn run_fixes(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    let run = Run::new(root);
    ids.iter()
        .map(|id| fix(&run, id).expect("the group asked for its own fix"))
        .collect()
}

const LOCK_DIRS_FIX: &str = "store-lock-dirs";

/// What one run knows about the store: the repository, the `store` config and the facts for its remote.
pub struct Context {
    repo: RepoHandle,
    config: StoreConfig,
    facts: Value,
    state_root: PathBuf,
    root: PathBuf,
    resolved: OnceCell<Result<Resolved, String>>,
    status: OnceCell<Result<Value, String>>,
}

/// A refused config file or a broken `store` value, worded as the Node doctor worded it.
fn es_config_text(error: fgos_config::store::ReadError) -> String {
    use fgos_config::store::ReadError;
    match error {
        ReadError::Snapshot(_) => format!("store-config: {}", super::config_read_text(error)),
        other => super::config_read_text(other),
    }
}

/// The setup context in the order the Node doctor built it: the platform, the repository and its facts for
/// `origin`, the strict config, then the facts for the configured remote.
pub fn build_context(root: &Path, state_root: &Path) -> Result<Context, String> {
    if !fgos_store_open::platform_supported() {
        return Err(fgos_store_open::UNSUPPORTED_PLATFORM.to_owned());
    }
    let (driver, repo) = fgos_store_open::resolve_repo(root, state_root, root, false)
        .map_err(|error| resolve_message(&error))?;
    let initial =
        fgos_store_open::facts(&driver, &repo, state_root, "origin").map_err(|e| e.to_string())?;
    let trusted_main = repo.trusted_main_root().to_path_buf();
    let config = StoreConfig::read_project(&trusted_main, |key| std::env::var(key).ok(), true)
        .map_err(es_config_text)?;
    let facts = if config.remote == "origin" {
        initial
    } else {
        fgos_store_open::facts(&driver, &repo, state_root, &config.remote)
            .map_err(|e| e.to_string())?
    };
    Ok(Context {
        repo,
        config,
        facts,
        state_root: state_root.to_path_buf(),
        root: root.to_path_buf(),
        resolved: OnceCell::new(),
        status: OnceCell::new(),
    })
}

impl Context {
    /// The facts of the store's remote, as `fgos events status` reports them.
    pub fn facts(&self) -> &Value {
        &self.facts
    }

    /// Whether the configured remote exists.
    pub fn remote_configured(&self) -> bool {
        self.facts["remoteFact"]["configured"] == json!(true)
    }

    fn resolved(&self) -> Result<&Resolved, String> {
        self.resolved
            .get_or_init(|| {
                let trusted_main = self.repo.trusted_main_root();
                fgos_store_open::resolve(&self.root, &self.state_root, trusted_main, false)
                    .map_err(|error| resolve_message(&error))
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    fn status(&self) -> Result<&Value, String> {
        self.status
            .get_or_init(|| {
                let mut setup = store_host::setup().map_err(|e| e.to_string())?;
                setup.state_root = Some(self.state_root.clone());
                let store = fgos_store_open::open_for_reading(&self.root, setup)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "store-no-repository".to_owned())?;
                store.status(&self.config.remote).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl Run<'_> {
    /// The run's one Store context; a failure is remembered with its message.
    pub fn store(&self) -> Result<&Context, &str> {
        self.store
            .get_or_init(|| build_context(self.root, &self.state_root))
            .as_ref()
            .map_err(String::as_str)
    }
}

fn pass(message: impl Into<String>) -> RowResult {
    RowResult {
        elapsed_ms: None,
        passed: true,
        status: None,
        message: Some(message.into()),
        fix_command: None,
        detail: None,
    }
}

fn warn(message: impl Into<String>) -> RowResult {
    pass(format!("warning: {}", message.into()))
}

fn fail(message: impl Into<String>) -> RowResult {
    RowResult {
        elapsed_ms: None,
        passed: false,
        ..pass(message)
    }
}

/// What JavaScript reads as true: a non-empty string, a non-zero number, an object or array, `true`.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn array_len(value: &Value) -> usize {
    value.as_array().map_or(0, Vec::len)
}

/// The text Node gave an unreadable open root.
fn lstat_message(path: &str, error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            format!("ENOENT: no such file or directory, lstat '{path}'")
        }
        std::io::ErrorKind::PermissionDenied => {
            format!("EACCES: permission denied, lstat '{path}'")
        }
        _ => error.to_string(),
    }
}

fn open_root(ctx: &Context) -> Result<RowResult, String> {
    let facts = ctx.facts();
    let root = facts["openRoot"].as_str().unwrap_or_default();
    let meta = std::fs::symlink_metadata(root).map_err(|e| lstat_message(root, &e))?;
    let guarantee = &facts["guarantee"];
    if !meta.is_dir() || meta.file_type().is_symlink() || guarantee["exclusion"] == json!("none") {
        return Ok(fail(format!("open root unavailable: {guarantee}")));
    }
    Ok(pass(format!("{root}: {guarantee}")))
}

fn machine_id(ctx: &Context) -> Result<RowResult, String> {
    let facts = ctx.facts();
    if let Some(error) = facts["machineError"].as_str() {
        return Ok(fail(error));
    }
    let shared = truthy(&ctx.status()?["machineRefShared"]);
    Ok(machine_id_of(
        facts["machineId"].as_str().unwrap_or_default(),
        shared,
    ))
}

fn machine_id_of(id: &str, shared: bool) -> RowResult {
    if shared {
        return warn(format!(
            "store-machine-ref-shared: {id}; set git config fgos.machineId <other-id> in one clone"
        ));
    }
    pass(id)
}

fn legacy_layout(ctx: &Context) -> Result<RowResult, String> {
    let resolved = ctx.resolved()?;
    let result = fgos_store_open::legacy_layout(&resolved.driver, &resolved.repo)
        .map_err(|e| e.to_string())?;
    if truthy(&result["passed"]) {
        return Ok(pass("legacy fence, ref and sealed tree match"));
    }
    let problems: Vec<&str> = result["problems"]
        .as_array()
        .map(|all| all.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    Ok(fail(problems.join("; ")))
}

/// What the pointer row reads: the store's status and the settings that decide which of its counts matter.
struct IncidentInput<'a> {
    status: &'a Value,
    remote_configured: bool,
    remote: &'a str,
    seal_interval_sec: u64,
    /// Commits are made by a publish, so events stay open as long as publishes are apart; 0 turns publishing off.
    sync_interval_sec: u64,
    now_sec: u64,
}

/// A read-only pointer to `fgos events status`: it counts what that verb reports from the same snapshot and never
/// repairs. Integrity problems (errors, skipped peer mirrors, their sync warnings) fail, because a broken store
/// does not heal on the normal path and the status verb always exits 0; every other count only warns.
fn incidents(ctx: &Context, now_sec: u64) -> Result<RowResult, String> {
    Ok(incidents_of(&IncidentInput {
        status: ctx.status()?,
        remote_configured: ctx.remote_configured(),
        remote: &ctx.config.remote,
        seal_interval_sec: ctx.config.seal_interval_sec,
        sync_interval_sec: ctx.config.sync_interval_sec,
        now_sec,
    }))
}

fn incidents_of(input: &IncidentInput) -> RowResult {
    let status = input.status;
    let age = status["streams"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|stream| stream["oldestUnsealedAgeSec"].as_f64())
        .fold(0.0_f64, f64::max);
    let sync_warnings = status["sync"]["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|warning| !fgos_store_open::is_shared_machine_ref(warning))
        .count();
    let integrity = array_len(&status["integrityErrors"])
        + array_len(&status["skippedMirrors"])
        + sync_warnings;
    let push = &status["lastPush"];
    let pending = status["streams"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|stream| {
            let name = stream["stream"].as_str().unwrap_or_default();
            (name == "project" || name.starts_with("project:"))
                && (truthy(&stream["unsealedCount"]) || truthy(&stream["closedSegmentsPending"]))
        });
    let behind_remote = truthy(&push["error"])
        || pending
        || status["aheadBehind"]["ahead"].as_f64().unwrap_or(0.0) > 0.0
        || truthy(&status["sync"]["unpublishedSince"]);
    let stale_push = push.is_null()
        || push["remote"].as_str() != Some(input.remote)
        || truthy(&push["error"])
        // A push record without a time is never stale: the age is not a number, and Node compared `NaN > 86400`.
        || push["time"]
            .as_f64()
            .is_some_and(|time| input.now_sec as f64 - time > 86400.0);
    let unpublished = input.remote_configured && behind_remote && stale_push;
    let orphans = array_len(&status["orphanBranches"]);
    let mut open = Vec::new();
    let open_for = input.seal_interval_sec.max(input.sync_interval_sec);
    if input.sync_interval_sec > 0 && age > 2.0 * open_for as f64 {
        open.push(format!("unsealed events age {}s", age as u64));
    }
    if orphans > 0 {
        open.push(format!("{orphans} orphan branch stream(s)"));
    }
    if integrity > 0 {
        open.push(format!("{integrity} integrity problem(s)"));
    }
    if unpublished {
        open.push("unpublished events".to_owned());
    }
    let missing = array_len(&status["missing"]);
    if missing > 0 {
        open.push(format!(
            "{missing} missing predecessor(s), {} event(s) deferred",
            array_len(&status["deferred"])
        ));
    }
    let point = format!("{}; run `fgos events status`", open.join("; "));
    if !open.is_empty() {
        warn(point)
    } else {
        pass("no unsealed backlog, integrity problem or unpublished event")
    }
}

fn now_sec() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Judges `id` when it is a Store row.
pub fn judge(run: &Run, id: &str) -> Option<RowResult> {
    if !ROW_IDS.contains(&id) {
        return None;
    }
    let context = match run.store() {
        Ok(context) => context,
        // The pointer only warns that it could not read; every other row fails on the one remembered error.
        Err(error) if id == "store-incidents" => {
            return Some(warn(format!("incidents not read: {error}")))
        }
        Err(error) => return Some(fail(error)),
    };
    let judged = match id {
        "store-open-root" => open_root(context),
        "store-machine-id" => machine_id(context),
        "store-legacy-layout" => legacy_layout(context),
        _ => incidents(context, now_sec()),
    };
    Some(judged.unwrap_or_else(|error| {
        if id == "store-incidents" {
            warn(format!("incidents not read: {error}"))
        } else {
            fail(error)
        }
    }))
}

/// Makes the store's directories under the Git common dir real private (0700 on Unix) directories for the project at `root`: the
/// setup context (the repository, then the strict `store` config) names the open root, and the Store
/// crate prepares it. The one piece of glue the lock-directory fix and `fgos init` share.
pub(crate) fn prepare_store_directories(root: &Path, state_root: &Path) -> Result<bool, String> {
    let context = build_context(root, state_root)?;
    let layout = Layout::new(context.repo.common_dir()).map_err(|e| e.detail)?;
    fgos_store_open::prepare_directories(&layout).map_err(|e| e.detail)
}

/// Runs `id` when it is a Store fix.
pub fn fix(run: &Run, id: &str) -> Option<FixResult> {
    if !FIX_IDS.contains(&id) {
        return None;
    }
    debug_assert_eq!(id, LOCK_DIRS_FIX);
    let outcome = prepare_store_directories(run.root, &run.state_root);
    Some(match outcome {
        Ok(changed) => FixResult::done(
            id,
            changed,
            if cfg!(windows) {
                "Store locks directory and its parents up to the Git common dir are private (no write access for other accounts)"
            } else {
                "Store locks directory and its parents up to the Git common dir are mode 0700"
            },
        ),
        Err(message) => FixResult::done(id, false, message),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-doctor-es-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(target_os = "linux")]
    use crate::wiring::doctor::testkit::Fixture;

    fn status(streams: Value, extra: Value) -> Value {
        let mut base = json!({
            "streams": streams, "integrityErrors": [], "skippedMirrors": [], "orphanBranches": [],
            "sync": {"warnings": []}, "lastPush": null, "aheadBehind": {"ahead": 0, "behind": 0},
        });
        for (key, value) in extra.as_object().unwrap() {
            base[key] = value.clone();
        }
        base
    }

    fn pointer(status: &Value, remote_configured: bool, now_sec: u64) -> RowResult {
        incidents_of(&IncidentInput {
            status,
            remote_configured,
            remote: "origin",
            seal_interval_sec: 300,
            sync_interval_sec: 300,
            now_sec,
        })
    }

    fn text(row: &RowResult) -> String {
        row.message.clone().unwrap()
    }

    #[test]
    fn incidents_warns_past_twice_the_seal_interval_and_never_fails_on_unsealed_age() {
        for (age, warns) in [(599, false), (601, true), (3601, true)] {
            let status = status(
                json!([{"stream": "local", "oldestUnsealedAgeSec": age}]),
                json!({}),
            );
            let row = pointer(&status, false, 0);
            assert!(row.passed, "{age}");
            assert_eq!(
                text(&row).starts_with("warning:"),
                warns,
                "{age}: {}",
                text(&row)
            );
            if warns {
                assert_eq!(
                    text(&row),
                    format!("warning: unsealed events age {age}s; run `fgos events status`")
                );
            }
        }
    }

    #[test]
    fn incidents_counts_what_is_open_and_only_ever_warns() {
        let clean = pointer(&status(json!([]), json!({})), true, 0);
        assert_eq!(
            text(&clean),
            "no unsealed backlog, integrity problem or unpublished event"
        );
        let orphan = pointer(
            &status(json!([]), json!({"orphanBranches": ["branch:gone"]})),
            false,
            0,
        );
        assert_eq!(
            text(&orphan),
            "warning: 1 orphan branch stream(s); run `fgos events status`"
        );
        let broken = pointer(
            &status(
                json!([]),
                json!({"orphanBranches": ["branch:gone"], "integrityErrors": [{"stream": "project"}]}),
            ),
            false,
            0,
        );
        assert!(
            broken.passed,
            "the row is a pointer: the verb it names settles it"
        );
        assert_eq!(
            text(&broken),
            "warning: 1 orphan branch stream(s); 1 integrity problem(s); run `fgos events status`"
        );
        let waiting = pointer(
            &status(
                json!([]),
                json!({"missing": [{"origin": "c1", "stream": "project", "seq": 2}], "deferred": [{}]}),
            ),
            false,
            0,
        );
        assert_eq!(
            text(&waiting),
            "warning: 1 missing predecessor(s), 1 event(s) deferred; run `fgos events status`"
        );
    }

    #[test]
    fn incidents_counts_a_skipped_peer_mirror_and_the_sync_warning_kept_for_it_but_not_the_shared_machine_ref_warning(
    ) {
        let status = status(
            json!([]),
            json!({"skippedMirrors": ["peer-bb"], "sync": {"warnings": ["peer-bb skipped", "store-machine-ref-shared: x"]}}),
        );
        let row = pointer(&status, false, 0);
        assert_eq!(
            text(&row),
            "warning: 2 integrity problem(s); run `fgos events status`"
        );
    }

    #[test]
    fn incidents_warns_for_real_unpublished_project_events_and_not_for_a_private_local_stream() {
        let local = status(
            json!([{"stream": "local", "unsealedCount": 1, "oldestUnsealedAgeSec": 0}]),
            json!({}),
        );
        assert!(!text(&pointer(&local, true, 0)).contains("unpublished events"));
        let project = status(
            json!([{"stream": "project", "unsealedCount": 1, "oldestUnsealedAgeSec": 0}]),
            json!({}),
        );
        assert!(text(&pointer(&project, true, 0))
            .ends_with("unpublished events; run `fgos events status`"));
        // No remote to publish to, or a push that succeeded within the day: nothing is overdue.
        assert!(!text(&pointer(&project, false, 0)).contains("unpublished events"));
        let pushed = status(
            json!([{"stream": "project", "unsealedCount": 1, "oldestUnsealedAgeSec": 0}]),
            json!({"lastPush": {"remote": "origin", "time": 1_000_000}}),
        );
        assert!(!text(&pointer(&pushed, true, 1_000_100)).contains("unpublished events"));
        assert!(text(&pointer(&pushed, true, 1_000_000 + 90_000)).contains("unpublished events"));
        // A push record that carries no time has no age, so it is never overdue.
        let untimed = status(
            json!([{"stream": "project", "unsealedCount": 1, "oldestUnsealedAgeSec": 0}]),
            json!({"lastPush": {"remote": "origin"}}),
        );
        assert!(!text(&pointer(&untimed, true, 10_000_000)).contains("unpublished events"));
    }

    #[test]
    fn a_machine_ref_another_clone_wrote_warns_and_names_the_fix() {
        assert_eq!(machine_id_of("m1", false).message.as_deref(), Some("m1"));
        assert_eq!(
            machine_id_of("m1", true).message.as_deref(),
            Some("warning: store-machine-ref-shared: m1; set git config fgos.machineId <other-id> in one clone")
        );
    }

    #[cfg(target_os = "linux")]
    fn row_of(f: &Fixture, id: &str) -> RowResult {
        judge(&f.run(), id).unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_fresh_repository_passes_the_open_root_machine_id_and_incidents_rows_and_the_legacy_layout_row(
    ) {
        let f = Fixture::new("fresh");
        for id in ROW_IDS {
            let row = row_of(&f, id);
            assert!(row.passed, "{id}: {}", text(&row));
        }
        assert_eq!(text(&row_of(&f, "store-machine-id")), "fixture-machine");
        assert_eq!(
            text(&row_of(&f, "store-incidents")),
            "no unsealed backlog, integrity problem or unpublished event"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_open_root_fails_with_the_path() {
        let f = Fixture::new("noroot");
        std::fs::remove_dir_all(f.repo.join(".git/fgos")).unwrap();
        let row = row_of(&f, "store-open-root");
        assert!(!row.passed);
        assert!(
            text(&row).starts_with("ENOENT: no such file or directory, lstat '"),
            "{}",
            text(&row)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_stream_for_a_branch_with_no_live_worktree_is_an_orphan_and_a_live_worktree_branch_key_is_not(
    ) {
        let f = Fixture::new("orphans");
        f.git(&["commit", "--allow-empty", "-qm", "root"]);
        let linked = f.temp.join("linked");
        f.git(&[
            "worktree",
            "add",
            "-qb",
            "Feature/Live_One",
            linked.to_str().unwrap(),
        ]);
        f.git(&[
            "update-ref",
            "refs/fgos/branch-events/fixture-machine/feature-live-one",
            "HEAD",
        ]);
        assert!(!text(&row_of(&f, "store-incidents")).contains("orphan"));
        f.git(&["worktree", "remove", linked.to_str().unwrap()]);
        assert!(
            text(&row_of(&f, "store-incidents")).starts_with("warning: 1 orphan branch stream(s)")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn two_events_under_one_number_warn_in_the_incidents_row() {
        use fgos_store_core::{
            memory::MemoryClone,
            order::Positions,
            ports::ledger::{EventInput, Ledger},
        };
        const DECLARATIONS: &str =
            include_str!("../../../../../packages/work-state/contracts/event-streams.v1.json");
        let f = Fixture::new("integrity");
        // Two copies with one clone id wrote different events under the same number.
        let events = |id: &str| {
            let clone = MemoryClone::new(&[DECLARATIONS], 7).unwrap();
            let mut ledger = clone.ledger("project").unwrap();
            ledger
                .append(&[EventInput {
                    event_type: "work.add".into(),
                    schema_version: 1,
                    payload: serde_json::json!({ "id": id }),
                    ts: "2026-01-01T00:00:00.000Z".into(),
                }])
                .unwrap();
            ledger.read(&Positions::new()).unwrap().events
        };
        let mut store = fgos_store_open::open_for_writing(
            &f.repo,
            fgos_store_open::Setup {
                state_root: Some(f.state.clone()),
                ..crate::wiring::store_host::setup().unwrap()
            },
            fgos_store_open::Writer::named("doctor-test"),
        )
        .unwrap()
        .unwrap();
        store.receive(&events("first")).unwrap();
        store.receive(&events("second")).unwrap();
        let row = row_of(&f, "store-incidents");
        assert!(row.passed);
        assert_eq!(
            text(&row),
            "warning: 1 integrity problem(s); run `fgos events status`"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_run_remembers_a_failed_setup_context_for_every_row_and_a_new_run_observes_the_repaired_file(
    ) {
        let f = Fixture::new("config");
        let config = f.repo.join(".fgos/config.yaml");
        std::fs::write(&config, "store: half-written: [\n").unwrap();
        let run = f.run();
        let first = judge(&run, "store-open-root").unwrap();
        assert!(!first.passed);
        assert!(
            text(&first).starts_with("store-config: "),
            "{}",
            text(&first)
        );
        assert_eq!(
            text(&judge(&run, "store-machine-id").unwrap()),
            text(&first),
            "one remembered failure"
        );
        let pointer = judge(&run, "store-incidents").unwrap();
        assert!(
            pointer.passed,
            "a pointer never fails; the open-root row carries the failure"
        );
        assert!(text(&pointer).starts_with("warning: incidents not read: store-config: "));
        std::fs::write(&config, "{}\n").unwrap();
        assert!(row_of(&f, "store-open-root").passed);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_malformed_seal_coalescing_window_fails_every_row() {
        let f = Fixture::new("coalesce");
        let config = f.repo.join(".fgos/config.yaml");
        for bad in ["0", "-5", "2.5", "'30'", "null"] {
            std::fs::write(
                &config,
                format!("store:\n  seal:\n    coalesceSec: {bad}\n"),
            )
            .unwrap();
            let row = row_of(&f, "store-open-root");
            assert!(!row.passed, "coalesceSec {bad}");
            assert!(text(&row).contains("coalesceSec"), "{}", text(&row));
        }
        std::fs::write(&config, "store:\n  seal:\n    coalesceSec: 5\n").unwrap();
        assert!(row_of(&f, "store-open-root").passed);
    }

    #[cfg(all(target_os = "linux", unix))]
    #[test]
    fn the_lock_dirs_fix_repairs_modes_below_fgos_and_creates_a_missing_tree_private() {
        use std::os::unix::fs::PermissionsExt;
        let f = Fixture::new("lockfix");
        let locks = f.repo.join(".git/fgos/events/locks");
        let owned = [
            locks.clone(),
            locks.parent().unwrap().to_path_buf(),
            f.repo.join(".git/fgos"),
        ];
        for dir in &owned[..2] {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o775)).unwrap();
            assert_eq!(
                fix(&f.run(), LOCK_DIRS_FIX).unwrap().changed,
                Some(true),
                "{dir:?}"
            );
            for each in &owned {
                assert_eq!(
                    std::fs::metadata(each).unwrap().permissions().mode() & 0o777,
                    0o700
                );
            }
            assert_eq!(fix(&f.run(), LOCK_DIRS_FIX).unwrap().changed, Some(false));
        }
        std::fs::remove_dir_all(&owned[2]).unwrap();
        assert_eq!(fix(&f.run(), LOCK_DIRS_FIX).unwrap().changed, Some(true));
        assert!(owned.iter().all(|dir| dir.is_dir()));
    }

    #[test]
    fn javascript_truthiness_is_kept_for_the_counts_a_status_carries() {
        for (value, expected) in [
            (json!(null), false),
            (json!(0), false),
            (json!(2), true),
            (json!(""), false),
            (json!("x"), true),
            (json!([]), true),
        ] {
            assert_eq!(truthy(&value), expected, "{value}");
        }
    }

    #[test]
    fn an_unreadable_open_root_reads_as_node_read_it() {
        let error = std::io::Error::from(std::io::ErrorKind::NotFound);
        assert_eq!(
            lstat_message("/r/.git/fgos/events", &error),
            "ENOENT: no such file or directory, lstat '/r/.git/fgos/events'"
        );
    }

    #[test]
    fn a_row_is_judged_only_when_it_is_an_store_row() {
        let root = scratch("ids");
        let run = Run::new(&root);
        assert!(judge(&run, "git-incidents").is_none());
        assert!(fix(&run, "git-wal-dir").is_none());
    }

    #[test]
    fn with_no_repository_every_row_fails_on_the_one_remembered_error_and_the_pointer_only_warns() {
        let root = scratch("norepo");
        let run = Run::new(&root);
        for id in ROW_IDS {
            let row = judge(&run, id).unwrap();
            if *id == "store-incidents" {
                assert!(row.passed);
                assert!(row
                    .message
                    .unwrap()
                    .starts_with("warning: incidents not read: "));
            } else {
                assert!(!row.passed, "{id}");
            }
        }
    }
}
