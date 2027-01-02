//! `fgos workflow start|resume`: a Workflow case opened or carried on by the host. A start resolves everything it
//! needs before anything is written (the roots, the definition: a registered Workflow or a units file, the run-level
//! checks, `--seats` rebuilt and dry-bound, the run's plan, `--frame`, `--account`, `--inherit`, `--case`), records
//! the run, opens its case under the run's `advance` and advances it: in this process with `--foreground`, else by a
//! detached `fgos workflow resume <id> --foreground` of this host. A conductor case (a guide with its own activities)
//! is opened and answered with no process at all. A resume reopens a step that failed on infrastructure and advances
//! the case the same way; it keeps the run's seats, timeout and account. A start with `--item` is conducted to its end
//! by [`super::item_discovery`].

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use fgos_execution::run_request::resolve_path;
use fgos_execution::run_unit_contract::RunUnitError;
use fgos_host_runtime::CategorisedRefusal;
use fgos_workflow::admission::port::AdmissionHost;
use fgos_workflow::definition::catalog::{load_workflow, persona_scope};
use fgos_workflow::definition::json_sha256;
use fgos_workflow::definition::seats::{
    expand_workflow_seats, normalize_seats, persona_name_of, seated_panel_units, SeatOptions,
};
use fgos_workflow::definition::units::translate_units_to_workflow;
use fgos_workflow::handoff::{assert_workflow_accept_outcomes, assert_write_chains};
use fgos_workflow::ledger::{project_workflow_state, read_events, LedgerError};
use fgos_workflow::lock::{acquire_advance, try_acquire_advance, AdvanceHold};
use fgos_workflow::proposer::ADVANCE_DETACHED_ENV;
use fgos_workflow::start::{
    charge_nested_case, create_workflow_run, digest_text, failed_step_to_reopen, has_human_gate,
    nested_counters_of, open_case_on_ledger, refund_nested_case, resolve_frame, NewRun, Opening,
    ParentCharge,
};
use serde_json::{json, Map, Value};

use super::run;
use super::seat_binding::HostMachine;
use super::unit_run_host::machine::{self, load_runner_config};
use super::unit_run_host::persona::{resolve_agent_definition, Lookup};
use super::workflow::{
    attach_warning, conductor_result, prune_quietly, read_case, refused_by, workflow_checkout,
    HostAdmission, HostConsent,
};

/// One `workflow start`: the definition it names and the flags that shape the run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StartAsk {
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub workflow_id: Option<String>,
    pub units: Option<String>,
    pub effort: Option<String>,
    pub timeout: Option<String>,
    pub account: Option<String>,
    pub request: Option<String>,
    /// `--item`: the backlog item a case-run Workflow is conducted for.
    pub item: Option<String>,
    /// `--plan` and `--phase` as given (text, or `true` for a bare flag).
    pub plan_flags: Map<String, Value>,
    pub stance_options: Option<Vec<String>>,
    /// Every `--context-ref` given, as the parser saw it (text, or `true` for a bare one).
    pub context_refs: Option<Value>,
    pub frame: Option<String>,
    pub seats: Option<String>,
    pub parent_case: Option<String>,
    pub inherit: Option<String>,
    pub worktree: Option<String>,
    pub detached: bool,
    /// A bare `--foreground`: a settled run exits with its outcome's code.
    pub outcome_exit: bool,
}

/// One `workflow resume`: the case, and the flags a resume only checks or refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeAsk {
    pub root: PathBuf,
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub case_id: String,
    pub seats: Option<String>,
    pub timeout_given: bool,
    pub account_given: bool,
    pub worktree: Option<String>,
    pub detached: bool,
    /// A bare `--foreground`: a settled run exits with its outcome's code.
    pub outcome_exit: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// A refusal of the run machinery under the class it was raised as.
fn unit_refusal(error: RunUnitError) -> CategorisedRefusal {
    run::run_refusal(error)
}

/// The commit `name` resolves to in the checkout at `dir`; `None` outside a repository.
fn commit_at(dir: &Path, name: &str) -> Option<String> {
    let (driver, repo) = fgos_git::GitDriver::open_at(dir).ok().flatten()?;
    driver
        .resolve_commit_ref(&repo, name)
        .ok()
        .flatten()
        .map(|oid| oid.as_str().to_string())
}

