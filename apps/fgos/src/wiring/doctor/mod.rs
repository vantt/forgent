//! `fgos doctor`: the engine of `fgos_distribution::doctor` over the registry, with the owners the registry
//! names. Rows a Rust component judges are adapters in this directory, one file per component group; the rows
//! whose layers Node still owns go through the one bridge in `bridge.rs`, which is the only file here that may
//! start Node.

pub mod bridge;
pub mod config;
pub mod confinement;
pub mod event_store;
pub mod execution;
pub mod git;
pub mod holder_lock;
pub mod identity;
pub mod mailbox;
pub mod observe;
pub mod packaging;
pub mod run_supervisor;
pub mod semantic_search;
pub mod session_host;
pub mod supervision;
pub mod terminal;
pub mod workflow;

use crate::routing::Call;
use fgos_distribution::doctor::{
    self, FixResult, Options, Owners, Palette, Registry, RowOutcome, RowOwner,
};
use fgos_host_runtime::cli_args::{parse_args_repeating, FlagScalar, FlagValue};
use fgos_host_runtime::{
    ContractRef, EventSink, HostInvocation, InvocationControl, OperationId, OperationProvider,
    OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle, ProviderOutcome,
    VerbAnswer,
};
use std::borrow::Cow;
use std::cell::OnceCell;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "doctor.run";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("packaging"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("doctor.run.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("doctor.run.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

const REGISTRY_JSON: &str =
    include_str!("../../../../../packages/distribution/contracts/doctor-registry.v1.json");
const CONFIG_ROWS_JSON: &str =
    include_str!("../../../../../packages/config/contracts/doctor-rows.v1.json");

/// The registry the host runs: the contract file with the config crate's rows as its `config` group.
/// The registry names which rows and fixes Rust judges today (`inRust`); the host's adapters are exactly those.
/// An entry the registry gives to Rust but has not listed yet is judged by its Node body through the bridge until
/// the phase that ports it adds the adapter and lists it, in one change.
pub fn registry() -> Result<Registry, String> {
    let registry = Registry::parse(REGISTRY_JSON, &[("config", CONFIG_ROWS_JSON)])?;
    for (kind, listed, adapters) in [
        ("row", &registry.in_rust_rows, NativeOwner::row_ids()),
        ("fix", &registry.in_rust_fixes, NativeOwner::fix_ids()),
    ] {
        let mut a: Vec<&str> = adapters;
        let mut l: Vec<&str> = listed.iter().map(String::as_str).collect();
        a.sort_unstable();
        l.sort_unstable();
        if a != l {
            return Err(format!(
                "doctor registry: the {kind}s it lists as judged in Rust ({l:?}) are not the host's adapters ({a:?})"
            ));
        }
    }
    Ok(registry)
}

/// One `fgos doctor` call: where it acts and what the person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorRequest {
    /// The project: the main checkout the root door resolved (`--dir` when named).
    pub root: PathBuf,
    pub fix: bool,
    /// `--dry-run` (needs `--fix`): list each fix that would run and the files it would write; run none.
    pub dry_run: bool,
    /// `--only <fix-id>` (repeatable): with `--fix`, run just these fixes and judge just the rows the named fixes repair. Empty runs every fix and judges every row.
    pub only: Vec<String>,
    pub strict: bool,
    pub pretty: bool,
}

/// What the Node CLI made of a flag: any value but an empty string is true (`--fix`, `--fix yes`, `--pretty`).
pub(crate) fn truthy(flag: Option<&FlagValue>) -> bool {
    match flag {
        None => false,
        Some(FlagValue::One(FlagScalar::Bool)) | Some(FlagValue::Many(_)) => true,
        Some(FlagValue::One(FlagScalar::Str(text))) => !text.is_empty(),
    }
}

/// One `--only` value: a fix id; the flag given bare is refused.
fn only_id(scalar: &FlagScalar) -> Result<String, String> {
    match scalar {
        FlagScalar::Str(id) if !id.is_empty() => Ok(id.clone()),
        _ => Err("doctor --only needs a fix id".to_owned()),
    }
}

/// Reads a call of `doctor` (`args[0]` is the verb) through the shared parser. `--strict` only counts as a bare
/// flag, as the Node CLI read it (`--strict yes` is a value, not strictness).
pub fn project_doctor_request(
    args: &[OsString],
    root: Result<PathBuf, String>,
) -> Result<DoctorRequest, String> {
    let call = Call::new(args);
    let flags = call.flags();
    let repeated = parse_args_repeating(args.get(1..).unwrap_or_default(), &["--only"])
        .map_err(|error| error.to_string())?;
    let only = match repeated.flag("only") {
        None => Vec::new(),
        Some(FlagValue::One(scalar)) => vec![only_id(scalar)?],
        Some(FlagValue::Many(all)) => all.iter().map(only_id).collect::<Result<_, _>>()?,
    };
    let fix = truthy(flags.flag("fix"));
    let dry_run = truthy(flags.flag("dry-run"));
    if dry_run && !fix {
        return Err("doctor --dry-run needs --fix: it lists the fixes that would run".to_owned());
    }
    Ok(DoctorRequest {
        root: root?,
        fix,
        dry_run,
        only,
        strict: matches!(flags.flag("strict"), Some(FlagValue::One(FlagScalar::Bool))),
        pretty: truthy(flags.flag("pretty")),
    })
}

/// The config door's answer to a project directory it cannot open (the rule of the door's own request check): the
/// rows that read the project's config say it as the row's failure. `None` when the directory resolves.
pub fn project_root_refusal(root: &Path) -> Option<&'static str> {
    std::fs::canonicalize(root)
        .is_err()
        .then_some("config-request-invalid (projectRoot)")
}

