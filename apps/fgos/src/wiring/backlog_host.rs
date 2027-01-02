//! The host's adapters of the work-item crate's ports onto the Store stream `project:work-item`, and the
//! recorder `fgos backlog add` calls: one `created` event plus a pending portfolio file, no commit and no merge-slot
//! wait. The caller is the one Identity resolved for the verb (`AddCaller`), written as the event's writer.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::OnceLock;
use std::time::Duration;

use fgos_git::{Inspect, PathValue};
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use fgos_identity::shared::EntryLog;
use fgos_questions::store::{Fold, LoggedEvent, Question, State};
use fgos_questions::usecase::{shown_label, shown_options};
use fgos_store_core::{order::Positions, state::Query};
use fgos_supervision::pending::PendingFileStore;
use fgos_supervision::plan_guard::{frontmatter_entries, string_key_in};
use fgos_supervision::portfolio::{body_has_heading, split_frontmatter, BacklogRef, ROW_INPUT};
use fgos_work_item::model::artifact::{kind_of, ArtifactKind};
use fgos_work_item::model::event::{Event, Widen};
use fgos_work_item::model::item::LiveWiden;
use fgos_work_item::model::kept::view_from_rows;
use fgos_work_item::model::view::short_address;
use fgos_work_item::model::view::View;
use fgos_work_item::{
    fold_text, Caller, CallerInfo, ClaimHolder, ClaimRef, DomainSpec, ItemLog, Refusal, Registry,
    TextRow,
};
use fgos_workflow::definition::guide::RIGOR_ORDER;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::backlog_door::{
    open_rows, refusal_text, section_word, text_of_body, CitedRow, CompiledRegistry, Door,
    GitClaims, LensInputs, LensQuery, LinkOp, NewRow, RowSource, SetItem, SystemClock, TextWrite,
    WriteOpts,
};
use super::identity_log::{StoreLog, StoreLogDoor};
use super::portfolio::{
    citing_of, classify_backlog_ref, model_search, relays_owner, AddCaller, AddRefusal,
    BacklogAddEnv, DoorCall, NewBacklogRow, Recorded, RecordedRow, RowSearch, TextOp,
};
use super::store_host::kept_rules::{work_item_event, WORK_ITEM_FOLD, WORK_ITEM_TEXT_FOLD};
use super::strategic_themes;
use fgos_work_item::model::event::Deviation;
use fgos_work_item::model::text::{history, join_body, NotApplied, Section};
use fgos_work_item::render::index::closing_plan;
use fgos_work_item::render::{render_item, render_item_over, DEFAULT_DOMAIN};

/// The registered Store stream of the work-item record.
pub const STREAM: &str = "project:work-item";
/// Rows opened through `backlog add` belong to the default domain's `task` work type until the row names its own.
const ADD_WORK_TYPE: &str = "task";

fn passed(refusal: fgos_identity::Refusal) -> Refusal {
    Refusal::new(refusal.reason).with("detail", refusal.detail)
}

/// The crate's log port over the clone's Store stream. A read is the view the store keeps folded; a write is
/// conditional on nothing having changed the target since. The position of an envelope in the store's order is only
/// the order a fold applies in: the store orders events across machines, so it is no identity.
pub struct StoreItemLog {
    log: StoreLog,
    /// The last view read, with how far it read.
    seen: RefCell<Option<(Positions, View)>>,
}

impl StoreItemLog {
    /// Opens the stream of the clone `dir` is in when `dir` is in a repository; `None` when it is not.
    pub fn open_if_present(dir: &Path, writer: &str) -> Result<Option<Self>, Refusal> {
        Ok(StoreLogDoor
            .open_store(dir, writer, STREAM)
            .map_err(passed)?
            .map(|log| Self {
                log,
                seen: RefCell::new(None),
            }))
    }

    /// Opens the stream of the clone `dir` is in, written as `writer`.
    pub fn open(dir: &Path, writer: &str) -> Result<Self, Refusal> {
        Self::open_if_present(dir, writer)?
            .ok_or_else(|| Refusal::new("store-open-failed").with("detail", "not in a repository"))
    }

    fn events(&self) -> Result<Vec<(u64, Event)>, Refusal> {
        let (envelopes, _) = self.log.envelopes().map_err(passed)?;
        envelopes
            .into_iter()
            .enumerate()
            .map(|(at, envelope)| {
                work_item_event(&envelope.event_type, envelope.payload)
                    .map(|event| (at as u64 + 1, event))
                    .map_err(|e| {
                        Refusal::new("work-item-event-unreadable").with("detail", e.to_string())
                    })
            })
            .collect()
    }

    /// The kept view and how far it read; the events themselves are folded only when a newer rule wrote the kept
    /// one.
    fn current(&self) -> Result<(Positions, View), Refusal> {
        let none = Query {
            limit: Some(0),
            ..Query::default()
        };
        let kept = self.log.kept(WORK_ITEM_FOLD, &none).map_err(passed)?;
        if let Some(state) = &kept {
            if let Some(seen) = self.seen.borrow().as_ref() {
                if seen.0 == state.covers {
                    return Ok(seen.clone());
                }
            }
        }
        let all = match kept {
            Some(_) => self
                .log
                .kept(WORK_ITEM_FOLD, &Query::default())
                .map_err(passed)?,
            None => None,
        };
        let read = match all {
            Some(state) => (
                state.covers,
                view_from_rows(state.rows.into_iter().map(|row| (row.key, row.value)))?,
            ),
            None => {
                let read_to = self.log.read_to().map_err(passed)?;
                (read_to, View::fold_converging(self.events()?))
            }
        };
        *self.seen.borrow_mut() = Some(read.clone());
        Ok(read)
    }
}

impl ItemLog for StoreItemLog {
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        let (kind, payload) = written(event)?;
        EntryLog::append(&self.log, &kind, payload).map_err(passed)
    }

    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        Ok(self
            .events()?
            .into_iter()
            .filter(|(at, _)| *at > sequence)
            .collect())
    }

    fn view(&self) -> Result<View, Refusal> {
        Ok(self.current()?.1)
    }

    fn text_rows(&self) -> Result<BTreeMap<String, TextRow>, Refusal> {
        let kept = self
            .log
            .kept(WORK_ITEM_TEXT_FOLD, &Query::default())
            .map_err(passed)?;
        let Some(state) = kept else {
            return Ok(fold_text(self.events()?.iter().map(|(_, event)| event)));
        };
        Ok(state
            .rows
            .into_iter()
            // A row that is not a text row keeps an event no release reads; the view refuses that one.
            .filter_map(|row| Some((row.key, serde_json::from_value(row.value).ok()?)))
            .collect())
    }

    fn text_row(&self, id: &str) -> Result<TextRow, Refusal> {
        let none = Query {
            limit: Some(0),
            ..Query::default()
        };
        if self
            .log
            .kept(WORK_ITEM_TEXT_FOLD, &none)
            .map_err(passed)?
            .is_none()
        {
            return Ok(self.text_rows()?.remove(id).unwrap_or_default());
        }
        self.log
            .kept_row(WORK_ITEM_TEXT_FOLD, id)
            .map_err(passed)?
            .map_or_else(
                || Ok(TextRow::default()),
                |row| {
                    serde_json::from_value(row.value).map_err(|e| {
                        Refusal::new("work-item-event-unreadable").with("detail", e.to_string())
                    })
                },
            )
    }

    fn append_onto(&self, view: &mut View, event: &Event) -> Result<bool, Refusal> {
        let (mut read_to, current) = self.current()?;
        *view = current;
        let target = event.target();
        let envelope = event.envelope();
        let (kind, payload) = written(event)?;
        // Under the store's lock only what arrived since the view was read is looked at.
        let appended = self
            .log
            .append_after(&read_to, &kind, payload, &mut |newer| {
                for arrived in newer {
                    if let Ok(e) = work_item_event(&arrived.event_type, arrived.payload.clone()) {
                        view.apply_converging(view.sequence + 1, &e);
                    }
                }
                view.version(target) == envelope.base_version
                    && !view.key_seen(target, &envelope.idempotency_key)
            })
            .map_err(passed)?;
        let Some((writer, last)) = appended else {
            return Ok(false);
        };
        let applied = view.apply_converging(view.sequence + 1, event);
        read_to.insert(writer, last);
        *self.seen.borrow_mut() = Some((read_to, view.clone()));
        Ok(applied)
    }

    fn append_all_onto(
        &self,
        view: &mut View,
        events: &[Event],
        holds: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        let (mut read_to, current) = self.current()?;
        *view = current;
        let records = events.iter().map(written).collect::<Result<Vec<_>, _>>()?;
        let mut folded = None;
        let appended = self
            .log
            .append_all_after(&read_to, records, &mut |newer| {
                for arrived in newer {
                    if let Ok(e) = work_item_event(&arrived.event_type, arrived.payload.clone()) {
                        view.apply_converging(view.sequence + 1, &e);
                    }
                }
                let mut next = view.clone();
                let all = holds(view) && next.apply_all_converging(events);
                folded = all.then_some(next);
                all
            })
            .map_err(passed)?;
        let (Some((writer, last)), Some(next)) = (appended, folded) else {
            return Ok(false);
        };
        *view = next;
        read_to.insert(writer, last);
        *self.seen.borrow_mut() = Some((read_to, view.clone()));
        Ok(true)
    }
}

/// The type and payload an event is stored as.
fn written(event: &Event) -> Result<(String, Value), Refusal> {
    let unwritable =
        |detail: String| Refusal::new("work-item-event-unwritable").with("detail", detail);
    let mut payload = serde_json::to_value(event).map_err(|e| unwritable(e.to_string()))?;
    let kind = payload
        .as_object_mut()
        .and_then(|map| map.remove("kind"))
        .and_then(|kind| kind.as_str().map(str::to_owned))
        .ok_or_else(|| unwritable("no kind".to_owned()))?;
    Ok((kind, payload))
}

/// The caller Identity resolved for the verb.
struct Resolved(CallerInfo);

impl Caller for Resolved {
    fn caller(&self) -> Result<CallerInfo, Refusal> {
        Ok(self.0.clone())
    }
}

/// Non-claim calls do not need to open the Git Remote port.
struct NoClaims;

