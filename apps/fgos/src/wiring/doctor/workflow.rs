//! The Workflow doctor rows: what the Workflow definitions a project would run ask of its runner config. Each row
//! reads the one catalog `fgos workflow start` runs from (`fgos_workflow::definition::workflow_catalog`: the
//! project's definitions first, then the running payload's) and binds through the Seat Binding route's own code
//! in process, so a row gives the answer a run would.
//!
//! - `workflow-capabilities-configured`: no unit names a tool ability whose tool is not present.
//! - `seat-binding-dry-bind`: every seat of every unit binds under the committed config, in a fixed headless
//!   session, with no lease and nothing started; the core capabilities bind a writing producer.
//! - `blind-steps-use-proven-pools`: a blind unit can only bind a provider family and transport a live canary
//!   proved blind.
//!
//! - `workflow-case-binding-sentinel`: the worktree bindings directory carries the sentinel that tells a reader it is
//!   the real one, not a masked view; its fix writes the sentinel.
//! - `workflow-case-bindings`: a read-only pointer to where the binding records and the case ledgers disagree
//!   (`fgos_workflow::bindings::inspect_case_bindings`); it warns and names `fgos workflow status <case>`, never fails
//!   and never repairs: the owning case's `advance` hold settles a record on the Workflow's own path.
//!
//! - `workflow-compiled`: every unit with workflow sources has its compiled file (the one the engine reads); its fix
//!   compiles the missing ones. A file behind its source is a warning naming `fgos workflow compile`, never
//!   repaired: putting an edit in force is a choice.
//!
//! A definition that cannot be read, parsed or validated is named by the row that reads the catalog and fails it;
//! the rest are still judged.

use super::{judged, Rows};
use crate::wiring::seat_binding::{serve_on, HostMachine, HostProbe};
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use fgos_execution::hosts::{CrateSeating, CrateTables};
use fgos_execution::patterns::{
    loop_of, resolve_collaboration, CollaborationFailure, ResolveOptions,
};
use fgos_execution::tools::unserved_tool_ability;
use fgos_workflow::bindings::{bindings_dir, inspect_case_bindings, SENTINEL_NAME};
use fgos_workflow::definition::compile::{
    compile, read_compiled, source_units, Compile, Compiled, CompiledFile, COMPILE_COMMAND,
};
use fgos_workflow::definition::steps::unit_fields_of_template;
use fgos_workflow::definition::{workflow_catalog, CatalogEntry};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const ROWS: &[&str] = &[
    "workflow-capabilities-configured",
    "seat-binding-dry-bind",
    "blind-steps-use-proven-pools",
    SENTINEL_ROW,
    BINDINGS_ROW,
    COMPILED_ROW,
];

const SENTINEL_ROW: &str = "workflow-case-binding-sentinel";
const BINDINGS_ROW: &str = "workflow-case-bindings";
const COMPILED_ROW: &str = "workflow-compiled";

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: &[SENTINEL_ROW, COMPILED_ROW],
    judge,
    fix,
};

fn fix(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    ids.iter()
        .map(|id| match *id {
            SENTINEL_ROW => {
                let (changed, message) = write_sentinel(&main_checkout(root));
                FixResult::done(id, changed, message)
            }
            COMPILED_ROW => {
                let (changed, message) =
                    compile_missing(root, crate::active_payload_root().ok().as_deref());
                FixResult::done(id, changed, message)
            }
            other => unreachable!("workflow group asked for fix {other}"),
        })
        .collect()
}

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let payload = crate::active_payload_root();
    let config = super::execution::Config::new(root);
    ids.iter()
        .map(|id| {
            timed(|| {
                match *id {
                    SENTINEL_ROW => return sentinel_row(&main_checkout(root)),
                    BINDINGS_ROW => return bindings_pointer(&main_checkout(root)),
                    COMPILED_ROW => return compiled_row(root, payload.as_deref().ok()),
                    _ => {}
                }
                let payload = match &payload {
                    Ok(payload) => payload.clone(),
                    Err(cause) => {
                        return judged(
                            false,
                            format!("the running payload cannot be resolved, so its Workflow definitions are unknown: {cause}"),
                        )
                    }
                };
                let rows = Inputs {
                    root,
                    payload_root: payload,
                    path_env: None,
                    registry: None,
                };
                let (passed, message) = match *id {
                    "workflow-capabilities-configured" => match config.raw() {
                        Ok(runner) => rows.capabilities_configured(runner),
                        Err(message) => (false, message.clone()),
                    },
                    "seat-binding-dry-bind" => rows.seat_binding_dry_bind(config.loaded()),
                    "blind-steps-use-proven-pools" => rows.blind_steps(config.loaded()),
                    other => unreachable!("workflow group asked for row {other}"),
                };
                judged(passed, message)
            })
        })
        .collect()
}

/// What the rows read besides the runner config: the project, the payload whose definitions ship, and the machine
/// a seat binds on (its PATH and confinement backend registry; the process's when not named).
pub(crate) struct Inputs<'a> {
    pub root: &'a Path,
    pub payload_root: PathBuf,
    pub path_env: Option<String>,
    /// A confinement backend registry given instead of the machine's (a test names its own).
    pub registry: Option<Option<Value>>,
}

// ---- the bindings rows -----------------------------------------------------------------------------------------

/// The main checkout the case ledgers and binding records live under: `root`'s own when it is a linked worktree,
/// `root` itself outside a repository.
fn main_checkout(root: &Path) -> PathBuf {
    fgos_git::GitDriver::topology_at(root)
        .ok()
        .flatten()
        .map(|repo| repo.trusted_main_root().to_path_buf())
        .unwrap_or_else(|| root.to_path_buf())
}

fn sentinel_row(main_root: &Path) -> RowOutcome {
    let dir = bindings_dir(main_root);
    if !dir.exists() {
        return judged(
            true,
            "info: no worktree has been bound by a Workflow case here",
        );
    }
    if !dir.join(SENTINEL_NAME).exists() {
        return judged(
            false,
            format!(
                "{} has no {SENTINEL_NAME} sentinel, so a reader cannot tell it from a masked view; run fgos doctor --fix",
                dir.display()
            ),
        );
    }
    judged(true, "bindings directory is marked as the real one")
}

/// Writes the sentinel into an existing bindings directory that lacks it; a nested dispatch writes nothing.
fn write_sentinel(main_root: &Path) -> (bool, String) {
    let dir = bindings_dir(main_root);
    if !dir.is_dir() || dir.join(SENTINEL_NAME).exists() {
        return (false, "the sentinel is in place".to_owned());
    }
    if fgos_execution::dispatch_env::current_dispatch_depth() != 0.0 {
        return (
            false,
            "a nested dispatch does not write the sentinel; run fgos doctor --fix outside it"
                .to_owned(),
        );
    }
    match fgos_durable_file::install_once_with_mode(
        &dir,
        SENTINEL_NAME,
        b"fgos workflow case bindings\n",
        0o644,
    ) {
        Ok(_) => (true, "wrote the sentinel".to_owned()),
        Err(e) => (false, format!("the sentinel cannot be written: {e}")),
    }
}

/// The read-only pointer: how many places the binding records and the ledgers disagree, named, and the verb that
/// shows them per case. It passes with a warning, writes nothing and has no fix.
fn bindings_pointer(main_root: &Path) -> RowOutcome {
    let found = inspect_case_bindings(main_root);
    if found.problems.is_empty() {
        return judged(
            true,
            format!("{} binding record(s) match their ledgers", found.records),
        );
    }
    judged(
        true,
        format!(
            "warning: {} binding record(s) disagree with their case ledgers: {}; run `fgos workflow status <case>`",
            found.problems.len(),
            listed(&found.problems)
        ),
    )
}

// ---- the compiled form -------------------------------------------------------------------------------------------

/// The units of `root` that have workflow sources and no compiled file the engine reads, by directory.
fn uncompiled(root: &Path) -> BTreeSet<String> {
    source_units(root)
        .iter()
        .filter(|u| u.has_sources())
        .filter(|u| !matches!(read_compiled(&u.dir), CompiledFile::Compiled(_)))
        .map(|u| u.rel())
        .collect()
}

/// A compile of `root` as its own form in force; a doctor never approves a loosening.
fn compile_of<'a>(
    root: &'a Path,
    payload: Option<&'a Path>,
    check: bool,
    only: Option<&'a BTreeSet<String>>,
) -> Result<Compiled, Vec<String>> {
    compile(&Compile {
        root,
        main_root: root,
        payload,
        source_checkout: fgos_distribution::launcher::source_checkout(root),
        check,
        loosened_by: None,
        approve: &|_, _| Err("the doctor approves nothing".to_string()),
        resolves: &|named| crate::wiring::instructions::name_resolves(named, root, payload),
        only,
    })
}

fn compiled_row(root: &Path, payload: Option<&Path>) -> RowOutcome {
    let missing = uncompiled(root);
    if !missing.is_empty() {
        return judged(
            false,
            format!(
                "no compiled form for {}, so their workflows are refused by name; run fgos doctor --fix or `{COMPILE_COMMAND}`",
                missing.into_iter().collect::<Vec<_>>().join(", ")
            ),
        );
    }
    match compile_of(root, payload, true, None) {
        Ok(done) if done.stale.is_empty() => judged(true, "the compiled form is in step"),
        Ok(done) => judged(
            true,
            format!(
                "warning: {}; an edit is in force once `{COMPILE_COMMAND}` passes",
                listed(&done.stale)
            ),
        ),
        Err(problems) => judged(
            true,
            format!(
                "warning: the sources do not compile, so the form in force stays: {}; see `{COMPILE_COMMAND} --check`",
                listed(&problems)
            ),
        ),
    }
}