/// What one doctor call shares between the rows a group judges in process: the project, the state root and the
/// facts read once (a failure is remembered, not recomputed per row).
pub struct Run<'a> {
    pub root: &'a Path,
    pub state_root: PathBuf,
    pub(crate) git: git::Cache,
    pub(crate) event_store: OnceCell<Result<event_store::Context, String>>,
}

impl<'a> Run<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self::with_state_root(root, fgos_holder_lock::state_root().0)
    }

    pub fn with_state_root(root: &'a Path, state_root: PathBuf) -> Self {
        Self {
            root,
            state_root,
            git: OnceCell::new(),
            event_store: OnceCell::new(),
        }
    }
}

/// What the config door says of one refusal, as the Node door client worded it: the id, where (`file:line:column`
/// and the path), the keyword in parentheses. A row that fails because a config file is refused says exactly this.
pub(crate) fn config_refusal_text(refusal: &fgos_config::error::ConfigRefusal) -> String {
    refusal.door_text()
}

/// The refusals of a config snapshot as one sentence (`; ` between them), or the kind of its I/O failure.
pub(crate) fn config_snapshot_text(error: fgos_config::snapshot::SnapshotError) -> String {
    use fgos_config::snapshot::SnapshotError;
    match error {
        SnapshotError::Refused(list) => list
            .iter()
            .map(config_refusal_text)
            .collect::<Vec<_>>()
            .join("; "),
        SnapshotError::Io(io) => format!("config-io ({:?})", io.kind()),
    }
}

/// The refusals of a config read as one sentence (`; ` between them), or the text of any other failure.
pub(crate) fn config_read_text(error: fgos_config::event_store::ReadError) -> String {
    use fgos_config::event_store::ReadError;
    use fgos_config::snapshot::SnapshotError;
    match error {
        ReadError::Snapshot(refused @ SnapshotError::Refused(_)) => config_snapshot_text(refused),
        other => crate::wiring::events::config_message(other),
    }
}

/// A row the owner judged: whether it passed and its one-sentence message. The level and the fix come from the
/// engine.
pub(crate) fn judged(passed: bool, message: impl Into<String>) -> RowOutcome {
    RowOutcome::Judged(doctor::RowResult {
        elapsed_ms: None,
        passed,
        status: None,
        message: Some(message.into()),
        fix_command: None,
        detail: None,
    })
}

/// One component group's adapter: the ids of the rows it judges and the fixes it runs, and the two calls that
/// answer for them. A group's file calls its component crate's public functions and words the answer; it never
/// re-derives a fact.
pub struct Rows {
    pub rows: &'static [&'static str],
    pub fixes: &'static [&'static str],
    /// Judges the group's rows `ids` (registry order) against the project root, one outcome per id, in order.
    pub judge: fn(&Path, &[&str]) -> Vec<RowOutcome>,
    /// Runs the group's fixes `ids` (registry order) against the project root, one result per id, in order.
    pub fix: fn(&Path, &[&str]) -> Vec<FixResult>,
}