impl ClaimRef for NoClaims {
    fn create(&self, _: &str, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
    fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
    fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, Refusal> {
        Ok(None)
    }
    fn delete(&self, _: &str, _: &str) -> Result<(), Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
}

/// The domain registry of a project: its own `domains/<domain>/compiled.json`, else the shipped release's.
///
/// The shipped release is resolved on first use, so the project's own registry answers every domain it carries
/// without resolving (and so verifying) the release: a read verb of a project that ships its own domains pays no
/// release check. A release that cannot be resolved answers no domain; the door's own refusals are unaffected.
struct ProjectRegistry {
    own: CompiledRegistry,
    shipped: OnceLock<Option<CompiledRegistry>>,
    /// The active release's payload root, resolved at most once per door.
    payload_root: fn() -> Result<PathBuf, String>,
}

impl ProjectRegistry {
    /// The shipped release's registry, resolved on the first domain the project's own registry does not answer.
    fn shipped(&self) -> Option<&CompiledRegistry> {
        self.shipped
            .get_or_init(|| {
                (self.payload_root)()
                    .ok()
                    .map(|root| CompiledRegistry { root })
            })
            .as_ref()
    }
}

impl Registry for ProjectRegistry {
    fn domain(&self, domain: &str) -> Option<DomainSpec> {
        self.own
            .domain(domain)
            .or_else(|| self.shipped().and_then(|r| r.domain(domain)))
    }
}

/// How the host asks for a plan's content check: the pack whose declared plan model (`planModel`) covers `plan_file`
/// (repository-relative) runs its check verb as `<pack> <check...> <args...> --dir <dir> --json`, `stdin` on its
/// standard input when given, answering what it printed and its exit status; `None` when no shipped pack's model
/// covers the file.
pub type AskPlanCheck = fn(&str, &[&str], Option<&[u8]>, &Path) -> Result<Option<Output>, String>;

static ASK_PLAN_CHECK: OnceLock<AskPlanCheck> = OnceLock::new();

/// Installs the plan-check asker (`pack_exec::ask_plan_check`); the host calls it first thing in `main`. A second
/// call is ignored. A process that installs none (a test binary that joins this file) asks no pack, as under a
/// release that ships none.
pub fn install_plan_check(ask: AskPlanCheck) {
    let _ = ASK_PLAN_CHECK.set(ask);
}

/// The flow facts of the supervisor's pull, as the host asks for them: the items of `ready` and running plans, then
/// the items open incidents on the supervision queue name. Both only move rows up the order.
pub type AskFlowFacts = fn(&Path) -> (Vec<String>, Vec<String>);

static ASK_FLOW_FACTS: OnceLock<AskFlowFacts> = OnceLock::new();

/// Installs the flow-fact reader (`supervision::flow_facts`); the host calls it first thing in `main`. A process that
/// installs none (a test binary that joins this file) reads no plan and no queue: no flow-blocker.
pub fn install_flow_facts(ask: AskFlowFacts) {
    let _ = ASK_FLOW_FACTS.set(ask);
}

/// What the host runs after the door served a claim of an address: the checkout, the state root, the address and, for
/// a release, its reason.
pub type AfterClaim = fn(&Path, &Path, &str, Option<&str>);

static AFTER_CLAIM: OnceLock<AfterClaim> = OnceLock::new();

/// Installs the listener of served claims (`allocator::entries::after_claim`); the host calls it first thing in
/// `main`. The door itself knows nothing of who listens.
pub fn install_after_claim(after: AfterClaim) {
    let _ = AFTER_CLAIM.set(after);
}

/// What judges a plain claim before the door takes it, by the checkout, the address, the holder and the caller's
/// persona and whether it is an agent: `Ok` with words to add to the answer, or the text of the refusal.
pub type StartGate = fn(&Path, &str, &str, &str, bool) -> Result<Option<String>, String>;

static START_GATE: OnceLock<StartGate> = OnceLock::new();

/// Installs the judge of new claims (`allocator::holds::by_hand`), as [`install_after_claim`] does its listener.
pub fn install_start_gate(gate: StartGate) {
    let _ = START_GATE.set(gate);
}

/// The machine `word` names, by its id or its short name; `Err` is the refusal in words.
pub(super) fn resolve_machine(root: &Path, state: &Path, word: &str) -> Result<String, String> {
    let named = fgos_work_item::HostFacts {
        host: Some(Some(word.to_owned())),
        prefer_host: None,
    };
    match resolve_hosts(root, state, &named) {
        Ok(facts) => Ok(facts.host.flatten().unwrap_or_else(|| word.to_owned())),
        Err(refusal) => Err(refusal_text(&refusal)),
    }
}

/// What says in words where a named machine leaves an address: whether there is something to say, over the view the
/// door already folded, and then the words, read at the clone they are asked for.
#[derive(Clone, Copy)]
pub struct Placement {
    pub concerns: fn(&Path, &fgos_work_item::model::view::View, &str) -> bool,
    pub words: fn(&Path, &str) -> Option<String>,
}

static PLACEMENT: OnceLock<Placement> = OnceLock::new();

/// Installs the composer of placement words (`allocator::words`), as [`install_after_claim`] does its listener.
pub fn install_placement(placement: Placement) {
    let _ = PLACEMENT.set(placement);
}

/// What `query ready|order` read besides the view: the waiting signals of questions and friction, and the flow facts
/// the supervisor's pull reads, so every reader of the one order gives the same relative order.
fn lens_inputs(root: &Path, view: &View) -> LensInputs {
    let main = main_root(root);
    let (discussions, plans) = citing_of(&main, view);
    let (flow_targets, incidents) = ASK_FLOW_FACTS
        .get()
        .map_or_else(Default::default, |ask| ask(root));
    LensInputs {
        signals: super::value_signals::read(&main, view, &plans, &discussions),
        flow_targets,
        incidents,
    }
}

/// The deviation a take of `address` records, or the refusal that asks for its reason (VO-D5): the rows the artifact
/// answers, resolved from the plan and discussion files, against the owner lens's advice for its stage.
fn claim_deviation(
    root: &Path,
    door: &Door<'_>,
    address: &str,
    why: Option<&str>,
) -> Result<Option<Deviation>, Refusal> {
    let view = door.view()?;
    let (discussions, plans) = citing_of(&main_root(root), &view);
    let answered = super::value_signals::resolve(&view, &plans, &discussions, address);
    if answered.is_empty() {
        return Ok(None);
    }
    door.claim_deviation(address, &answered, why, &|view| lens_inputs(root, view))
}

/// The ids of every open non-goal row in the owner lens's order, with the flow facts and signals the supervisor's pull
/// reads: the row order of `plans/backlog.md`, so the file shows the order `query ready` answers. Rows the lens does
/// not name (closed ones, goals) are left to the caller's own tie-break.
pub fn value_order(root: &Path, view: &View) -> Vec<String> {
    use fgos_work_item::query::{owner_lens, Filter, LensFacts, ValueProjection};
    let inputs = lens_inputs(root, view);
    let now = fgos_work_item::Clock::now(&SystemClock);
    let projection = ValueProjection::from_view(view.clone(), inputs.signals.iter().cloned());
    let facts = LensFacts {
        now: &now,
        flow_targets: &inputs.flow_targets,
        incidents: &inputs.incidents,
    };
    owner_lens(&projection, &facts, &Filter::default())
        .ordered
        .into_iter()
        .map(|o| o.id)
        .collect()
}

/// The record and the row order a land-time index reads besides the item files (`portfolio::IndexLens`). A record that
/// cannot be read leaves both empty: the rows then follow created and id, and no tier shows.
pub fn index_inputs(root: &Path) -> (Vec<String>, View) {
    let store = view(root, "backlog-index").unwrap_or_default();
    (value_order(root, &store), store)
}

/// The verdict of the pack that checks a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanCheck {
    /// No shipped pack declares a model covering the plan file: nothing was checked.
    NotShipped,
    /// The `data` of the report it printed (null when it printed none).
    Passed(Value),
    /// The message of every error its report names.
    Failed(Vec<String>),
}