fn compile_missing(root: &Path, payload: Option<&Path>) -> (bool, String) {
    let missing = uncompiled(root);
    if missing.is_empty() {
        return (false, "every unit has its compiled form".to_owned());
    }
    match compile_of(root, payload, false, Some(&missing)) {
        Ok(done) => (
            !done.written.is_empty(),
            format!("wrote {}", done.written.join(", ")),
        ),
        Err(problems) => (false, format!("cannot compile: {}", listed(&problems))),
    }
}

// ---- the catalog -----------------------------------------------------------------------------------------------

/// The catalog a row evaluates and the files it could not evaluate.
pub(crate) struct Catalog {
    pub entries: Vec<CatalogEntry>,
    pub unreadable: Vec<String>,
}

/// The catalog of `project_root` over `payload_root`, each file that cannot be read, parsed or validated named
/// instead of stopping the walk.
pub(crate) fn read_catalog(project_root: &Path, payload_root: &Path) -> Result<Catalog, String> {
    let mut unreadable = Vec::new();
    let entries = workflow_catalog(Some(project_root), payload_root, Some(&mut unreadable))
        .map_err(|error| error.to_string())?;
    Ok(Catalog {
        entries,
        unreadable,
    })
}

/// Where a catalog entry's definition came from, for a message that names it: `project definition <file>`.
fn source_of(entry: &CatalogEntry) -> String {
    format!(
        "{} definition {}",
        entry.source.root.name(),
        entry.source.source_path.display()
    )
}

/// The activities a definition declares itself (top level or under `guide`), not the ones the guide derives from
/// its steps.
pub(crate) fn declared_activities(raw: &Value) -> &[Value] {
    raw.get("activities")
        .and_then(Value::as_array)
        .or_else(|| raw.pointer("/guide/activities").and_then(Value::as_array))
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// A row's verdict with the Workflow files it could not evaluate added: any unreadable file fails the row.
fn with_unreadable((passed, message): (bool, String), unreadable: &[String]) -> (bool, String) {
    if unreadable.is_empty() {
        return (passed, message);
    }
    (
        false,
        format!(
            "{message}; Workflow definitions that cannot be read or parsed, so they are not evaluated: {}",
            unreadable.join("; ")
        ),
    )
}

/// The unit a definition's unit stands for, as the runner starts it: the one projection of its template.
fn unit_contract(unit: &Value) -> Map<String, Value> {
    let empty = json!({});
    let template = unit.get("template").unwrap_or(&empty);
    let mut out = Map::new();
    out.insert("id".into(), unit.get("id").cloned().unwrap_or(Value::Null));
    out.insert(
        "objective".into(),
        template
            .get("objective")
            .cloned()
            .unwrap_or_else(|| json!("")),
    );
    out.extend(unit_fields_of_template(template));
    out
}

fn text<'v>(value: &'v Value, key: &str) -> &'v str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// A value as a JavaScript template literal shows it (`undefined` when absent), for the messages Node wrote.
fn shown(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) => "null".to_owned(),
        Some(other) => other.to_string(),
    }
}

/// The steps of a validated definition with their units.
fn units_of(workflow: &Value) -> impl Iterator<Item = (&Value, &Value)> {
    workflow
        .get("steps")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|step| {
            step.get("units")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(move |unit| (step, unit))
        })
}

// ---- the seat binding, in process --------------------------------------------------------------------------------

/// A failure the route answered for a request, as its message.
struct RouteFailure(String);

impl Inputs<'_> {
    fn machine(&self, herdr_present: bool) -> HostMachine {
        let machine = HostMachine::new(self.path_env.as_deref(), Some(herdr_present));
        match &self.registry {
            Some(registry) => machine.with_registry(registry.clone()),
            None => machine,
        }
    }

    /// One seat-binding op answered in process: the answer's `key` section, or the route's failure.
    fn route(
        &self,
        op: &str,
        request: Value,
        herdr_present: bool,
        key: &str,
    ) -> Result<Value, RouteFailure> {
        let line = serve_on(op, &request, &self.machine(herdr_present));
        match line.get("result").and_then(Value::as_str) {
            Some("failed") => Err(RouteFailure(
                line.pointer("/failure/message")
                    .and_then(Value::as_str)
                    .unwrap_or("the derivation refused the request")
                    .to_owned(),
            )),
            Some("error") => Err(RouteFailure(format!(
                "seat-binding {op}: {}: {}",
                text(&line, "code"),
                text(&line, "message")
            ))),
            _ => Ok(line.get(key).cloned().unwrap_or(Value::Null)),
        }
    }

    /// The session every seat of the dry bind is bound against: headless. What a person's own session would add
    /// is not the config's business, and a doctor row gives the same answer wherever it runs; whether herdr is
    /// present is the machine's answer, not the session's.
    fn session() -> Value {
        json!({ "headless": true, "hasNativeAgent": false, "postureAtLaunch": false })
    }

    /// Every seat a unit's pattern dispatches, bound in its order without running any of them: `{ outcome, seats }`.
    fn dry_bind(
        &self,
        unit: &Map<String, Value>,
        runner: &Value,
        herdr_present: bool,
        workflow_id: Option<&str>,
    ) -> Result<Value, RouteFailure> {
        let mut request = json!({
            "unit": unit,
            "runner": runner,
            "session": Self::session(),
            "overrides": [],
            "raiseAuthorized": false,
        });
        if let Some(id) = workflow_id {
            request["workflowId"] = json!(id);
        }
        self.route("dry-bind", request, herdr_present, "dryBind")
            .map_err(|RouteFailure(message)| {
                RouteFailure(format!("seat-binding dry-bind: {message}"))
            })
    }
}

// ---- workflow-capabilities-configured ---------------------------------------------------------------------------

/// Every string stored under a key named `capability`, at any depth, breadth first.
fn capability_values(root: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let mut queue = vec![root];
    let mut next = 0;
    while next < queue.len() {
        let node = queue[next];
        next += 1;
        match node {
            Value::Object(map) => {
                for (key, value) in map {
                    match value {
                        Value::String(text) if key == "capability" && !text.trim().is_empty() => {
                            found.push(text.trim().to_owned())
                        }
                        other => queue.push(other),
                    }
                }
            }
            Value::Array(items) => queue.extend(items),
            _ => {}
        }
    }
    found
}

impl Inputs<'_> {
    /// No Workflow unit names a tool ability (a capability a `kind: tool` executor lists in `for`) whose tool is
    /// not present; any other capability is a label and passes. `runner` is the effective section.
    pub(crate) fn capabilities_configured(&self, runner: &Value) -> (bool, String) {
        let catalog = match read_catalog(self.root, &self.payload_root) {
            Ok(catalog) => catalog,
            Err(message) => return (false, message),
        };
        let mut uses: Vec<(String, Vec<String>)> = Vec::new();
        for entry in &catalog.entries {
            let user = format!("{} from {}", entry.id, entry.source.root.name());
            for capability in capability_values(&entry.raw) {
                match uses.iter_mut().find(|(known, _)| *known == capability) {
                    Some((_, users)) if users.contains(&user) => {}
                    Some((_, users)) => users.push(user.clone()),
                    None => uses.push((capability, vec![user.clone()])),
                }
            }
        }
        let machine = self.machine(false);
        let probe = HostProbe::new(&machine, Some(self.root.to_path_buf()));
        let unserved: Vec<String> = uses
            .iter()
            .filter(|(capability, _)| unserved_tool_ability(runner, capability, &probe).is_some())
            .map(|(capability, users)| format!("{capability} ({})", users.join(", ")))
            .collect();
        let verdict = if unserved.is_empty() {
            (
                true,
                format!(
                    "every capability a Workflow unit names ({}) is a label or a tool ability whose tool is present",
                    uses.len()
                ),
            )
        } else {
            (
                false,
                format!(
                    "Workflow units name tool abilities whose tool is not present: {} -- install the tool its kind: tool executor names, or fix that executor's invocation",
                    unserved.join("; ")
                ),
            )
        };
        with_unreadable(verdict, &catalog.unreadable)
    }
}

// ---- seat-binding-dry-bind ---------------------------------------------------------------------------------------

/// The most entries a list in the message names before it says how many more there are.
const MAX_LISTED: usize = 8;

fn listed(items: &[String]) -> String {
    if items.len() > MAX_LISTED {
        format!(
            "{}; and {} more",
            items[..MAX_LISTED].join("; "),
            items.len() - MAX_LISTED
        )
    } else {
        items.join("; ")
    }
}

/// A refusal that says the config has no answer for the seat is information, not a failure: no pool is configured
/// for the capability, a pool has no usable account in the config view, the capability is served by a tool
/// executor, or no agent CLI is installed. Every other refusal is a policy refusal and fails.
fn info_refusal(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "no-candidate" | "headless-no-executor" => "no pool configured",
        "pool-unusable" | "pool-excluded" => "account state",
        "not-an-agent-seat" => "tool executor",
        "agent-cli-missing" => "no agent CLI installed",
        _ => return None,
    })
}

const CORE_CAPABILITIES: [&str; 2] = ["execute", "code:implement"];