/// The plan directory name `--plan plans/<name>` gives; `None` without the flag. `with_plan` has checked it.
fn plan_name(flags: &Map<String, Value>) -> Option<String> {
    let dir = flags.get("plan")?.as_str()?.trim();
    let plan = fgos_execution::unit::normalize_plan_ref(Some(&json!({ "dir": dir }))).ok()??;
    plan.dir.strip_prefix("plans/").map(str::to_string)
}

/// The paths the main checkout changed since `commit`; `None` when that cannot be read in full.
pub(super) fn changed_since(main_root: &Path, commit: &str) -> Option<Vec<String>> {
    let (driver, repo) = fgos_git::GitDriver::open_at(main_root).ok().flatten()?;
    let before = driver.resolve_commit_ref(&repo, commit).ok().flatten()?;
    let after = driver.resolve_commit_ref(&repo, "HEAD").ok().flatten()?;
    let sides = fgos_git::DiffSides::Objects(&before, &after);
    let scope = fgos_git::DiffScope::default();
    let page = driver.diff(&repo, sides, &scope, None, 4096).ok()?;
    page.complete.then(|| {
        page.entries
            .iter()
            .map(|e| String::from_utf8_lossy(&e.path).into_owned())
            .collect()
    })
}

/// What a start has resolved before anything is written.
pub(super) struct Resolved {
    pub(super) main_root: PathBuf,
    worktree: PathBuf,
    pub(super) workflow: Value,
    pub(super) workflow_id: String,
    context_refs: Vec<String>,
    seats: Option<Value>,
    pub(super) effort: Option<String>,
    pub(super) timeout_ms: Option<u64>,
    pub(super) account: Option<String>,
    pub(super) runner: Value,
}

impl Resolved {
    fn loop_of(&self, pattern: Option<&str>) -> Option<String> {
        fgos_execution::patterns::loop_of(pattern.map(|p| json!(p)).as_ref(), Some(&self.runner))
    }
}

/// `sha256` and size of every plain-path shared ref, read from `root`; a hand-off reference is skipped and a file
/// that cannot be read is named unreadable.
fn digest_context_refs(refs: &[String], root: &Path) -> Value {
    let digests = refs
        .iter()
        .filter(|r| !(r.starts_with("unit-run:") || r.starts_with("gate-answer:")))
        .map(
            |r| match std::fs::read(Path::new(&resolve_path(&root.to_string_lossy(), r))) {
                Ok(bytes) => json!({
                    "ref": r,
                    "sha256": fgos_execution::handoff::sha256_hex(&bytes),
                    "bytes": bytes.len(),
                }),
                Err(_) => json!({ "ref": r, "unreadable": true }),
            },
        )
        .collect();
    Value::Array(digests)
}

/// The short statement a start prints about the seats it pinned, so the owner sees what will run before the first
/// seat spends anything. Refs are digested at start and read live while seats run.
fn seats_echo(seats: &Value) -> Value {
    let refs = seats
        .get("refDigests")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let personas: Vec<Value> = seats
        .get("personas")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| json!({ "seat": p.get("seat"), "name": p.get("name"), "tier": p.get("tier"), "source": p.get("source") }))
        .collect();
    json!({
        "personas": personas,
        "refs": {
            "count": refs.len(),
            "totalBytes": refs.iter().map(|r| r.get("bytes").and_then(Value::as_u64).unwrap_or(0)).sum::<u64>(),
            "unreadable": refs.iter().filter(|r| r.get("unreadable") == Some(&Value::Bool(true))).map(|r| r["ref"].clone()).collect::<Vec<_>>(),
        },
        "note": "refs are digested at start; seats read them live while they run, so a later edit still reaches a seat",
    })
}