/// Every group the host judges in process. A phase that ports a group of rows adds its line here.
const GROUPS: &[&Rows] = &[
    &config::GROUP,
    &confinement::GROUP,
    &git::GROUP,
    &event_store::GROUP,
    &execution::GROUP,
    &holder_lock::GROUP,
    &identity::GROUP,
    &mailbox::GROUP,
    &observe::GROUP,
    &packaging::GROUP,
    &run_supervisor::GROUP,
    &semantic_search::GROUP,
    &session_host::GROUP,
    &supervision::GROUP,
    &terminal::GROUP,
    &workflow::GROUP,
];

/// The rows and fixes a Rust component judges in process, by id. The registry's `inRust` lists must equal
/// [`NativeOwner::row_ids`] and [`NativeOwner::fix_ids`]; a test pins it.
/// `node` is the bridge whose Node reports the version the row `node-version-and-git` judges; without one the row
/// judges Git alone.
pub struct NativeOwner<'a> {
    pub node: Option<&'a bridge::NodeBridge>,
    /// A dry run: each fix is listed as one that would run, with the files it would write, and none is run.
    pub dry_run: bool,
}

/// What a dry run says of one fix a Rust group owns: it would run, and which files it would write. The hook fixes
/// name their hook file and shell-pin file; any other fix decides its own writes when it runs.
fn would_run(root: &Path, id: &str) -> String {
    match packaging::cli_of_hook_row(id) {
        Some(cli) => {
            let files: Vec<String> =
                fgos_distribution::agent_hooks::install_write_targets(root, cli)
                    .iter()
                    .map(|file| file.display().to_string())
                    .collect();
            format!(
                "would run; would write, only where a change is needed (the old file is copied beside it first): {}",
                files.join(", ")
            )
        }
        None if id == "agent-hooks-not-duplicated" => {
            let files: Vec<String> = fgos_distribution::agent_hooks::duplicate_hook_files(root)
                .iter()
                .map(|file| file.display().to_string())
                .collect();
            format!(
                "would run; would write, only where an fgOS extra copy is found (the old file is copied beside it first): {}",
                files.join(", ")
            )
        }
        None => "would run; the files it writes are known only when it runs".to_owned(),
    }
}

impl NativeOwner<'_> {
    pub fn row_ids() -> Vec<&'static str> {
        GROUPS
            .iter()
            .flat_map(|group| group.rows)
            .copied()
            .collect()
    }

    pub fn fix_ids() -> Vec<&'static str> {
        GROUPS
            .iter()
            .flat_map(|group| group.fixes)
            .copied()
            .collect()
    }
}

/// The row whose Node half the report's owner judges, from the version the bridge's own Node reported: no process
/// is started to ask.
const NODE_AND_GIT: &str = "node-version-and-git";

/// The Git half of the row (`outcome`) with the Node half in front of it: a Node that is missing or older than the
/// release requires fails the row and names the Node to install; a passing row names both versions.
fn with_node(outcome: RowOutcome, node: bridge::NodeFact) -> RowOutcome {
    let Some(verdict) = node.verdict(&bridge::node_requirement()) else {
        return outcome;
    };
    match (verdict, outcome) {
        (Err(message), _) => judged(false, message),
        (Ok(version), RowOutcome::Judged(mut result)) if result.passed => {
            result.message = Some(format!(
                "node {version}, {}",
                result.message.unwrap_or_default()
            ));
            RowOutcome::Judged(result)
        }
        (Ok(_), outcome) => outcome,
    }
}

fn no_answer(id: &str, what: &str) -> String {
    format!("no {what} {id} is judged in process")
}