/// The executors of a runner section (`executors`, else `runner.executors`).
fn executors_of(runner: &Value) -> &Value {
    runner
        .get("executors")
        .or_else(|| runner.pointer("/runner/executors"))
        .unwrap_or(&Value::Null)
}

/// What the posture section of the row found: failures, information lines and `capability -> executor` coverage.
struct Posture {
    problems: Vec<String>,
    info: Vec<String>,
    coverage: Vec<String>,
}

impl Inputs<'_> {
    /// The core capabilities (and every capability whose own pool holds an agent executor) must bind a writing
    /// producer, so a config whose executors cannot carry the confinement posture is named before a run refuses it.
    fn capability_postures(&self, runner: &Value) -> Result<Posture, String> {
        let executors = executors_of(runner);
        let mut caps: Vec<String> = CORE_CAPABILITIES.iter().map(|c| c.to_string()).collect();
        let section = runner.get("capabilities").and_then(Value::as_object);
        for (name, entry) in section.into_iter().flatten() {
            if !fgos_execution::executor_model::has_own_prefer_pool(runner, name) {
                continue;
            }
            let prefer = entry.get("prefer").unwrap_or(&Value::Null);
            let candidates: Vec<&Value> = match prefer {
                Value::Array(list) => list
                    .iter()
                    .flat_map(|item| match item {
                        Value::Array(inner) => inner.iter().collect::<Vec<_>>(),
                        other => vec![other],
                    })
                    .collect(),
                other => vec![other],
            };
            let agent = candidates.iter().any(|candidate| {
                let id = match candidate {
                    Value::String(id) => Some(id.as_str()),
                    other => other.get("executor").and_then(Value::as_str),
                };
                match id.and_then(|id| executors.get(id)) {
                    None => true,
                    Some(executor) => executor.get("kind").and_then(Value::as_str) != Some("tool"),
                }
            });
            if agent && !caps.contains(name) {
                caps.push(name.clone());
            }
        }
        let (mut posture_failures, mut no_pool, mut no_cli, mut other_failures, mut coverage) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut cli_fix = String::new();
        for cap in &caps {
            let id: String = cap
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                        c
                    } else {
                        '-'
                    }
                })
                .collect();
            let unit = json!({
                "id": format!("posture-check-{id}"),
                "capability": cap,
                "objective": format!("Check posture for {cap}"),
                "writes": ["scratch/placeholder"],
            });
            let request = json!({
                "ask": { "unit": unit, "role": "producer" },
                "walk": {},
                "runner": runner,
                "session": Self::session(),
            });
            let mut binding = self
                .route("bind", request, false, "binding")
                .map_err(|RouteFailure(message)| message)?;
            if let Some(refusal) =
                fgos_execution::bind::bypass_outside_head_refusal(&binding, runner)
            {
                binding = json!({ "refused": refusal });
            }
            if let Some(refused) = binding.get("refused") {
                let detail = refused
                    .get("detail")
                    .filter(|d| fgos_execution::js::truthy(Some(d)))
                    .map(|d| format!(" ({})", shown(Some(d))))
                    .unwrap_or_default();
                let reason = shown(refused.get("reason"));
                match reason.as_str() {
                    "posture-unavailable" => {
                        posture_failures.push(format!("{cap}: posture-unavailable{detail}"))
                    }
                    "headless-no-executor" | "no-candidate" => no_pool.push(cap.clone()),
                    "agent-cli-missing" => {
                        no_cli.push(cap.clone());
                        cli_fix = refused
                            .get("fix")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned();
                    }
                    _ => other_failures.push(format!("{cap}: {reason}{detail}")),
                }
            } else if let Some(executor) = binding
                .get("executor")
                .filter(|e| fgos_execution::js::truthy(Some(e)))
            {
                let invocation = binding
                    .get("invocation")
                    .filter(|i| fgos_execution::js::truthy(Some(i)))
                    .map(|i| format!(" ({})", shown(Some(i))))
                    .unwrap_or_default();
                coverage.push(format!("{cap} -> {}{invocation}", shown(Some(executor))));
            }
        }
        let mut problems = Vec::new();
        if !posture_failures.is_empty() {
            problems.push(format!(
                "executors lack required posture confinement: {}. Fix: (1) Add an invocation with sandbox.backend \"bwrap\" to executors.<id> in .fgos/config.json, or (2) remove project-level executors.<id> overrides from .fgos/config.json to inherit healthy global executors from ~/.fgos/config.json.",
                posture_failures.join("; ")
            ));
        }
        if !other_failures.is_empty() {
            problems.push(format!(
                "other posture failures: {}.",
                other_failures.join("; ")
            ));
        }
        let mut info = Vec::new();
        if !no_pool.is_empty() {
            info.push(format!(
                "no candidate executor available for capabilities: {}. Fix: Declare runner.capabilities.<cap>.prefer in .fgos/config.json.",
                no_pool.join(", ")
            ));
        }
        // A machine with no agent CLI has nothing to bind yet: said once, with the fix, never a failure.
        if !no_cli.is_empty() {
            info.push(format!(
                "no agent CLI is installed, so {} bind nothing yet. Fix: {cli_fix}",
                no_cli.join(", ")
            ));
        }
        Ok(Posture {
            problems,
            info,
            coverage,
        })
    }

    /// Binds every seat of every Workflow unit the way a run would, without a lease and without starting anything.
    /// A policy refusal fails the row; the rest is information: capabilities with no pool, account-state refusals,
    /// tiers lowered by `maxTier` and seats that share a provider family. `runner` is the loaded runner config.
    pub(crate) fn seat_binding_dry_bind(&self, runner: Result<Value, String>) -> (bool, String) {
        let runner = match runner {
            Ok(runner) => runner,
            Err(message) => {
                return (
                    true,
                    format!("runner config not loadable here, seats not bound: {message}"),
                )
            }
        };
        let catalog = match read_catalog(self.root, &self.payload_root) {
            Ok(catalog) => catalog,
            Err(message) => return (false, message),
        };
        let posture = match self.capability_postures(&runner) {
            Ok(posture) => posture,
            Err(message) => return (false, message),
        };
        let shipped = fgos_config::standard::shipped_runner_catalog();
        let mut problems = posture.problems;
        let mut info = posture.info;
        let (mut units, mut bound) = (0usize, 0usize);
        let mut unserved: Vec<String> = Vec::new();
        let mut missing_clis: Vec<String> = Vec::new();
        for entry in &catalog.entries {
            let wf = &entry.workflow;
            let wf_id = text(wf, "id");
            let defined = source_of(entry);
            let flag = |problems: &mut Vec<String>, line: String| {
                problems.push(format!("{line} [{defined}]"))
            };
            if entry.overrides_shipped {
                info.push(format!(
                    "{wf_id}: {defined} replaces the shipped definition"
                ));
            }
            for activity in declared_activities(&entry.raw) {
                let Some(unit) = activity.get("unit").filter(|u| u.is_object()) else {
                    continue;
                };
                if unit.get("step").is_some() && unit.get("units").is_some() {
                    continue;
                }
                if unit
                    .get("pattern")
                    .and_then(Value::as_str)
                    .is_none_or(|p| p.trim().is_empty())
                {
                    continue;
                }
                let selectors = json!({ "activityUnit": unit });
                let ask = ResolveOptions {
                    unit: None,
                    selectors: Some(&selectors),
                    request: None,
                    in_case: true,
                    reason: None,
                    runner_config: Some(&runner),
                    shipped: Some(&shipped),
                    origins: None,
                };
                if let Err(failure) = resolve_collaboration(&ask, &CrateTables, &CrateSeating) {
                    let message = match failure {
                        CollaborationFailure::Collaboration(e) => e.message,
                        CollaborationFailure::Seat(e) => e.message,
                    };
                    flag(
                        &mut problems,
                        format!("{wf_id}/{}: {message}", shown(activity.get("id"))),
                    );
                }
            }
            for (step, u) in units_of(wf) {
                let unit = unit_contract(u);
                let Some(capability) = unit.get("capability").and_then(Value::as_str) else {
                    continue;
                };
                units += 1;
                let label = format!(
                    "{wf_id}/{}/{} (capability \"{capability}\")",
                    text(step, "id"),
                    text(u, "id")
                );
                let template = u.get("template").unwrap_or(&Value::Null);
                if template.get("acceptOutcomes").is_some() {
                    let pattern = template.get("pattern");
                    let loop_name = loop_of(pattern, Some(&json!({ "effective": runner })))
                        .unwrap_or_else(|| match pattern.and_then(Value::as_str) {
                            Some(p @ ("solo" | "reviewed" | "panel" | "debate")) => p.to_owned(),
                            _ => "solo".to_owned(),
                        });
                    if loop_name != "reviewed" {
                        flag(
                            &mut problems,
                            format!("{label}: acceptOutcomes requires a reviewed template and unique pass/findings outcomes"),
                        );
                        continue;
                    }
                }
                let seats = match self.dry_bind(&unit, &runner, false, Some(wf_id)) {
                    Ok(simulated) => simulated
                        .get("seats")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    Err(RouteFailure(message)) => {
                        flag(
                            &mut problems,
                            format!("{label}: could not be evaluated ({message})"),
                        );
                        continue;
                    }
                };
                for seat in &seats {
                    let name = shown(seat.get("seat"));
                    if let Some(refused) = seat
                        .get("refused")
                        .filter(|r| fgos_execution::js::truthy(Some(r)))
                    {
                        let reason = shown(refused.get("reason"));
                        if reason == "cli-missing" {
                            // Every candidate this seat could use runs a CLI the machine does not have: nothing to
                            // repair in the config, so a warning that names what to install.
                            unserved.push(format!("{label}: seat {name}"));
                            for cli in refused
                                .get("missingClis")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                            {
                                let cli = shown(Some(cli));
                                if !missing_clis.contains(&cli) {
                                    missing_clis.push(cli);
                                }
                            }
                        } else if let Some(kind) = info_refusal(&reason) {
                            info.push(format!("{label}: seat {name} not bound, {kind} ({reason})"));
                        } else {
                            flag(
                                &mut problems,
                                format!(
                                    "{label}: seat {name} refused for {reason}: {}",
                                    shown(refused.get("detail"))
                                ),
                            );
                        }
                        continue;
                    }
                    bound += 1;
                    if let Some(lowered) = seat
                        .get("loweredFrom")
                        .filter(|l| fgos_execution::js::truthy(Some(l)))
                    {
                        info.push(format!(
                            "{label}: seat {name} runs at {}, lowered from {} by max-tier-cap ({})",
                            shown(seat.get("tier")),
                            shown(lowered.get("from")),
                            shown(lowered.get("fromSource"))
                        ));
                    }
                    if let Some(shares) = seat
                        .get("sharesFamilyWith")
                        .and_then(Value::as_array)
                        .filter(|shares| !shares.is_empty())
                    {
                        let shares: Vec<String> = shares.iter().map(|s| shown(Some(s))).collect();
                        info.push(format!(
                            "{label}: seat {name}={} shares a provider family with {} (a preference, not a failure)",
                            shown(seat.get("executor")),
                            shares.join(", ")
                        ));
                    }
                }
            }
        }
        let unserved_warning = if unserved.is_empty() {
            String::new()
        } else {
            missing_clis.sort();
            let install = if missing_clis.is_empty() {
                String::new()
            } else {
                format!("; install one of {} to bind them", missing_clis.join(", "))
            };
            format!(
                "warning: {} seat(s) have no candidate whose agent CLI is installed{install}: {}; ",
                unserved.len(),
                listed(&unserved)
            )
        };
        let coverage = if posture.coverage.is_empty() {
            String::new()
        } else {
            format!("; posture: {}", posture.coverage.join(", "))
        };
        let notes = if info.is_empty() {
            coverage
        } else {
            format!("{coverage}; info ({}): {}", info.len(), listed(&info))
        };
        let verdict = if !problems.is_empty() {
            let summary = if problems.iter().all(|p| p.contains("refused for")) {
                format!("{} seat(s) are refused by policy", problems.len())
            } else {
                format!("{} problem(s) found", problems.len())
            };
            (false, format!("{summary}: {}{notes}", problems.join(" | ")))
        } else if units == 0 {
            (
                true,
                format!("{unserved_warning}no Workflow unit to bind{notes}"),
            )
        } else {
            (
                true,
                format!(
                    "{unserved_warning}{bound} seat(s) of {units} Workflow unit(s) bind{notes}"
                ),
            )
        };
        with_unreadable(verdict, &catalog.unreadable)
    }
}