/// Asks the check verb of the model covering `plan_file` with `args`, at the main checkout `main`: exit 0 passes, a
/// report whose `ok` is false fails with its errors, and any other answer (a pack that could not start, a usage
/// refusal, no report) is `Err` with what the pack said, never a pass.
pub fn plan_check(
    plan_file: &str,
    args: &[&str],
    stdin: Option<&[u8]>,
    main: &Path,
) -> Result<PlanCheck, String> {
    let Some(ask) = ASK_PLAN_CHECK.get() else {
        return Ok(PlanCheck::NotShipped);
    };
    let Some(output) = ask(plan_file, args, stdin, main)? else {
        return Ok(PlanCheck::NotShipped);
    };
    if output.status.success() {
        let report = serde_json::from_slice::<Value>(&output.stdout)
            .map_or(Value::Null, |envelope| envelope["data"].clone());
        return Ok(PlanCheck::Passed(report));
    }
    let report = serde_json::from_slice::<Value>(&output.stdout)
        .ok()
        .map(|envelope| envelope["data"].clone())
        .filter(|data| data["ok"] == Value::Bool(false) && data["plans"].is_array());
    let Some(report) = report else {
        return Err(format!(
            "the plan check of {plan_file}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    };
    let errors = report["plans"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|plan| plan["errors"].as_array().into_iter().flatten())
        .map(|error| {
            error["message"]
                .as_str()
                .or_else(|| error["code"].as_str())
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    Ok(PlanCheck::Failed(errors))
}

/// How many error messages a `plan-contract-failed` refusal names before it counts the rest.
const NAMED_ERRORS: usize = 5;

/// The stage of the question that asks the owner to approve an end state, and the one option label that approves.
pub(super) const APPROVAL_STAGE: &str = "approve-end-state";
const APPROVE: &str = "Approve";

/// Whether `status` on `address` is an end state only the owner's approval opens for a head [`needs_owner`] answers
/// for: a plan going `ready`, a discussion going `settled`. A phase address is not one.
pub fn needs_approval(address: &str, status: &str) -> bool {
    !address.contains('#')
        && ((address.starts_with("plan:") && status == "ready")
            || (address.starts_with("discussion:") && status == "settled"))
}

pub use fgos_work_item::model::view::same_artifact;

/// The address a `claim` of a discussion acts on: the form the record holds the claim under, else the
/// directory form, `discussion:ds-<id>-<topic>`, when the record or a discussion directory names exactly one.
/// Any other address is itself.
fn resolved_address(root: &Path, caller: &AddCaller, address: &str) -> String {
    let Some(short) = short_address(address) else {
        return address.to_owned();
    };
    let view = view(root, &caller.writer).unwrap_or_default();
    if let Some(claimed) = view.claim_address(address) {
        return claimed.to_owned();
    }
    let listed = [main_root(root), root.to_path_buf()]
        .into_iter()
        .filter_map(|at| std::fs::read_dir(at.join("plans/discussions")).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .map(|dir| format!("discussion:{dir}"));
    let forms: BTreeSet<String> = view
        .artifacts
        .keys()
        .cloned()
        .chain(listed)
        .filter(|form| *form != short && same_artifact(form, &short))
        .collect();
    match forms.first() {
        Some(form) if forms.len() == 1 => form.clone(),
        _ => address.to_owned(),
    }
}

/// Whether this caller must hold the owner's approval. A head asks the workflows of the main checkout of `root`
/// (`workflow_laws::needs_owner`); a head call whose persona did not resolve (the host runs a head's call with
/// `FGOS_HEAD_ROLE` set) could be any head, so it always does. A caller that is no head never does.
pub(crate) fn needs_owner(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    caller: &AddCaller,
) -> bool {
    match caller.persona.as_str() {
        "agent" => std::env::var_os("FGOS_HEAD_ROLE").is_some_and(|role| !role.is_empty()),
        "reader" => false,
        persona => super::workflow_laws::needs_owner(&main_root(root), payload_root, persona),
    }
}

/// Whether this call carries the owner's own word: a person at a terminal (no agent process, no head behind the
/// call), or the caller that relays the owner.
fn owners_word(caller: &AddCaller) -> bool {
    relays_owner(caller)
        || (!caller.is_agent
            && caller.persona == "agent"
            && std::env::var_os("FGOS_HEAD_ROLE").is_none_or(|role| role.is_empty()))
}

/// Why row `id` cannot enter the workflow the owner's intent `word` leads to in the row's own domain and work type:
/// the workflow takes a settled discussion, which a bare row stands in for only with the heading a claim of the row
/// asks for. `None` when nothing is missing, or no route of that word can be read here (the router then refuses or
/// judges it). The one judgement for every entry, the door among them.
pub(super) fn intent_missing_input(
    main: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    id: &str,
    word: &str,
) -> Result<Option<String>, Refusal> {
    let view = view(main, "intent-input")?;
    let Some(item) = view.items.get(id) else {
        return Ok(None);
    };
    let domain = match item.domain.as_str() {
        "" => fgos_work_item::render::DEFAULT_DOMAIN,
        domain => domain,
    };
    let Ok((routes, catalog)) = super::workflow_laws::domain_routes(main, payload_root, domain)
    else {
        return Ok(None);
    };
    let takes_a_settled_discussion =
        fgos_workflow::definition::intent_for(&routes, &item.work_type, "item", "init")
            .and_then(|words| words.get(word))
            .and_then(Value::as_str)
            .is_some_and(|id| {
                catalog.iter().any(|entry| {
                    entry.id == id
                        && entry.workflow["runner"]["kind"] == "role"
                        && entry.workflow["input"]["artifact"] == "discussion"
                        && entry.workflow["input"]["status"] == "settled"
                })
            });
    if !takes_a_settled_discussion || has_done_when(main, id)? {
        return Ok(None);
    }
    Ok(Some(format!(
        "the owner's intent \"{word}\" needs the row's `{}` heading",
        ROW_INPUT.needs_heading.unwrap_or_default()
    )))
}

/// Whether the text of row `id` carries the heading a planner's claim of a row needs.
fn has_done_when(main: &Path, id: &str) -> Result<bool, Refusal> {
    let Some(heading) = ROW_INPUT.needs_heading else {
        return Ok(true);
    };
    Ok(row_body(main, "intent-input", id)?.is_some_and(|body| body_has_heading(&body, heading)))
}

/// When `address` last left an end state (a reopening), in epoch milliseconds: an approval asked before it is spent.
/// The folded view keeps no history, so the record's events are replayed one by one.
fn left_end_state_at(events: Vec<(u64, Event)>, address: &str) -> Option<i64> {
    let ended = |status: &str| {
        if address.starts_with("plan:") {
            matches!(status, "ready" | "running" | "done" | "withdrawn")
        } else {
            status == "settled"
        }
    };
    let mut view = View::default();
    let mut left = None;
    for (sequence, event) in events {
        let target = event.target();
        if !same_artifact(target, address) {
            view.apply_converging(sequence, &event);
            continue;
        }
        let status = |view: &View| view.artifacts.get(target).and_then(|a| a.status.clone());
        let was = status(&view);
        view.apply_converging(sequence, &event);
        if was.is_some_and(|s| ended(&s)) && status(&view).is_some_and(|s| !ended(&s)) {
            left = parse_rfc3339_millis(&event.envelope().at);
        }
    }
    left
}

/// A discussion directory's name without its `ds-<id>-`.
fn topic_of(dir: &str) -> String {
    fgos_supervision::portfolio::discussion_id(dir)
        .and_then(|id| dir.strip_prefix(&id)?.strip_prefix('-').map(str::to_owned))
        .unwrap_or_else(|| dir.to_owned())
}

// ---- the text an owner approves -----------------------------------------------------------------------------

/// Where a project keeps its discussions.
const DISCUSSIONS: &str = "plans/discussions";
/// The words that open the line of an approval question's `scope.allows` naming the text approved. The door writes it.
const APPROVED_MARKER: &str = "Approved text:";
/// Largest discussion file read from a commit.
const DISCUSSION_FILE_LIMIT: usize = 8 * 1024 * 1024;

/// The files of one discussion directory at a commit, by their path inside it.
type DiscussionFiles = BTreeMap<String, Vec<u8>>;

fn opened(at: &Path) -> Result<(fgos_git::GitDriver, fgos_git::RepoHandle), String> {
    fgos_git::GitDriver::open_at(at)
        .map_err(|e| e.cause)?
        .ok_or_else(|| "not a repository".to_owned())
}

/// Every path under `prefix` at `commit`, a directory's own entry left out.
fn paths_at(
    driver: &fgos_git::GitDriver,
    repo: &fgos_git::RepoHandle,
    commit: &fgos_git::Oid,
    prefix: &str,
) -> Result<Vec<Vec<u8>>, String> {
    let mut paths = Vec::new();
    let mut cursor = None;
    loop {
        let page = driver
            .list_tree(repo, commit, prefix.as_bytes(), cursor, 10_000)
            .map_err(|e| e.cause)?;
        let files = page
            .entries
            .into_iter()
            .filter(|entry| entry.kind != fgos_git::ObjectType::Tree);
        paths.extend(files.map(|entry| entry.path));
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => return Ok(paths),
        }
    }
}

fn discussion_files(
    driver: &fgos_git::GitDriver,
    repo: &fgos_git::RepoHandle,
    commit: &fgos_git::Oid,
    dir: &str,
) -> Result<DiscussionFiles, String> {
    let prefix = format!("{DISCUSSIONS}/{dir}/");
    let paths = paths_at(driver, repo, commit, &prefix)?;
    let mut files = DiscussionFiles::new();
    for chunk in paths.chunks(100) {
        let reads = driver
            .read_paths_at(repo, commit, chunk, DISCUSSION_FILE_LIMIT)
            .map_err(|e| e.cause)?;
        for (path, read) in chunk.iter().zip(reads) {
            let path = String::from_utf8_lossy(path);
            let PathValue::Blob(bytes) = read.value else {
                return Err(format!("{path} is no file that can be read"));
            };
            let name = path.strip_prefix(&prefix).unwrap_or(&path);
            files.insert(name.to_owned(), bytes);
        }
    }
    Ok(files)
}

/// `DISCUSSION.md` with what a status change rewrites blanked: the frontmatter's `status:` value and the first
/// `discussion:` marker of the body. Anything else on those lines stays, so it counts as a change.
fn without_status(bytes: &[u8]) -> Vec<u8> {
    let word = |value: &str| {
        let value = value.trim().trim_matches(['"', '\'']);
        !value.is_empty() && value.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
    };
    let (mut out, mut front, mut marked) = (Vec::new(), false, false);
    for (at, line) in bytes.split_inclusive(|b| *b == b'\n').enumerate() {
        let text = String::from_utf8_lossy(line);
        let text = text.trim_end_matches(['\n', '\r']);
        if text == "---" && (at == 0 || front) {
            front = at == 0;
        }
        let key = if front { "status:" } else { "discussion:" };
        if (front || !marked) && text.strip_prefix(key).is_some_and(word) {
            marked |= !front;
            out.extend_from_slice(key.as_bytes());
            out.push(b'\n');
        } else {
            out.extend_from_slice(line);
        }
    }
    out
}

/// `DISCUSSION.md` without the one log line that records the owner's `Approve` of question `id`:
/// `- <YYYY-MM-DD>, <id>, Approve`. `None` when it holds no such line.
fn without_approval_line(bytes: &[u8], id: &str) -> Option<Vec<u8>> {
    let tail = format!(", {id}, {APPROVE}");
    let is_line = |line: &[u8]| {
        std::str::from_utf8(line)
            .ok()
            .map(|text| text.trim_end_matches(['\n', '\r']))
            .and_then(|text| text.strip_prefix("- ")?.strip_suffix(&tail))
            .is_some_and(|date| {
                date.len() == 10
                    && date.bytes().enumerate().all(|(at, b)| match at {
                        4 | 7 => b == b'-',
                        _ => b.is_ascii_digit(),
                    })
            })
    };
    let lines: Vec<&[u8]> = bytes.split_inclusive(|b| *b == b'\n').collect();
    let found = lines.iter().position(|line| is_line(line))?;
    Some(
        lines
            .iter()
            .enumerate()
            .filter(|(at, _)| *at != found)
            .flat_map(|(_, line)| line.iter().copied())
            .collect(),
    )
}

/// The files as an approval compares them.
fn approvable(mut files: DiscussionFiles) -> DiscussionFiles {
    if let Some(text) = files.get_mut("DISCUSSION.md") {
        *text = without_status(text);
    }
    files
}

/// One digest of the directory: every path and its bytes, each preceded by its length.
fn text_digest(files: &DiscussionFiles) -> String {
    let mut hash = Sha256::new();
    for (name, bytes) in files {
        for part in [name.as_bytes(), bytes.as_slice()] {
            hash.update((part.len() as u64).to_be_bytes());
            hash.update(part);
        }
    }
    format!("sha256:{:x}", hash.finalize())
}

/// The digest the door wrote into a question's `scope.allows`, `None` for a question that carries none.
fn approved_digest(allows: &str) -> Option<&str> {
    let mut found = allows
        .lines()
        .filter_map(|line| line.strip_prefix(APPROVED_MARKER)?.strip_prefix(' '))
        .filter(|digest| {
            digest
                .strip_prefix("sha256:")
                .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        });
    found.next().filter(|_| found.next().is_none())
}

/// Why [`stamp_approved_text`] refused an ask.
// The test crates that mount the backlog door include this file without the ask door.
#[allow(dead_code)]
pub(super) enum AskedText {
    /// The asker wrote the line the door writes.
    Written(String),
    /// The text to approve cannot be named.
    Unnamed(String),
}

/// What `questions ask` does to its input before the question is recorded. A line of `parts.scope.allows` the asker
/// wrote in the door's own form is refused. An approval question about a discussion, asked from a linked worktree
/// `checkout`, gets the line naming the digest of that discussion's directory as the branch has it committed; a
/// directory with changes not saved is refused, since the owner would read other text than what can land.
#[allow(dead_code)]
pub(super) fn stamp_approved_text(checkout: &Path, input: &mut Value) -> Result<(), AskedText> {
    let word = |at: &str| {
        input
            .pointer(at)
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    let allows = word("/parts/scope/allows").to_owned();
    if allows.contains(APPROVED_MARKER) {
        return Err(AskedText::Written(format!(
            "the `{APPROVED_MARKER}` line is written by this door, never by the asker"
        )));
    }
    let linked = std::fs::metadata(checkout.join(".git")).is_ok_and(|m| m.is_file());
    if word("/stage") != APPROVAL_STAGE || allows.trim().is_empty() || !linked {
        return Ok(());
    }
    let Some((name, _)) = word("/ref")
        .strip_prefix("discussion:")
        .and_then(|rest| rest.split_once('#'))
    else {
        return Ok(());
    };
    let unnamed = AskedText::Unnamed;
    let dirs: Vec<String> = std::fs::read_dir(checkout.join(DISCUSSIONS))
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    let dir = match dirs.iter().find(|dir| *dir == name) {
        Some(dir) => dir,
        None => {
            let mut of_topic = dirs.iter().filter(|dir| topic_of(dir) == name);
            match (of_topic.next(), of_topic.next()) {
                (Some(dir), None) => dir,
                // The ref check refuses a discussion the checkout does not hold.
                (None, _) => return Ok(()),
                _ => {
                    return Err(unnamed(format!(
                        "several discussions have the topic {name}; name the directory in the ref"
                    )))
                }
            }
        }
    };
    let (driver, repo) = opened(checkout).map_err(unnamed)?;
    let head = driver
        .resolve_commit_ref(&repo, "HEAD")
        .map_err(|e| unnamed(e.cause))?
        .ok_or_else(|| unnamed("the checkout has no HEAD commit".to_owned()))?;
    let path = format!("{DISCUSSIONS}/{dir}/");
    let unsaved = unsaved_under(&driver, &repo, &path).map_err(unnamed)?;
    if !unsaved.is_empty() {
        return Err(unnamed(format!(
            "{} is not saved: save it, then ask",
            unsaved.join(", ")
        )));
    }
    let files = discussion_files(&driver, &repo, &head, dir).map_err(unnamed)?;
    if files.is_empty() {
        return Err(unnamed(format!("{path} is not saved: save it, then ask")));
    }
    let digest = text_digest(&approvable(files));
    input["parts"]["scope"]["allows"] =
        Value::from(format!("{allows}\n{APPROVED_MARKER} {digest}"));
    Ok(())
}

/// The changed and untracked paths of the checkout under the directory `prefix`.
fn unsaved_under(
    driver: &fgos_git::GitDriver,
    repo: &fgos_git::RepoHandle,
    prefix: &str,
) -> Result<Vec<String>, String> {
    let (mut found, mut cursor) = (Vec::new(), None);
    loop {
        let page = driver
            .status(
                repo,
                fgos_git::Untracked::Normal,
                fgos_git::Submodules::IgnoreDirty,
                fgos_git::Ignored::Excluded,
                cursor,
                1_000,
            )
            .map_err(|e| e.cause)?;
        for entry in page.entries {
            let path = String::from_utf8_lossy(&entry.path).into_owned();
            if path.starts_with(prefix) || (path.ends_with('/') && prefix.starts_with(&path)) {
                found.push(path);
            }
        }
        if page.complete {
            return Ok(found);
        }
        cursor = page.next_cursor;
    }
}

/// The trunk as one judgement of an approval reads it: the commit, and the discussion directories it holds.
struct Trunk {
    driver: fgos_git::GitDriver,
    repo: fgos_git::RepoHandle,
    tip: fgos_git::Oid,
    dirs: BTreeSet<String>,
}

fn read_trunk(main: &Path, writer: &str) -> Result<Trunk, String> {
    let (tip, _) = super::branch_refresh::trunk_commit(main, writer, Some(FETCH_BUDGET))?;
    let (driver, repo) = opened(main)?;
    let prefix = format!("{DISCUSSIONS}/");
    let dirs = paths_at(&driver, &repo, &tip, &prefix)?
        .iter()
        .filter_map(|path| {
            let path = String::from_utf8_lossy(path);
            Some(path.strip_prefix(&prefix)?.split_once('/')?.0.to_owned())
        })
        .collect();
    Ok(Trunk {
        driver,
        repo,
        tip,
        dirs,
    })
}

/// The refusal of a discussion the trunk does not hold; `what` names it.
fn not_landed(what: &str, trunk: &Trunk) -> String {
    format!(
        "{what} is not on the trunk (read at {}): land it first",
        trunk.tip.as_str()
    )
}

/// Passes when the directory of the discussion on the trunk is the one `question` approved, digest for digest, the
/// one log line that records the approval apart. Answers the approved and the landed commit.
fn check_landed_text(
    trunk: &Trunk,
    address: &str,
    names: &[String],
    question: &Question,
    approved: &str,
) -> Result<String, String> {
    let id = &question.asked.id;
    let commit = &question.asked.origin.commit;
    let Trunk {
        driver,
        repo,
        tip,
        dirs,
    } = trunk;
    let prefix = format!("{DISCUSSIONS}/");
    let dir = dirs
        .iter()
        .find(|dir| {
            same_artifact(&format!("discussion:{dir}"), address) || names.iter().any(|n| n == *dir)
        })
        .ok_or_else(|| not_landed(&format!("the discussion {id} approved"), trunk))?;
    let mut landed = approvable(discussion_files(driver, repo, tip, dir)?);
    let note = format!("approved {commit}, landed {}", tip.as_str());
    if text_digest(&landed) == approved {
        return Ok(note);
    }
    if let Some(text) = landed.get_mut("DISCUSSION.md") {
        if let Some(without) = without_approval_line(text, id) {
            *text = without;
            if text_digest(&landed) == approved {
                return Ok(note);
            }
        }
    }
    // The changed files are named from the approved commit, where this machine has it.
    let before = driver
        .resolve_commit_ref(repo, commit)
        .ok()
        .flatten()
        .and_then(|at| discussion_files(driver, repo, &at, dir).ok())
        .map(approvable)
        .filter(|files| text_digest(files) == approved);
    let changed = match before {
        Some(before) => {
            let files: BTreeSet<&String> = before.keys().chain(landed.keys()).collect();
            files
                .into_iter()
                .filter(|name| before.get(*name) != landed.get(*name))
                .map(|name| format!("{prefix}{dir}/{name}"))
                .collect::<Vec<_>>()
                .join(", ")
        }
        None => format!(
            "{prefix}{dir} (the file cannot be named: commit {commit} is not on this machine)"
        ),
    };
    Err(format!(
        "what is on the trunk differs from what {id} approved: {changed}; ask again"
    ))
}

/// The topic of the discussion `address` names, every name (directory, short id, topic) a question may refer to it
/// by, and whether any directory of it is known. The directories are those `trunk` holds and those the record names: a
/// discussion just made on a branch is on record before the trunk holds it. The main checkout's working tree, which
/// may lag the trunk, is read only when those two do not settle it: the trunk cannot be read, or neither knows the
/// discussion. A topic two directories share names neither.
fn discussion_names(
    main: &Path,
    address: &str,
    trunk: Option<&BTreeSet<String>>,
) -> (String, Vec<String>, bool) {
    let name = address.strip_prefix("discussion:").unwrap_or(address);
    let mut dirs: BTreeSet<String> = trunk.cloned().unwrap_or_default();
    // A record that cannot be read adds no name: the approval is then not found, and the write is refused.
    if let Ok(view) = view(main, "approval-names") {
        dirs.extend(
            view.artifacts
                .keys()
                .filter(|key| short_address(key).is_some_and(|short| short != **key))
                .filter_map(|key| key.strip_prefix("discussion:").map(str::to_owned)),
        );
    }
    let named = |dir: &String| same_artifact(&format!("discussion:{dir}"), address);
    if trunk.is_none() || !dirs.iter().any(named) {
        dirs.extend(
            std::fs::read_dir(main.join(DISCUSSIONS))
                .into_iter()
                .flatten()
                .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned())),
        );
    }
    let Some(dir) = dirs.iter().find(|dir| named(dir)) else {
        return (topic_of(name), vec![name.to_owned()], false);
    };
    let topic = topic_of(dir);
    let mut names = vec![name.to_owned(), dir.clone()];
    names.extend(fgos_supervision::portfolio::discussion_id(dir));
    if dirs.iter().filter(|d| topic_of(d) == topic).count() == 1 {
        names.push(topic.clone());
    }
    (topic, names, true)
}

/// The owner questions of the clone `main`, folded from their stream.
pub(super) fn owner_questions(main: &Path) -> Result<Fold, String> {
    let read = |e: fgos_identity::Refusal| format!("{}: {}", e.reason, e.detail);
    let log = StoreLogDoor
        .open_stream(main, "questions-reader", fgos_questions::record::STREAM)
        .map_err(read)?
        .ok_or("not in a repository")?;
    let (events, _) = log.read().map_err(read)?;
    let events: Vec<LoggedEvent> = events
        .into_iter()
        .map(|event| LoggedEvent {
            event_type: event.event_type,
            payload: event.payload,
        })
        .collect();
    Ok(fgos_questions::store::fold(&events))
}

/// The owner chose `Approve` on `question`, in person: not through an agent's or a shaper's record of the owner's
/// word, and not by free text or a default.
pub(super) fn approves(question: &Question) -> bool {
    let Some(answer) = &question.answer else {
        return false;
    };
    answer.by == "owner"
        && !matches!(answer.via.as_deref(), Some("agent" | "shaper"))
        && shown_options(&question.asked.parts.options)
            .iter()
            .find(|shown| answer.option.as_deref() == Some(shown.option.label.as_str()))
            .is_some_and(|shown| {
                shown_label(shown)
                    .split_once(". ")
                    .is_some_and(|(_, words)| words == APPROVE)
            })
}

/// The case frame the owner approves with a plan: the most each case of the plan may be opened with, and the lowest
/// rigor floor it may be opened at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RunFrame {
    pub dispatches: u64,
    pub mutating_dispatches: u64,
    /// The rigor floors a case may name: the approved one and every higher one.
    pub rigor_floors: Vec<String>,
}

/// The words that open the frame line of an approval question's `scope.allows`.
const FRAME_MARKER: &str = "Run frame:";

/// The frame line as the door reads it, with the rigor words it accepts.
fn frame_shape() -> String {
    format!(
        "{FRAME_MARKER} dispatches=<n>, mutatingDispatches=<n>, rigorFloor=<{}>",
        RIGOR_ORDER.join("|")
    )
}

/// Why the `Run frame:` line in the `scope.allows` of a question at `stage` about `reference` would be refused when
/// the approved plan is set `ready`; `None` for a line that reads, for no line, and for a question that approves no
/// plan.
pub(super) fn frame_line_problem(stage: &str, reference: &str, allows: &str) -> Option<String> {
    let read =
        stage == APPROVAL_STAGE && reference.starts_with("plan:") && allows.contains(FRAME_MARKER);
    (read && stated_frame(allows).is_none()).then(|| {
        format!(
            "a plan's approval states its run frame in exactly one `{}` line",
            frame_shape()
        )
    })
}

/// The frame a question's `scope.allows` asks the owner to allow: exactly one `Run frame:` line, naming the two
/// counts and the rigor floor once each and nothing else, ended by the line or by a `.` or `;`.
fn stated_frame(allows: &str) -> Option<RunFrame> {
    let mut parts = allows.split(FRAME_MARKER);
    let (_, rest, None) = (parts.next()?, parts.next()?, parts.next()) else {
        return None;
    };
    let line = rest.split(['\n', '.', ';']).next()?;
    let (mut dispatches, mut mutating, mut floor) = (None, None, None);
    for pair in line.split(',') {
        let (key, value) = pair.split_once('=')?;
        let (slot, value) = match (key.trim(), value.trim()) {
            ("dispatches", v) => (&mut dispatches, v),
            ("mutatingDispatches", v) => (&mut mutating, v),
            ("rigorFloor", v) => (&mut floor, v),
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    let count = |v: &str| {
        v.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| v.parse::<u64>().ok())
            .flatten()
    };
    let lowest = RIGOR_ORDER.iter().position(|r| Some(*r) == floor)?;
    Some(RunFrame {
        dispatches: count(dispatches?)?,
        mutating_dispatches: count(mutating?)?,
        rigor_floors: RIGOR_ORDER[lowest..]
            .iter()
            .map(|r| (*r).to_owned())
            .collect(),
    })
}

/// The approval questions about `address` that are not cancelled, newest first.
fn approval_questions<'a>(fold: &'a Fold, address: &str, names: &[String]) -> Vec<&'a Question> {
    let (kind, _) = address.split_once(':').unwrap_or_default();
    let mut found: Vec<&Question> = fold
        .questions()
        .filter(|q| q.asked.stage == APPROVAL_STAGE && q.state != State::Cancelled)
        .filter(|q| {
            let about = q.asked.origin.value.split('#').next().unwrap_or_default();
            about
                .split_once(':')
                .is_some_and(|(k, name)| k == kind && names.iter().any(|n| n == name))
        })
        .collect();
    found.sort_by_key(|q| std::cmp::Reverse(parse_rfc3339_millis(&q.asked.asked_at)));
    found
}

/// The discussions `holder` held when it took `row` and each one it claimed since, released ones included: the door
/// gives a discussion's claim back in the same write that ends it, so only the record's events still say whose it was.
/// Claiming again a row never released (a claim origin lost) keeps what was counted.
pub(super) fn discussions_claimed_since(
    main: &Path,
    row: &str,
    holder: &str,
    writer: &str,
) -> Result<Vec<String>, String> {
    let events = StoreItemLog::open_if_present(main, writer)
        .and_then(|log| log.map_or_else(|| Ok(Vec::new()), |log| log.read_since(0)))
        .map_err(|why| format!("{row}: {}", refusal_text(&why)))?;
    let mut live = std::collections::BTreeSet::<String>::new();
    let mut claimed = std::collections::BTreeSet::<String>::new();
    let mut row_held = false;
    for (_, event) in events {
        match event {
            Event::ArtifactClaimSet(claim) if claim.artifact == row => {
                if claim.holder != holder {
                    row_held = false;
                } else if !row_held {
                    row_held = true;
                    claimed = live.clone();
                }
            }
            Event::ArtifactClaimSet(claim)
                if claim.holder == holder && claim.artifact.starts_with("discussion:") =>
            {
                live.insert(claim.artifact.clone());
                if row_held {
                    claimed.insert(claim.artifact);
                }
            }
            Event::ArtifactClaimReleased(release) if release.holder == holder => {
                if release.artifact == row {
                    row_held = false;
                } else {
                    live.remove(&release.artifact);
                }
            }
            _ => {}
        }
    }
    Ok(claimed.into_iter().collect())
}

/// The discussions whose latest claim in the record is `holder`'s on `machine`, released ones included: the door gives
/// a claim back in the same write that settles or pauses a discussion, so only the record's events still say whose it
/// was.
// The test crates that mount the backlog door include this file without the heads that ask.
#[allow(dead_code)]
pub(super) fn discussions_last_claimed_by(
    main: &Path,
    holder: &str,
    machine: &str,
    writer: &str,
) -> Result<Vec<String>, String> {
    let events = StoreItemLog::open_if_present(main, writer)
        .and_then(|log| log.map_or_else(|| Ok(Vec::new()), |log| log.read_since(0)))
        .map_err(|why| format!("{holder}: {}", refusal_text(&why)))?;
    let mut last = std::collections::BTreeMap::<String, bool>::new();
    for (_, event) in events {
        if let Event::ArtifactClaimSet(claim) = event {
            if claim.artifact.starts_with("discussion:") {
                let mine = claim.holder == holder && claim.host == machine;
                last.insert(claim.artifact, mine);
            }
        }
    }
    Ok(last
        .into_iter()
        .filter_map(|(address, mine)| mine.then_some(address))
        .collect())
}

/// When `address` was last reopened, read from the record.
fn reopened_at(main: &Path, address: &str, writer: &str) -> Result<Option<i64>, String> {
    let events = StoreItemLog::open_if_present(main, writer)
        .and_then(|log| log.map_or_else(|| Ok(Vec::new()), |log| log.read_since(0)))
        .map_err(|why| format!("{address}: {}", refusal_text(&why)))?;
    Ok(left_end_state_at(events, address))
}

/// Whether an approval asked at `asked_at` is older than the last reopening.
fn spent(asked_at: &str, reopened: Option<i64>) -> bool {
    let asked = parse_rfc3339_millis(asked_at);
    reopened.is_some_and(|left| asked.is_none_or(|at| at <= left))
}

/// The case frame the owner last approved for the plan `dir`, with the question that carries it: the newest approval
/// question the owner answered `Approve` that states a frame, asked since the plan was last reopened. A question still
/// open, answered otherwise or recorded by an agent changes nothing, so asking for more never widens by itself.
pub(super) fn approved_frame(
    main: &Path,
    dir: &str,
    writer: &str,
) -> Result<Option<(String, RunFrame)>, String> {
    let address = format!("plan:{dir}");
    let fold = owner_questions(main)?;
    let reopened = reopened_at(main, &address, writer)?;
    Ok(approval_questions(&fold, &address, &[dir.to_owned()])
        .into_iter()
        .filter(|q| approves(q) && !spent(&q.asked.asked_at, reopened))
        .find_map(|q| {
            Some((
                q.asked.id.clone(),
                stated_frame(&q.asked.parts.scope.allows)?,
            ))
        }))
}

/// Passes when the newest approval question about `address` that is not cancelled was asked after the artifact last
/// left an end state and the owner approved it, and, with `frame`, that question states the case frame; else says
/// what to ask. A question about a discussion that names the digest of the approved text also asks that the trunk
/// holds that text, and answers the approved and the landed commit.
fn check_approval(
    main: &Path,
    address: &str,
    writer: &str,
    frame: bool,
) -> Result<Option<String>, String> {
    // One read of the trunk, and so one fetch, serves the names and the landed text.
    let trunk = address
        .starts_with("discussion:")
        .then(|| read_trunk(main, writer));
    let (reference, names, placed) = match address.strip_prefix("plan:") {
        Some(dir) => (address.to_owned(), vec![dir.to_owned()], true),
        None => {
            let read = trunk.as_ref().and_then(|read| read.as_ref().ok());
            let (topic, names, placed) =
                discussion_names(main, address, read.map(|read| &read.dirs));
            (format!("discussion:{topic}#Q<n>"), names, placed)
        }
    };
    let ask = format!(
        "ask the owner with `fgos questions ask` at stage `{APPROVAL_STAGE}`, ref `{reference}`, with an option \
         labelled `{APPROVE}`, and set the status after the owner chooses it"
    );
    let fold = owner_questions(main)
        .map_err(|why| format!("{address}: the question store cannot be read ({why}); {ask}"))?;
    let unapproved =
        |why: &str| -> Result<Option<String>, String> { Err(format!("{address}: {why}; {ask}")) };
    let Some(question) = approval_questions(&fold, address, &names)
        .into_iter()
        .next()
    else {
        // With no directory known, a question that names the topic cannot be told to be about this one.
        return match &trunk {
            Some(Ok(trunk)) if !placed => unapproved(&not_landed("the discussion", trunk)),
            _ => unapproved("no approval question asks about it"),
        };
    };
    let id = &question.asked.id;
    if !approves(question) {
        return unapproved(&format!(
            "the newest approval question, {id}, is not answered `{APPROVE}` by the owner"
        ));
    }
    if spent(
        &question.asked.asked_at,
        reopened_at(main, address, writer)?,
    ) {
        return unapproved(&format!(
            "{id} approved an earlier state, and the artifact was reopened since"
        ));
    }
    if frame && stated_frame(&question.asked.parts.scope.allows).is_none() {
        return unapproved(&format!(
            "{id} approves no run frame: its scope.allows needs exactly one `{}` line",
            frame_shape()
        ));
    }
    match (approved_digest(&question.asked.parts.scope.allows), trunk) {
        (Some(approved), Some(trunk)) => trunk
            .and_then(|trunk| check_landed_text(&trunk, address, &names, question, approved))
            .map(Some)
            .or_else(|why| unapproved(&why)),
        _ => Ok(None),
    }
}

/// Whether the plan file of the main checkout is a `lane: fast` plan, whose frame its admission approves.
fn fast_plan(main: &Path, dir: &str) -> bool {
    // The lane alone: a file whose status is outside the vocabulary is still a fast plan.
    let file = format!("plans/{dir}/plan.md");
    std::fs::read(main.join(&file))
        .ok()
        .and_then(|bytes| string_key_in(&file, &bytes, "lane"))
        .is_some_and(|lane| lane == "fast")
}

/// The checks a `set` into an end state passes before the write lock opens, so a refused one writes nothing. First
/// the owner's approval (`end-state-not-approved`, for a head [`needs_owner`] answers for; for a plan that is not
/// `lane: fast` the approval states the run frame). Then, for `set plan:<dir> --status
/// ready`, the coding pack judges the main checkout's plan as `ready` (the record holds the status, so its file may
/// still say `draft`): a plan that fails, or a pack that cannot answer, is refused `plan-contract-failed`. Any other
/// call, a phase address (`plan:<dir>#phase-<id>`) included, asks nothing (`None`). The second answer is what the
/// approval adds to the status's reason.
fn check_ready(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    call: &DoorCall,
    caller: &AddCaller,
) -> Result<(Option<PlanCheck>, Option<String>), AddRefusal> {
    let first = call
        .positional
        .first()
        .map(String::as_str)
        .unwrap_or_default();
    let status = call.status.as_deref().unwrap_or_default();
    if call.sub != "set" || !needs_approval(first, status) {
        return Ok((None, None));
    }
    let main = main_root(root);
    let mut approval = None;
    if needs_owner(&main, payload_root, caller) {
        let frame = first
            .strip_prefix("plan:")
            .is_some_and(|dir| !fast_plan(&main, dir));
        approval =
            check_approval(&main, first, &caller.writer, frame).map_err(|detail| AddRefusal {
                code: "end-state-not-approved".to_owned(),
                detail,
            })?;
    }
    let Some(dir) = first.strip_prefix("plan:") else {
        return Ok((None, approval));
    };
    let refused = |detail: String| AddRefusal {
        code: "plan-contract-failed".to_owned(),
        detail,
    };
    let plan = main.join("plans").join(dir);
    let file = format!("plans/{dir}/plan.md");
    match plan_check(
        &file,
        &[&plan.to_string_lossy(), "--as", "ready"],
        None,
        &main,
    )
    .map_err(refused)?
    {
        PlanCheck::Failed(errors) => {
            let mut detail = format!(
                "plans/{dir} fails the plan contract: {}",
                errors[..errors.len().min(NAMED_ERRORS)].join("; ")
            );
            if errors.len() > NAMED_ERRORS {
                detail.push_str(&format!(" (and {} more)", errors.len() - NAMED_ERRORS));
            }
            Err(refused(detail))
        }
        checked => Ok((Some(checked), approval)),
    }
}

/// The recorder of `backlog add`: opens the stream as the caller's session and runs the door's `add` under the record
/// lock. `payload_root` names the active release, whose domains a
/// project without its own falls back to.
pub fn record_row(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    row: &NewBacklogRow,
    caller: &AddCaller,
) -> Result<Value, AddRefusal> {
    with_door(root, payload_root, caller, true, None, |door, _| {
        door.add(
            &NewRow {
                id: row.id.clone(),
                title: row.title.clone(),
                priority: row.priority.clone(),
                area: row.area.clone(),
                domain: DEFAULT_DOMAIN.to_owned(),
                work_type: row
                    .work_type
                    .clone()
                    .unwrap_or_else(|| ADD_WORK_TYPE.to_owned()),
                path: row.path.clone(),
                prose: row.prose.clone(),
                discovered_from: row.discovered_from.clone(),
                value: row.value.clone(),
            },
            &WriteOpts::default(),
        )
    })
}

/// What the backlog add use case reaches on this machine: the record's write lock, this recorder, and the
/// near-duplicate search over the machine's embedding model. `fgos backlog add` and the discovered-work port share it.
pub fn add_env(payload_root: fn() -> Result<PathBuf, String>) -> BacklogAddEnv {
    BacklogAddEnv {
        hold: std::sync::Arc::new(hold_add),
        record: std::sync::Arc::new(move |root, row, caller| {
            record_row(root, payload_root, row, caller)
        }),
        near: model_search(RowSearch {
            model_dir: fgos_holder_lock::state_root::model_root(),
            embedder: fgos_agent_context_engine::store::EmbedderChoice::Model,
        }),
        recorded: std::sync::Arc::new(recorded_rows),
    }
}

// ---- the text of a row ----------------------------------------------------------------------------------------

/// The rows of the record of the clone `root` is in, each with its file form when the record holds its text.
pub fn recorded_rows(root: &Path) -> Result<Recorded, String> {
    let read = |why: Refusal| refusal_text(&why);
    let Some(log) = StoreItemLog::open_if_present(root, "backlog-search").map_err(read)? else {
        return Ok(Recorded::default());
    };
    let view = log.view().map_err(read)?;
    let texts = log.text_rows().map_err(read)?;
    let plans = view
        .artifacts
        .iter()
        .filter(|(address, _)| address.starts_with("plan:") && !address.contains('#'))
        .filter_map(|(address, plan)| Some((address.clone(), plan.status.clone()?)))
        .collect();
    let rows = view
        .items
        .values()
        .map(|item| RecordedRow {
            id: item.id.clone(),
            title: item.title.clone(),
            area: item.area.clone(),
            closed: matches!(item.status.as_str(), "done" | "wontfix"),
            text: texts
                .get(&item.id)
                .filter(|row| row.has_text())
                .and_then(|row| render_item(&view, &item.id, &join_body(&row.text())).ok())
                .map(|rendered| rendered.text.into_bytes()),
        })
        .collect();
    Ok(Recorded { rows, plans })
}

/// The row files of the main checkout, tracked and pending (a pending one stands in for a tracked one at its path);
/// with `only`, the files of that row.
fn row_sources(main: &Path, only: Option<&str>) -> Result<Vec<RowSource>, Refusal> {
    let unreadable = |detail: String| Refusal::new("input-invalid").with("detail", detail);
    let wanted = |name: &str| {
        name.ends_with(".md")
            && !name.starts_with('.')
            && only.is_none_or(|id| {
                name.strip_prefix(id)
                    .is_some_and(|rest| rest.starts_with('-') || rest == ".md")
            })
    };
    let mut files: BTreeMap<String, Result<String, String>> = BTreeMap::new();
    for dir in ROW_DIRS {
        let listing = match std::fs::read_dir(main.join(dir)) {
            Ok(listing) => listing,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(unreadable(format!("cannot list {dir}: {e}"))),
        };
        for entry in listing {
            let entry = entry.map_err(|e| unreadable(format!("cannot list {dir}: {e}")))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if wanted(&name) {
                let text = std::fs::read_to_string(entry.path())
                    .map_err(|e| format!("the file cannot be read: {e}"));
                files.insert(format!("{dir}{name}"), text);
            }
        }
    }
    for file in PendingFileStore::under(main).list().map_err(unreadable)? {
        let in_rows = ROW_DIRS
            .iter()
            .any(|dir| file.path.strip_prefix(dir).is_some_and(wanted));
        if in_rows {
            let text = String::from_utf8(file.bytes)
                .map_err(|_| "the pending file is not UTF-8".to_owned());
            files.insert(file.path, text);
        }
    }
    Ok(files
        .into_iter()
        .filter_map(|(path, text)| row_source(path, text))
        // A legacy id with dashes also prefixes longer ids' files: the id the file names decides.
        .filter(|row| only.is_none_or(|id| row.id.as_deref().is_none_or(|held| held == id)))
        .collect())
}

/// What opens the line a print writes into a row file it could not write whole. The line is the print's own, no part
/// of the row's text.
pub(super) const PRINT_WARNING: &str = "> fgos print: ";

/// `body` without the warning line a print put above it, and whether it had one.
pub(super) fn without_print_warning(body: &str) -> (&str, bool) {
    body.strip_prefix('\n')
        .and_then(|rest| rest.strip_prefix(PRINT_WARNING))
        .and_then(|rest| rest.split_once('\n'))
        .map_or((body, false), |(_, rest)| (rest, true))
}

/// One row file as the copy reads it; `None` for a file that holds only a print's warning, which is no row text.
pub(super) fn row_source(path: String, text: Result<String, String>) -> Option<RowSource> {
    let id = text.as_deref().ok().and_then(id_of_file);
    let body = text.and_then(|text| {
        split_frontmatter(&text)
            .map(|(_, body)| body.to_owned())
            .ok_or_else(|| "the file has no frontmatter".to_owned())
    });
    let body = match body {
        Ok(body) => {
            let (rest, warned) = without_print_warning(&body);
            if warned && rest.trim().is_empty() {
                return None;
            }
            Ok(rest.to_owned())
        }
        why => why,
    };
    Some(RowSource { id, path, body })
}

/// The view and the row texts a print renders from. Unlike the land-time index, a record that cannot be read refuses:
/// a print of an empty view would leave every file behind.
pub(super) fn print_record(
    main: &Path,
    writer: &str,
) -> Result<(View, BTreeMap<String, TextRow>), String> {
    let read = |why: Refusal| refusal_text(&why);
    let log = StoreItemLog::open_if_present(main, writer)
        .map_err(read)?
        .ok_or_else(|| "not in a repository".to_owned())?;
    Ok((log.view().map_err(read)?, log.text_rows().map_err(read)?))
}

/// What the one-time copy would answer for `files` (`import --text --check`), writing nothing.
pub(super) fn check_copy(
    main: &Path,
    caller: &AddCaller,
    files: &[RowSource],
) -> Result<Value, String> {
    // The copy judges text only: no domain of the shipped registry is asked for.
    fn no_payload() -> Result<PathBuf, String> {
        Err("a check of the copy reads no release".to_owned())
    }
    with_door(main, no_payload, caller, false, None, |door, _| {
        door.copy_rows(files, true)
    })
    .map_err(|why| why.detail)
}

/// The body of the one row file of `id`; `None` when it has no file, `row-file-broken` when the file cannot be read
/// as one row's.
fn row_file_body(main: &Path, id: &str) -> Result<Option<String>, Refusal> {
    let broken = |detail: String| {
        Refusal::new("row-file-broken")
            .with("id", id)
            .with("detail", detail)
    };
    let mut found = row_sources(main, Some(id))?;
    if found.len() > 1 {
        let paths: Vec<&str> = found.iter().map(|row| row.path.as_str()).collect();
        return Err(broken(format!("the row is in {}", paths.join(" and "))));
    }
    found.pop().map(|row| row.body.map_err(broken)).transpose()
}

/// The body of row `id` as a decision reads it: the record's text, and for a row not copied yet the body of its file
/// under the notes appended since. `None` when neither holds the row.
pub fn row_body(main: &Path, writer: &str, id: &str) -> Result<Option<String>, Refusal> {
    let row = match StoreItemLog::open_if_present(main, writer)? {
        Some(log) => log.text_row(id)?,
        None => TextRow::default(),
    };
    if row.has_text() {
        return Ok(Some(join_body(&row.text())));
    }
    Ok(row_file_body(main, id)?.map(|body| match row.all_notes() {
        Some(notes) => format!("{body}\n{notes}\n"),
        None => body,
    }))
}

/// The text of row `id` as `show` prints it, with where it was read from: the record, or for a row not copied yet its
/// file under the notes appended since.
fn shown_text(door: &Door<'_>, main: &Path, id: &str) -> Result<(TextRow, &'static str), Refusal> {
    let mut row = door.log.text_row(id)?;
    if row.has_text() {
        return Ok((row, "record"));
    }
    let Some(text) = row_file_body(main, id)?.as_deref().and_then(text_of_body) else {
        return Ok((row, "record"));
    };
    row.why = text.why;
    row.done_when = text.done_when;
    row.notes = text.notes;
    Ok((row, "file"))
}

/// Adds the text of row `id` to what `show` answers; with `--section`, answers that section alone.
fn show_text(
    door: &Door<'_>,
    main: &Path,
    id: &str,
    call: &DoorCall,
    out: &mut Value,
) -> Result<(), Refusal> {
    let (row, source) = match shown_text(door, main, id) {
        Ok(read) => read,
        // The facts still read when an uncopied row's file does not; asking for the text alone is refused.
        Err(why) if call.section.is_none() && why.code == "row-file-broken" => {
            out["textError"] = Value::from(refusal_text(&why));
            return Ok(());
        }
        Err(why) => return Err(why),
    };
    let asked: Vec<Section> = match call.section {
        Some(section) => vec![section],
        None => Section::ALL.to_vec(),
    };
    let lost: Vec<&NotApplied> = row
        .not_applied
        .iter()
        .filter(|lost| asked.contains(&lost.section))
        .collect();
    if let Some(section) = call.section {
        *out = serde_json::json!({
            "id": id,
            "version": out["version"],
            "section": section_word(section),
            "text": row.section(section),
        });
    } else {
        out["text"] = serde_json::to_value(row.text()).unwrap_or(Value::Null);
    }
    out["textSource"] = Value::from(source);
    if !lost.is_empty() {
        // A change that lost to another write: it is not in the text, and is written again from here.
        out["notApplied"] = serde_json::to_value(lost).unwrap_or(Value::Null);
    }
    if call.history {
        let events = door.log.read_since(0)?;
        let past: serde_json::Map<String, Value> = asked
            .into_iter()
            .map(|section| {
                let past = history(events.iter().map(|(_, e)| e), id, section);
                let past = serde_json::to_value(past).unwrap_or(Value::Null);
                (section_word(section).to_owned(), past)
            })
            .collect();
        out["history"] = Value::Object(past);
    }
    Ok(())
}

/// The text command of a `set` call, from its flag and the bytes on stdin.
fn text_write(op: TextOp, stdin: Option<&[u8]>) -> Result<TextWrite, Refusal> {
    let invalid = |detail: &str| Refusal::new("input-invalid").with("detail", detail);
    let text = stdin.ok_or_else(|| invalid("the text is read from stdin, and stdin was empty"))?;
    let text = std::str::from_utf8(text).map_err(|_| invalid("the text is not UTF-8"))?;
    Ok(match op {
        TextOp::AppendNote => TextWrite::Append(text.to_owned()),
        TextOp::Rewrite(section) => TextWrite::Rewrite {
            section,
            text: text.to_owned(),
        },
        TextOp::Replace(section) => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Sentence {
                old: String,
                new: String,
            }
            let Sentence { old, new } = serde_json::from_str(text).map_err(|_| {
                invalid("--replace reads {\"old\": \"...\", \"new\": \"...\"} from stdin")
            })?;
            TextWrite::Replace { section, old, new }
        }
    })
}

/// How long a write waits for another session's write to finish. Holds are short, so the door queues rather than
/// refuses; the bound stays under what a head's client waits for.
const WRITE_WAIT_MS: u64 = 30_000;

/// The clone's main checkout: the root its pending files, its Store and its lock directory belong to.
fn main_root(root: &Path) -> PathBuf {
    fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf())
}