/// Resolve everything a start needs without touching the store; a refused request creates no run.
pub(super) fn resolve_start(ask: &StartAsk) -> Result<Resolved, CategorisedRefusal> {
    let cwd = ask.cwd.to_string_lossy().into_owned();
    let roots = machine::git_roots(&ask.cwd, true).map_err(validation)?;
    let main_root = ask.dir.as_deref().map_or_else(
        || roots.main_checkout_root.clone(),
        |d| PathBuf::from(resolve_path(&cwd, d)),
    );
    let worktree = ask.worktree.as_deref().map_or_else(
        || roots.worktree_root.clone(),
        |w| PathBuf::from(resolve_path(&cwd, w)),
    );
    let payload =
        crate::active_payload_root().map_err(|e| CategorisedRefusal::new("precondition", e))?;
    let mut workflow = match (&ask.units, &ask.workflow_id) {
        (Some(units), _) => translate_units_to_workflow(Path::new(&resolve_path(&cwd, units)))
            .map_err(|e| validation(e.message))?,
        (None, Some(id)) => {
            load_workflow(id, Some(&main_root), &payload)
                .map_err(|e| validation(e.message))?
                .workflow
        }
        (None, None) => {
            return Err(validation(
                "startWorkflow requires workflowId, workflow, or unitsPath",
            ))
        }
    };
    let workflow_id = fgos_execution::js::text(workflow.get("id"));
    if ask.units.is_some() {
        assert_write_chains(&workflow).map_err(validation)?;
    }
    let units = || {
        workflow["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|s| s["units"].as_array().into_iter().flatten())
    };
    // Only a read-only workflow runs outside a repository: a unit that declares writes still needs one.
    let writes = units().any(|u| {
        u["template"]["writes"]
            .as_array()
            .is_some_and(|w| !w.is_empty())
    });
    if roots.not_a_repository && writes {
        return Err(validation(format!(
            "fgos run must run inside a git repository (cwd: {cwd}): not a working repository"
        )));
    }
    // A human gate's consent lives in the repository's store: no store, no consent.
    if roots.not_a_repository && has_human_gate(&workflow) {
        return Err(validation(format!(
            "workflow {workflow_id} has a human gate, and its approval is recorded in the repository's store: run \"git init\" in {cwd} first (a Workflow with no human gate runs outside a repository) [store-no-repository]"
        )));
    }
    let effort = match &ask.effort {
        Some(e) => {
            fgos_execution::tier_cell::assert_reasoning_effort(e, None, None)
                .map_err(|e| validation(e.message))?;
            Some(e.clone())
        }
        None => None,
    };
    let timeout_ms = ask
        .timeout
        .as_deref()
        .map(|t| fgos_execution::bind::parse_run_timeout(t, "--timeout"))
        .transpose()
        .map_err(validation)?;
    let account = match &ask.account {
        Some(a) if fgos_execution::js::trim(a).is_empty() => {
            return Err(validation("--account requires a non-empty account id"))
        }
        Some(a) => Some(fgos_execution::js::trim(a).to_string()),
        None => None,
    };
    let refs_value = fgos_workflow::definition::validate::normalize_context_refs(
        ask.context_refs.as_ref(),
        "contextRefs",
    )
    .map_err(|e| validation(e.message))?;
    let context_refs: Vec<String> = refs_value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_str().map(str::to_string))
        .collect();
    let runner = load_runner_config(&main_root).map_err(unit_refusal)?;
    let mut resolved = Resolved {
        main_root,
        worktree,
        workflow: Value::Null,
        workflow_id,
        context_refs,
        seats: None,
        effort,
        timeout_ms,
        account,
        runner,
    };
    let loop_of = |p: Option<&str>| resolved.loop_of(p);
    assert_workflow_accept_outcomes(&workflow, &loop_of).map_err(unit_refusal)?;
    let mut seats = None;
    if let Some(given) = &ask.seats {
        // Names are resolved (a missing or malformed one refused) before any run exists; the text found now is
        // what the run pins, in the scope the run's Units look personas up in.
        let scope = persona_scope(&resolved.workflow_id, Some(&resolved.main_root), &payload).map(
            |(dir, domain)| {
                json!({
                    "workflowDir": dir.map(|d| d.to_string_lossy().into_owned()),
                    "owningDomain": domain,
                })
            },
        );
        let entries = normalize_seats(&json!(given)).map_err(|e| validation(e.message))?;
        let mut personas = Map::new();
        for entry in &entries {
            let Some(name) = persona_name_of(entry) else {
                continue;
            };
            match resolve_agent_definition(name, &resolved.worktree, &payload, scope.as_ref())
                .map_err(unit_refusal)?
            {
                Lookup::Found(found) => {
                    personas.insert(name.to_string(), found);
                }
                Lookup::NotFound(why) => return Err(validation(why)),
            }
        }
        let expansion = expand_workflow_seats(
            &workflow,
            &json!(given),
            &SeatOptions {
                context_refs: &resolved.context_refs,
                personas: &personas,
                loop_of: &loop_of,
            },
        )
        .map_err(|e| validation(e.message))?;
        workflow = expansion.workflow;
        let mut provenance = expansion.provenance;
        provenance["refDigests"] = digest_context_refs(&resolved.context_refs, &resolved.worktree);
        seats = Some(provenance);
    }
    // After --seats: a rebuilt definition keeps no plan.
    let workflow = with_plan(workflow, &ask.plan_flags, &resolved.main_root)?;
    let cross_repo = resolved
        .context_refs
        .iter()
        .map(String::as_str)
        .chain(units_refs(&workflow).iter().map(String::as_str))
        .any(|r| !(r.starts_with("unit-run:") || r.starts_with("gate-answer:")));
    if cross_repo && resolved.main_root != resolved.worktree {
        let main_of = |dir: &Path| {
            machine::git_roots(dir, false)
                .ok()
                .map(|r| r.main_checkout_root)
        };
        if main_of(&resolved.main_root) != main_of(&resolved.worktree) {
            return Err(validation("Workflow contextRefs cannot use plain paths across repositories; use unit-run:<id>/<role> or gate-answer:<workflowRunId>/<stepId>"));
        }
    }
    resolved.workflow = workflow;
    resolved.seats = seats;
    Ok(resolved)
}