// ---- blind-steps-use-proven-pools --------------------------------------------------------------------------------

/// The (provider family, transport, confinement backend) triples a live canary proved blind: a worker of that
/// family, run through that transport under that backend, could not read a peer run's report, run directory or
/// process. Evidence: plans/reports/read-confinement-slice-2-261005.md (canary table, 2026-10-05) and, for gemini
/// (agy), plans/reports/agy-blind-canary-261005.md (2026-10-05); claude/cli and xai/cli were proven the same day
/// with the same unit (same report, addendum); deepseek/herdr on 2026-10-15 (same report, second addendum).
///
/// `family` is the provider family Seat Binding derives for the executor; `transport` is `herdr` (a herdr-spawn
/// invocation) or `cli` (a cli-spawn invocation). To prove another pair: run the blind canary for it, then add a
/// row here.
pub const BLIND_PROVEN_PAIRS: [(&str, &str, &str); 11] = [
    ("claude", "herdr", "bwrap"),
    ("openai", "herdr", "bwrap"),
    ("openai", "cli", "bwrap"),
    ("xai", "herdr", "bwrap"),
    ("z-ai", "cli", "bwrap"),
    ("deepseek", "cli", "bwrap"),
    ("deepseek", "herdr", "bwrap"),
    ("gemini", "herdr", "bwrap"),
    ("gemini", "cli", "bwrap"),
    ("claude", "cli", "bwrap"),
    ("xai", "cli", "bwrap"),
];

/// A candidate left out only because its model or pool is not configured yet would bind once the config is
/// completed, so the proof counts it; every other filter (governance, posture, skills) is a real exclusion.
const CONFIG_GAPS: [&str; 2] = ["tier-cell-missing", "pool-unusable"];

/// One executor/invocation a blind seat could bind, with what the proof reads of it.
#[derive(Clone)]
struct Candidate {
    executor: String,
    invocation: String,
    family: Option<String>,
    transport: &'static str,
    backend: String,
}

impl Candidate {
    fn proven(&self) -> bool {
        let Some(family) = &self.family else {
            return false;
        };
        let family = family.to_lowercase();
        BLIND_PROVEN_PAIRS
            .iter()
            .any(|(f, t, b)| *f == family && *t == self.transport && *b == self.backend)
    }
}