impl RowOwner for NativeOwner<'_> {
    /// One fix at a time, in the order asked: a fix may rely on one before it, whichever group owns each.
    fn run_fixes(&self, root: &Path, ids: &[&str]) -> Vec<FixResult> {
        ids.iter()
            .map(|id| {
                match GROUPS.iter().find(|group| group.fixes.contains(id)) {
                    Some(_) if self.dry_run => {
                        Some(FixResult::done(id, false, would_run(root, id)))
                    }
                    Some(group) => (group.fix)(root, &[id]).into_iter().next(),
                    None => None,
                }
                .unwrap_or_else(|| {
                    FixResult::done(id, false, format!("no fix {id} is run in process"))
                })
            })
            .collect()
    }

    /// A group judges all of its rows in one call, so what its rows share is read once; the answers go back in
    /// the order asked.
    fn judge_rows(&self, root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
        let mut answers: Vec<Option<RowOutcome>> = ids.iter().map(|_| None).collect();
        for group in GROUPS {
            let at: Vec<usize> = (0..ids.len())
                .filter(|&i| group.rows.contains(&ids[i]))
                .collect();
            if at.is_empty() {
                continue;
            }
            let asked: Vec<&str> = at.iter().map(|&i| ids[i]).collect();
            for (&i, outcome) in at.iter().zip((group.judge)(root, &asked)) {
                answers[i] = Some(outcome);
            }
        }
        ids.iter()
            .zip(answers)
            .map(|(id, answer)| {
                let outcome = answer.unwrap_or_else(|| RowOutcome::Unavailable {
                    message: no_answer(id, "row"),
                    next: "run fgos doctor again".to_owned(),
                });
                match (self.node, *id) {
                    (Some(bridge), NODE_AND_GIT) => with_node(outcome, bridge.node_fact()),
                    _ => outcome,
                }
            })
            .collect()
    }
}

/// One run against `owners`: the report as JSON, the exit status `--strict` asks for, and the `--pretty` text
/// when asked.
pub fn answer(request: &DoctorRequest, registry: &Registry, owners: &Owners) -> VerbAnswer {
    let report = doctor::run(
        registry,
        owners,
        &request.root,
        Options {
            fix: request.fix,
            only: request.only.clone(),
        },
    );
    // An interrupted run prints nothing and ends as a signalled process does (128 + signal) once the host has
    // written its invocation record.
    if let Some(signal) = report.interrupted {
        return VerbAnswer {
            data: serde_json::Value::Null,
            exit: 128 + signal,
            text: Some(String::new()),
        };
    }
    VerbAnswer {
        exit: report.exit_code(request.strict),
        text: request
            .pretty
            .then(|| doctor::render_pretty(&report, Palette::for_stdout())),
        data: serde_json::to_value(&report).expect("a report is plain data"),
    }
}

/// The provider of `doctor.run`.
pub struct DoctorProvider {
    descriptor: ProviderDescriptor,
}