/// Every unit template's own context refs.
fn units_refs(workflow: &Value) -> Vec<String> {
    workflow["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["units"].as_array().into_iter().flatten())
        .flat_map(|u| {
            u["template"]["contextRefs"]
                .as_array()
                .into_iter()
                .flatten()
        })
        .filter_map(|r| r.as_str().map(str::to_string))
        .collect()
}

/// The definition with every unit's `plan` checked (an existing plans/<dir>) and, where a unit names none, the run's
/// `--plan`/`--phase` given to it. A unit's own plan wins over the run's.
fn with_plan(
    mut workflow: Value,
    flags: &Map<String, Value>,
    main_root: &Path,
) -> Result<Value, CategorisedRefusal> {
    let root = main_root.to_string_lossy().into_owned();
    let is_plan_directory =
        |m: &str, p: &str| super::unit_run_host::checks::is_plan_directory(m, p);
    let checks = fgos_execution::hosts::PlanChecks {
        is_plan_directory: &is_plan_directory,
    };
    let refused = |r: fgos_execution::unit::Refusal| validation(r.message);
    let run_plan = fgos_execution::run_request::plan_from_flags(flags, &root, &checks)
        .map_err(refused)?
        .map(|p| p.to_json());
    for step in workflow["steps"].as_array_mut().into_iter().flatten() {
        for unit in step["units"].as_array_mut().into_iter().flatten() {
            let template = &mut unit["template"];
            let own = template.get("plan").cloned().unwrap_or(Value::Null);
            fgos_execution::run_request::existing_plan_ref(&own, &root, &checks)
                .map_err(refused)?;
            if let (Some(plan), true, Some(t)) =
                (&run_plan, own.is_null(), template.as_object_mut())
            {
                t.insert("plan".into(), plan.clone());
            }
        }
    }
    Ok(workflow)
}

/// Dry-bind the seated panel units of a rebuilt definition before anything is spent: a seat no candidate can serve
/// refuses the start; seats that would share a provider family are only noted.
fn preflight_seats(resolved: &Resolved) -> Result<Vec<String>, CategorisedRefusal> {
    let machine = HostMachine::new(None, None);
    let loop_of = |p: Option<&str>| resolved.loop_of(p);
    let (mut warnings, mut refused) = (Vec::new(), Vec::new());
    for unit in seated_panel_units(&resolved.workflow, &loop_of) {
        let request = json!({
            "unit": unit,
            "runner": resolved.runner,
            "session": { "headless": true },
        });
        let line = super::seat_binding::serve_on("dry-bind", &request, &machine);
        if line["result"] != "ok" {
            let failure = line.get("failure").unwrap_or(&line);
            return Err(validation(fgos_execution::js::text(failure.get("message"))));
        }
        let unit_id = fgos_execution::js::text(unit.get("id"));
        for seat in line["dryBind"]["seats"].as_array().into_iter().flatten() {
            let name = fgos_execution::js::text(seat.get("seat"));
            if let Some(r) = seat.get("refused").filter(|r| !r.is_null()) {
                refused.push(format!(
                    "{unit_id}/{name}: {}: {}",
                    fgos_execution::js::text(r.get("reason")),
                    fgos_execution::js::text(r.get("detail"))
                ));
            } else if let Some(shared) = seat["sharesFamilyWith"]
                .as_array()
                .filter(|s| !s.is_empty())
            {
                let shared: Vec<String> = shared
                    .iter()
                    .map(|s| fgos_execution::js::text(Some(s)))
                    .collect();
                warnings.push(format!(
                    "{unit_id}/{name}={} shares a provider family with {}",
                    fgos_execution::js::text(seat.get("executor")),
                    shared.join(", ")
                ));
            }
        }
    }
    if !refused.is_empty() {
        return Err(validation(format!(
            "--seats cannot be served by the current pools, no run was created: {}",
            refused.join("; ")
        )));
    }
    Ok(warnings)
}

/// A new run's id: `wf-run-<epoch ms>-<8 hex>`.
pub(super) fn new_run_id() -> Result<String, CategorisedRefusal> {
    let random = fgos_identity::text::random_bytes::<4>().map_err(|e| {
        CategorisedRefusal::unexpected(format!("no random bytes for a run id: {e}"))
    })?;
    Ok(format!(
        "wf-run-{}-{}",
        super::supervision::now_ms(),
        fgos_execution::handoff::hex(&random)
    ))
}

/// The account a start pins must be a configured account of its pool.
fn check_account(account: &str, runner: &Value) -> Result<(), CategorisedRefusal> {
    let pin = fgos_execution::account_pin::parse_account_pin(account)
        .map_err(|p| validation(format!("--account: {}", p.detail)))?;
    let inventory =
        fgos_execution::accounts::provider_account_inventory(runner, &HostMachine::new(None, None));
    let known = inventory
        .get(&fgos_execution::accounts::legacy_state_key(&pin.pool))
        .and_then(|p| p.get("accounts"))
        .and_then(Value::as_object)
        .is_some_and(|a| a.contains_key(&pin.id));
    if known {
        return Ok(());
    }
    Err(validation(format!(
        "account \"{account}\" is not configured: pool \"{}\" has no account \"{}\" in runner.llmAccounts",
        pin.pool, pin.id
    )))
}

/// A start refusal of the case machinery: a code the CLI knows keeps its category, any other is the caller's to fix.
pub(super) fn start_refused(e: LedgerError) -> CategorisedRefusal {
    let refusal = refused_by(e.clone());
    if refusal.category == "unexpected" {
        return validation(format!("{} [{}]", e.message, e.code));
    }
    refusal
}

/// `workflow start`.
pub(crate) fn start(ask: &StartAsk) -> Result<Value, CategorisedRefusal> {
    if let Some(item) = &ask.item {
        return super::item_discovery::conduct(ask, item);
    }
    let worktree_given = ask.worktree.as_deref().is_some_and(|w| !w.is_empty());
    let warning = run::dir_differs_warning(&ask.cwd, ask.dir.as_deref(), worktree_given);
    let r = resolve_start(ask)?;
    let warnings = if ask.seats.is_some() {
        preflight_seats(&r)?
    } else {
        Vec::new()
    };
    let guide = r.workflow.get("guide").cloned().unwrap_or(Value::Null);
    // A frame flag that widens the guide's defaults refuses here, so it creates no run.
    let frame = resolve_frame(&guide, ask.frame.as_deref()).map_err(|e| validation(e.message))?;
    let config_snapshot = fgos_execution::runner_config::snapshot_runner_config(&r.runner);
    if let Some(account) = &r.account {
        check_account(account, &r.runner)?;
    }
    let request = ask.request.as_deref();
    // Milestones taken over from a closed case are checked before anything is charged or created.
    let inherits = match &ask.inherit {
        Some(from) => Some(
            fgos_workflow::inherit::inherit_from(
                &r.main_root,
                from,
                &guide,
                &json_sha256(&guide),
                &digest_text(request.unwrap_or("")),
                commit_at(&r.worktree, "HEAD").as_deref(),
            )
            .map_err(|e| validation(e.message))?,
        ),
        // A plan-scoped check holds for the plan, so a later case of it takes the milestone over unasked.
        None => match plan_name(&ask.plan_flags) {
            Some(plan) => fgos_workflow::inherit::find_plan_inherit(
                &r.main_root,
                &guide,
                &plan,
                &r.worktree,
                &|commit| changed_since(&r.main_root, commit),
            ),
            None => None,
        },
    };
    // A case opened under a parent case is charged to the parent's frame first; one that cannot open gives it back.
    let parent = match &ask.parent_case {
        Some(parent) => {
            let port = HostAdmission::port(&r.main_root);
            let held = port
                .nested_start_refusal(parent)
                .map_err(|e| validation(format!("{} [{}]", e.message, e.code)))?;
            if let Some(refused) = held {
                return Err(validation(format!(
                    "workflow start --case {parent} refused {}: {}",
                    fgos_execution::js::text(refused.get("code")),
                    fgos_execution::js::text(refused.get("condition"))
                )));
            }
            let reservation = HostAdmission::new(&r.main_root)
                .reservation_id()
                .map_err(CategorisedRefusal::unexpected)?;
            Some(
                charge_nested_case(
                    &r.main_root,
                    parent,
                    &reservation,
                    &r.workflow_id,
                    &nested_counters_of(&r.workflow, &frame),
                )
                .map_err(start_refused)?,
            )
        }
        None => None,
    };
    let refund = |parent: &Option<ParentCharge>| {
        if let Some(charge) = parent {
            let _ = refund_nested_case(&r.main_root, charge);
        }
    };
    let run_id = match new_run_id() {
        Ok(id) => id,
        Err(e) => {
            refund(&parent);
            return Err(e);
        }
    };
    let stance_options = match &ask.stance_options {
        Some(list) => {
            let given = json!(list);
            match fgos_execution::unit::normalize_stance_options(Some(&given)) {
                Ok(list) => list.into_iter().map(Value::String).collect(),
                Err(e) => {
                    refund(&parent);
                    return Err(validation(e.message));
                }
            }
        }
        None => Vec::new(),
    };
    let created = create_workflow_run(
        &r.main_root,
        &run_id,
        &NewRun {
            workflow_id: r.workflow_id.clone(),
            workflow: r.workflow.clone(),
            config_snapshot,
            request: ask.request.clone(),
            stance_options,
            context_refs: r.context_refs.iter().map(|c| json!(c)).collect(),
            work_type: None,
            seats: r.seats.clone(),
            effort: r.effort.clone(),
            timeout_ms: r.timeout_ms,
            account: r.account.clone(),
        },
    );
    if let Err(e) = created {
        refund(&parent);
        return Err(start_refused(e));
    }
    let opened = open_case(
        &r,
        &run_id,
        &guide,
        &frame,
        request,
        Lineage {
            parent: parent.as_ref(),
            inherits: inherits.as_ref(),
            plan: plan_name(&ask.plan_flags).as_deref(),
        },
    );
    let hold = match opened {
        Ok(hold) => hold,
        Err(e) => {
            refund(&parent);
            return Err(start_refused(e));
        }
    };
    let mut started = if guide.get("kind").and_then(Value::as_str) == Some("guide") {
        drop(hold);
        let read = read_case(&r.main_root, &run_id).map_err(refused_by)?;
        conductor_result(read, &run_id)
    } else if ask.detached {
        drop(hold);
        spawn_advance(
            &r.main_root,
            &run_id,
            &ask.cwd,
            ask.worktree.as_ref().map(|_| r.worktree.as_path()),
        )
        .map_err(refused_by)?
    } else {
        let state = super::workflow_advance::advance_case(&r.main_root, &r.worktree, hold)
            .map_err(refused_by)?;
        if state["status"] == "completed" {
            prune_quietly(&r.main_root, super::supervision::now_ms());
        }
        state
    };
    if let Some(seats) = started
        .get("seats")
        .filter(|s| fgos_execution::js::truthy(Some(s)))
    {
        let echo = seats_echo(seats);
        started["seatsEcho"] = echo;
    }
    if !warnings.is_empty() {
        started["seatsPreflight"] = json!({ "warnings": warnings });
    }
    Ok(attach_warning(started, warning))
}

/// What a case is opened from, when it is opened from something: a charging parent, inherited state, a plan.
#[derive(Default)]
pub(super) struct Lineage<'a> {
    pub parent: Option<&'a ParentCharge>,
    pub inherits: Option<&'a Value>,
    pub plan: Option<&'a str>,
}