/// Takes the registry mutex `name` of the clone `root` through the registry's `LockScope`, never a lock of this
/// file's own; the scope refuses a second hold, so a section takes it once.
fn hold(
    root: &Path,
    name: &str,
    key: Option<&str>,
) -> Result<fgos_holder_lock::LockScope<'static>, Refusal> {
    let busy = |detail: String| Refusal::new("lock-busy").with("detail", detail);
    let mut scope =
        fgos_holder_lock::LockScope::seeded(Vec::new()).map_err(|e| busy(e.to_string()))?;
    let mut params = std::collections::BTreeMap::from([(
        "fgosDir".to_owned(),
        main_root(root).join(".fgos").to_string_lossy().into_owned(),
    )]);
    if let Some(key) = key {
        // An artifact address is not a file name on every platform.
        let plain = |c: char| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '-'
            }
        };
        params.insert("key".to_owned(), key.chars().map(plain).collect());
    }
    scope
        .acquire(name, &params, fgos_holder_lock::Wait::Ms(WRITE_WAIT_MS))
        .map_err(|e| busy(e.to_string()))?;
    Ok(scope)
}

/// Holds the repository's work-item record lock for one write: the read, the checks and the append of a write run as
/// one critical section, so two sessions never both pass the same base-version or key check. (The fold settles the
/// same race across machines.) Nothing that waits on git, the network or a merge slot runs under it.
fn serialize_write(root: &Path) -> Result<fgos_holder_lock::LockScope<'static>, Refusal> {
    hold(root, "work-item-record", None)
}