impl Inputs<'_> {
    /// Every executor/invocation a seat could bind (a primary or a fallback), in rank order, from the route's own
    /// explanation of the seat; nothing is leased, spawned or written.
    fn candidates(
        &self,
        unit: &Map<String, Value>,
        seat: &Value,
        runner: &Value,
        herdr_present: bool,
    ) -> Result<Vec<Candidate>, RouteFailure> {
        let ask = json!({
            "unit": unit,
            "seat": seat.get("seat"),
            "role": seat.get("role"),
            "posture": seat.get("posture"),
            "independentOf": [],
            "overrides": [],
            "blind": true,
        });
        let request =
            json!({ "ask": ask, "walk": {}, "runner": runner, "session": Self::session() });
        let explained = self.route("explain", request, herdr_present, "explanation")?;
        let view = explained.pointer("/launchView/executors");
        let family = |executor: &str| {
            view.and_then(|v| v.get(executor))
                .and_then(|e| e.get("family"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let ranked = explained.pointer("/output/ranked");
        let mut found: Vec<(String, Value, Option<String>)> = Vec::new();
        for candidate in ranked
            .and_then(|r| r.get("candidates"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let executor = text(candidate, "executor").to_owned();
            let family = family(&executor);
            found.push((
                executor,
                candidate.get("invocation").cloned().unwrap_or(Value::Null),
                family,
            ));
        }
        for skip in ranked
            .and_then(|r| r.get("skipped"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let executor = text(skip, "executor");
            let launch = view.and_then(|v| v.get(executor));
            let default_invocation = launch
                .and_then(|l| l.get("defaultInvocation"))
                .filter(|d| fgos_execution::js::truthy(Some(d)));
            let disallowed = launch
                .and_then(|l| l.get("disallowed"))
                .is_some_and(|d| fgos_execution::js::truthy(Some(d)));
            if CONFIG_GAPS.contains(&text(skip, "reason")) && !disallowed {
                if let Some(invocation) = default_invocation {
                    found.push((executor.to_owned(), invocation.clone(), family(executor)));
                }
            }
        }
        let executors = executors_of(runner);
        Ok(found
            .into_iter()
            .map(|(executor, invocation, family)| {
                let declared = executors
                    .get(&executor)
                    .and_then(|e| e.get("invocations"))
                    .and_then(Value::as_array)
                    .and_then(|all| {
                        all.iter()
                            .find(|i| i.get("id") == Some(&invocation) && !invocation.is_null())
                    });
                Candidate {
                    transport: match declared
                        .and_then(|i| i.get("adapter"))
                        .and_then(Value::as_str)
                    {
                        Some("herdr-spawn") => "herdr",
                        Some("cli-spawn") => "cli",
                        _ => "unknown",
                    },
                    backend: declared
                        .and_then(|i| i.pointer("/confinement/backend"))
                        .map(|b| shown(Some(b)))
                        .unwrap_or_else(|| "none".to_owned()),
                    executor,
                    invocation: shown(Some(&invocation)),
                    family,
                }
            })
            .collect())
    }

    /// Every blind Workflow unit's capability pool can only bind executors whose provider family and transport
    /// were proven blind. `runner` is the loaded runner config.
    pub(crate) fn blind_steps(&self, runner: Result<Value, String>) -> (bool, String) {
        let runner = match runner {
            Ok(runner) => runner,
            Err(message) => {
                return (
                    true,
                    format!(
                        "runner config not loadable here, blind pools not evaluated: {message}"
                    ),
                )
            }
        };
        let catalog = match read_catalog(self.root, &self.payload_root) {
            Ok(catalog) => catalog,
            Err(message) => return (false, message),
        };
        let mut problems = Vec::new();
        let mut evaluated = 0usize;
        for entry in &catalog.entries {
            let wf_id = text(&entry.workflow, "id");
            for (step, u) in units_of(&entry.workflow) {
                let template = u.get("template").unwrap_or(&Value::Null);
                let Some(capability) = template.get("capability").and_then(Value::as_str) else {
                    continue;
                };
                if template.get("blind") != Some(&Value::Bool(true)) {
                    continue;
                }
                evaluated += 1;
                let label = format!(
                    "{wf_id}/{}/{} (capability \"{capability}\")",
                    text(step, "id"),
                    text(u, "id")
                );
                let mut unit = unit_contract(u);
                unit.insert("blind".into(), Value::Bool(true));
                let judged = (|| -> Result<Vec<Candidate>, RouteFailure> {
                    // The pattern decides which seats exist; the bind decides what each could be.
                    let simulated = self.dry_bind(&unit, &runner, true, None)?;
                    let seats = simulated
                        .get("seats")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let mut unproven: Vec<Candidate> = Vec::new();
                    // Which invocation a candidate takes depends on whether the run happens inside a herdr session.
                    for herdr_present in [true, false] {
                        for seat in &seats {
                            for candidate in self.candidates(&unit, seat, &runner, herdr_present)? {
                                if candidate.proven() {
                                    continue;
                                }
                                match unproven.iter_mut().find(|known| {
                                    known.executor == candidate.executor
                                        && known.invocation == candidate.invocation
                                }) {
                                    Some(known) => *known = candidate,
                                    None => unproven.push(candidate),
                                }
                            }
                        }
                    }
                    Ok(unproven)
                })();
                match judged {
                    Ok(unproven) => {
                        for c in unproven {
                            problems.push(format!(
                                "{label}: {} via {} (family {}, {}, confinement {}) [{}]",
                                c.executor,
                                c.invocation,
                                c.family.as_deref().unwrap_or("undefined"),
                                c.transport,
                                c.backend,
                                source_of(entry)
                            ));
                        }
                    }
                    Err(RouteFailure(message)) => problems.push(format!(
                        "{label}: could not be evaluated ({message}) [{}]",
                        source_of(entry)
                    )),
                }
            }
        }
        let verdict = if !problems.is_empty() {
            (
                false,
                format!(
                    "blind steps can bind executors not proven to keep a worker blind: {} -- remove that executor from the capability's prefer pool for the blind step, or run the blind canary for that provider family and transport and add the pair to BLIND_PROVEN_PAIRS in apps/fgos/src/wiring/doctor/workflow.rs",
                    problems.join(" | ")
                ),
            )
        } else if evaluated == 0 {
            (true, "not applicable: no Workflow unit is blind".to_owned())
        } else {
            (
                true,
                format!("every blind Workflow unit ({evaluated}) can only bind provider families proven blind"),
            )
        };
        with_unreadable(verdict, &catalog.unreadable)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A directory removed when dropped.
    pub(crate) struct Scratch(pub PathBuf);

    impl Scratch {
        pub(crate) fn new(label: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = fgos_process::test_support::temp_dir().join(format!(
                "fgos-doctor-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        pub(crate) fn write(&self, rel: &str, text: &str) -> &Self {
            let file = self.0.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
            self
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A PATH holding one stub executable per named CLI, so a test states the machine instead of reading it.
    pub(crate) fn stub_clis(names: &[&str]) -> Scratch {
        let dir = Scratch::new("clis");
        for name in names {
            // Windows finds a program by its extension, so a stub is named as an executable there.
            let file = dir
                .0
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            std::fs::write(&file, "#!/bin/sh\nexit 0\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        dir
    }

    const ALL_CLIS: &[&str] = &[
        "claude",
        "codex",
        "omp",
        "pi",
        "agy",
        "glm",
        "gemini",
        "openai",
        "unconfined",
    ];

    /// The machine registry naming bwrap, as a machine that ran setup has it.
    /// `executable` is a file that exists on every platform (see [`stub_clis`]): the backend counts only where its
    /// executable can be started.
    pub(crate) fn bwrap_registry(executable: &std::path::Path) -> Value {
        json!({
            "contract": "confinement-backend-registry.v1",
            "confinementBackends": { "bwrap": { "type": "bwrap", "enabled": true, "executable": executable } }
        })
    }

    struct World {
        project: Scratch,
        payload: Scratch,
        clis: Scratch,
        bwrap: Scratch,
    }

    impl World {
        fn new() -> Self {
            World {
                project: Scratch::new("project"),
                payload: Scratch::new("payload"),
                clis: stub_clis(ALL_CLIS),
                bwrap: stub_clis(&["bwrap"]),
            }
        }

        /// A world whose payload ships one definition.
        fn shipping(yaml: &str) -> Self {
            let world = World::new();
            world.payload.write("core/workflows/fixture.yaml", yaml);
            world
        }

        fn inputs(&self) -> Inputs<'_> {
            for root in [&self.project.0, &self.payload.0] {
                // A test that writes a broken file keeps the form it had, as a failed compile does.
                let _ = fgos_workflow::definition::compile::compile_fixture(root);
            }
            Inputs {
                root: &self.project.0,
                payload_root: self.payload.0.clone(),
                path_env: Some(self.clis.0.display().to_string()),
                registry: Some(Some(bwrap_registry(
                    &self
                        .bwrap
                        .0
                        .join(format!("bwrap{}", std::env::consts::EXE_SUFFIX)),
                ))),
            }
        }

        fn dry_bind(&self, runner: Value) -> (bool, String) {
            self.inputs().seat_binding_dry_bind(Ok(runner))
        }

        fn blind(&self, runner: Value) -> (bool, String) {
            self.inputs().blind_steps(Ok(runner))
        }
    }

    fn row(outcome: RowOutcome) -> (bool, String) {
        let RowOutcome::Judged(row) = outcome else {
            panic!("a bindings row is always judged")
        };
        (row.passed, row.message.unwrap())
    }

    #[test]
    fn the_sentinel_row_fails_until_its_fix_marks_the_bindings_directory_and_the_bindings_pointer_only_warns(
    ) {
        let scratch = Scratch::new("bindings");
        let root = scratch.0.as_path();
        assert_eq!(
            row(sentinel_row(root)),
            (
                true,
                "info: no worktree has been bound by a Workflow case here".to_owned()
            )
        );
        assert_eq!(
            row(bindings_pointer(root)),
            (true, "0 binding record(s) match their ledgers".to_owned())
        );

        scratch.write(".fgos/workflow-runs/.bindings/k1.json", "{broken");
        let (passed, message) = row(sentinel_row(root));
        assert!(
            !passed
                && message.contains("has no .root sentinel")
                && message.ends_with("run fgos doctor --fix"),
            "{message}"
        );
        let (passed, message) = row(bindings_pointer(root));
        assert!(passed, "a pointer never fails");
        assert_eq!(
            message,
            "warning: 1 binding record(s) disagree with their case ledgers: record k1 does not parse (binding-unsettled); run `fgos workflow status <case>`"
        );
        let record = root.join(".fgos/workflow-runs/.bindings/k1.json");
        assert_eq!(
            std::fs::read_to_string(&record).unwrap(),
            "{broken",
            "the pointer writes nothing"
        );

        let done = fix(root, &[SENTINEL_ROW]);
        assert_eq!(
            (done[0].changed, done[0].message.as_deref()),
            (Some(true), Some("wrote the sentinel"))
        );
        assert_eq!(
            row(sentinel_row(root)),
            (
                true,
                "bindings directory is marked as the real one".to_owned()
            )
        );
        let again = fix(root, &[SENTINEL_ROW]);
        assert_eq!(again[0].changed, Some(false));
        assert_eq!(
            std::fs::read_to_string(&record).unwrap(),
            "{broken",
            "the fix touches no record"
        );
    }

    fn has(message: &str, part: &str) -> bool {
        message.contains(part)
    }

    // ---- seat-binding-dry-bind ----------------------------------------------------------------------------------

    /// Native-agent executors carry no spawned process, so a bind accepts them for any posture without the machine.
    fn runner(capabilities: Value) -> Value {
        let families = [
            ("alpha", "claude"),
            ("beta", "xai"),
            ("gamma", "z-ai"),
            ("delta", "deepseek"),
        ];
        let mut executors = Map::new();
        let mut policies = Map::new();
        for (id, family) in families {
            executors.insert(
                id.into(),
                json!({ "agentType": id, "providerModel": family }),
            );
            policies.insert(
                family.into(),
                json!({ "nano": "m", "standard": "m", "advanced": "m", "flagship": "m", "frontier": "m" }),
            );
        }
        json!({
            "executors": executors,
            "modelPolicies": policies,
            "capabilities": capabilities,
            "loops": fgos_config::standard::shipped_runner_catalog()["loops"],
        })
    }

    fn prefer(ids: &[&str]) -> Value {
        json!({ "prefer": ids.iter().map(|id| json!({ "executor": id })).collect::<Vec<_>>() })
    }

    const PANEL: &str = "id: panel-fixture\ntitle: Panel fixture\nsteps:\n  - id: ideas\n    title: Ideas\n    units:\n      - id: generate\n        template:\n          capability: fixture:generate\n          pattern: panel\n          seats:\n            - { seat: member-1, role: producer }\n            - { seat: member-2, role: producer }\n            - { seat: member-3, role: producer }\n            - { seat: synthesizer, role: synthesizer }\n          objective: Generate ideas\n  - id: tally\n    title: Tally\n    dependsOn: [ideas]\n    units:\n      - id: rank\n        template:\n          capability: fixture:rank\n          pattern: solo\n          objective: Rank the ideas\n";
    const SOLO: &str = "id: solo-fixture\ntitle: Solo fixture\nsteps:\n  - id: draft\n    title: Draft\n    units:\n      - id: write\n        template:\n          capability: fixture:draft\n          pattern: solo\n          objective: Draft the thing\n";
    const REVIEWED: &str = "id: reviewed-fixture\nsteps:\n  - id: build\n    units:\n      - id: draft\n        template: { capability: fixture:draft, pattern: reviewed, objective: Draft }\n";
    const DEBATE: &str = "id: debate-fixture\ntitle: Debate fixture\nsteps:\n  - id: argue\n    title: Argue\n    units:\n      - id: dispute\n        template:\n          capability: fixture:dispute\n          pattern: debate\n          seats:\n            - { seat: thesis, role: producer }\n            - { seat: antithesis, role: producer }\n            - { seat: judge, role: judge }\n          objective: Decide the question\n";
    const MALFORMED: &str = "id: broken\nsteps:\n  - id: a\n   units: [\n";

    #[test]
    fn a_panel_with_as_many_families_as_panelists_binds_and_the_synthesizer_shares_a_family_as_information(
    ) {
        let world = World::shipping(PANEL);
        let (passed, message) = world.dry_bind(runner(json!({
            "fixture:generate": prefer(&["alpha", "beta", "gamma"]),
            "fixture:rank": prefer(&["alpha"]),
        })));
        assert!(passed, "{message}");
        assert!(
            has(
                &message,
                "panel-fixture/ideas/generate (capability \"fixture:generate\")"
            ),
            "{message}"
        );
        assert!(
            has(
                &message,
                "seat synthesizer=alpha shares a provider family with member-1"
            ),
            "{message}"
        );
        assert!(has(&message, "a preference, not a failure"));
        assert!(!has(&message, "fixture/tally"));
        // A fourth family seats the synthesizer apart.
        let (passed, message) = world.dry_bind(runner(
            json!({ "fixture:generate": prefer(&["alpha", "beta", "gamma", "delta"]) }),
        ));
        assert!(passed, "{message}");
        assert!(
            has(&message, "4 seat(s) of 2 Workflow unit(s) bind"),
            "{message}"
        );
        assert!(!has(&message, "shares a provider family"));
    }

    #[test]
    fn a_seat_no_independent_family_can_take_fails_as_a_policy_refusal() {
        let world = World::shipping(REVIEWED);
        let (passed, message) =
            world.dry_bind(runner(json!({ "fixture:draft": prefer(&["alpha"]) })));
        assert!(!passed);
        assert!(has(&message, "reviewed-fixture/build/draft (capability \"fixture:draft\"): seat reviewer refused for independence-unsatisfiable"), "{message}");
        assert!(
            message.starts_with("1 seat(s) are refused by policy: "),
            "{message}"
        );
        let world = World::shipping(DEBATE);
        let (passed, message) = world.dry_bind(runner(
            json!({ "fixture:dispute": prefer(&["alpha", "beta"]) }),
        ));
        assert!(!passed);
        assert!(has(&message, "debate-fixture/argue/dispute (capability \"fixture:dispute\"): seat judge refused for independence-unsatisfiable"), "{message}");
    }

    #[test]
    fn a_capability_with_no_pool_is_information_and_a_config_that_does_not_load_is_a_note() {
        let world = World::shipping(PANEL);
        let (passed, message) = world.dry_bind(runner(json!({})));
        assert!(passed, "{message}");
        assert!(
            has(
                &message,
                "seat member-1 not bound, no pool configured (headless-no-executor)"
            ),
            "{message}"
        );
        let (passed, message) = world
            .inputs()
            .seat_binding_dry_bind(Err("no such file".into()));
        assert!(passed);
        assert_eq!(
            message,
            "runner config not loadable here, seats not bound: no such file"
        );
        let (passed, message) = world.inputs().blind_steps(Err("no such file".into()));
        assert!(passed);
        assert_eq!(
            message,
            "runner config not loadable here, blind pools not evaluated: no such file"
        );
    }

    #[test]
    fn a_tier_with_no_cell_fails_naming_the_line_to_change_and_a_tier_cap_is_information() {
        let world = World::shipping(SOLO);
        let mut config = runner(
            json!({ "fixture:draft": { "prefer": [{ "executor": "alpha" }], "tier": "frontier" } }),
        );
        config["modelPolicies"]["claude"] = json!({ "standard": "m" });
        let (passed, message) = world.dry_bind(config.clone());
        assert!(!passed);
        assert!(
            has(&message, "seat producer refused for tier-cell-missing: "),
            "{message}"
        );
        assert!(
            has(&message, "frontier") && has(&message, "capabilities.\"fixture:draft\".prefer"),
            "{message}"
        );
        config["modelPolicies"]["claude"]["frontier"] = json!("m");
        assert!(world.dry_bind(config).0);
        let mut capped = runner(
            json!({ "fixture:draft": { "prefer": [{ "executor": "alpha" }], "tier": "frontier" } }),
        );
        capped["maxTier"] = json!("advanced");
        let (passed, message) = world.dry_bind(capped);
        assert!(passed, "{message}");
        assert!(
            has(
                &message,
                "seat producer runs at advanced, lowered from frontier by max-tier-cap"
            ),
            "{message}"
        );
    }

    #[test]
    fn a_persona_on_a_blind_unit_decides_the_seat_tier_as_the_run_starts_it() {
        let world = World::shipping("id: persona-fixture\ntitle: Persona fixture\nsteps:\n  - id: blind-proposals\n    title: Blind proposals\n    units:\n      - id: propose\n        template:\n          capability: fixture:draft\n          pattern: solo\n          persona: panelist\n          blind: true\n          objective: Propose without seeing the others\n");
        let mut config = runner(json!({ "fixture:draft": prefer(&["alpha"]) }));
        config["personas"] = json!({ "panelist": { "tier": "frontier" } });
        config["modelPolicies"]["claude"] = json!({ "standard": "m" });
        let (passed, message) = world.dry_bind(config);
        assert!(
            !passed,
            "the persona raises the seat to a tier the family has no cell for"
        );
        assert!(
            has(&message, "seat producer refused for tier-cell-missing: ")
                && has(&message, "frontier"),
            "{message}"
        );
    }

    #[test]
    fn a_packaged_workflow_directory_is_read_like_a_flat_file() {
        let world = World::new();
        world
            .payload
            .write("core/workflows/solo-fixture/wf.solo-fixture.yaml", SOLO);
        let (passed, message) =
            world.dry_bind(runner(json!({ "fixture:draft": prefer(&["alpha"]) })));
        assert!(passed, "{message}");
        assert!(
            has(&message, "1 seat(s) of 1 Workflow unit(s) bind"),
            "{message}"
        );
    }

    #[test]
    fn an_activity_unit_of_a_guide_is_resolved_and_an_unknown_pattern_or_parameter_is_named() {
        let world = World::shipping("id: activity-unknown-pattern-guide\nsteps:\n  - id: s\n    units:\n      - id: u\n        template: { capability: fixture:draft, objective: o }\nactivities:\n  - id: act-unknown\n    effects: none\n    unit:\n      pattern: non-existent-pattern\n");
        let (passed, message) =
            world.dry_bind(runner(json!({ "fixture:draft": prefer(&["alpha"]) })));
        assert!(!passed);
        assert!(has(&message, "activity-unknown-pattern-guide/act-unknown: pattern \"non-existent-pattern\" is not in the catalog"), "{message}");
        let world = World::shipping("id: activity-bad-params-guide\nsteps:\n  - id: s\n    units:\n      - id: u\n        template: { capability: fixture:draft, objective: o }\nactivities:\n  - id: act-bad-param\n    effects: none\n    unit:\n      pattern: solo\n      params:\n        unsupportedParam: 42\n  - id: act-skipped\n    effects: none\n    unit:\n      step: some-step\n      units:\n        - u1\n");
        let (passed, message) =
            world.dry_bind(runner(json!({ "fixture:draft": prefer(&["alpha"]) })));
        assert!(!passed);
        assert!(
            has(&message, "activity-bad-params-guide/act-bad-param"),
            "{message}"
        );
        assert!(
            has(
                &message,
                "unknown parameter \"unsupportedParam\" in activity unit for loop \"solo\""
            ),
            "{message}"
        );
        assert!(!has(&message, "act-skipped"));
    }

    #[test]
    fn a_project_definition_of_a_shipped_id_is_the_one_bound_and_the_message_names_it() {
        let world = World::new();
        world.payload.write(
            "core/workflows/reviewed.yaml",
            &REVIEWED.replace("pattern: reviewed", "pattern: solo"),
        );
        world
            .project
            .write("core/workflows/reviewed.yaml", REVIEWED);
        let one_family = json!({
            "executors": { "alpha": { "agentType": "alpha", "providerModel": "claude" } },
            "capabilities": { "fixture:draft": { "prefer": [{ "executor": "alpha" }] } },
        });
        let (passed, message) = world.dry_bind(one_family);
        assert!(
            !passed,
            "the shipped solo definition passes; the project reviewed one runs and fails"
        );
        let file = world
            .project
            .0
            .join("core")
            .join("workflows")
            .join("reviewed.yaml");
        assert!(has(&message, "reviewed-fixture/build/draft"), "{message}");
        assert!(
            has(&message, &format!("project definition {}", file.display())),
            "{message}"
        );
        assert!(
            has(
                &message,
                &format!(
                    "reviewed-fixture: project definition {} replaces the shipped definition",
                    file.display()
                )
            ),
            "{message}"
        );
    }

    #[test]
    fn an_unparsable_definition_fails_every_row_that_reads_the_catalog_and_the_others_are_still_judged(
    ) {
        let world = World::new();
        // A definition in force that this binary cannot use, beside its source, which no longer parses either.
        let break_one = || {
            fgos_workflow::definition::compile::compile_fixture(&world.project.0).unwrap();
            let file = world.project.0.join("core/compiled.json");
            let mut doc: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            doc["workflows"]["broken"] = json!({ "id": "broken", "steps": 7 });
            doc["sources"]["broken"] = json!({ "path": "core/workflows/broken.yaml" });
            std::fs::write(&file, doc.to_string()).unwrap();
            world.project.write("core/workflows/broken.yaml", MALFORMED);
        };
        world
            .project
            .write("core/workflows/reviewed.yaml", REVIEWED);
        break_one();
        let one_family = json!({
            "executors": { "alpha": { "agentType": "alpha", "providerModel": "claude" } },
            "capabilities": { "fixture:draft": { "prefer": [{ "executor": "alpha" }] } },
        });
        let named = |message: &str| {
            assert!(
                message.contains("core/workflows/broken.yaml: cannot be validated: "),
                "{message}"
            );
        };
        let (passed, message) = world.dry_bind(one_family.clone());
        assert!(!passed);
        assert!(
            has(&message, "reviewed-fixture/build/draft"),
            "the parsable definition was judged: {message}"
        );
        named(&message);
        let (passed, message) = world.blind(one_family);
        assert!(!passed);
        assert!(
            message.starts_with("not applicable: no Workflow unit is blind; "),
            "the normal verdict is kept: {message}"
        );
        named(&message);
        std::fs::remove_file(world.project.0.join("core/workflows/broken.yaml")).unwrap();
        world.project.write("core/workflows/uses.yaml", "id: uses\nsteps:\n  - id: a\n    units:\n      - id: u\n        template: { capability: impact-analysis }\n");
        break_one();
        let gone = json!({ "executors": { "gone-tool": { "kind": "tool", "for": ["impact-analysis"], "invocations": [{ "via": "cli", "command": "fgos-no-such-tool-binary", "args": [] }] } } });
        let (passed, message) = world.inputs().capabilities_configured(&gone);
        assert!(!passed);
        assert!(
            has(
                &message,
                "tool abilities whose tool is not present: impact-analysis"
            ),
            "{message}"
        );
        named(&message);
    }

    #[test]
    fn a_self_referencing_definition_is_a_named_problem_and_does_not_hang_the_capability_walk() {
        let world = World::new();
        world.project.write(
            "core/workflows/loop.yaml",
            "id: loop\nsteps: &s\n  - id: a\n    capability: demo:loop\n    again: *s\n",
        );
        let (passed, message) = world.inputs().capabilities_configured(&json!({}));
        assert!(!passed);
        assert!(
            has(
                &message,
                "core/workflows/loop.yaml: cannot be parsed: node limit (line 3, column"
            ),
            "{message}"
        );
    }

    // The posture section: the core capabilities, and every capability whose own pool holds an agent executor, bind
    // a writing producer.
    fn posture_runner(executors: Value, capabilities: Value) -> Value {
        let tiers = json!({ "nano": "nano-model", "standard": "standard-model", "advanced": "advanced-model", "flagship": "flagship-model", "frontier": "frontier-model" });
        let mut policies = Map::new();
        for family in [
            "claude",
            "gemini",
            "openai",
            "xai",
            "z-ai",
            "deepseek",
            "unconfined",
        ] {
            policies.insert(family.into(), tiers.clone());
        }
        json!({ "modelPolicies": policies, "executors": executors, "capabilities": capabilities })
    }

    fn bwrap_agent(family: &str) -> Value {
        json!({ "kind": "agent", "providerModel": family, "invocations": [{ "id": format!("{family}-cli-bwrap"), "via": "cli", "adapter": "cli-spawn", "command": family, "args": ["-p", "{prompt}"], "confinement": { "backend": "bwrap" } }] })
    }

    fn unconfined_agent(family: &str) -> Value {
        json!({ "kind": "agent", "providerModel": family, "invocations": [{ "id": "cli", "via": "cli", "command": family, "args": ["-p", "{prompt}"] }] })
    }

    #[test]
    fn core_capabilities_and_agent_pools_bind_a_writing_producer_and_list_their_executor() {
        let world = World::new();
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "claude": bwrap_agent("claude"), "gemini": bwrap_agent("gemini"), "nativeClaude": { "agentType": "claude", "providerModel": "claude" } }),
            json!({ "execute": { "prefer": "claude" }, "code:implement": { "prefer": [{ "executor": "gemini" }] }, "custom:native": { "prefer": "nativeClaude" } }),
        ));
        assert!(passed, "{message}");
        for part in [
            "execute -> claude",
            "code:implement -> gemini",
            "custom:native -> nativeClaude",
        ] {
            assert!(has(&message, part), "{part}: {message}");
        }
        // A tool-only pool and a description-only entry are not bound.
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "claude": bwrap_agent("claude"), "toolExecutor": { "kind": "tool", "description": "Tool executor", "invocations": [{ "via": "mcp", "command": "mcp:tool" }] } }),
            json!({
                "execute": { "prefer": "claude" },
                "code:implement": { "prefer": "claude" },
                "custom:no-pool": { "description": "description only without prefer" },
                "custom:with-pool": { "prefer": ["claude"] },
                "tool:capability": { "prefer": "toolExecutor" },
            }),
        ));
        assert!(passed, "{message}");
        assert!(has(&message, "custom:with-pool -> claude"), "{message}");
        assert!(
            !has(&message, "custom:no-pool") && !has(&message, "tool:capability"),
            "{message}"
        );
    }

    #[test]
    fn an_executor_that_cannot_carry_the_posture_fails_and_a_core_capability_with_no_pool_is_information(
    ) {
        let world = World::new();
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "openai": unconfined_agent("openai"), "claude": bwrap_agent("claude") }),
            json!({ "execute": { "prefer": "openai" }, "code:implement": { "prefer": "claude" } }),
        ));
        assert!(!passed, "{message}");
        assert!(
            has(
                &message,
                "executors lack required posture confinement: execute: posture-unavailable"
            ),
            "{message}"
        );
        assert!(
            has(&message, "sandbox.backend \"bwrap\"")
                && has(&message, "remove project-level executors.<id> overrides")
        );
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "claude": bwrap_agent("claude") }),
            json!({ "execute": { "description": "a capability with no pool" }, "code:implement": { "prefer": "claude" } }),
        ));
        assert!(passed, "{message}");
        assert!(has(&message, "no candidate executor available for capabilities: execute. Fix: Declare runner.capabilities.<cap>.prefer"), "{message}");
        assert!(!has(&message, "sandbox.backend"));
        // Both at once, each with its own fix.
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "unconfinedExec": unconfined_agent("unconfined") }),
            json!({ "execute": { "prefer": "unconfinedExec" }, "code:implement": { "description": "a capability with no pool" } }),
        ));
        assert!(!passed, "{message}");
        assert!(
            has(
                &message,
                "executors lack required posture confinement: execute"
            ),
            "{message}"
        );
        assert!(
            has(
                &message,
                "no candidate executor available for capabilities: code:implement"
            ),
            "{message}"
        );
    }

    #[test]
    fn a_machine_with_no_agent_cli_is_told_so_with_the_fix_and_never_failed() {
        let mut world = World::new();
        world.clis = stub_clis(&[]);
        let (passed, message) = world.dry_bind(posture_runner(
            json!({ "claude": bwrap_agent("claude") }),
            json!({ "execute": { "prefer": "claude" } }),
        ));
        assert!(passed, "{message}");
        let at = message
            .find("no agent CLI is installed, so ")
            .unwrap_or_else(|| panic!("{message}"));
        assert!(
            message[at..].contains("execute")
                && message[at..].contains("bind nothing yet. Fix: install one of claude"),
            "{message}"
        );
    }

    /// The runner section the committed project config loads to, read with an empty machine (no global file), so the
    /// test does not depend on the account running it.
    fn committed_runner(repo: &Path) -> Value {
        let home = Scratch::new("home");
        let ctx = fgos_config::machine::context(&fgos_config::detect::NoDetectors).unwrap();
        let req = fgos_config::snapshot::SnapshotRequest {
            project_root: repo.to_path_buf(),
            trusted_root: repo.to_path_buf(),
            global_dir: home.0.join(".fgos"),
            class: fgos_config::snapshot::SessionClass::Unconfined,
        };
        let snapshot =
            fgos_config::snapshot::snapshot(&ctx, &req).expect("the committed config reads");
        let loaded = crate::wiring::dispatch_decide::loaded_runner(&snapshot);
        fgos_execution::decide::check_loaded_runner(loaded, &repo.to_string_lossy())
            .map(|(runner, _)| runner)
            .unwrap_or_else(|failure| panic!("{}", failure.message()))
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    }

    #[test]
    fn the_committed_config_binds_every_seat_of_every_shipped_workflow_and_a_missing_cli_is_only_a_warning(
    ) {
        let repo = repo_root();
        let runner = committed_runner(&repo);
        let clis = stub_clis(ALL_CLIS);
        let bwrap = stub_clis(&["bwrap"]);
        let inputs = Inputs {
            root: &repo,
            payload_root: repo.clone(),
            path_env: Some(clis.0.display().to_string()),
            registry: Some(Some(bwrap_registry(
                &bwrap
                    .0
                    .join(format!("bwrap{}", std::env::consts::EXE_SUFFIX)),
            ))),
        };
        let (passed, message) = inputs.seat_binding_dry_bind(Ok(runner.clone()));
        assert!(passed, "{message}");
        let (passed, message) = inputs.blind_steps(Ok(runner.clone()));
        assert!(passed, "{message}");
        // With only claude installed the config still binds; the seats no installed CLI serves are a warning.
        let only_claude = stub_clis(&["claude"]);
        let inputs = Inputs {
            path_env: Some(only_claude.0.display().to_string()),
            ..inputs
        };
        let (passed, message) = inputs.seat_binding_dry_bind(Ok(runner));
        assert!(passed, "{message}");
        assert!(message.starts_with("warning: "), "{message}");
        let head = &message[..message
            .find(':')
            .map(|at| at + 200)
            .unwrap_or(message.len())
            .min(message.len())];
        assert!(
            has(
                head,
                "seat(s) have no candidate whose agent CLI is installed; install one of "
            ),
            "{message}"
        );
        assert!(has(head, "pi"), "{message}");
    }

    // ---- blind-steps-use-proven-pools ---------------------------------------------------------------------------

    fn cli_bwrap(id: &str, command: &str) -> Value {
        json!({ "id": id, "via": "cli", "adapter": "cli-spawn", "command": command, "args": ["-p", "{prompt}"], "confinement": { "backend": "bwrap" } })
    }

    fn herdr_bwrap(id: &str, command: &str) -> Value {
        json!({ "id": id, "via": "cli", "adapter": "herdr-spawn", "command": command, "args": ["{prompt}"], "confinement": { "backend": "bwrap" } })
    }

    fn blind_runner(capabilities: Value) -> Value {
        json!({
            "executors": {
                // proven: deepseek through a bwrap cli invocation; xai through herdr
                "deepseek": { "kind": "agent", "providerModel": "deepseek", "invocations": [cli_bwrap("pi-cli-bwrap", "pi")] },
                "xai": { "kind": "agent", "providerModel": "xai", "invocations": [herdr_bwrap("pi-herdr-bwrap", "pi")] },
                // z-ai through herdr is not a proven pair (only its cli was measured)
                "glm-herdr": { "kind": "agent", "providerModel": "z-ai", "invocations": [herdr_bwrap("pi-herdr-glm", "pi")] },
                // mistral is a family no canary has proven on either transport
                "mistral": { "kind": "agent", "providerModel": "mistral", "invocations": [herdr_bwrap("agy-herdr-bwrap", "agy"), cli_bwrap("agy-cli-bwrap", "agy")] },
                // a proven family with no confinement: blind could not be enforced on it
                "deepseek-bare": { "kind": "agent", "providerModel": "deepseek", "invocations": [{ "id": "pi-cli", "via": "cli", "adapter": "cli-spawn", "command": "pi", "args": ["-p", "{prompt}"] }] },
            },
            "capabilities": capabilities,
        })
    }

    fn blind_workflow(blind: bool) -> String {
        format!(
            "id: blind-fixture\ntitle: Blind fixture\nsteps:\n  - id: propose\n    title: Propose\n    units:\n      - id: ideas\n        template:\n          capability: fixture:propose\n          pattern: solo\n          objective: Propose ideas\n{}",
            if blind { "          blind: true\n" } else { "" }
        )
    }

    #[test]
    fn the_proven_table_holds_exactly_the_canary_pairs() {
        let mut rows: Vec<String> = BLIND_PROVEN_PAIRS
            .iter()
            .map(|(f, t, _)| format!("{f}/{t}"))
            .collect();
        rows.sort();
        assert_eq!(
            rows,
            [
                "claude/cli",
                "claude/herdr",
                "deepseek/cli",
                "deepseek/herdr",
                "gemini/cli",
                "gemini/herdr",
                "openai/cli",
                "openai/herdr",
                "xai/cli",
                "xai/herdr",
                "z-ai/cli"
            ]
        );
        assert!(BLIND_PROVEN_PAIRS
            .iter()
            .all(|(_, _, backend)| *backend == "bwrap"));
    }

    #[test]
    fn a_blind_unit_passes_only_when_every_candidate_is_a_proven_pair() {
        let world = World::shipping(&blind_workflow(false));
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["mistral"]) }),
        ));
        assert!(passed);
        assert_eq!(message, "not applicable: no Workflow unit is blind");
        let world = World::shipping(&blind_workflow(true));
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["deepseek", "xai"]) }),
        ));
        assert!(passed, "{message}");
        assert_eq!(
            message,
            "every blind Workflow unit (1) can only bind provider families proven blind"
        );
        // An unconfined invocation is never a candidate, so it is not reported.
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["deepseek-bare", "deepseek"]) }),
        ));
        assert!(passed, "{message}");
    }

    #[test]
    fn an_unproven_family_or_transport_fails_naming_the_executor_the_invocation_and_the_fix() {
        let world = World::shipping(&blind_workflow(true));
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["deepseek", "mistral"]) }),
        ));
        assert!(!passed);
        for part in [
            "blind-fixture/propose/ideas (capability \"fixture:propose\")",
            "mistral via agy-herdr-bwrap (family mistral, herdr",
            "mistral via agy-cli-bwrap (family mistral, cli",
            "remove that executor from the capability's prefer pool",
            "BLIND_PROVEN_PAIRS",
        ] {
            assert!(has(&message, part), "{part}: {message}");
        }
        assert!(!has(&message, "deepseek via"), "{message}");
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["glm-herdr"]) }),
        ));
        assert!(!passed);
        assert!(
            has(&message, "glm-herdr via pi-herdr-glm (family z-ai, herdr"),
            "{message}"
        );
    }

    #[test]
    fn a_blind_pool_is_resolved_as_a_run_resolves_it() {
        let world = World::shipping(&blind_workflow(true));
        // An executor with no command of its own takes the family the global command gives it.
        let mut runner = blind_runner(json!({ "fixture:propose": prefer(&["inherits"]) }));
        runner["executors"]["inherits"] = json!({ "kind": "agent", "invocations": [{ "id": "bare-cli", "via": "cli", "args": ["{prompt}"], "confinement": { "backend": "bwrap" } }] });
        runner["executor"] = json!({ "command": "gemini" });
        let (passed, message) = world.blind(runner);
        assert!(!passed, "{message}");
        assert!(
            has(&message, "inherits via bare-cli (family gemini,"),
            "{message}"
        );
        // A prefix entry is a pool; the bare verb of the capability is not a lookup key.
        let (passed, message) =
            world.blind(blind_runner(json!({ "fixture:*": prefer(&["mistral"]) })));
        assert!(!passed);
        assert!(has(&message, "mistral via agy-herdr-bwrap"), "{message}");
        let (passed, message) =
            world.blind(blind_runner(json!({ "propose": prefer(&["mistral"]) })));
        assert!(passed, "{message}");
    }

    #[test]
    fn a_project_definition_of_a_shipped_id_is_the_blind_unit_judged() {
        let world = World::shipping(&blind_workflow(false));
        world
            .project
            .write("core/workflows/fixture.yaml", &blind_workflow(true));
        let (passed, message) = world.blind(blind_runner(
            json!({ "fixture:propose": prefer(&["mistral"]) }),
        ));
        assert!(
            !passed,
            "the shipped definition is not blind; the project one is, and it runs"
        );
        let file = world
            .project
            .0
            .join("core")
            .join("workflows")
            .join("fixture.yaml");
        assert!(
            has(&message, &format!("project definition {}", file.display())),
            "{message}"
        );
    }

    // ---- workflow-capabilities-configured -----------------------------------------------------------------------

    #[test]
    fn a_capability_is_a_label_unless_a_tool_executor_serves_it_and_its_tool_is_missing() {
        let world = World::new();
        assert!(world.inputs().capabilities_configured(&json!({})).0);
        world.project.write("core/workflows/mine.yaml", "id: mine\nsteps:\n  - id: s\n    units:\n      - id: u0\n        template:\n          capability: impact-analysis\n      - id: u1\n        template:\n          capability: mine:frame\n");
        let (passed, message) = world.inputs().capabilities_configured(&json!({}));
        assert!(passed, "no tool executor names it: a label: {message}");
        assert!(
            !has(&message, "mine:frame") && !has(&message, "warning"),
            "{message}"
        );
        let gone = json!({ "executors": { "gone-graph": { "kind": "tool", "for": ["impact-analysis"], "invocations": [{ "via": "cli", "command": "fgos-no-such-tool-binary", "args": [] }] } } });
        let (passed, message) = world.inputs().capabilities_configured(&gone);
        assert!(!passed);
        assert!(
            has(&message, "impact-analysis (mine from project)"),
            "{message}"
        );
        assert!(!has(&message, "mine:frame"), "{message}");
        world.clis.write(
            &format!("graph-tool{}", std::env::consts::EXE_SUFFIX),
            "#!/bin/sh\nexit 0\n",
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(
                world.clis.0.join("graph-tool"),
                std::fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
        let served = json!({ "executors": { "graph": { "kind": "tool", "for": ["impact-analysis"], "invocations": [{ "via": "cli", "command": "graph-tool", "args": [] }] } } });
        let (passed, message) = world.inputs().capabilities_configured(&served);
        assert!(passed, "{message}");
    }
}