/// Open the recorded run's case under its `advance`: the hold, for the caller to advance under or let go.
#[allow(clippy::too_many_arguments)]
pub(super) fn open_case(
    r: &Resolved,
    run_id: &str,
    guide: &Value,
    frame: &Value,
    request: Option<&str>,
    lineage: Lineage<'_>,
) -> Result<AdvanceHold, LedgerError> {
    let Lineage {
        parent,
        inherits,
        plan,
    } = lineage;
    let consent = HostConsent(&r.main_root);
    let hold = acquire_advance(&r.main_root, run_id, Some(&consent))?;
    // A conductor case binds the worktree it is going to write in; a playbook case binds when it admits a writer.
    let worktree = if guide.get("kind").and_then(Value::as_str) == Some("guide") {
        let (common, reference) =
            workflow_checkout(&r.worktree).map_err(|message| LedgerError {
                code: "checkout-unreadable",
                message,
            })?;
        Some((r.worktree.as_path(), common, reference))
    } else {
        None
    };
    let plan = plan.map(|dir| json!({ "dir": dir, "mainCommit": commit_at(&r.main_root, "HEAD") }));
    open_case_on_ledger(
        &r.main_root,
        &hold,
        Opening {
            guide,
            frame,
            request,
            base_commit: commit_at(&r.worktree, "HEAD"),
            legacy: false,
            parent,
            inherits,
            plan: plan.as_ref(),
            worktree,
        },
    )?;
    Ok(hold)
}