/// The record lock of one call, which a claim verb gives up while a ref or a presence record crosses the network.
struct RecordHold {
    root: PathBuf,
    scope: std::cell::RefCell<Option<fgos_holder_lock::LockScope<'static>>>,
}

impl RecordHold {
    /// Runs `effect` without the record lock and takes it again before answering. The write lock of the artifact
    /// (`work-item-effect`) still keeps other claim verbs of it out meanwhile.
    fn released<T>(&self, effect: impl FnOnce() -> Result<T, Refusal>) -> Result<T, Refusal> {
        self.scope.borrow_mut().take();
        let out = effect();
        // The effect may already be real on origin, so its record is worth more than one wait.
        let mut again = serialize_write(&self.root);
        for _ in 0..3 {
            if again.is_ok() {
                break;
            }
            again = serialize_write(&self.root);
        }
        *self.scope.borrow_mut() = Some(again?);
        out
    }
}

/// The claim refs as a door under the record lock reaches them: every call runs without the lock.
struct YieldingClaims<'a, 'h> {
    refs: GitClaims<'h>,
    record: &'a RecordHold,
}

impl ClaimRef for YieldingClaims<'_, '_> {
    fn create(
        &self,
        artifact: &str,
        holder: &str,
        host: &str,
        base: &str,
    ) -> Result<ClaimHolder, Refusal> {
        self.record
            .released(|| self.refs.create(artifact, holder, host, base))
    }
    fn advance(&self, artifact: &str, holder: &str, base: &str) -> Result<ClaimHolder, Refusal> {
        self.record
            .released(|| self.refs.advance(artifact, holder, base))
    }
    fn read_holder(&self, artifact: &str) -> Result<Option<ClaimHolder>, Refusal> {
        self.record.released(|| self.refs.read_holder(artifact))
    }
    fn delete(&self, artifact: &str, holder: &str) -> Result<(), Refusal> {
        self.record.released(|| self.refs.delete(artifact, holder))
    }
    fn handoff(&self, artifact: &str, holder: &str, to: &str) -> Result<ClaimHolder, Refusal> {
        self.record
            .released(|| self.refs.handoff(artifact, holder, to))
    }
    fn take_over(
        &self,
        artifact: &str,
        holder: &str,
        seen: &ClaimHolder,
    ) -> Result<ClaimHolder, Refusal> {
        self.record
            .released(|| self.refs.take_over(artifact, holder, seen))
    }
}