impl DoctorProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for DoctorProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for DoctorProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<DoctorRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not DoctorRequest".into())
                })?
                .clone();
            let registry = registry().map_err(ProviderError::ProviderFailed)?;
            Options {
                fix: request.fix,
                only: request.only.clone(),
            }
            .check(&registry)
            .map_err(ProviderError::SemanticValidation)?;
            // Rows run Rust and Node code that blocks (spawns, waits): never on the async worker.
            let answered = tokio::task::spawn_blocking(move || {
                let bridge = bridge::NodeBridge::new().dry_run(request.dry_run);
                answer(
                    &request,
                    &registry,
                    &Owners {
                        native: &NativeOwner {
                            node: Some(&bridge),
                            dry_run: request.dry_run,
                        },
                        bridge: &bridge,
                    },
                )
            })
            .await
            .map_err(|error| ProviderError::ProviderFailed(error.to_string()))?;
            Ok(ProviderOutcome::completed(
                DESCRIPTOR.outcome_contract.clone(),
                Box::new(answered),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_distribution::doctor::OwnerKind;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    fn request(args: &[&str]) -> DoctorRequest {
        project_doctor_request(&os(args), Ok(PathBuf::from("/p"))).unwrap()
    }

    fn git_passes() -> RowOutcome {
        judged(true, "git available")
    }

    fn text(outcome: RowOutcome) -> (bool, String) {
        match outcome {
            RowOutcome::Judged(result) => (result.passed, result.message.unwrap_or_default()),
            RowOutcome::Unavailable { message, .. } => (false, message),
        }
    }

    #[test]
    fn the_node_row_names_the_version_the_bridge_reported_and_fails_where_node_is_old_or_missing() {
        use bridge::NodeFact;
        let ok = with_node(git_passes(), NodeFact::Version("v22.4.1".into()));
        assert_eq!(text(ok), (true, "node v22.4.1, git available".to_owned()));
        let old = with_node(git_passes(), NodeFact::Version("v16.20.2".into()));
        assert_eq!(
            text(old),
            (false, "node v16.20.2 \u{2014} need >=18".to_owned())
        );
        let (passed, missing) = text(with_node(
            git_passes(),
            NodeFact::Missing("No such file or directory (os error 2)".into()),
        ));
        assert!(!passed);
        assert!(missing.starts_with("node is not available"), "{missing}");
        assert!(missing.ends_with("install Node 18 or newer"), "{missing}");
        // A Node that started and never ended its call (it could not load the payload, exited non-zero or timed out)
        // reported no version: the row fails and names the Node to install.
        let (passed, failed) = text(with_node(
            git_passes(),
            NodeFact::Failed("it stopped before it finished (exit status: 3)".into()),
        ));
        assert!(!passed);
        assert!(
            failed.starts_with("node did not report its version (it stopped before it finished")
                && failed.ends_with("install Node 18 or newer"),
            "{failed}"
        );
        // Nothing reported yet: the row judges Git alone, and a failing Git row stays as it was.
        assert_eq!(
            text(with_node(git_passes(), NodeFact::Unknown)),
            (true, "git available".to_owned())
        );
        let git_fails = with_node(
            judged(false, "git not available: x"),
            NodeFact::Version("v22.0.0".into()),
        );
        assert_eq!(text(git_fails), (false, "git not available: x".to_owned()));
    }

    #[test]
    fn the_flags_read_as_the_node_cli_read_them() {
        let plain = request(&["doctor"]);
        assert!(!plain.fix && !plain.strict && !plain.pretty);
        let all = request(&["doctor", "--fix", "--strict", "--pretty"]);
        assert!(all.fix && all.strict && all.pretty);
        // A value turns --strict into a string, which was never `=== true`; --fix and --pretty stay truthy.
        let valued = request(&["doctor", "--strict", "yes", "--fix", "yes", "--pretty", "x"]);
        assert!(!valued.strict && valued.fix && valued.pretty);
        let empty = request(&["doctor", "--fix", "", "--pretty", ""]);
        assert!(!empty.fix && !empty.pretty);
        // --dry-run only makes sense with --fix.
        assert!(request(&["doctor", "--fix", "--dry-run"]).dry_run);
        assert!(!all.dry_run);
        assert_eq!(
            project_doctor_request(&os(&["doctor", "--dry-run"]), Ok(PathBuf::from("/p"))),
            Err("doctor --dry-run needs --fix: it lists the fixes that would run".to_owned())
        );
        // --only collects every use, in order; absent it is empty; given bare it is refused.
        assert!(plain.only.is_empty());
        let named = request(&[
            "doctor",
            "--fix",
            "--only",
            "codex-hook-wired",
            "--only",
            "pi-hook-wired",
        ]);
        assert_eq!(named.only, ["codex-hook-wired", "pi-hook-wired"]);
        assert_eq!(
            project_doctor_request(&os(&["doctor", "--fix", "--only"]), Ok(PathBuf::from("/p"))),
            Err("doctor --only needs a fix id".to_owned())
        );
    }

    #[test]
    fn a_row_or_fix_belongs_to_exactly_one_group() {
        let mut rows = std::collections::HashSet::new();
        let mut fixes = std::collections::HashSet::new();
        for group in GROUPS {
            assert!(
                group.rows.iter().all(|id| rows.insert(*id)),
                "a row is in two groups"
            );
            assert!(
                group.fixes.iter().all(|id| fixes.insert(*id)),
                "a fix is in two groups"
            );
        }
    }

    /// A project directory holding a hand-written Claude settings file, and a snapshot of every file under it.
    fn hook_project(tag: &str, settings: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("fgos-doctor-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(root.join(".claude").join("settings.json"), settings).unwrap();
        root
    }

    fn snapshot(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut files = std::collections::BTreeMap::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in std::fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let bytes = std::fs::read(&path).unwrap();
                    files.insert(path, bytes);
                }
            }
        }
        files
    }

    #[test]
    fn a_dry_run_lists_one_would_run_entry_per_fix_and_leaves_every_file_as_it_was() {
        let root = hook_project("dry-run", "{\"mine\": 1}");
        let before = snapshot(&root);
        let owner = NativeOwner {
            node: None,
            dry_run: true,
        };
        let ids = NativeOwner::fix_ids();
        let results = owner.run_fixes(&root, &ids);
        assert_eq!(results.len(), ids.len());
        for (result, id) in results.iter().zip(&ids) {
            assert_eq!(result.id, *id);
            assert_eq!(result.changed, Some(false), "{id}");
            let message = result.message.as_deref().unwrap_or_default();
            assert!(message.starts_with("would run"), "{id}: {message}");
        }
        assert_eq!(snapshot(&root), before, "a dry run wrote a file");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_real_fix_that_rewrites_a_hook_file_names_the_copy_it_kept_beside_it() {
        let root = hook_project("backup", "{\"mine\": 1}");
        let owner = NativeOwner {
            node: None,
            dry_run: false,
        };
        let results = owner.run_fixes(&root, &["dispatch-decide-hook-wired"]);
        let message = results[0].message.clone().unwrap_or_default();
        assert_eq!(results[0].changed, Some(true), "{message}");
        let copies: Vec<PathBuf> = std::fs::read_dir(root.join(".claude"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("settings.json.fgos-backup-")
            })
            .collect();
        assert_eq!(copies.len(), 1, "{message}");
        assert_eq!(
            std::fs::read_to_string(&copies[0]).unwrap(),
            "{\"mine\": 1}"
        );
        assert!(
            message.contains(&copies[0].file_name().unwrap().to_string_lossy().to_string()),
            "{message}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_malformed_hook_file_is_reported_with_its_file_line_and_column() {
        let root = hook_project("malformed", "{\n  \"a\": 1,\n  oops\n}");
        let owner = NativeOwner {
            node: None,
            dry_run: false,
        };
        let outcome = owner
            .judge_rows(&root, &["dispatch-decide-hook-wired"])
            .remove(0);
        let RowOutcome::Judged(row) = outcome else {
            panic!("the hook row was not judged");
        };
        let message = row.message.unwrap_or_default();
        assert!(!row.passed, "{message}");
        assert!(message.contains("settings.json:3:3"), "{message}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_call_with_no_project_is_the_projection_error() {
        assert_eq!(
            project_doctor_request(&os(&["doctor"]), Err("no project".into())),
            Err("no project".into())
        );
    }

    #[test]
    fn the_registry_the_host_embeds_parses_and_lists_exactly_the_adapters_the_host_has() {
        let registry = registry().unwrap();
        assert!(!registry.rows.is_empty() && !registry.fixes.is_empty());
        let sorted = |mut ids: Vec<&str>| {
            ids.sort_unstable();
            ids.into_iter().map(str::to_owned).collect::<Vec<_>>()
        };
        let listed = |ids: &[String]| sorted(ids.iter().map(String::as_str).collect());
        assert_eq!(
            listed(&registry.in_rust_rows),
            sorted(NativeOwner::row_ids())
        );
        assert_eq!(
            listed(&registry.in_rust_fixes),
            sorted(NativeOwner::fix_ids())
        );
    }

    #[test]
    fn a_hook_fix_that_also_repairs_the_shell_pin_still_repairs_its_own_hook_row() {
        let registry = registry().unwrap();
        for id in ["dispatch-decide-hook-wired", "pi-hook-wired"] {
            let fix = registry.fixes.iter().find(|f| f.id == id).unwrap();
            assert!(fix.repairs.iter().any(|r| r == id), "{id} lost its own row");
            assert!(fix.repairs.iter().any(|r| r == "agent-shell-pinned"));
        }
    }

    #[test]
    fn the_registry_splits_the_rows_and_fixes_between_rust_and_the_bridge_as_measured() {
        let registry = registry().unwrap();
        let count = |step: &str| {
            registry
                .rows
                .iter()
                .filter(|row| row.owner.kind == OwnerKind::Bridge && row.owner.label == step)
                .count()
        };
        assert_eq!(registry.rows.len(), 122);
        assert_eq!(
            (count("S5"), count("S6a"), count("S6b"), count("S7")),
            (0, 0, 0, 3)
        );
        assert_eq!(registry.row_ids(OwnerKind::Native).len(), 119);
        assert_eq!(registry.fixes.len(), 33);
        assert_eq!(registry.fix_ids(OwnerKind::Bridge).len(), 0);
    }

    #[test]
    fn every_bridged_entry_names_the_step_that_removes_it() {
        let registry = registry().unwrap();
        let steps = ["S6a", "S6b", "S7"];
        for owner in registry
            .rows
            .iter()
            .map(|row| &row.owner)
            .chain(registry.fixes.iter().map(|fix| &fix.owner))
            .filter(|owner| owner.kind == OwnerKind::Bridge)
        {
            assert!(steps.contains(&owner.label.as_str()), "{}", owner.label);
        }
    }

    #[test]
    fn the_answer_carries_the_strict_exit_the_report_and_the_pretty_text_only_when_asked() {
        struct Failing;
        impl RowOwner for Failing {
            fn run_fixes(&self, _: &Path, ids: &[&str]) -> Vec<FixResult> {
                ids.iter()
                    .map(|id| FixResult::done(id, false, ""))
                    .collect()
            }
            fn judge_rows(&self, _: &Path, ids: &[&str]) -> Vec<RowOutcome> {
                ids.iter()
                    .map(|_| RowOutcome::Unavailable {
                        message: "down".into(),
                        next: "retry".into(),
                    })
                    .collect()
            }
        }
        let registry = registry().unwrap();
        let owners = Owners {
            native: &Failing,
            bridge: &Failing,
        };
        let lax = answer(&request(&["doctor"]), &registry, &owners);
        assert_eq!(lax.exit, 0);
        assert!(lax.text.is_none());
        assert_eq!(lax.data["ok"], false);
        assert_eq!(lax.data["next"], serde_json::json!(["retry"]));
        let strict = answer(
            &request(&["doctor", "--strict", "--pretty"]),
            &registry,
            &owners,
        );
        assert_eq!(strict.exit, 1);
        assert!(strict.text.unwrap().starts_with("fgos doctor\n"));
    }
}

/// Real repositories for the row adapters' tests: a repository with its own machine id, a private state root, the
/// controller's activation fence and the Event Store's locks directory, the way a project `fgctl init` prepared it.
#[cfg(test)]
pub(crate) mod testkit {
    use super::Run;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    pub struct Fixture {
        pub temp: PathBuf,
        pub repo: PathBuf,
        pub state: PathBuf,
    }

    fn private(path: &Path) {
        std::fs::create_dir_all(path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    pub fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    impl Fixture {
        pub fn new(name: &str) -> Self {
            let temp = std::env::temp_dir().join(format!(
                "fgos-doctor-{name}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let repo = temp.join("repo");
            std::fs::create_dir_all(&repo).unwrap();
            git(&repo, &["init", "-q", "-b", "main"]);
            git(&repo, &["config", "user.name", "Fixture"]);
            git(&repo, &["config", "user.email", "fixture@example.test"]);
            git(&repo, &["config", "fgos.machineId", "fixture-machine"]);
            let state = temp.join("state");
            private(&state);
            private(&repo.join(".git/fgos"));
            private(&repo.join(".git/fgos/events"));
            private(&repo.join(".git/fgos/events/locks"));
            let fence = repo.join(".fgos/locks/activation.lock");
            std::fs::create_dir_all(&fence).unwrap();
            std::fs::write(
                fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            Self { temp, repo, state }
        }

        /// A directory that is no repository.
        pub fn plain(name: &str) -> Self {
            let mut fixture = Self::new(name);
            let plain = fixture.temp.join("plain");
            private(&plain);
            fixture.repo = plain;
            fixture
        }

        pub fn git(&self, args: &[&str]) -> String {
            git(&self.repo, args)
        }

        #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
        pub fn with_remote(&self) -> PathBuf {
            let remote = self.temp.join("remote");
            git(
                &self.temp,
                &["init", "--bare", "-q", remote.to_str().unwrap()],
            );
            self.git(&["remote", "add", "origin", remote.to_str().unwrap()]);
            remote
        }

        /// A fresh run: each judgment of a test starts from what is on disk now.
        pub fn run(&self) -> Run<'_> {
            Run::with_state_root(&self.repo, self.state.clone())
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.temp);
        }
    }
}