/// `workflow resume`: a playbook case is advanced (here with `--foreground`, else by a detached process), refused
/// while another process holds `advance`, naming the holder; a conductor case only has what waits beside its ledger
/// folded in. A step that failed on infrastructure reopens; one a verdict ended is refused `nothing-to-resume`.
pub(crate) fn resume(ask: &ResumeAsk) -> Result<Value, CategorisedRefusal> {
    if ask.timeout_given {
        return Err(validation("--timeout cannot change a resumed workflow run: it keeps the timeout it was started with"));
    }
    if ask.account_given {
        return Err(validation("--account cannot change a resumed workflow run: it keeps the account its seats were bound to"));
    }
    let worktree_given = ask.worktree.as_deref().is_some_and(|w| !w.is_empty());
    let warning = run::dir_differs_warning(&ask.cwd, ask.dir.as_deref(), worktree_given);
    let (root, case_id) = (&ask.root, ask.case_id.as_str());
    let consent = HostConsent(root);
    let hold = match try_acquire_advance(root, case_id, Some(&consent)).map_err(refused_by)? {
        Some(hold) => hold,
        None => {
            if let Ok(read) = read_case(root, case_id) {
                if read.projection["kind"] == "guide" {
                    return Ok(attach_warning(conductor_result(read, case_id), warning));
                }
            }
            // Refuses, naming the holder; the hold is this call's when the holder let go meanwhile.
            acquire_advance(root, case_id, Some(&consent)).map_err(refused_by)?
        }
    };
    let read = read_case(root, case_id).map_err(refused_by)?;
    if let Some(given) = &ask.seats {
        let given = normalize_seats(&json!(given)).map_err(|e| validation(e.message))?;
        let stored: Vec<String> = read.state["seats"]["seats"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| fgos_execution::js::text(Some(s)))
            .collect();
        if given != stored {
            let started = if stored.is_empty() {
                "no --seats".to_string()
            } else {
                format!("seats \"{}\"", stored.join("|"))
            };
            return Err(validation(format!(
                "Workflow run \"{case_id}\" started with {started}; resume refuses different --seats (given \"{}\")",
                given.join("|")
            )));
        }
    }
    if read.projection["kind"] == "guide" {
        drop(hold);
        return Ok(attach_warning(conductor_result(read, case_id), warning));
    }
    let reopen = failed_step_to_reopen(&read.state).map_err(start_refused)?;
    let worktree_path = super::workflow::advance_worktree(&ask.cwd, ask.worktree.as_deref());
    let resumed = if ask.detached {
        drop(hold);
        spawn_advance(
            root,
            case_id,
            &ask.cwd,
            worktree_given.then_some(worktree_path.as_path()),
        )
        .map_err(refused_by)?
    } else {
        // The only way a failed step runs again: this one reopening, which the next advance acts on once.
        if let Some(step) = reopen {
            fgos_workflow::ledger::write::append_event(
                root,
                &hold,
                "step.start",
                json!({ "stepId": step }),
            )
            .map_err(refused_by)?;
        }
        let state = super::workflow_advance::advance_case(root, &worktree_path, hold)
            .map_err(refused_by)?;
        if state["status"] == "completed" {
            prune_quietly(root, super::supervision::now_ms());
        }
        state
    };
    Ok(attach_warning(resumed, warning))
}