/// The mutex `backlog add` takes around its near-duplicate search and its record step together, so two adds of one
/// idea never both pass the search while other writes go on.
pub fn hold_add(root: &Path) -> Result<Box<dyn std::any::Any>, AddRefusal> {
    guard(hold(root, "work-item-effect", Some("add")))
}

fn guard(
    held: Result<fgos_holder_lock::LockScope<'static>, Refusal>,
) -> Result<Box<dyn std::any::Any>, AddRefusal> {
    held.map(|scope| Box::new(scope) as Box<dyn std::any::Any>)
        .map_err(|refusal| AddRefusal {
            code: refusal.code.clone(),
            detail: refusal_text(&refusal),
        })
}

/// Holds the write lock of the clone `root` until the returned guard drops, for a proof that a verb waits on it.
#[allow(dead_code)]
pub fn hold_write(root: &Path) -> Result<Box<dyn std::any::Any>, AddRefusal> {
    guard(serialize_write(root))
}

/// Builds the door of the clone `root` as `caller` and runs `serve` on it; a refusal of the crate is answered as the
/// verb's refusal with its code and text. A `write` runs under the record lock; a door that passes `false` only
/// reads. `claim` names the machine state root and the artifact of a verb that may move a claim ref: it takes the
/// artifact's own mutex first and gives the record lock up around every ref call. `payload_root` is resolved only when the project's own registry
/// does not answer the asked domain, so a verb that needs no shipped domain never resolves the release.
fn with_door(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    caller: &AddCaller,
    write: bool,
    claim: Option<(&Path, &str)>,
    serve: impl FnOnce(&Door, Option<&RecordHold>) -> Result<Value, Refusal>,
) -> Result<Value, AddRefusal> {
    let refuse = |refusal: Refusal| AddRefusal {
        code: refusal.code.clone(),
        detail: refusal_text(&refusal),
    };
    let effect = claim
        .map(|(_, artifact)| hold(root, "work-item-effect", Some(artifact)))
        .transpose()
        .map_err(refuse)?;
    // The refs are opened before the record lock: opening them already asks git.
    let refs = claim
        .map(|(state, _)| GitClaims::open(root, state, &caller.machine, &caller.writer))
        .transpose()
        .map_err(refuse)?;
    let record = RecordHold {
        root: root.to_path_buf(),
        scope: std::cell::RefCell::new(
            write
                .then(|| serialize_write(root))
                .transpose()
                .map_err(refuse)?,
        ),
    };
    let log = StoreItemLog::open(root, &caller.writer).map_err(refuse)?;
    let who = Resolved(CallerInfo {
        handle: caller.handle.clone(),
        roles: vec![caller.persona.clone()],
        machine: caller.machine.clone(),
        is_agent: caller.is_agent,
    });
    let pending = PendingFileStore::under(&main_root(root));
    let registry = ProjectRegistry {
        own: CompiledRegistry {
            root: root.to_path_buf(),
        },
        shipped: OnceLock::new(),
        payload_root,
    };
    let claims = refs.map(|refs| YieldingClaims {
        refs: refs.with_handle(&caller.handle).with_held_lock(
            effect
                .as_ref()
                .and_then(|scope| scope.handle("work-item-effect"))
                .expect("claim writes hold the artifact mutex"),
        ),
        record: &record,
    });
    let claims: &dyn ClaimRef = claims
        .as_ref()
        .map_or(&NoClaims as &dyn ClaimRef, |claims| claims);
    let door = Door {
        log: &log,
        caller: &who,
        registry: &registry,
        clock: &SystemClock,
        claims,
        pending: &pending,
    };
    serve(&door, claim.map(|_| &record)).map_err(refuse)
}

/// Every artifact fact (plan, phase, discussion: status and claim) of the view, keyed by address, in one fold of the
/// stream. The supervision's readers of plan and discussion status take it through the door's view, never from a
/// file's frontmatter.
pub fn read_artifacts(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    caller: &AddCaller,
) -> Result<Value, AddRefusal> {
    with_door(root, payload_root, caller, false, None, |door, _| {
        Ok(serde_json::to_value(&door.view()?.artifacts).unwrap_or(Value::Null))
    })
}

/// The ids of every row the work-item record of the clone `dir` is in holds, in one fold of the stream; none when
/// `dir` is in no repository. For a reader outside the door that only asks whether an id names a row.
pub fn row_ids(dir: &Path, reader: &str) -> Result<BTreeSet<String>, Refusal> {
    Ok(view(dir, reader)?.items.into_keys().collect())
}

/// The whole view of the work-item record of the clone `dir` is in, in one fold of the stream; the empty view when
/// `dir` is in no repository. For a reader outside the door that reads many rows at once (the supervision's pull).
pub fn view(dir: &Path, reader: &str) -> Result<View, Refusal> {
    let Some(log) = StoreItemLog::open_if_present(dir, reader)? else {
        return Ok(View::default());
    };
    Ok(View::fold_converging(log.read_since(0)?))
}

/// The facts of row `id` in the work-item record of the clone `dir` is in, as the record folds them; `None` when it
/// holds no such row or `dir` is in no repository. For a reader outside the door that reads one row.
pub fn row(dir: &Path, reader: &str, id: &str) -> Result<Option<Value>, Refusal> {
    Ok(view(dir, reader)?
        .items
        .get(id)
        .map(|item| serde_json::to_value(item).unwrap_or(Value::Null)))
}

// ---- the plan on the trunk ----------------------------------------------------------------------------------

/// How long a close waits for origin before it reads the last fetched tip.
const FETCH_BUDGET: Duration = Duration::from_secs(20);
/// Largest plan or row file read from the trunk.
const TIP_FILE_LIMIT: usize = 4 * 1024 * 1024;
/// Where a row's file lives: open, or archived once closed.
const ROW_DIRS: [&str; 2] = ["plans/backlog/", "plans/backlog-archive/"];

/// What a close reads of a plan: the rows it closes, and, when the tip read is not origin's current one, what was
/// read instead.
struct PlanAtTip {
    cited: Vec<CitedRow>,
    note: Option<String>,
}

/// The rows the plan `dir` cites under `source` and does not list under `keepOpen`, as its `plan.md` says at origin's
/// trunk tip (the last fetched one when origin cannot be reached). The working files of no checkout are read.
fn plan_at_tip(main: &Path, writer: &str, dir: &str) -> Result<PlanAtTip, Refusal> {
    let unreadable = |detail: String| Refusal::new("trunk-unreadable").with("detail", detail);
    let (tip, note) = super::branch_refresh::trunk_commit(main, writer, Some(FETCH_BUDGET))
        .map_err(unreadable)?;
    let (driver, repo) = fgos_git::GitDriver::open_at(main)
        .map_err(|e| unreadable(e.cause))?
        .ok_or_else(|| unreadable("not a repository".to_owned()))?;
    let read = |path: &str| -> Result<Option<Vec<u8>>, Refusal> {
        let mut read = driver
            .read_paths_at(&repo, &tip, &[path.as_bytes().to_vec()], TIP_FILE_LIMIT)
            .map_err(|e| unreadable(e.cause))?;
        match read.pop().map(|r| r.value) {
            Some(PathValue::Blob(bytes)) => Ok(Some(bytes)),
            Some(PathValue::Error(e)) => Err(unreadable(e.cause)),
            _ => Ok(None),
        }
    };
    let file = format!("plans/{dir}/plan.md");
    let bytes = read(&file)?.ok_or_else(|| {
        Refusal::new("plan-not-on-trunk")
            .with("path", file.clone())
            .with("tip", tip.as_str())
    })?;
    let of_file = |refusal: Refusal, detail: String| {
        refusal.with("path", file.clone()).with("detail", detail)
    };
    let bad_source = |why| of_file(Refusal::new("plan-source-invalid"), why);
    let bad_keep_open = |why| of_file(Refusal::new("plan-keep-open-invalid"), why);
    let front = frontmatter_entries(&file, &bytes).map_err(bad_source)?;
    let source = string_list(&front, "source").map_err(bad_source)?;
    let keep_open = string_list(&front, "keepOpen").map_err(bad_keep_open)?;
    for kept in &keep_open {
        let why = match classify_backlog_ref(kept) {
            BacklogRef::Invalid | BacklogRef::NotBacklog => "is not a backlog id",
            _ if !source.contains(kept) => "is not in this plan's source",
            _ => continue,
        };
        return Err(bad_keep_open(format!("keepOpen entry '{kept}' {why}")));
    }
    // A `p-` entry that is neither minted nor a legacy shape is a typo, not a source to skip. Entries that are not
    // backlog references (discussion paths, other ids) stay as they are.
    let mut ids: BTreeMap<String, bool> = BTreeMap::new();
    for entry in source.into_iter().filter(|e| !keep_open.contains(e)) {
        match classify_backlog_ref(&entry) {
            BacklogRef::Invalid => {
                return Err(bad_source(format!("source '{entry}' is not a backlog id")))
            }
            BacklogRef::Minted => drop(ids.insert(entry, true)),
            BacklogRef::Legacy => drop(ids.insert(entry, false)),
            BacklogRef::NotBacklog => {}
        }
    }
    let mut row_files: Vec<String> = Vec::new();
    for prefix in ROW_DIRS.iter().filter(|_| !ids.is_empty()) {
        let mut cursor = None;
        loop {
            let page = driver
                .list_tree(&repo, &tip, prefix.as_bytes(), cursor, 10_000)
                .map_err(|e| unreadable(e.cause))?;
            row_files.extend(
                page.entries
                    .into_iter()
                    .filter_map(|e| String::from_utf8(e.path).ok()),
            );
            match page.next_cursor {
                Some(next) if !page.complete => cursor = Some(next),
                _ => break,
            }
        }
    }
    let mut cited = Vec::new();
    for (id, minted) in ids {
        let mut file = None;
        for path in &row_files {
            let name = path.rsplit('/').next().unwrap_or_default();
            // A legacy id with dashes also prefixes longer ids' files: the frontmatter id decides.
            if name.starts_with(&format!("{id}-"))
                && read(path)?.is_some_and(|b| string_key_in(path, &b, "id").as_ref() == Some(&id))
            {
                file = Some(path.clone());
                break;
            }
        }
        cited.push(CitedRow { id, minted, file });
    }
    Ok(PlanAtTip { cited, note })
}