/// Hand advancing a recorded case to a detached `fgos workflow resume <id> --foreground` of this host, whose output
/// goes to `advance.log` beside the ledger; returns at once with the case's state and where to read progress.
pub(crate) fn spawn_advance(
    root: &Path,
    case_id: &str,
    cwd: &Path,
    worktree: Option<&Path>,
) -> Result<Value, LedgerError> {
    let unavailable = |why: String| LedgerError {
        code: "advance-unavailable",
        message: why,
    };
    let exe = std::env::current_exe()
        .map_err(|e| unavailable(format!("the host cannot name itself: {e}")))?;
    let mut argv: Vec<OsString> = vec![
        exe.into_os_string(),
        "workflow".into(),
        "resume".into(),
        case_id.into(),
        "--dir".into(),
        root.as_os_str().to_os_string(),
    ];
    if let Some(worktree) = worktree {
        argv.push("--worktree".into());
        argv.push(worktree.as_os_str().to_os_string());
    }
    argv.push("--foreground".into());
    let log = fgos_workflow::ledger::run_dir(root, case_id)?.join("advance.log");
    let env = [(OsString::from(ADVANCE_DETACHED_ENV), OsString::from("1"))];
    let pid = super::workflow::spawn_detached(&argv, cwd, &env, &log)
        .map_err(|e| unavailable(format!("cannot start the detached advance: {e}")))?;
    let mut state = project_workflow_state(&read_events(root, case_id, true)?);
    state["caseId"] = json!(case_id);
    state["detached"] = json!({
        "pid": pid,
        "logPath": log.to_string_lossy(),
        "statusCommand": format!("fgos workflow status {case_id}"),
    });
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_path_refs_are_digested_run_refs_skipped_and_a_missing_file_marked_unreadable() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ref-digests-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("policy.md"), "close in 6 days").unwrap();
        let refs: Vec<String> = [
            "policy.md",
            "unit-run:abc/producer",
            "gate-answer:wf/close",
            "gone.md",
        ]
        .iter()
        .map(|r| r.to_string())
        .collect();
        let digests = digest_context_refs(&refs, &root);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            digests,
            json!([
                { "ref": "policy.md", "sha256": fgos_execution::handoff::sha256_hex(b"close in 6 days"), "bytes": 15 },
                { "ref": "gone.md", "unreadable": true },
            ])
        );
    }

    #[test]
    fn the_echo_names_the_pinned_personas_and_totals_the_refs_without_carrying_persona_text() {
        let echo = seats_echo(&json!({
            "personas": [{ "seat": "panelist-1", "name": "x", "tier": "domain", "source": "domains/d/agents/x.yaml", "text": "SECRET TEXT", "digest": "d" }],
            "refDigests": [{ "ref": "a.md", "sha256": "s", "bytes": 10 }, { "ref": "b.md", "unreadable": true }],
        }));
        assert_eq!(
            echo["personas"],
            json!([{ "seat": "panelist-1", "name": "x", "tier": "domain", "source": "domains/d/agents/x.yaml" }])
        );
        assert_eq!(
            echo["refs"],
            json!({ "count": 2, "totalBytes": 10, "unreadable": ["b.md"] })
        );
        assert!(!echo.to_string().contains("SECRET TEXT"));
        assert!(echo["note"].as_str().unwrap().contains("read them live"));
    }
}