/// A frontmatter list of strings; an absent or null key is empty.
fn string_list(
    entries: &[(String, fgos_yaml_doc::Value)],
    key: &str,
) -> Result<Vec<String>, String> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(fgos_yaml_doc::Value::Seq(items)) => items
            .iter()
            .map(|v| match v {
                fgos_yaml_doc::Value::Str(s) => Ok(s.clone()),
                _ => Err(format!("{key} holds an entry that is not a string")),
            })
            .collect(),
        None | Some(fgos_yaml_doc::Value::Null) => Ok(Vec::new()),
        Some(_) => Err(format!("{key} is not a list")),
    }
}

// ---- what phase 5 of the backlog-view plan reaches the record through ------------------------------------------

/// Records a widen of a plan's footprint, or withdraws paths of earlier ones. `base` is the plan's version the
/// caller judged the widen on: a plan that moved since refuses `stale-base-version`; `None` takes the current one.
#[allow(dead_code)]
pub fn record_widen(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    caller: &AddCaller,
    address: &str,
    widen: Widen,
    base: Option<String>,
) -> Result<Value, AddRefusal> {
    with_door(root, payload_root, caller, true, None, |door, _| {
        door.set_widen(address, widen, &WriteOpts { base, key: None })
    })
}

/// The widens of a plan that stand: added and not withdrawn since.
#[allow(dead_code)]
pub fn live_widens(dir: &Path, reader: &str, address: &str) -> Result<Vec<LiveWiden>, Refusal> {
    Ok(view(dir, reader)?
        .artifacts
        .get(address)
        .map(|a| a.widens.clone())
        .unwrap_or_default())
}

/// The rows the plan `dir` cites that the record still holds open, for a plan the record calls `done`; none for any
/// other plan.
#[allow(dead_code)]
pub fn rows_left_open(root: &Path, reader: &str, dir: &str) -> Result<Vec<String>, Refusal> {
    let main = main_root(root);
    let view = view(&main, reader)?;
    let status = view
        .artifacts
        .get(&format!("plan:{dir}"))
        .and_then(|a| a.status.as_deref());
    if status != Some("done") {
        return Ok(Vec::new());
    }
    Ok(open_rows(&view, &plan_at_tip(&main, reader, dir)?.cited))
}

/// Closes one row [`rows_left_open`] listed for the `done` plan `dir`, through the plan's own close. That list, read
/// at origin's tip, is the evidence: no checkout's `plan.md` is read.
pub fn close_row_left_open(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    caller: &AddCaller,
    dir: &str,
    row: &str,
) -> Result<(), AddRefusal> {
    let address = format!("plan:{dir}");
    let cited = [CitedRow {
        id: row.to_owned(),
        minted: true,
        file: None,
    }];
    with_door(root, payload_root, caller, true, None, |door, _| {
        door.close_rows_of_done_plan(&address, &cited)
    })
    .map(drop)
}

/// The id a rendered item file names in its frontmatter.
pub(super) fn id_of_file(text: &str) -> Option<String> {
    let body = text.strip_prefix("---\n")?;
    let front = body.split("\n---").next()?;
    front.lines().find_map(|line| {
        let id = line
            .strip_prefix("id:")?
            .trim()
            .trim_matches(|c| c == '"' || c == '\'');
        (!id.is_empty()).then(|| id.to_owned())
    })
}

/// The file `import` reads is read before the door opens, so an unreadable path writes nothing.
fn read_import_file(
    root: &Path,
    call: &DoorCall,
    input_error: impl Fn(String) -> AddRefusal,
) -> Result<Option<String>, AddRefusal> {
    if call.sub != "import" || call.text_copy {
        return Ok(None);
    }
    let first = call
        .positional
        .first()
        .map(String::as_str)
        .unwrap_or_default();
    let path = if Path::new(first).is_absolute() {
        PathBuf::from(first)
    } else {
        root.join(first)
    };
    std::fs::read_to_string(&path)
        .map(Some)
        .map_err(|e| input_error(format!("cannot read {}: {e}", path.display())))
}

/// The text of every open row the record holds: its title and the body of its file under `plans/backlog` (the
/// frontmatter is left out: its links are edges already). A row with no file reads as its title alone.
pub fn row_texts(
    root: &Path,
    view: &fgos_work_item::model::view::View,
) -> BTreeMap<String, String> {
    let mut texts: BTreeMap<String, String> = view
        .items
        .values()
        .map(|item| (item.id.clone(), item.title.clone()))
        .collect();
    let recorded = StoreItemLog::open_if_present(root, "backlog-suggest")
        .and_then(|log| log.map_or_else(|| Ok(BTreeMap::new()), |log| log.text_rows()))
        .unwrap_or_default();
    for (id, row) in recorded.iter().filter(|(_, row)| row.has_text()) {
        if let Some(text) = texts.get_mut(id) {
            text.push('\n');
            text.push_str(&join_body(&row.text()));
        }
    }
    let Ok(listing) = std::fs::read_dir(root.join("plans/backlog")) else {
        return texts;
    };
    for entry in listing.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let id = name.splitn(3, '-').take(2).collect::<Vec<_>>().join("-");
        if recorded.get(&id).is_some_and(TextRow::has_text) {
            continue;
        }
        let Some(text) = texts.get_mut(&id) else {
            continue;
        };
        let Ok(file) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let body = file
            .strip_prefix("---\n")
            .and_then(|f| f.split_once("\n---"))
            .map_or(file.as_str(), |(_, body)| body);
        text.push('\n');
        text.push_str(body);
    }
    texts
}

/// What a `link` call does with each relation it names, from its flags.
fn link_op(call: &DoorCall) -> LinkOp {
    let evidence = call.evidence.clone();
    if call.remove {
        LinkOp::Remove
    } else if call.accept {
        LinkOp::Accept
    } else if call.proposed {
        LinkOp::Propose {
            evidence: evidence.unwrap_or_default(),
        }
    } else {
        LinkOp::Add { evidence }
    }
}

/// Serves `set`, `link`, `show`, `query`, `import` and `claim` as `caller`: the read verbs read the view, the write
/// verbs append events (no file written, no commit).
pub fn run_call(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    call: &DoorCall,
    caller: &AddCaller,
) -> Result<Value, AddRefusal> {
    let input_error = |detail: String| AddRefusal {
        code: "input-invalid".to_owned(),
        detail,
    };
    let file = read_import_file(root, call, input_error)?;
    serve_call(
        root,
        payload_root,
        call,
        caller,
        &fgos_holder_lock::state_root().0,
        file,
    )
}

/// Serves a call with an explicit machine state root, without changing process environment (the seam the
/// integration tests use; the binary serves through `run_call`).
#[allow(dead_code)]
pub fn run_call_with_state_root(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    call: &DoorCall,
    caller: &AddCaller,
    state: &Path,
) -> Result<Value, AddRefusal> {
    let file = read_import_file(root, call, |detail| AddRefusal {
        code: "input-invalid".to_owned(),
        detail,
    })?;
    serve_call(root, payload_root, call, caller, state, file)
}

/// The form of a plan or discussion that holds its claim, for a status write of it. Such a write takes the mutex a
/// release of that claim holds, so the status never moves between the release's check and its delete of the ref; it
/// may also end the claim. One with no claim (or a record that cannot be read) needs none.
fn claimed_status_write(
    root: &Path,
    caller: &AddCaller,
    call: &DoorCall,
    first: &str,
) -> Option<String> {
    let writes = call.sub == "set"
        && call.status.is_some()
        && (first.starts_with("plan:") || first.starts_with("discussion:"));
    if !writes {
        return None;
    }
    let view = view(root, &caller.writer).ok()?;
    view.claim_address(first).map(str::to_owned)
}

/// The pin in force of an address: its own, else that of the row it names, else that of a row its source names,
/// else, for a plan neither claimed nor running, the `host` its own file writes. Every door that refuses, takes
/// over or reports a pinned artifact asks here.
pub struct Pins {
    main: PathBuf,
    discussions: Vec<fgos_work_item::render::CitingDiscussion>,
    plans: Vec<fgos_work_item::render::CitingPlan>,
}

/// A pin in force and where it is written.
pub struct Pin {
    pub host: String,
    /// The directory of the plan whose own file writes it; `None` when the record holds it.
    pub written_in: Option<String>,
}

impl Pins {
    pub fn read(root: &Path) -> Self {
        let main = main_root(root);
        // A pin follows the `source` lists only, so no recorded status is laid over these.
        let (discussions, plans) = citing_of(&main, &View::default());
        Self {
            main,
            discussions,
            plans,
        }
    }

    pub fn of(&self, view: &fgos_work_item::model::view::View, address: &str) -> Option<String> {
        self.in_force(view, address).map(|pin| pin.host)
    }

    /// [`Pins::of`], saying also where the pin is written.
    pub fn in_force(&self, view: &fgos_work_item::model::view::View, address: &str) -> Option<Pin> {
        let recorded = |host| Pin {
            host,
            written_in: None,
        };
        if let Some(host) = view.artifact(address).and_then(|a| a.host.clone()) {
            return Some(recorded(host));
        }
        let named = address.split_once(':').map_or(address, |(_, rest)| rest);
        let cited = super::value_signals::resolve(view, &self.plans, &self.discussions, address);
        std::iter::once(named.to_owned())
            .chain(cited)
            .find_map(|row| view.items.get(&row).and_then(|item| item.host.clone()))
            .map(recorded)
            .or_else(|| self.written_in_file(view, address))
    }

    /// The `host` the file of the plan `address` pins it to. A `host` beside a `lead` is not one: a claim writes
    /// both lines and the render after it ends removes both, so until then they say where the plan ran. A claimed
    /// or running plan is placed by its claim and reads nothing here.
    fn written_in_file(
        &self,
        view: &fgos_work_item::model::view::View,
        address: &str,
    ) -> Option<Pin> {
        let dir = address.strip_prefix("plan:")?.split('#').next()?;
        let plan = self.plans.iter().find(|p| p.dir == dir)?;
        let whole = format!("plan:{dir}");
        let status = view.artifact(&whole).and_then(|a| a.status.as_deref());
        if view.claim_of(&whole).is_some() || status.unwrap_or(&plan.status) == "running" {
            return None;
        }
        let file = self.main.join("plans").join(dir).join("plan.md");
        let text = std::fs::read_to_string(file).ok()?;
        let front = super::portfolio::yaml_front(&text)?;
        let value = |key: &str| front.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        use fgos_yaml_doc::Value as Yaml;
        let empty = |v: &Yaml| *v == Yaml::Null || *v == Yaml::Str(String::new());
        if value("lead").is_some_and(|lead| !empty(lead)) {
            return None;
        }
        match value("host")? {
            Yaml::Str(host) if !host.is_empty() => Some(Pin {
                host: host.clone(),
                written_in: Some(dir.to_owned()),
            }),
            _ => None,
        }
    }
}

/// Refuses a claim of `address` by another machine than the one its pin in force names.
fn check_pin(
    root: &Path,
    door: &Door<'_>,
    address: &str,
    machine: &str,
    refusal: fn(String) -> Refusal,
) -> Result<(), Refusal> {
    match Pins::read(root).of(&door.view()?, address) {
        Some(pin) if pin != machine => Err(refusal(pin)),
        _ => Ok(()),
    }
}

/// How `machine`'s presence stands on this machine's clock: what a takeover is judged by.
fn standing_of(
    root: &Path,
    state: &Path,
    machine: &str,
) -> Result<fgos_work_item::Standing, Refusal> {
    use fgos_identity::presence::Verdict;
    use fgos_work_item::Standing;
    let lines = super::presence::standings(&main_root(root), state)
        .map_err(|r| Refusal::new("presence-unavailable").with("detail", r.detail))?;
    Ok(lines.iter().find(|line| line.machine == machine).map_or(
        Standing::Unknown,
        |line| match line.verdict {
            Verdict::Fresh { .. } => Standing::Fresh,
            Verdict::Stale { .. } => Standing::Stale,
            Verdict::Retired { .. } => Standing::Retired,
            Verdict::Unknown => Standing::Unknown,
        },
    ))
}

/// The `--host` and `--prefer-host` of a call as machine ids: each names a machine by its id or its short name.
fn resolve_hosts(
    root: &Path,
    state: &Path,
    hosts: &fgos_work_item::HostFacts,
) -> Result<fgos_work_item::HostFacts, Refusal> {
    let named = |host: &Option<Option<String>>| matches!(host, Some(Some(_)));
    if !named(&hosts.host) && !named(&hosts.prefer_host) {
        return Ok(hosts.clone());
    }
    let main = main_root(root);
    let known = super::presence::known(&main, state);
    let one = |given: &Option<Option<String>>| -> Result<Option<Option<String>>, Refusal> {
        let Some(Some(word)) = given else {
            return Ok(given.clone());
        };
        if known.machines.iter().any(|m| m.id == *word) {
            return Ok(given.clone());
        }
        let ids: Vec<&str> = known
            .machines
            .iter()
            .filter(|m| m.name.as_deref() == Some(word))
            .map(|m| m.id.as_str())
            .collect();
        match ids.as_slice() {
            [id] => Ok(Some(Some((*id).to_owned()))),
            [] => {
                let listed: Vec<String> = known
                    .machines
                    .iter()
                    .map(|m| match &m.name {
                        Some(name) => format!("{name} ({})", m.id),
                        None => m.id.clone(),
                    })
                    .collect();
                let mut refusal = Refusal::new("host-unknown")
                    .with("host", word.clone())
                    .with("known", listed);
                if let Some(why) = &known.unread {
                    refusal = refusal.with("detail", why.clone());
                }
                Err(refusal)
            }
            _ => Err(Refusal::new("host-ambiguous")
                .with("host", word.clone())
                .with(
                    "ids",
                    ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>(),
                )),
        }
    };
    Ok(fgos_work_item::HostFacts {
        host: one(&hosts.host)?,
        prefer_host: one(&hosts.prefer_host)?,
    })
}

fn serve_call(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    call: &DoorCall,
    caller: &AddCaller,
    state: &Path,
    file: Option<String>,
) -> Result<Value, AddRefusal> {
    let mut opts = WriteOpts {
        base: call.base.clone(),
        key: call.key.clone(),
    };
    let given = call
        .positional
        .first()
        .map(String::as_str)
        .unwrap_or_default();
    // A status is written where the caller names it (the fold reads it under every form); a claim goes to one form.
    let resolved = if call.sub == "claim" {
        resolved_address(root, caller, given)
    } else {
        given.to_owned()
    };
    let first = resolved.as_str();
    // The base a caller read under the given form stands for the same version of the resolved one.
    if first != given && opts.base.is_some() {
        if let Ok(view) = view(root, &caller.writer) {
            if opts.base.as_deref() == Some(view.version(given)) {
                opts.base = Some(view.version(first).to_owned());
            }
        }
    }
    let write = !matches!(call.sub.as_str(), "show" | "query");
    let (checked, approval) = check_ready(root, payload_root, call, caller)?;
    // The reason of an approved status names the commits the approval joins.
    let reason = match (call.reason.as_deref(), approval) {
        (Some(given), Some(commits)) => Some(format!("{given}; {commits}")),
        (given, commits) => commits.or(given.map(str::to_owned)),
    };
    let closes = first.strip_prefix("plan:").filter(|_| {
        call.sub == "set"
            && call.status.as_deref() == Some("done")
            && kind_of(first) == Some(ArtifactKind::Plan)
    });
    // A close already recorded under this key is answered from the record, whatever became of the plan since. A
    // record that cannot be read is reported by the write below.
    let recorded = closes
        .and_then(|_| view(root, &caller.writer).ok())
        .and_then(|view| super::backlog_door::closed_by_key(&view, first, &opts));
    // Read before the record lock: the read fetches from origin.
    let closing = match closes {
        Some(dir) if recorded.is_none() => Some(
            plan_at_tip(&main_root(root), &caller.writer, dir).map_err(|why| AddRefusal {
                code: why.code.clone(),
                detail: refusal_text(&why),
            })?,
        ),
        _ => None,
    };
    // The address whose mutex and claim refs this call takes.
    let claimed = claimed_status_write(root, caller, call, first);
    let claims = claimed
        .as_deref()
        .or((call.sub == "claim").then_some(first));
    // Resolved before the door opens, so an unknown machine writes nothing.
    let hosts = resolve_hosts(root, state, &call.hosts).map_err(|refusal| AddRefusal {
        code: refusal.code.clone(),
        detail: refusal_text(&refusal),
    })?;
    // A plain claim opens a new piece of work; a release, a hand-off, a take-over and an advance carry one on.
    let takes =
        call.sub == "claim" && !(call.release || call.handoff || call.take_over || call.advance);
    let barred = match (START_GATE.get(), call.holder.as_deref()) {
        (Some(gate), Some(holder)) if takes => {
            let root = main_root(root);
            gate(&root, first, holder, &caller.persona, caller.is_agent).map_err(|why| {
                AddRefusal {
                    code: why.split(':').next().unwrap_or_default().to_owned(),
                    detail: why,
                }
            })?
        }
        _ => None,
    };
    // Set by a `show` of something a machine is named or listed for.
    let placed = std::cell::Cell::new(false);
    let mut answer = with_door(
        root,
        payload_root,
        caller,
        write,
        claims.map(|address| (state, address)),
        |door, record| {
            match call.sub.as_str() {
                "set" if first.starts_with("plan:") || first.starts_with("discussion:") => {
                    if call.intent.is_some() {
                        return Err(Refusal::new("intent-item-only").with("ref", first));
                    }
                    // The status write and the pin write are two events; each carries its own key.
                    let mut answer = None;
                    if let Some(first_answer) = &recorded {
                        answer = Some(first_answer.clone());
                    } else if let Some(plan) = &closing {
                        let mut closed =
                            door.close_plan(first, &plan.cited, call.reason.as_deref(), &opts)?;
                        if let Some(note) = &plan.note {
                            closed["planRead"] = Value::from(note.as_str());
                        }
                        answer = Some(closed);
                    } else if let Some(status) = call.status.as_deref() {
                        answer = Some(door.set_artifact(
                            first,
                            status,
                            reason.as_deref(),
                            call.lifts.as_deref(),
                            &opts,
                        )?);
                    }
                    if !hosts.is_empty() {
                        let part = WriteOpts {
                            base: if answer.is_none() {
                                opts.base.clone()
                            } else {
                                None
                            },
                            key: opts.key.as_ref().map(|k| format!("{k}@host")),
                        };
                        answer = Some(door.set_artifact_hosts(first, &hosts, &part)?);
                    }
                    answer.ok_or_else(|| Refusal::new("nothing-to-set").with("id", first))
                }
                "set" if call.text_op.is_some() => {
                    let op = call.text_op.expect("guarded");
                    let write = text_write(op, call.stdin.as_deref())?;
                    let file = if door.log.text_row(first)?.has_text() {
                        None
                    } else {
                        row_file_body(&main_root(root), first)?
                            .as_deref()
                            .and_then(text_of_body)
                    };
                    door.set_text(first, &write, file.as_ref(), &opts)
                }
                "set" => door.set(
                    first,
                    &SetItem {
                        title: call.title.clone(),
                        area: call.area.clone(),
                        domain: call.domain.clone(),
                        // The plan files are read for a `done` status only, the one that needs a closing plan: the
                        // main checkout's, never the caller's tree, under the statuses the record holds.
                        closed_by_plan: match call.status.as_deref() {
                            Some("done") => {
                                let (_, plans) = citing_of(&main_root(root), &door.view()?);
                                closing_plan(&plans, first).map(str::to_owned)
                            }
                            _ => None,
                        },
                        status: call.status.clone(),
                        reason: call.reason.clone(),
                        status_c: call.layer_c.clone(),
                        work_type: call.work_type.clone(),
                        ceiling: call.ceiling.clone(),
                        goal_rank: call.goal_rank,
                        goal: call.goal.clone(),
                        strategic_theme: call.strategic_theme.clone(),
                        strategic_theme_ids: call
                            .strategic_theme
                            .as_deref()
                            .filter(|t| !t.is_empty())
                            .and_then(|_| strategic_themes::read(root))
                            .map(|themes| strategic_themes::ids(&themes)),
                        reviewed: call.reviewed.clone(),
                        active: call.active,
                        not_before: call.not_before.clone(),
                        waiting_on: call.waiting_on.clone(),
                        value: call.value.clone(),
                        hosts: hosts.clone(),
                        intent: call.intent.clone(),
                        intent_by_owner: owners_word(caller),
                        intent_input_missing: match call.intent.as_deref() {
                            Some(word) => {
                                intent_missing_input(&main_root(root), payload_root, first, word)?
                                    .is_some()
                            }
                            None => false,
                        },
                    },
                    &opts,
                ),
                "link" => {
                    let mut answer = Value::Null;
                    let op = link_op(call);
                    for (at, (relation, target)) in call.relations.iter().enumerate() {
                        // One key per relation so each write is its own replay-checked event.
                        let part = WriteOpts {
                            base: if at == 0 { opts.base.clone() } else { None },
                            key: opts.key.as_ref().map(|k| format!("{k}@{at}")),
                        };
                        answer = door.link(first, relation, target, &op, &part)?;
                    }
                    Ok(answer)
                }
                "claim" => {
                    let holder = call
                        .holder
                        .as_deref()
                        .ok_or_else(|| Refusal::new("claim-holder-required"))?;
                    if let Some(judged) = &call.judged {
                        door.check_judged(first, judged)?;
                    }
                    if call.release {
                        door.release(first, holder, call.reason.as_deref(), &opts)
                    } else if call.handoff {
                        let to = call.to.as_deref().unwrap_or_default();
                        check_pin(root, door, first, to, |pin| {
                            Refusal::new("item-pinned").with("host", pin)
                        })?;
                        door.handoff(first, holder, to, call.reason.as_deref(), &opts)
                    } else if call.take_over {
                        let standing_of = |machine: &str| {
                            record
                                .expect("a claim call holds the record")
                                .released(|| standing_of(root, state, machine))
                        };
                        if let Some(pin) = Pins::read(root).of(&door.view()?, first) {
                            return Err(Refusal::new("item-pinned").with("host", pin));
                        }
                        door.take_over(first, holder, call.reason.as_deref(), &standing_of, &opts)
                    } else if call.advance {
                        door.advance(
                            first,
                            holder,
                            call.claim_base.as_deref().unwrap_or_default(),
                            &opts,
                        )
                    } else {
                        check_pin(root, door, first, &caller.machine, |pin| {
                            Refusal::new("held-other-machine").with("host", pin)
                        })?;
                        let deviation = claim_deviation(root, door, first, call.why.as_deref())?;
                        // Only a start that reopens a paused discussion names a status on a claim.
                        match call.status.as_deref() {
                            Some(status) => {
                                door.claim_reopening(first, holder, status, deviation, &opts)
                            }
                            None => door.claim(
                                first,
                                holder,
                                call.claim_base.as_deref(),
                                deviation,
                                &opts,
                            ),
                        }
                    }
                }
                "show" => {
                    let view = door.view()?;
                    let mut out = door.show_over(&view, first)?;
                    if view.items.contains_key(first) {
                        show_text(door, &main_root(root), first, call, &mut out)?;
                    } else if call.section.is_some() || call.history {
                        return Err(Refusal::new("unknown-item").with("id", first));
                    }
                    placed.set(
                        PLACEMENT
                            .get()
                            .is_some_and(|p| (p.concerns)(&main_root(root), &view, first)),
                    );
                    Ok(out)
                }
                "query" if first == "suggest" => {
                    let view = door.view()?;
                    let texts = row_texts(root, &view);
                    door.suggest(&texts, call.positional.get(1).map(String::as_str))
                }
                "query" if first == "deviations" => door.deviations(call.since.as_deref()),
                "query" if matches!(first, "ready" | "order") => {
                    let lens = LensQuery {
                        criteria: call
                            .lens
                            .as_deref()
                            .map(|w| w.split(',').map(|c| c.trim().to_owned()).collect()),
                        area: call.area.clone(),
                        domain: call.domain.clone(),
                        stage: call.stage.clone(),
                    };
                    door.query_ordered(first, &lens, &|view| lens_inputs(root, view))
                }
                "query" => {
                    let active_themes = (first == "goals")
                        .then(|| strategic_themes::read(root))
                        .flatten()
                        .map(|themes| strategic_themes::active_ids(&themes))
                        .unwrap_or_default();
                    door.query(
                        first,
                        call.positional.get(1).map(String::as_str),
                        &active_themes,
                    )
                }
                "import" if call.text_copy => {
                    door.copy_rows(&row_sources(&main_root(root), None)?, call.check)
                }
                "import" => {
                    let text = file.as_deref().unwrap_or_default();
                    let id = id_of_file(text).ok_or_else(|| {
                        Refusal::new("invalid-field")
                            .with("detail", "the file names no id in its frontmatter")
                    })?;
                    let view = door.view()?;
                    // A row the record does not hold has been rendered nowhere yet: its import creates the item.
                    let last_render = if view.items.contains_key(&id) {
                        render_item_over(&view, &id, text)?.text
                    } else {
                        String::new()
                    };
                    door.import_file(&id, &last_render, text, &opts)
                }
                other => Err(Refusal::new("unknown-subcommand").with("detail", other.to_owned())),
            }
        },
    )?;
    // A claim verb, or a status that may have ended the claim.
    let served = call.sub == "claim"
        || claimed.is_some()
            && matches!(
                call.status.as_deref(),
                Some("ready" | "done" | "withdrawn" | "settled" | "paused")
            );
    if let Some(after) = AFTER_CLAIM.get().filter(|_| served) {
        let released = call
            .release
            .then(|| call.reason.as_deref().unwrap_or_default());
        after(root, state, first, released);
    }
    if let (Some(words), Value::Object(map)) = (barred, &mut answer) {
        map.insert("hold".to_owned(), Value::from(words));
    }
    // Said after the write and outside its lock: the facts are read as they now stand.
    let pinned = call.sub == "set" && !hosts.is_empty();
    if pinned || placed.get() {
        let words = PLACEMENT
            .get()
            .and_then(|p| (p.words)(&main_root(root), first));
        if let (Some(words), Value::Object(map)) = (words, &mut answer) {
            map.insert("placement".to_owned(), Value::from(words));
        }
    }
    if let (Some(PlanCheck::NotShipped), Value::Object(map)) = (checked, &mut answer) {
        map.insert("planCheck".to_owned(), Value::from("not-shipped"));
    }
    Ok(answer)
}
