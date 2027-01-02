//! The grown `fgos backlog` door: `add`, `set`, `link`, `show`, `query`, `import` and `claim` over the work-item
//! record. The pure rules live in `fgos-work-item`; this file wires its ports (the Store stream, Identity,
//! the clock, the domain registry, the claim ref) and keeps the per-machine view at `.fgos/cache/work-items.json`.
//! A write appends events and renders nothing: row files and `plans/backlog.md` reach the trunk with the next
//! `fgos backlog print` (`backlog_print.rs`). The text of a row is written to the record only.
//!
//! This file compiles standalone (test binaries include it by path), so it names only external crates.

use fgos_git::RefFamily;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::origin_ref::OriginRef;
use super::portfolio::Judged;
use fgos_supervision::pending::{PendingFile, PendingFileStore};
use fgos_supervision::portfolio::split_frontmatter;
use fgos_work_item::model::artifact::{
    check_artifact_status, check_claim_fact_path, kind_of, WritePath,
};
use fgos_work_item::model::checks::{
    check_accept, check_base_version, check_classification, check_idempotency, check_item_exists,
    check_link,
};
use fgos_work_item::model::checks::{check_goal_target, check_is_goal, check_strategic_theme};
use fgos_work_item::model::event::{
    ArtifactClaimReleased, ArtifactClaimSet, ArtifactHostSet, ArtifactStatusSet, CeilingSet,
    Created, Deviation, Envelope, Event, FactsSet, GoalListSet, Imported, Intent, LayerCSet,
    LinkChange, Links, StageSet, StatusSet, Widen, Writer, NEVER_BASE,
};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::stage::{check_ceiling, derive_stage, is_last_stage, StageInput};
use fgos_work_item::model::text::{
    first_difference, history, section_text, split_body, unclosed_fence, CreatedText, Section,
    SectionChange,
};
use fgos_work_item::model::transition::{check_status_transition, TransitionCtx};
use fgos_work_item::model::value::{check_value_facts, ValueFacts};
use fgos_work_item::model::view::{RecordedDeviation, View};
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::query::{Criterion, Filter, LensFacts, Signal, ValueProjection};
use fgos_work_item::render::{
    blob_sha, classify, diff, event_value, item_of_text, render_item, Scope, Verdict,
};
use fgos_work_item::HostFacts;
use fgos_work_item::{
    query, Caller, CallerInfo, ClaimHolder, ClaimRef, Clock, ItemLog, Refusal, Registry, TextRow,
};
use serde_json::{json, Value};

/// The refusal of a give-back whose claim or status changed since the caller judged it.
pub const JUDGED_CHANGED: &str = "judged-claim-changed";

/// The relations `link` adds or removes.
pub const RELATIONS: [&str; 8] = [
    "source",
    "dependsOn",
    "discoveredFrom",
    "parent",
    "mergedInto",
    "waitsFor",
    "related",
    "supersedes",
];

/// What one `link` call does with a relation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkOp {
    /// Hold the edge now; `evidence` is its one-line reason, when given.
    Add { evidence: Option<String> },
    /// Record the edge as proposed with its evidence: nothing reads it until it is accepted.
    Propose { evidence: String },
    /// Turn a proposed edge into a held one.
    Accept,
    /// Drop the edge, held or proposed.
    Remove,
}
/// A `stale-blocked` item has waited at least this many days (measured from `created`).
pub const STALE_DAYS: u64 = 14;

/// What the caller's flags say about the write's version and replay protection.
#[derive(Debug, Clone, Default)]
pub struct WriteOpts {
    /// The key of the last accepted event on the target, as `show` and every write answer print it.
    pub base: Option<String>,
    pub key: Option<String>,
}

/// The facts `set` may change on an item; an absent field is left alone.
#[derive(Debug, Clone, Default)]
pub struct SetItem {
    /// The directory of a plan whose status is `done` and that cites the row under `source` without listing it
    /// under `keepOpen`: the evidence for the `plan-closed` condition. The caller reads it from the plan files.
    pub closed_by_plan: Option<String>,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub status_c: Option<String>,
    pub work_type: Option<String>,
    pub title: Option<String>,
    pub area: Option<String>,
    pub domain: Option<String>,
    pub ceiling: Option<String>,
    pub goal_rank: Option<u64>,
    /// The goal the row serves; an empty id clears it. The id must be an item of `workType: goal`.
    pub goal: Option<String>,
    /// The strategic theme of a goal; an empty id clears it. Checked against `strategic_theme_ids`.
    pub strategic_theme: Option<String>,
    /// The ids on the project's strategic theme list, read by the host when `strategic_theme` is named; `None`
    /// when the list could not be read, which refuses every theme.
    pub strategic_theme_ids: Option<Vec<String>>,
    pub reviewed: Option<String>,
    pub active: Option<bool>,
    pub not_before: Option<String>,
    pub waiting_on: Option<String>,
    /// Mission, tier, effort, risk and the Done-when facet this call sets, already stamped with their evidence and
    /// source by the host.
    pub value: Option<ValueFacts>,
    /// The machine pin and preference of the row.
    pub hosts: HostFacts,
    /// The owner's intent word; an empty word clears it.
    pub intent: Option<String>,
    /// Whether this caller passes on the owner's own word (a person, or the secretary), resolved by the host.
    pub intent_by_owner: bool,
    /// Whether the workflow the intent word leads to needs a `Done when` the row's file does not carry, judged by the
    /// host.
    pub intent_input_missing: bool,
}

/// Refuses `host-invalid` for a machine id that is not a valid Identity machine id.
fn check_hosts(hosts: &HostFacts) -> Result<(), Refusal> {
    for named in [&hosts.host, &hosts.prefer_host]
        .into_iter()
        .flatten()
        .flatten()
    {
        if !fgos_identity::machine::valid_machine_id(named) {
            return Err(Refusal::new("host-invalid").with("host", named.clone()));
        }
    }
    Ok(())
}

/// What `query ready|order` read besides the view: the waiting signals and the flow facts, resolved by the host.
#[derive(Debug, Clone, Default)]
pub struct LensInputs {
    pub signals: Vec<Signal>,
    /// The items of `ready` and running plans.
    pub flow_targets: Vec<String>,
    /// The items open incidents on the supervision queue name.
    pub incidents: Vec<String>,
}

/// One `query ready|order` call: the criteria of an agent lens (`None` is the owner lens) and the filters.
#[derive(Debug, Clone, Default)]
pub struct LensQuery {
    pub criteria: Option<Vec<String>>,
    /// A row's `area` is the component it belongs to, so `--component` filters the same field.
    pub area: Option<String>,
    pub domain: Option<String>,
    pub stage: Option<String>,
}

/// A new row: its facts and the prose of its file.
#[derive(Debug, Clone)]
pub struct NewRow {
    pub id: String,
    pub title: String,
    pub priority: String,
    pub area: String,
    pub domain: String,
    pub work_type: String,
    pub path: String,
    pub prose: String,
    /// The item whose run reported this row (RUL45): written as the row's `discoveredFrom` link in its `created` event.
    pub discovered_from: Option<String>,
    /// The value facts written with the row, checked as `set` checks them.
    pub value: Option<ValueFacts>,
}

/// The event that writes an item's value facts, of `set` and of `add`.
fn value_facts_event(id: String, facts: ValueFacts, envelope: Envelope) -> Event {
    Event::FactsSet(FactsSet {
        host: None,
        prefer_host: None,
        id,
        title: None,
        domain: None,
        work_type: None,
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        value: Some(Box::new(facts)),
        intent: None,
        text: None,
        note_append: None,
        copied: false,
        envelope,
    })
}

/// The key two discovered rows of one source are the same work by: the title, whitespace collapsed, lowercased.
fn discovered_title_key(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub struct Door<'a> {
    pub log: &'a dyn ItemLog,
    pub caller: &'a dyn Caller,
    pub registry: &'a dyn Registry,
    pub clock: &'a dyn Clock,
    pub claims: &'a dyn ClaimRef,
    pub pending: &'a PendingFileStore,
}

static KEYS: AtomicU64 = AtomicU64::new(0);

/// One event still to be given its envelope.
type Part<'f> = Box<dyn FnOnce(Envelope) -> Event + 'f>;

/// A backlog row a plan cites under `source` and does not list under `keepOpen`, as the host read it from the plan on
/// the trunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitedRow {
    pub id: String,
    /// A minted id names a row; an id of a legacy shape may name nothing.
    pub minted: bool,
    /// The row's file on the trunk, when it has one.
    pub file: Option<String>,
}

/// What one judged close writes: its events, the ids of the rows they close, and the claim they release (its address
/// and holder).
struct Close {
    events: Vec<Event>,
    rows: Vec<String>,
    released: Option<(String, String)>,
}

impl Door<'_> {
    // ---- the view -------------------------------------------------------------------------------------------

    /// The view: the whole stream folded on every read, with the events that lost a race dropped. No position in the
    /// stream is kept between reads: the store orders events across machines, so an event fetched later can sort
    /// before events already read.
    pub fn view(&self) -> Result<View, Refusal> {
        self.log.view()
    }

    // ---- the envelope ---------------------------------------------------------------------------------------

    fn writer(&self) -> Result<CallerInfo, Refusal> {
        self.caller.caller()
    }

    /// The caller's key of write part `part`: the key itself for the first, `<key>#<part>` after it.
    fn part_key(opts: &WriteOpts, part: usize) -> Option<String> {
        opts.key.as_ref().map(|key| {
            if part == 0 {
                key.clone()
            } else {
                format!("{key}#{part}")
            }
        })
    }

    /// The envelope of one event about `target`, after the base-version and replay checks. A write that names no
    /// base takes the target's current version; one that names a stale base is refused.
    fn envelope(
        &self,
        view: &View,
        who: &CallerInfo,
        target: &str,
        opts: &WriteOpts,
        part: usize,
    ) -> Result<Envelope, Refusal> {
        let base = opts
            .base
            .clone()
            .unwrap_or_else(|| view.version(target).to_owned());
        check_base_version(view, target, &base)?;
        let key = Self::part_key(opts, part).unwrap_or_else(|| {
            format!(
                "{}-{}-{}",
                who.handle,
                self.clock.now(),
                KEYS.fetch_add(1, Ordering::Relaxed)
            )
        });
        check_idempotency(view, target, &key)?;
        Ok(Envelope {
            writer: Writer {
                kind: Some(if who.is_agent { "agent" } else { "person" }.to_owned()),
                session_id: None,
                handle: who.handle.clone(),
                roles: who.roles.clone(),
                persona: None,
                pane: None,
                machine: who.machine.clone(),
                author: None,
                commit: None,
            },
            base_version: base,
            idempotency_key: key,
            at: self.clock.now(),
            claim_epoch: None,
        })
    }

    /// Appends `events` one after another; each sees the version the one before left, so only the first carries the
    /// caller's base. After each append the stream is read again: an event that lost a race with another writer's
    /// (the fold drops it) is refused as a stale base. A multi-part write retried under the same key skips the parts
    /// already recorded, so a failure after part 0 can be retried; a retry with nothing left to write is a replay.
    fn append_all(
        &self,
        target: &str,
        opts: &WriteOpts,
        build: Vec<Box<dyn FnOnce(Envelope) -> Event + '_>>,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let mut view = self.view()?;
        let (parts, mut versions) = (build.len(), Vec::new());
        for (part, make) in build.into_iter().enumerate() {
            if parts > 1 {
                if let Some(key) = Self::part_key(opts, part) {
                    if view.key_seen(target, &key) {
                        continue;
                    }
                }
            }
            // Only the first part carries the caller's base; a later part takes the version the one before left.
            let step_opts = if part == 0 {
                opts.clone()
            } else {
                WriteOpts {
                    base: None,
                    key: opts.key.clone(),
                }
            };
            let mut event = make(self.envelope(&view, &who, target, &step_opts, part)?);
            stamp_claim_epoch(&view, &mut event);
            let key = event.envelope().idempotency_key.clone();
            if !self.log.append_onto(&mut view, &event)? {
                return Err(Refusal::new(code::STALE_BASE_VERSION)
                    .with("expected", event.envelope().base_version.clone())
                    .with("actual", view.version(target)));
            }
            versions.push(key);
        }
        if versions.is_empty() {
            return Err(Refusal::new(code::REPLAYED_KEY)
                .with("idempotencyKey", opts.key.clone().unwrap_or_default()));
        }
        // Each accepted event's key is the version it left the target at; the last is the target's version now.
        Ok(json!({ "target": target, "versions": versions }))
    }

    // ---- writes ---------------------------------------------------------------------------------------------

    /// `add`: one `created` event carrying the row's text, and one facts event when the row brings value facts. A
    /// refused fact refuses the whole add. No file, no commit, no merge-slot wait.
    pub fn add(&self, row: &NewRow, opts: &WriteOpts) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        if view.items.contains_key(&row.id) {
            return Err(Refusal::new("item-exists").with("id", row.id.clone()));
        }
        check_classification(self.registry, &row.domain, &row.work_type, None)?;
        // Before anything is written: a refused fact leaves no row.
        let facts = row.value.as_ref().filter(|v| !v.is_empty());
        if let Some(facts) = facts {
            check_value_facts(&row.id, &row.work_type, None, facts)?;
        }
        if let Some(source) = &row.discovered_from {
            check_item_exists(&view, source)?;
            // Under the record lock, so two settles of one source never both record the same work.
            let key = discovered_title_key(&row.title);
            if let Some((id, _)) = view.items.iter().find(|(_, item)| {
                item.links.discovered_from.as_deref() == Some(source.as_str())
                    && discovered_title_key(&item.title) == key
            }) {
                return Err(Refusal::new("discovered-already-captured")
                    .with("id", id.clone())
                    .with("source", source.clone()));
            }
        }
        let spec = self.registry.domain(&row.domain).unwrap_or_default();
        let status = spec
            .a_of_b("proposed")
            .unwrap_or_else(|| "backlog".to_owned());
        let status_b = Some(if spec.layer_b.is_empty() {
            status.clone()
        } else {
            "proposed".to_owned()
        });
        let category = vocabulary().category(&status);
        let now = self.clock.now();
        let stage = derive_stage(
            spec.workflows
                .get(&row.work_type)
                .unwrap_or(&spec.default_workflow),
            &StageInput {
                domain: &row.domain,
                work_type: &row.work_type,
                status: &status,
                ..StageInput::default()
            },
        )?;
        let envelope = self.envelope(&view, &who, &row.id, opts, 0)?;
        let event = Event::Created(Box::new(Created {
            id: row.id.clone(),
            title: row.title.clone(),
            domain: row.domain.clone(),
            work_type: row.work_type.clone(),
            priority: row.priority.clone(),
            area: row.area.clone(),
            status: status.clone(),
            status_b,
            status_c: None,
            status_category: category,
            stage: Some(stage.stage),
            step: stage.step,
            workflow: None,
            workflow_digest: None,
            goal: None,
            goal_rank: None,
            reviewed: None,
            active: None,
            ceiling: None,
            park_reason: None,
            not_before: None,
            waiting_on: None,
            links: row.discovered_from.as_ref().map(|source| Links {
                discovered_from: Some(source.clone()),
                ..Links::default()
            }),
            origin: None,
            created: now.get(..10).unwrap_or(&now).to_owned(),
            created_by: Some(format!(
                "{}:{}",
                who.roles.first().map_or("", String::as_str),
                who.handle
            )),
            text: text_of_body(
                split_frontmatter(&row.prose).map_or(row.prose.as_str(), |(_, body)| body),
            ),
            envelope,
        }));
        let key = event.envelope().idempotency_key.clone();
        self.log.append(&event)?;
        // A concurrent add of the same id wins in the fold; this one is then a stale write.
        if !self.view()?.key_seen(&row.id, &key) {
            return Err(Refusal::new(code::STALE_BASE_VERSION).with("id", row.id.clone()));
        }
        let mut version = key;
        if let Some(facts) = facts {
            // The row is recorded by now, so a failure here names it: `backlog set` can still write the facts.
            version = self
                .add_facts(&who, &row.id, facts, opts)
                .map_err(|refusal| refusal.with("id", row.id.clone()))?;
        }
        Ok(json!({ "id": row.id, "version": version }))
    }

    /// The facts event of a new row, write part 1 after its `created` event; answers its key.
    fn add_facts(
        &self,
        who: &CallerInfo,
        id: &str,
        facts: &ValueFacts,
        opts: &WriteOpts,
    ) -> Result<String, Refusal> {
        // The caller's base is the new row's, so this part takes the version `created` left.
        let opts = WriteOpts {
            base: None,
            key: opts.key.clone(),
        };
        let envelope = self.envelope(&self.view()?, who, id, &opts, 1)?;
        let key = envelope.idempotency_key.clone();
        self.log
            .append(&value_facts_event(id.to_owned(), facts.clone(), envelope))?;
        if !self.view()?.key_seen(id, &key) {
            return Err(Refusal::new(code::STALE_BASE_VERSION));
        }
        Ok(key)
    }

    /// `set <id>`: one event per fact changed, in a fixed order. Never a stage: the door derives it.
    pub fn set(&self, id: &str, what: &SetItem, opts: &WriteOpts) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        let build = self.item_parts(&view, &who, id, what)?;
        self.append_all(id, opts, build)
    }

    /// The events of one `set` of the item `id`, judged against `view`: one builder per fact changed, in a fixed order.
    fn item_parts<'f>(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        what: &SetItem,
    ) -> Result<Vec<Part<'f>>, Refusal> {
        check_item_exists(view, id)?;
        let item = view.items[id].clone();
        // A call that moves the row's domain or work type is judged by what it moves to.
        let domain = what.domain.as_ref().unwrap_or(&item.domain);
        let work_type = what.work_type.as_ref().unwrap_or(&item.work_type);
        let spec = self
            .registry
            .domain(domain)
            .ok_or_else(|| Refusal::new(code::UNKNOWN_DOMAIN).with("domain", domain.clone()))?;
        let id_s = id.to_owned();
        let mut build: Vec<Part<'f>> = Vec::new();
        let mut status_now = item.status.clone();
        // The ceiling this call writes: the one named, raised to the intent's stage and never lowered by it.
        let mut ceiling = what.ceiling.clone();

        // The intent is written first: a call that dies before the ceiling is completed by running it again.
        if let Some(word) = &what.intent {
            if !what.intent_by_owner {
                return Err(Refusal::new("intent-owner-only").with("id", id));
            }
            let intent = if word.is_empty() {
                None
            } else {
                let vocabulary = vocabulary();
                let stage = vocabulary
                    .intents
                    .get(word)
                    .ok_or_else(|| Refusal::new("intent-unknown").with("intent", word.clone()))?;
                if what.intent_input_missing {
                    return Err(Refusal::new("intent-needs-done-when").with("id", id));
                }
                // A named ceiling is judged before the word's stage can stand in for it.
                if let Some(named) = &what.ceiling {
                    check_ceiling(named)?;
                }
                // With an intent the highest of the held, the named and the word's stage wins.
                let rank =
                    |c: &Option<String>| c.as_deref().and_then(|c| vocabulary.stage_index(c));
                let mut top = item.ceiling.clone();
                for candidate in [what.ceiling.clone(), Some(stage.clone())] {
                    if rank(&top) < rank(&candidate) {
                        top = candidate;
                    }
                }
                if what.ceiling.is_some() || top != item.ceiling {
                    ceiling = top;
                }
                Some(Intent {
                    word: word.clone(),
                    by: "owner".to_owned(),
                })
            };
            let id = id_s.clone();
            build.push(Box::new(move |envelope| {
                Event::FactsSet(FactsSet {
                    host: None,
                    prefer_host: None,
                    id,
                    title: None,
                    domain: None,
                    work_type: None,
                    priority: None,
                    area: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    value: None,
                    intent: Some(intent),
                    text: None,
                    note_append: None,
                    copied: false,
                    envelope,
                })
            }));
        }
        if what.title.is_some() || what.area.is_some() || what.domain.is_some() {
            for (field, value) in [("title", &what.title), ("area", &what.area)] {
                if value
                    .as_deref()
                    .is_some_and(|v| v.trim().is_empty() || v.contains(['\n', '\r']))
                {
                    return Err(Refusal::new("invalid-field")
                        .with("field", field)
                        .with("reason", "one-line-required"));
                }
            }
            if what.domain.is_some() {
                check_classification(self.registry, domain, work_type, None)?;
            }
            let (id, title) = (id_s.clone(), what.title.clone());
            let (area, domain) = (what.area.clone(), what.domain.clone());
            build.push(Box::new(move |envelope| {
                Event::FactsSet(FactsSet {
                    host: None,
                    prefer_host: None,
                    id,
                    title,
                    domain,
                    work_type: None,
                    priority: None,
                    area,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    value: None,
                    intent: None,
                    text: None,
                    note_append: None,
                    copied: false,
                    envelope,
                })
            }));
        }
        if let Some(work_type) = &what.work_type {
            check_classification(self.registry, domain, work_type, None)?;
            let (id, work_type) = (id_s.clone(), work_type.clone());
            build.push(Box::new(move |envelope| {
                Event::FactsSet(FactsSet {
                    host: None,
                    prefer_host: None,
                    id,
                    title: None,
                    domain: None,
                    work_type: Some(work_type),
                    priority: None,
                    area: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    value: None,
                    intent: None,
                    text: None,
                    note_append: None,
                    copied: false,
                    envelope,
                })
            }));
        }
        if let Some(wanted) = &what.status {
            let to = spec.a_of_b(wanted).ok_or_else(|| {
                Refusal::new(code::TRANSITION_NOT_ALLOWED)
                    .with("from", item.status.clone())
                    .with("to", wanted.clone())
                    .with("condition", Value::Null)
            })?;
            let workflow = spec
                .workflows
                .get(work_type)
                .unwrap_or(&spec.default_workflow);
            let after_last = item
                .stage
                .as_deref()
                .is_some_and(|s| is_last_stage(workflow, s));
            // A row a done plan closes names that plan when the caller gave no reason of their own.
            let closed_reason = what
                .closed_by_plan
                .as_ref()
                .filter(|_| to == "done" && item.status != "delivered")
                .map(|dir| format!("closed by plan:{dir}"));
            let reason = what.reason.clone().or(closed_reason);
            check_status_transition(
                &item.status,
                &to,
                &TransitionCtx {
                    caller_holds_claim: false,
                    reason: what.reason.as_deref(),
                    caller_is_person: !who.is_agent,
                    after_last_stage: after_last,
                    plan_closed: what.closed_by_plan.is_some(),
                },
            )?;
            let status_c = match &what.status_c {
                Some(c) => {
                    spec.check_layer_c(work_type, c, &to)?;
                    Some(c.clone())
                }
                None => Some(spec.default_layer_c(work_type, &to)),
            };
            let derived = derive_stage(
                workflow,
                &StageInput {
                    domain,
                    work_type,
                    status: &to,
                    recorded_stage: item.stage.as_deref(),
                    step: item.step.as_deref(),
                    ceiling: ceiling.as_deref().or(item.ceiling.as_deref()),
                    ..StageInput::default()
                },
            )?;
            let (id, wanted, to_s, reason) = (id_s.clone(), wanted.clone(), to.clone(), reason);
            let (not_before, waiting_on) = (what.not_before.clone(), what.waiting_on.clone());
            build.push(Box::new(move |envelope| {
                Event::StatusSet(StatusSet {
                    id,
                    status: to_s.clone(),
                    status_b: Some(wanted),
                    status_c,
                    status_category: vocabulary().category(&to_s),
                    reason,
                    park_reason: None,
                    not_before: not_before.map(Some),
                    waiting_on: waiting_on.map(Some),
                    envelope,
                })
            }));
            if item.stage.as_deref() != Some(derived.stage.as_str()) || item.step != derived.step {
                let id = id_s.clone();
                build.push(Box::new(move |envelope| {
                    Event::StageSet(StageSet {
                        id,
                        stage: derived.stage,
                        step: derived.step,
                        workflow: None,
                        workflow_digest: None,
                        envelope,
                    })
                }));
            }
            status_now = to;
        } else {
            if let Some(c) = &what.status_c {
                spec.check_layer_c(work_type, c, &status_now)?;
                let (id, c) = (id_s.clone(), c.clone());
                build.push(Box::new(move |envelope| {
                    Event::LayerCSet(LayerCSet {
                        id,
                        status_c: c,
                        status_b: None,
                        status: None,
                        envelope,
                    })
                }));
            }
            // With no status change the dates and the waiting-on ride their own facts event, whether or not a
            // layer-c name was given with them.
            if what.not_before.is_some() || what.waiting_on.is_some() {
                let (id, not_before, waiting_on) = (
                    id_s.clone(),
                    what.not_before.clone(),
                    what.waiting_on.clone(),
                );
                build.push(Box::new(move |envelope| {
                    Event::FactsSet(FactsSet {
                        host: None,
                        prefer_host: None,
                        id,
                        title: None,
                        domain: None,
                        work_type: None,
                        priority: None,
                        area: None,
                        park_reason: None,
                        not_before: not_before.map(Some),
                        waiting_on: waiting_on.map(Some),
                        value: None,
                        intent: None,
                        text: None,
                        note_append: None,
                        copied: false,
                        envelope,
                    })
                }));
            }
        }
        let _ = status_now;
        if let Some(ceiling) = &ceiling {
            check_ceiling(ceiling)?;
            let (id, ceiling) = (id_s.clone(), vocabulary().stage_name(ceiling).to_owned());
            build.push(Box::new(move |envelope| {
                Event::CeilingSet(CeilingSet {
                    id,
                    ceiling: Some(ceiling),
                    envelope,
                })
            }));
        }
        if what.goal_rank.is_some()
            || what.goal.is_some()
            || what.strategic_theme.is_some()
            || what.reviewed.is_some()
            || what.active.is_some()
        {
            let goal = match what.goal.as_deref() {
                None => None,
                Some("") => Some(None),
                Some(goal) => {
                    check_goal_target(view, goal)?;
                    Some(Some(goal.to_owned()))
                }
            };
            let strategic_theme = match what.strategic_theme.as_deref() {
                None => None,
                Some("") => Some(None),
                Some(theme) => {
                    check_is_goal(id, what.work_type.as_deref().unwrap_or(&item.work_type))?;
                    check_strategic_theme(
                        theme,
                        what.strategic_theme_ids.as_deref().unwrap_or(&[]),
                    )?;
                    Some(Some(theme.to_owned()))
                }
            };
            let (id, rank, reviewed, active) = (
                id_s.clone(),
                what.goal_rank,
                what.reviewed.clone(),
                what.active,
            );
            build.push(Box::new(move |envelope| {
                Event::GoalListSet(GoalListSet {
                    id,
                    goal,
                    goal_rank: rank.map(Some),
                    strategic_theme,
                    reviewed,
                    active,
                    envelope,
                })
            }));
        }
        if let Some(facts) = what.value.as_ref().filter(|v| !v.is_empty()) {
            let goal = match what.goal.as_deref() {
                Some("") => None,
                Some(goal) => Some(goal),
                None => item.goal.as_deref(),
            };
            check_value_facts(
                id,
                what.work_type.as_deref().unwrap_or(&item.work_type),
                goal,
                facts,
            )?;
            let (id, facts) = (id_s.clone(), facts.clone());
            build.push(Box::new(move |envelope| {
                value_facts_event(id, facts, envelope)
            }));
        }
        if !what.hosts.is_empty() {
            check_hosts(&what.hosts)?;
            let (id, hosts) = (id_s.clone(), what.hosts.clone());
            build.push(Box::new(move |envelope| {
                Event::FactsSet(FactsSet {
                    host: hosts.host,
                    prefer_host: hosts.prefer_host,
                    id,
                    title: None,
                    domain: None,
                    work_type: None,
                    priority: None,
                    area: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    value: None,
                    intent: None,
                    text: None,
                    note_append: None,
                    copied: false,
                    envelope,
                })
            }));
        }
        if build.is_empty() {
            return Err(Refusal::new("nothing-to-set").with("id", id));
        }
        Ok(build)
    }

    /// `set plan:<dir>|discussion:<id> --host|--no-host|--prefer-host|--no-prefer-host`: one artifact pin event. A
    /// pin of a running plan held by another machine is not this machine's to change (`host-change-refused`).
    pub fn set_artifact_hosts(
        &self,
        address: &str,
        hosts: &HostFacts,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if !matches!(kind_of(address), Some(k) if k != fgos_work_item::model::artifact::ArtifactKind::Phase)
        {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        check_hosts(hosts)?;
        let who = self.writer()?;
        let view = self.view()?;
        if hosts.host.is_some() {
            if let Some(artifact) = view.artifacts.get(address) {
                let running = artifact.status.as_deref() == Some("running");
                if let Some(claim) = view
                    .claim_of(address)
                    .filter(|c| running && c.host != who.machine)
                {
                    return Err(Refusal::new("host-change-refused")
                        .with("ref", address)
                        .with("host", claim.host.clone()));
                }
            }
        }
        let (a, hosts) = (address.to_owned(), hosts.clone());
        self.append_all(
            address,
            opts,
            vec![Box::new(move |envelope| {
                Event::ArtifactHostSet(ArtifactHostSet {
                    artifact: a,
                    host: hosts.host,
                    prefer_host: hosts.prefer_host,
                    widen: None,
                    envelope,
                })
            })],
        )
    }

    /// `link <id>`: add, propose, accept or remove one relation.
    pub fn link(
        &self,
        id: &str,
        relation: &str,
        target: &str,
        op: &LinkOp,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        if !RELATIONS.contains(&relation) {
            return Err(Refusal::new("unknown-relation").with("relation", relation));
        }
        match op {
            LinkOp::Remove => check_item_exists(&view, id)?,
            LinkOp::Accept => {
                check_accept(&view, id, relation, target)?;
                check_link(&view, id, relation, target)?;
            }
            LinkOp::Add { .. } | LinkOp::Propose { .. } => check_link(&view, id, relation, target)?,
        }
        let digest = pair_digest(&view, id, target);
        let (id_s, relation_s, target_s, op) = (
            id.to_owned(),
            relation.to_owned(),
            target.to_owned(),
            op.clone(),
        );
        self.append_all(
            id,
            opts,
            vec![Box::new(move |envelope| {
                let mut change = LinkChange::held(&id_s, &relation_s, &target_s, envelope);
                match op {
                    LinkOp::Remove => return Event::LinkRemoved(change),
                    LinkOp::Accept => {}
                    LinkOp::Add { evidence } => change.evidence = evidence,
                    LinkOp::Propose { evidence } => {
                        change.proposed = true;
                        change.evidence = Some(evidence);
                        change.pair_digest = Some(digest);
                    }
                }
                Event::LinkAdded(change)
            })],
        )
    }

    /// `set plan:<dir>|plan:<dir>#phase-<id>|discussion:<ds-id> --status`: one artifact status event.
    pub fn set_artifact(
        &self,
        address: &str,
        status: &str,
        reason: Option<&str>,
        lifts: Option<&str>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        check_artifact_status(&view, address, status, reason, lifts)?;
        let mut parts: Vec<Box<dyn FnOnce(Envelope) -> Event + '_>> = Vec::new();
        let (a, s, r, l) = (
            address.to_owned(),
            status.to_owned(),
            reason.map(str::to_owned),
            lifts.map(str::to_owned),
        );
        parts.push(Box::new(move |envelope| {
            Event::ArtifactStatusSet(ArtifactStatusSet {
                artifact: a,
                status: s,
                reason: r,
                lifts: l,
                envelope,
            })
        }));
        // A plan handed to `ready` by the holder of its claim, a plan or discussion that goes `done` or
        // `withdrawn`, and a shaper's discussion that goes `settled` or `paused`, ends its claim in the same write,
        // so admission can take a fresh one. The ref goes first: a refusal there writes no status. A closing claim
        // whose ref is already gone is still released in the record; a door with no claim refs (a checkpoint's dry
        // run) leaves a closing claim alone. A shaper's release that origin cannot take now is left to the keeper.
        let who = self.writer()?;
        let claimed = view.claim_address(address).unwrap_or(address).to_owned();
        let mut released_apart = None;
        if let Some((held, reason)) = ends_claim(&view, address, status, &who) {
            let shaper = fgos_supervision::portfolio::shaper_claim_ended(&held, Some(status));
            let closing = reason != "handed-to-ready";
            let released = match self.claims.delete(&claimed, &held) {
                Err(e) if closing && e.code == "claims-unavailable" => false,
                Err(e) if closing && e.code == "claim-not-held" => true,
                Err(_) if shaper => false,
                Err(e) => return Err(e),
                Ok(()) => true,
            };
            if released {
                let release = claim_released(&claimed, held, &who.machine, reason);
                if claimed == address {
                    parts.push(release);
                } else {
                    released_apart = Some(release);
                }
            }
        }
        let answer = self.append_all(address, opts, parts)?;
        // A release is an event of the address that holds the claim, with that address's own version chain.
        if let Some(release) = released_apart {
            let part = WriteOpts {
                base: None,
                key: opts.key.as_ref().map(|k| format!("{k}@release")),
            };
            self.append_all(&claimed, &part, vec![release])?;
        }
        Ok(answer)
    }

    // ---- closing a plan with its rows -----------------------------------------------------------------------

    /// `set plan:<dir> --status done`: the plan's status, the `done` of every cited row still open and the release of
    /// the plan's claim are appended together, or nothing is. One row that cannot close refuses the whole write and the
    /// refusal carries every such row. A plan already `done` closes the cited rows still open. The claim ref on origin
    /// is deleted only after the append; one that cannot be deleted is left to the keeper. A stale guard is retried
    /// once over a fresh view; a repeat under the same key answers what the first call wrote.
    pub fn close_plan(
        &self,
        address: &str,
        cited: &[CitedRow],
        reason: Option<&str>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        self.close(address, cited, reason, opts, false)
    }

    /// [`Door::close_plan`] for the rows a `done` plan left open: a plan the view it writes on no longer calls `done`
    /// was reopened, and nothing is written.
    pub fn close_rows_of_done_plan(
        &self,
        address: &str,
        cited: &[CitedRow],
    ) -> Result<Value, Refusal> {
        self.close(address, cited, None, &WriteOpts::default(), true)
    }

    fn close(
        &self,
        address: &str,
        cited: &[CitedRow],
        reason: Option<&str>,
        opts: &WriteOpts,
        only_done: bool,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let mut first_try = true;
        loop {
            let view = self.view()?;
            if let Some(first) = closed_by_key(&view, address, opts) {
                return Ok(first);
            }
            let status = view
                .artifacts
                .get(address)
                .and_then(|a| a.status.as_deref());
            if only_done && status != Some("done") {
                return Ok(json!({ "target": address, "versions": [], "closed": [] }));
            }
            // A plan not yet done gets a status event, which a reopen beats. A plan already done gets none, so the
            // append itself judges that it is still done.
            let already_done = status == Some("done");
            let still_done = |at: &View| {
                !already_done
                    || at.artifacts.get(address).and_then(|a| a.status.as_deref()) == Some("done")
            };
            check_artifact_status(&view, address, "done", reason, None)?;
            if let Some(base) = &opts.base {
                check_base_version(&view, address, base)?;
            }
            let close = self.judge_close(&view, &who, address, cited, reason, opts)?;
            if close.events.is_empty() {
                return Err(Refusal::new("nothing-to-set").with("id", address));
            }
            let mut fresh = view.clone();
            if !self
                .log
                .append_all_onto(&mut fresh, &close.events, &still_done)?
            {
                if std::mem::take(&mut first_try) {
                    continue;
                }
                return Err(Refusal::new(code::STALE_BASE_VERSION)
                    .with("expected", view.version(address))
                    .with("actual", fresh.version(address)));
            }
            let versions: Vec<&str> = close
                .events
                .iter()
                .filter(|e| e.target() == address)
                .map(|e| e.envelope().idempotency_key.as_str())
                .collect();
            let mut answer =
                json!({ "target": address, "versions": versions, "closed": close.rows });
            if let Some((claimed, holder)) = &close.released {
                match self.claims.delete(claimed, holder) {
                    Ok(()) => {}
                    Err(e) if e.code == "claim-not-held" => {}
                    Err(e) => answer["claimRefLeft"] = json!(refusal_text(&e)),
                }
            }
            return Ok(answer);
        }
    }

    fn judge_close(
        &self,
        view: &View,
        who: &CallerInfo,
        address: &str,
        cited: &[CitedRow],
        reason: Option<&str>,
        opts: &WriteOpts,
    ) -> Result<Close, Refusal> {
        let mut scratch = view.clone();
        let mut events = Vec::new();
        let done = view
            .artifacts
            .get(address)
            .and_then(|a| a.status.as_deref())
            == Some("done");
        if !done {
            let (artifact, reason) = (address.to_owned(), reason.map(str::to_owned));
            let part: Part = Box::new(move |envelope| {
                Event::ArtifactStatusSet(ArtifactStatusSet {
                    artifact,
                    status: "done".to_owned(),
                    reason,
                    lifts: None,
                    envelope,
                })
            });
            let at = (address, 0);
            let status_opts = WriteOpts {
                base: opts.base.clone(),
                key: close_key(opts, address),
            };
            self.push_part(&mut scratch, who, at, &status_opts, part, &mut events)?;
        }
        let dir = address.strip_prefix("plan:").unwrap_or(address);
        let (mut rows, mut refused) = (Vec::new(), Vec::new());
        for row in cited {
            let Some(item) = view.items.get(&row.id) else {
                // A legacy id with no row and no file names nothing to close.
                if row.minted || row.file.is_some() {
                    let command = match &row.file {
                        Some(file) => format!("fgos backlog import {file}"),
                        None => format!(
                            "take {} out of `source` of plans/{dir}/plan.md (or list it under keepOpen), land \
                             that, then run `fgos backlog set {address} --status done` again",
                            row.id
                        ),
                    };
                    refused.push(
                        json!({ "row": row.id, "code": code::UNKNOWN_ITEM, "command": command }),
                    );
                }
                continue;
            };
            if is_closed(&item.status) {
                continue;
            }
            let what = SetItem {
                status: Some("done".to_owned()),
                closed_by_plan: Some(dir.to_owned()),
                ..SetItem::default()
            };
            let row_opts = WriteOpts {
                base: None,
                key: close_key(opts, address).map(|key| format!("{key}@{}", row.id)),
            };
            match self.item_parts(view, who, &row.id, &what) {
                Ok(parts) => {
                    for (at, part) in parts.into_iter().enumerate() {
                        let at = (row.id.as_str(), at);
                        self.push_part(&mut scratch, who, at, &row_opts, part, &mut events)?;
                    }
                    rows.push(row.id.clone());
                }
                Err(why) => refused.push(json!({
                    "row": row.id,
                    "code": why.code,
                    "detail": refusal_text(&why),
                    "command": settles(&row.id, &item.status),
                })),
            }
        }
        if !refused.is_empty() {
            return Err(Refusal::new("plan-rows-not-closable")
                .with("ref", address)
                .with("rows", refused));
        }
        let mut released = None;
        if let Some((holder, why)) = ends_claim(view, address, "done", who) {
            let claimed = view.claim_address(address).unwrap_or(address).to_owned();
            let part = claim_released(&claimed, holder.clone(), &who.machine, why);
            let release_opts = WriteOpts {
                base: None,
                key: close_key(opts, address).map(|key| format!("{key}@release")),
            };
            let at = (claimed.as_str(), 0);
            self.push_part(&mut scratch, who, at, &release_opts, part, &mut events)?;
            released = Some((claimed, holder));
        }
        Ok(Close {
            events,
            rows,
            released,
        })
    }

    /// Gives part `part` of the write to `target` its envelope over `scratch`, the view as the events before it leave
    /// it, and adds it to `events`.
    fn push_part(
        &self,
        scratch: &mut View,
        who: &CallerInfo,
        (target, part): (&str, usize),
        opts: &WriteOpts,
        make: Part<'_>,
        events: &mut Vec<Event>,
    ) -> Result<(), Refusal> {
        // Only the first part of a target carries the caller's base.
        let opts = WriteOpts {
            base: opts.base.clone().filter(|_| part == 0),
            key: opts.key.clone(),
        };
        let mut event = make(self.envelope(scratch, who, target, &opts, part)?);
        stamp_claim_epoch(scratch, &mut event);
        scratch.apply_converging(scratch.sequence + 1, &event);
        events.push(event);
        Ok(())
    }

    // ---- widens ----------------------------------------------------------------------------------------------

    /// Records a widen of a plan's footprint, or withdraws paths of earlier ones.
    pub fn set_widen(
        &self,
        address: &str,
        widen: Widen,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if kind_of(address) != Some(fgos_work_item::model::artifact::ArtifactKind::Plan) {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        let artifact = address.to_owned();
        self.append_all(
            address,
            opts,
            vec![Box::new(move |envelope| {
                Event::ArtifactHostSet(ArtifactHostSet {
                    artifact,
                    host: None,
                    prefer_host: None,
                    widen: Some(widen),
                    envelope,
                })
            })],
        )
    }

    /// `claim`: take the cross-machine claim ref first, then record the claim fact. A refusal of the ref (held by
    /// another machine or role) writes no fact.
    pub fn claim(
        &self,
        address: &str,
        holder: &str,
        base: Option<&str>,
        deviation: Option<Deviation>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        self.take(address, holder, base, None, deviation, opts)
    }

    /// [`Door::claim`] that records `status` before the claim, once the ref is this holder's. One record lock covers
    /// both, so no other write of this machine stands between them, and a refused ref writes neither.
    pub fn claim_reopening(
        &self,
        address: &str,
        holder: &str,
        status: &str,
        deviation: Option<Deviation>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        self.take(address, holder, None, Some(status), deviation, opts)
    }

    fn take(
        &self,
        address: &str,
        holder: &str,
        base: Option<&str>,
        reopen: Option<&str>,
        deviation: Option<Deviation>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if !matches!(kind_of(address), Some(k) if k != fgos_work_item::model::artifact::ArtifactKind::Phase)
        {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        let who = self.writer()?;
        check_claim_fact_path(address, holder, WritePath::Claim)?;
        let view = self.view()?;
        self.envelope(&view, &who, address, opts, 0)?;
        // The pin is hard: a claim from another machine than the pinned one is refused like a claim held there.
        if let Some(pin) = view
            .artifacts
            .get(address)
            .and_then(|a| a.host.as_deref())
            .filter(|pin| *pin != who.machine)
        {
            return Err(Refusal::new("held-other-machine").with("host", pin));
        }
        let record = |held: ClaimHolder, deviation: Option<Deviation>| {
            if let Some(status) = reopen {
                if let Err(why) =
                    self.set_artifact(address, status, None, None, &WriteOpts::default())
                {
                    // A delete that fails too leaves a ref the next take by this holder adopts.
                    let _ = self.claims.delete(address, holder);
                    return Err(why);
                }
            }
            self.record_claim(address, held, deviation, opts)
        };
        let held = match self
            .claims
            .create(address, holder, &who.machine, base.unwrap_or(""))
        {
            Ok(held) => held,
            // The push of a ref origin already holds answers who holds it; this machine's own role reads as held.
            Err(lost) if lost.code == CLAIM_EXISTS || lost.code == "held-claimed" => {
                return match self.claims.read_holder(address)? {
                    // A write cut off between the ref and the record: this machine's own role records it.
                    Some(held)
                        if held.host == who.machine
                            && held.holder == holder
                            && view.claim_of(address).is_none() =>
                    {
                        record(held, deviation)
                    }
                    Some(held) => Err(refuse_held(&held, &who.machine)),
                    None => Err(lost),
                };
            }
            Err(other) => return Err(other),
        };
        record(held, deviation)
    }

    /// The deviation a take of `address` records, or the refusal that asks for its reason (VO-D5). The advice is the
    /// owner lens's first item for the stage the claim starts (`execute` for a plan, `plan` for a discussion); a take
    /// that answers it, or answers no row, records nothing. Any other take names the advised item until `why` gives
    /// the reason. `answered` are the rows the artifact answers.
    pub fn claim_deviation(
        &self,
        address: &str,
        answered: &[String],
        why: Option<&str>,
        inputs_of: &dyn Fn(&View) -> LensInputs,
    ) -> Result<Option<Deviation>, Refusal> {
        let view = self.view()?;
        let inputs = inputs_of(&view);
        let now = self.clock.now();
        let stage = if address.starts_with("plan:") {
            "execute"
        } else {
            "plan"
        };
        let projection = ValueProjection::from_view(view, inputs.signals.iter().cloned());
        let facts = LensFacts {
            now: &now,
            flow_targets: &inputs.flow_targets,
            incidents: &inputs.incidents,
        };
        let filter = Filter {
            reaches: Some(stage),
            ..Filter::default()
        };
        let ordered = query::owner_lens(&projection, &facts, &filter).ordered;
        let Some((advised, chosen)) = query::deviation_of(&ordered, answered) else {
            return Ok(None);
        };
        match why.filter(|w| !w.trim().is_empty()) {
            Some(why) => Ok(Some(Deviation {
                advised,
                chosen,
                why: why.to_owned(),
            })),
            None => Err(Refusal::new("deviation-why-required")
                .with("advised", advised)
                .with("chosen", chosen)),
        }
    }

    /// `query deviations [--since <ts>]`: the takes that differed from the order's advice, oldest first. Reads only.
    pub fn deviations(&self, since: Option<&str>) -> Result<Value, Refusal> {
        let view = self.view()?;
        let rows: Vec<&RecordedDeviation> = view
            .deviations
            .iter()
            .filter(|d| since.is_none_or(|s| d.at.as_str() >= s))
            .collect();
        Ok(json!({ "deviations": rows }))
    }

    /// A successor can advance only a claim on this machine; the adapter verifies its remote parent.
    pub fn advance(
        &self,
        address: &str,
        holder: &str,
        base: &str,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        check_claim_fact_path(address, holder, WritePath::Claim)?;
        let view = self.view()?;
        self.envelope(&view, &who, address, opts, 0)?;
        self.check_claim_kept(&view, address, &who.machine)?;
        let held = self.claims.advance(address, holder, base)?;
        self.record_claim(address, held, None, opts)
    }

    /// Refuses `claim-lost` when origin's claim ref of `address` is no longer this machine's at the epoch the
    /// record holds for it: another machine holds it, or its epoch moved on. Nothing is written.
    fn check_claim_kept(&self, view: &View, address: &str, machine: &str) -> Result<(), Refusal> {
        let recorded = view
            .artifacts
            .get(address)
            .and_then(|a| a.claim.as_ref())
            .map_or(0, |claim| claim.epoch);
        match self.claims.read_holder(address)? {
            Some(origin) => match fgos_work_item::claim_lost(address, &origin, machine, recorded) {
                Some(lost) => Err(lost),
                None => Ok(()),
            },
            None => Ok(()),
        }
    }

    fn record_claim(
        &self,
        address: &str,
        held: ClaimHolder,
        deviation: Option<Deviation>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let (a, h) = (address.to_owned(), held);
        // The ref is already published: the caller's base was checked before it, and a write that landed while the
        // ref crossed the network must not leave the claim unrecorded.
        self.append_all(
            address,
            &WriteOpts {
                base: None,
                key: opts.key.clone(),
            },
            vec![Box::new(move |envelope| {
                Event::ArtifactClaimSet(ArtifactClaimSet {
                    artifact: a,
                    holder: h.holder,
                    host: h.host,
                    base: Some(h.base).filter(|b| !b.is_empty()),
                    claim_ref: Some(h.claim_ref),
                    epoch: Some(h.epoch),
                    claim_id: Some(h.id).filter(|id| !id.is_empty()),
                    deviation,
                    envelope,
                })
            })],
        )
    }

    /// `claim --handoff --to <machine>`: the holder gives its claim to another machine, one epoch higher; the claim
    /// fact records it, so the receiving machine's record already holds the new epoch when it reads the stream.
    /// A pinned item moves only to its pin.
    pub fn handoff(
        &self,
        address: &str,
        holder: &str,
        to: &str,
        reason: Option<&str>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if !matches!(kind_of(address), Some(k) if k != fgos_work_item::model::artifact::ArtifactKind::Phase)
        {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        let who = self.writer()?;
        check_claim_fact_path(address, holder, WritePath::Claim)?;
        if !fgos_identity::machine::valid_machine_id(to) || to == who.machine {
            return Err(Refusal::new("host-invalid").with("host", to));
        }
        let view = self.view()?;
        view.check_claim_release(address, holder)?;
        self.envelope(&view, &who, address, opts, 0)?;
        self.check_claim_kept(&view, address, &who.machine)?;
        if let Some(pin) = view
            .artifacts
            .get(address)
            .and_then(|a| a.host.as_deref())
            .filter(|pin| *pin != to)
        {
            return Err(Refusal::new("item-pinned").with("host", pin));
        }
        let held = self.claims.handoff(address, holder, to)?;
        let mut answer = self.record_claim(address, held.clone(), None, opts)?;
        answer["handedOff"] = json!({"to": to, "epoch": held.epoch, "reason": reason});
        Ok(answer)
    }

    /// `claim --take-over`: this machine takes the claim of a holder whose presence is stale past T or retired,
    /// one epoch higher. Refuses `item-pinned` for a pinned item, `holder-fresh` while the holder's presence is
    /// fresh or was never seen, and tells a taker that lost the race on origin who won. `standing_of` judges a
    /// machine on this machine's clock.
    pub fn take_over(
        &self,
        address: &str,
        holder: &str,
        reason: Option<&str>,
        standing_of: &dyn Fn(&str) -> Result<fgos_work_item::Standing, Refusal>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if !matches!(kind_of(address), Some(k) if k != fgos_work_item::model::artifact::ArtifactKind::Phase)
        {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        let who = self.writer()?;
        check_claim_fact_path(address, holder, WritePath::Claim)?;
        let view = self.view()?;
        self.envelope(&view, &who, address, opts, 0)?;
        let origin = self
            .claims
            .read_holder(address)?
            .ok_or_else(|| Refusal::new(code::CLAIM_NOT_HELD).with("ref", address))?;
        if origin.host == who.machine {
            return Err(refuse_held(&origin, &who.machine));
        }
        if let Some(pin) = view.artifacts.get(address).and_then(|a| a.host.as_deref()) {
            return Err(Refusal::new("item-pinned").with("host", pin));
        }
        let standing = standing_of(&origin.host)?;
        if !standing.takeable() {
            return Err(Refusal::new("holder-fresh")
                .with("host", origin.host.clone())
                .with(
                    "standing",
                    if standing == fgos_work_item::Standing::Fresh {
                        "fresh"
                    } else {
                        "unknown"
                    },
                ));
        }
        let held = self.claims.take_over(address, holder, &origin)?;
        let mut answer = self.record_claim(address, held.clone(), None, opts)?;
        answer["tookOver"] = json!({"from": origin.host, "fromEpoch": origin.epoch,
            "epoch": held.epoch, "reason": reason});
        Ok(answer)
    }

    /// Refuses [`JUDGED_CHANGED`] when the claim of `address` (the record's, else origin's) or its status is no
    /// longer what the caller judged. The caller holds the artifact's effect mutex and has written nothing yet.
    pub fn check_judged(&self, address: &str, judged: &Judged) -> Result<(), Refusal> {
        let mut view = self.view()?;
        let present = match view.claim_of(address) {
            Some(claim) => Some((claim.id.clone(), claim.epoch)),
            None => {
                let held = self.claims.read_holder(address)?;
                // The record lock was given up for origin: the status is read after it.
                view = self.view()?;
                held.map(|held| (Some(held.id).filter(|id| !id.is_empty()), held.epoch))
            }
        };
        let status = view.artifact(address).and_then(|a| a.status.as_deref());
        if present.as_ref() == Some(&judged.claim) && status == judged.status.as_deref() {
            Ok(())
        } else {
            Err(Refusal::new(JUDGED_CHANGED).with("ref", address))
        }
    }

    /// `claim --release`: only the holder, only after the claim ref is deleted.
    pub fn release(
        &self,
        address: &str,
        holder: &str,
        reason: Option<&str>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        view.check_claim_release(address, holder)?;
        self.envelope(&view, &who, address, opts, 0)?;
        self.check_claim_kept(&view, address, &who.machine)?;
        match self.claims.delete(address, holder) {
            // The ref is already gone and the record still names this holder: the release is still to be written.
            Err(e) if e.code == "claim-not-held" && self.claims.read_holder(address)?.is_none() => {
            }
            other => other?,
        }
        let (a, h, host, r) = (
            address.to_owned(),
            holder.to_owned(),
            who.machine.clone(),
            reason.map(str::to_owned),
        );
        self.append_all(
            address,
            &WriteOpts {
                base: None,
                key: opts.key.clone(),
            },
            vec![Box::new(move |envelope| {
                Event::ArtifactClaimReleased(ArtifactClaimReleased {
                    artifact: a,
                    holder: h,
                    host,
                    reason: r,
                    envelope,
                })
            })],
        )
    }

    /// `import <path>`: one file's rendered fields, classified against the view; the valid ones become one
    /// `imported` event attributed to the caller. Answers each field's verdict. The import of a row the record
    /// does not hold yet is its initial load: the file creates the item.
    pub fn import(
        &self,
        id: &str,
        last_render: &str,
        file_text: &str,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        let (verdicts, fields) = self.import_part(&view, &who, id, last_render, file_text)?;
        if let Some(fields) = fields {
            let (mut scratch, mut events) = (view.clone(), Vec::new());
            self.push_fields(&mut scratch, &who, id, opts, fields, &mut events)?;
            self.append_text(&view, &events)?;
        }
        Ok(json!({ "id": id, "fields": verdicts }))
    }

    /// `import <path>` of one row file, its fields and its text: both are judged first, then appended together under
    /// one base check, so a refusal writes nothing.
    pub fn import_file(
        &self,
        id: &str,
        last_render: &str,
        file_text: &str,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        let (verdicts, fields) = self.import_part(&view, &who, id, last_render, file_text)?;
        let body = split_frontmatter(file_text).map_or("", |(_, body)| body);
        let (text, write) = self.judge_text(&view, &who, id, body)?;
        if fields.is_some() || write.is_some() {
            if let Some(base) = &opts.base {
                check_base_version(&view, id, base)?;
            }
        }
        let mut scratch = view.clone();
        let mut events = Vec::new();
        if let Some(fields) = fields {
            self.push_fields(&mut scratch, &who, id, opts, fields, &mut events)?;
        }
        match write {
            Some(TextImport::Copy(event)) => events.push(*event),
            Some(TextImport::Change(change)) => {
                let opts = WriteOpts {
                    base: None,
                    key: opts.key.as_ref().map(|key| format!("{key}@text")),
                };
                self.push_part(&mut scratch, &who, (id, 0), &opts, change, &mut events)?;
            }
            None => {}
        }
        if !events.is_empty() {
            self.append_text(&view, &events)?;
        }
        Ok(json!({ "id": id, "fields": verdicts, "text": text }))
    }

    /// Adds the events of a file's valid fields to `events`: the `imported` event of the fields other than a status
    /// move, when there are any, then the events `set --status` derives from the row as that event leaves it.
    fn push_fields(
        &self,
        scratch: &mut View,
        who: &CallerInfo,
        id: &str,
        opts: &WriteOpts,
        fields: FieldImport,
        events: &mut Vec<Event>,
    ) -> Result<(), Refusal> {
        let first = usize::from(fields.event.is_some());
        if let Some(event) = fields.event {
            self.push_part(scratch, who, (id, 0), opts, event, events)?;
        }
        if let Some(what) = &fields.moved {
            let parts = self.item_parts(scratch, who, id, what)?;
            for (at, part) in parts.into_iter().enumerate() {
                self.push_part(scratch, who, (id, first + at), opts, part, events)?;
            }
        }
        Ok(())
    }

    /// The fields of a file judged against `view`: each field's verdict, and what the valid ones write.
    fn import_part(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        last_render: &str,
        file_text: &str,
    ) -> Result<(Vec<Value>, Option<FieldImport>), Refusal> {
        if !view.items.contains_key(id) {
            return self.import_new(view, id, file_text);
        }
        let changes = diff(Scope::Item, last_render, file_text)
            .map_err(|e| Refusal::new("invalid-field").with("detail", e.0))?;
        let ctx = TransitionCtx {
            caller_is_person: !who.is_agent,
            ..TransitionCtx::default()
        };
        let classified = classify(view, self.registry, id, &changes, &[], &ctx)?;
        let mut fields: BTreeMap<String, Value> = BTreeMap::new();
        let mut verdicts: Vec<(&str, String)> = Vec::new();
        let mut status = None;
        for c in &classified {
            let name = c.change.field.as_str();
            let word = match (&c.verdict, c.change.now.as_ref().map(event_value)) {
                (Verdict::BothSides, _) => "both-sides".to_owned(),
                // `classify` knows neither the row's stage nor what `set` requires, so its answer on a status word
                // is not used: `status_move` is the judge.
                (_, Some(Value::String(wanted))) if name == "status" => {
                    status = Some(wanted);
                    "import".to_owned()
                }
                (Verdict::Import, now) => {
                    fields.insert(name.to_owned(), now.unwrap_or(Value::Null));
                    "import".to_owned()
                }
                (Verdict::Refuse(r), _) => format!("refused:{}", r.code),
            };
            verdicts.push((name, word));
        }
        let mut moved = None;
        if let Some(wanted) = status {
            match self.status_move(view, who, id, wanted, &mut fields) {
                Ok(what) => moved = what,
                Err(refusal) => {
                    refuse_field(&mut verdicts, "status", &refusal);
                    // A layer-c name the file changed was judged against the refused status: it is judged again
                    // against the status the row keeps.
                    if let Err(refusal) = self.kept_layer_c(&view.items[id], &fields) {
                        fields.remove("statusC");
                        refuse_field(&mut verdicts, "statusC", &refusal);
                    }
                }
            }
        }
        let event = (!fields.is_empty()).then(|| imported(id, fields, file_text));
        let import = (event.is_some() || moved.is_some()).then_some(FieldImport { event, moved });
        let verdicts = verdicts
            .into_iter()
            .map(|(field, verdict)| json!({ "field": field, "verdict": verdict }))
            .collect();
        Ok((verdicts, import))
    }

    /// Judges an imported status word of the held row `id`, and takes it into `fields` or out as a move. The file
    /// shows the layer-b name and the record keeps the layer-a one. A word of the status the row already has
    /// renames its layer-b status only, for which `set` has no move. A move to another layer-a status is `set`'s,
    /// with the layer-c name the file changed, and `set`'s own derivation is the one judge of it.
    fn status_move(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        wanted: String,
        fields: &mut BTreeMap<String, Value>,
    ) -> Result<Option<SetItem>, Refusal> {
        let item = &view.items[id];
        let text = |name: &str| fields.get(name).and_then(Value::as_str).map(str::to_owned);
        let domain = text("domain").unwrap_or_else(|| item.domain.clone());
        let spec = self
            .registry
            .domain(&domain)
            .ok_or_else(|| Refusal::new(code::UNKNOWN_DOMAIN).with("domain", domain.clone()))?;
        // A word the domain does not map is never a rename, even when it spells the row's own status.
        if spec.a_of_b(&wanted).as_ref() == Some(&item.status) {
            if item.status_b.as_ref().unwrap_or(&item.status) != &wanted {
                fields.insert("statusB".to_owned(), Value::String(wanted));
            }
            return Ok(None);
        }
        // Judged on the domain and work type the file's other fields give the row, as it will be written.
        let judged = SetItem {
            status: Some(wanted.clone()),
            status_c: text("statusC"),
            domain: text("domain"),
            work_type: text("workType"),
            ..SetItem::default()
        };
        self.item_parts(view, who, id, &judged)?;
        fields.remove("statusC");
        Ok(Some(SetItem {
            status: Some(wanted),
            status_c: judged.status_c,
            ..SetItem::default()
        }))
    }

    /// Whether the layer-c name among `fields` fits the status `item` has.
    fn kept_layer_c(
        &self,
        item: &fgos_work_item::model::item::Item,
        fields: &BTreeMap<String, Value>,
    ) -> Result<(), Refusal> {
        let text = |name: &str| fields.get(name).and_then(Value::as_str);
        let Some(c) = text("statusC") else {
            return Ok(());
        };
        let domain = text("domain").unwrap_or(&item.domain);
        let spec = self
            .registry
            .domain(domain)
            .ok_or_else(|| Refusal::new(code::UNKNOWN_DOMAIN).with("domain", domain))?;
        spec.check_layer_c(text("workType").unwrap_or(&item.work_type), c, &item.status)
    }

    /// The initial load: a row whose item the record does not hold yet creates it. One `imported` event carries
    /// every fact the file gives the item, the layer-a status and the stage the door derived from it, and the
    /// file's blob sha, attributed to the caller; the file then renders back to itself. Re-importing the unchanged
    /// file writes nothing, and a later hand edit is classified against the item this created, as any import of an
    /// item the record holds.
    fn import_new(
        &self,
        view: &View,
        id: &str,
        file_text: &str,
    ) -> Result<(Vec<Value>, Option<FieldImport>), Refusal> {
        // A row id never carries an address separator: `plan:<dir>` or `plan:<dir>#phase-<id>` names another
        // record, and loading one of those would create an item no backlog row names.
        if id.contains(':') || id.contains('#') {
            return Err(Refusal::new("invalid-field")
                .with("field", "id")
                .with("reason", "not-a-row-id")
                .with("id", id));
        }
        let now = self.clock.now();
        let item = item_of_text(view, self.registry, id, file_text, &now)?;
        let mut facts: Vec<(&str, Value)> = vec![
            ("title", json!(item.title)),
            ("status", json!(item.status)),
            ("statusCategory", json!(item.status_category)),
            ("priority", json!(item.priority)),
            ("area", json!(item.area)),
            ("domain", json!(item.domain)),
            ("workType", json!(item.work_type)),
            ("created", json!(item.created)),
        ];
        for (key, value) in [
            ("statusB", &item.status_b),
            ("statusC", &item.status_c),
            ("stage", &item.stage),
            ("step", &item.step),
            ("goal", &item.goal),
            ("reviewed", &item.reviewed),
            ("ceiling", &item.ceiling),
            ("parkReason", &item.park_reason),
            ("notBefore", &item.not_before),
            ("waitingOn", &item.waiting_on),
            ("createdBy", &item.created_by),
            ("discoveredFrom", &item.links.discovered_from),
            ("parent", &item.links.parent),
            ("mergedInto", &item.links.merged_into),
        ] {
            if let Some(value) = value {
                facts.push((key, json!(value)));
            }
        }
        if let Some(rank) = item.goal_rank {
            facts.push(("goalRank", json!(rank)));
        }
        if let Some(active) = item.active {
            facts.push(("active", json!(active)));
        }
        if !item.links.source.is_empty() {
            facts.push(("source", json!(item.links.source)));
        }
        if !item.links.depends_on.is_empty() {
            facts.push(("dependsOn", json!(item.links.depends_on)));
        }
        let verdicts: Vec<Value> = facts
            .iter()
            .map(|(field, _)| json!({ "field": field, "verdict": "import" }))
            .collect();
        let fields: BTreeMap<String, Value> = facts
            .into_iter()
            .map(|(field, value)| (field.to_owned(), value))
            .collect();
        let import = FieldImport {
            event: Some(imported(id, fields, file_text)),
            moved: None,
        };
        Ok((verdicts, Some(import)))
    }

    // ---- reads ----------------------------------------------------------------------------------------------

    /// `show <id>`: the item's facts, its pending file when a land has not carried it yet, and a plan or
    /// discussion's facts and claim.
    pub fn show(&self, id: &str) -> Result<Value, Refusal> {
        self.show_over(&self.view()?, id)
    }

    /// [`Door::show`] over a view the caller already folded, so a verb that also needs the view reads the stream once.
    pub fn show_over(&self, view: &View, id: &str) -> Result<Value, Refusal> {
        if let Some(item) = view.items.get(id) {
            let mut out = serde_json::to_value(item).unwrap_or(Value::Null);
            mark_stale_proposals(view, item, &mut out);
            out["version"] = json!(view.version(id));
            out["claimed"] = json!(false);
            let pending = self
                .pending
                .list()
                .unwrap_or_default()
                .into_iter()
                .find(|f| file_names_id(f, id));
            if let Some(file) = pending {
                out["pendingFile"] = json!(file.path);
            }
            return Ok(out);
        }
        if let Some(artifact) = view.artifact(id) {
            let mut out = serde_json::to_value(artifact).unwrap_or(Value::Null);
            // One discussion, one item: the asked address answers with the claim held under either form.
            out["address"] = json!(id);
            out["claim"] = json!(view.claim_of(id));
            out["version"] = json!(view.version(id));
            // The facts the fold held out as written under an older claim epoch: review entries, not state.
            let held_out: Vec<_> = view
                .stale_epoch_events
                .iter()
                .filter(|e| e.artifact == id || e.artifact.starts_with(&format!("{id}#")))
                .collect();
            if !held_out.is_empty() {
                out["staleEpochEvents"] = json!(held_out);
            }
            return Ok(out);
        }
        Err(Refusal::new(code::UNKNOWN_ITEM).with("id", id))
    }

    /// `query ready|order`: the one value order, as the owner lens or the agent lens the caller names, over the open
    /// items the filter keeps. `ready` keeps the items `ready` answers that no active claim works on; `order` keeps
    /// every open non-goal item and adds each item's dependency layer. Each item answers its reasons on one line.
    /// Nothing is written.
    pub fn query_ordered(
        &self,
        which: &str,
        lens: &LensQuery,
        inputs_of: &dyn Fn(&View) -> LensInputs,
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        let inputs = inputs_of(&view);
        let now = self.clock.now();
        let criteria = match &lens.criteria {
            None => None,
            Some(words) => Some(
                words
                    .iter()
                    .map(|w| {
                        Criterion::parse(w).ok_or_else(|| {
                            Refusal::new("unknown-criterion").with("criterion", w.as_str())
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        };
        let projection = ValueProjection::from_view(view.clone(), inputs.signals.iter().cloned());
        let facts = LensFacts {
            now: &now,
            flow_targets: &inputs.flow_targets,
            incidents: &inputs.incidents,
        };
        let filter = Filter {
            reaches: None,
            ready: which == "ready",
            area: lens.area.as_deref(),
            domain: lens.domain.as_deref(),
            stage: lens.stage.as_deref(),
        };
        let mut ordered = match &criteria {
            None => query::owner_lens(&projection, &facts, &filter).ordered,
            Some(criteria) => query::agent_lens(&projection, &facts, &filter, criteria),
        };
        let reasons = |o: &query::Ordered| -> Vec<Value> {
            o.reasons
                .iter()
                .map(|r| json!({"code": r.code, "detail": r.detail}))
                .collect()
        };
        if which == "ready" {
            ordered.retain(|o| !claimed(&view, &o.id));
            let ids: Vec<&str> = ordered.iter().map(|o| o.id.as_str()).collect();
            let items: Vec<Value> = ordered
                .iter()
                .map(|o| json!({"id": o.id, "line": o.line(), "reasons": reasons(o)}))
                .collect();
            return Ok(json!({ "ready": ids, "items": items }));
        }
        let layers = query::order(&view)
            .map_err(|e| Refusal::new("cycle").with("detail", format!("{e:?}")))?;
        let layer_of = |id: &str| layers.layers.iter().position(|l| l.iter().any(|i| i == id));
        let items: Vec<Value> = ordered
            .iter()
            .map(|o| {
                json!({
                    "id": o.id,
                    "layer": layer_of(&o.id),
                    "bucket": o.bucket.code(),
                    "vector": projection.vector(&o.id),
                    "line": o.line(),
                    "reasons": reasons(o),
                })
            })
            .collect();
        let lens_name = lens
            .criteria
            .as_ref()
            .map_or(json!("owner"), |words| json!(words));
        Ok(json!({
            "lens": lens_name,
            "items": items,
            "layers": layers.layers,
            "cyclic": layers.cyclic,
            "cycleMembers": layers.cycle_members,
        }))
    }

    /// `query <what-if|stale-blocked|top-unblock|goal|goals|health>` (`ready` and `order` are [`Door::query_ordered`]).
    /// `stale-blocked` takes a cutoff of [`STALE_DAYS`] days before `now`.
    /// `active_themes` are the ids of the project's active strategic themes, read by the caller; `query goals` names
    /// the themes no active goal serves from them.
    pub fn query(
        &self,
        which: &str,
        arg: Option<&str>,
        active_themes: &[String],
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        let now = self.clock.now();
        let known = |id: &str| check_item_exists(&view, id);
        Ok(match which {
            "what-if" => {
                let id = arg.ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", ""))?;
                known(id)?;
                json!({ "unblocks": query::what_if(&view, &now, id) })
            }
            "stale-blocked" => {
                let cutoff = days_before(&now, STALE_DAYS);
                let rows: Vec<Value> = query::stale_blocked(&view, &cutoff)
                    .into_iter()
                    .map(|r| json!({"id": r.id, "status": r.status, "created": r.created}))
                    .collect();
                json!({ "staleBlocked": rows })
            }
            "top-unblock" => {
                if let Some(goal) = arg {
                    known(goal)?;
                }
                let rows: Vec<Value> = query::top_unblock(&view, arg, 5).into_iter().map(|p| json!({"id": p.id, "unblocks": p.unblocks, "newlyUnblocks": p.newly_unblocks})).collect();
                json!({ "picks": rows })
            }
            "goal" => {
                let id = arg.ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", ""))?;
                known(id)?;
                json!({ "scope": query::goal_scope(&view, id) })
            }
            "health" => {
                let stale =
                    |item: &fgos_work_item::model::item::Item,
                     p: &fgos_work_item::model::event::ProposedEdge| {
                        pair_digest(&view, &item.id, &p.to) != p.pair_digest
                    };
                let h = query::health(&view, &now, &stale);
                json!({ "health": {
                    "openRows": h.open_rows,
                    "rowsWithNoEdge": h.rows_with_no_edge,
                    "readyWithOpenNeighbour": h.ready_with_open_neighbour,
                    "proposedWaiting": h.proposed_waiting,
                    "staleProposed": h.stale_proposed,
                    "redundantEdges": h.redundant_edges,
                    "supersedesOpen": h.supersedes_open,
                } })
            }
            "goals" => {
                let goals = query::goals(&view);
                let (without, unserved) = query::theme_gaps(&goals, active_themes);
                let rows: Vec<Value> = goals.into_iter().map(|g| json!({"id": g.id, "title": g.title, "goalRank": g.goal_rank, "reviewed": g.reviewed, "active": g.active, "strategicTheme": g.strategic_theme})).collect();
                json!({ "goals": rows, "withoutStrategicTheme": without, "strategicThemesWithoutGoal": unserved })
            }
            other => return Err(Refusal::new("unknown-query").with("query", other)),
        })
    }

    /// `query suggest [id]`: candidate edges from the rows' texts (`texts`: row id to title and body, read by the
    /// host). Reads only: no edge is written, the agent that takes a row decides.
    pub fn suggest(
        &self,
        texts: &BTreeMap<String, String>,
        id: Option<&str>,
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        if let Some(id) = id {
            check_item_exists(&view, id)?;
        }
        let rows: Vec<Value> = query::suggest(&view, texts, id)
            .into_iter()
            .map(|s| json!({"from": s.from, "to": s.to, "relation": s.relation, "blocking": s.blocking, "signal": s.signal, "evidence": s.evidence}))
            .collect();
        Ok(json!({ "suggestions": rows }))
    }

    /// The rendered file of an item over the prose the pending store or the caller holds.
    pub fn render(&self, id: &str, prose: &str) -> Result<String, Refusal> {
        Ok(render_item(&self.view()?, id, prose)?.text)
    }
}

// ---- the text of a row ----------------------------------------------------------------------------------------

/// A row whose text is over this many bytes is written and answered with a reminder.
pub const TEXT_WARN_BYTES: usize = 10 * 1024;
/// The most rows one append of the copy carries.
const COPY_BATCH: usize = 200;

/// One text command of `set`: what the writer gave on stdin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextWrite {
    /// A note after the notes the row holds.
    Append(String),
    /// A whole section anew.
    Rewrite { section: Section, text: String },
    /// `old`, found exactly once in the section, becomes `new`.
    Replace {
        section: Section,
        old: String,
        new: String,
    },
}

/// A row file of the main checkout as the copy reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowSource {
    /// The id the file names; none for a file that names none.
    pub id: Option<String>,
    pub path: String,
    /// The body below the frontmatter, or why the file cannot be copied.
    pub body: Result<String, String>,
}

/// The sections a file body holds; none for a body with no text at all.
pub fn text_of_body(body: &str) -> Option<CreatedText> {
    Some(split_body(body).text).filter(|text| *text != CreatedText::default())
}

/// The word a section is named by in a command.
pub fn section_word(section: Section) -> &'static str {
    match section {
        Section::Why => "why",
        Section::DoneWhen => "done-when",
        Section::Notes => "notes",
    }
}

fn sections_of(text: &CreatedText) -> impl Iterator<Item = (Section, &String)> {
    Section::ALL
        .into_iter()
        .zip([&text.why, &text.done_when, &text.notes])
        .filter_map(|(section, part)| Some((section, part.as_ref()?)))
}

/// What a section holds for text a writer gave: no text and an unclosed fence are refused.
fn given_text(text: &str) -> Result<String, Refusal> {
    let text = section_text(text);
    if text.is_empty() {
        return Err(Refusal::new("text-empty"));
    }
    closed_fences(&text)?;
    Ok(text)
}

fn closed_fences(text: &str) -> Result<(), Refusal> {
    if unclosed_fence(text) {
        return Err(Refusal::new("text-unclosed-fence"));
    }
    Ok(())
}

/// The first line of the file `body` that the text of `row` does not give back; `None` when the row holds that text,
/// with or without the notes appended since.
fn unmatched_line(body: &str, row: &TextRow) -> Option<String> {
    let mut text = row.text();
    let line = first_difference(body, &text)?;
    text.notes.clone_from(&row.notes);
    first_difference(body, &text).map(|_| line)
}

impl Door<'_> {
    /// An envelope outside the version chain: a note append or a copy, which no other write can lose or push out.
    fn append_envelope(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        opts: &WriteOpts,
    ) -> Result<Envelope, Refusal> {
        let opts = WriteOpts {
            base: None,
            key: opts.key.clone(),
        };
        let mut envelope = self.envelope(view, who, id, &opts, 0)?;
        envelope.base_version = NEVER_BASE.to_owned();
        Ok(envelope)
    }

    /// The one-time copy of a row's file text: it applies only where the record holds no text of the row.
    fn copy_event(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        text: &CreatedText,
    ) -> Result<Event, Refusal> {
        // It names no appended note as seen, so a note appended before it stays after its text.
        let sections = sections_of(text)
            .map(|(section, now)| {
                let change = SectionChange {
                    now: now.clone(),
                    was: String::new(),
                    seen: Vec::new(),
                };
                (section, change)
            })
            .collect();
        let envelope = self.append_envelope(view, who, id, &WriteOpts::default())?;
        Ok(text_event(id, Some(sections), None, true, envelope))
    }

    /// Appends the events of one text write together, or nothing; answers the view after it.
    fn append_text(&self, view: &View, events: &[Event]) -> Result<View, Refusal> {
        let mut fresh = view.clone();
        if !self.log.append_all_onto(&mut fresh, events, &|_| true)? {
            let target = events.last().map_or("", Event::target);
            return Err(Refusal::new(code::STALE_BASE_VERSION)
                .with("expected", view.version(target))
                .with("actual", fresh.version(target)));
        }
        Ok(fresh)
    }

    /// `set <row> --append-note|--rewrite|--replace`: one text write. A row not copied yet is copied from `file` (the
    /// text of its row file) in the same append. A refused command writes nothing.
    pub fn set_text(
        &self,
        id: &str,
        write: &TextWrite,
        file: Option<&CreatedText>,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        check_item_exists(&view, id)?;
        let mut row = self.log.text_row(id)?;
        let mut events = Vec::new();
        if let Some(text) = file.filter(|_| !row.has_text()) {
            let copy = self.copy_event(&view, &who, id, text)?;
            row.apply(&copy);
            events.push(copy);
        }
        let copied = !events.is_empty();
        let event = match write {
            TextWrite::Append(text) => {
                let note = given_text(text)?;
                let envelope = self.append_envelope(&view, &who, id, opts)?;
                text_event(id, None, Some(note), false, envelope)
            }
            TextWrite::Rewrite { section, text } => {
                let now = given_text(text)?;
                self.section_event(&who, (&view, id), &row, (*section, now), opts)?
            }
            TextWrite::Replace { section, old, new } => {
                if old.is_empty() {
                    return Err(Refusal::new("text-empty"));
                }
                let was = row.section(*section).unwrap_or_default();
                let found = was
                    .char_indices()
                    .filter(|(at, _)| was[*at..].starts_with(old.as_str()))
                    .count();
                if found != 1 {
                    let refusal = if found == 0 {
                        Refusal::new("text-moved")
                    } else {
                        Refusal::new("text-ambiguous")
                    };
                    return Err(refusal
                        .with("id", id)
                        .with("section", section_word(*section))
                        .with("current", was));
                }
                let now = section_text(&was.replacen(old.as_str(), new, 1));
                closed_fences(&now)?;
                self.section_event(&who, (&view, id), &row, (*section, now), opts)?
            }
        };
        row.apply(&event);
        events.push(event);
        let fresh = self.append_text(&view, &events)?;
        let bytes: usize = Section::ALL
            .iter()
            .filter_map(|s| row.section(*s))
            .map(|text| text.len())
            .sum();
        let mut answer = json!({
            "target": id,
            "version": fresh.version(id),
            "copied": copied,
            "textBytes": bytes,
        });
        if bytes > TEXT_WARN_BYTES {
            answer["warnings"] = json!([format!(
                "text-large: the row holds {bytes} bytes of text, over {TEXT_WARN_BYTES}: move detail to a report file"
            )]);
        }
        Ok(answer)
    }

    /// The change of a whole section of `row` to `now`, on the current version. A notes change names the appended
    /// notes the row read here holds, which `now` stands for; one that arrives meanwhile stays after it.
    fn section_event(
        &self,
        who: &CallerInfo,
        (view, id): (&View, &str),
        row: &TextRow,
        (section, now): (Section, String),
        opts: &WriteOpts,
    ) -> Result<Event, Refusal> {
        let change = SectionChange {
            now,
            was: row.section(section).unwrap_or_default(),
            seen: match section {
                Section::Notes => row.note_keys(),
                _ => Vec::new(),
            },
        };
        let envelope = self.envelope(view, who, id, opts, 0)?;
        let text = BTreeMap::from([(section, change)]);
        Ok(text_event(id, Some(text), None, false, envelope))
    }

    /// The text of one hand-edited row file judged against `view`: each section's verdict, and what to write. Each
    /// section the record reads otherwise is written over it; a text the record held before and has since changed is
    /// not brought back. A row not copied yet takes the whole text.
    fn judge_text(
        &self,
        view: &View,
        who: &CallerInfo,
        id: &str,
        body: &str,
    ) -> Result<(Vec<Value>, Option<TextImport>), Refusal> {
        let Some(text) = text_of_body(body) else {
            return Ok((Vec::new(), None));
        };
        let row = self.log.text_row(id)?;
        let verdict = |section: Section, word: &str| json!({ "section": section_word(section), "verdict": word });
        if !row.has_text() {
            let mut verdicts = Vec::new();
            for (section, now) in sections_of(&text) {
                closed_fences(now)?;
                verdicts.push(verdict(section, "import"));
            }
            let copy = self.copy_event(view, who, id, &text)?;
            return Ok((verdicts, Some(TextImport::Copy(Box::new(copy)))));
        }
        let mut verdicts = Vec::new();
        let mut changes = BTreeMap::new();
        let mut events: Option<Vec<Event>> = None;
        for (section, now) in sections_of(&text) {
            let was = row.section(section).unwrap_or_default();
            // The file's writer saw an appended note when the file holds it; any other stays after the file's text.
            let (mut seen, mut unseen) = (Vec::new(), Vec::new());
            if section == Section::Notes {
                for note in &row.appended {
                    if now.contains(&note.text) {
                        seen.push(note.key.clone());
                    } else {
                        unseen.push(note.text.as_str());
                    }
                }
            }
            let merged = std::iter::once(now.as_str())
                .chain(unseen)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("\n\n");
            if merged == was {
                verdicts.push(verdict(section, "same"));
                continue;
            }
            if events.is_none() {
                let read = self.log.read_since(0)?;
                events = Some(read.into_iter().map(|(_, e)| e).collect());
            }
            let earlier = history(events.iter().flatten(), id, section);
            if earlier.iter().any(|past| past.was == *now) {
                verdicts.push(verdict(section, "refused:text-behind-record"));
                continue;
            }
            closed_fences(now)?;
            let now = now.clone();
            changes.insert(section, SectionChange { now, was, seen });
            verdicts.push(verdict(section, "import"));
        }
        let write = (!changes.is_empty()).then(|| {
            let id = id.to_owned();
            TextImport::Change(Box::new(move |envelope| {
                text_event(&id, Some(changes), None, false, envelope)
            }))
        });
        Ok((verdicts, write))
    }

    /// `import --text [--check]`: every row file's text into the record. A row whose text the record holds is never
    /// replaced, and no copy moves a version, so it pushes out no fact written at the same time. Each copied row is
    /// compared with its file again after the append. `check` writes nothing.
    pub fn copy_rows(&self, files: &[RowSource], check: bool) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        let held = self.log.text_rows()?;
        let mut paths: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for file in files {
            if let Some(id) = &file.id {
                paths.entry(id).or_default().push(&file.path);
            }
        }
        let mut answers = Vec::new();
        let mut events = Vec::new();
        let mut copied: Vec<(usize, &str, &str)> = Vec::new();
        for file in files {
            let broken = |why: String| ("broken", "detail", why);
            let (word, field, said) = match (&file.id, &file.body) {
                (_, Err(why)) => broken(why.clone()),
                (None, _) => broken("the file names no id in its frontmatter".to_owned()),
                (Some(id), _) if !view.items.contains_key(id) => {
                    broken("the record holds no such row".to_owned())
                }
                (Some(id), _) if paths[id.as_str()].len() > 1 => broken(format!(
                    "the row is in {}",
                    paths[id.as_str()].join(" and ")
                )),
                (Some(id), Ok(body)) => {
                    let mut row = held.get(id).cloned().unwrap_or_default();
                    if row.has_text() {
                        match unmatched_line(body, &row) {
                            None => ("already", "", String::new()),
                            Some(line) => ("unmatched", "line", line),
                        }
                    } else if let Some(text) = text_of_body(body) {
                        let copy = self.copy_event(&view, &who, id, &text)?;
                        row.apply(&copy);
                        match unmatched_line(body, &row) {
                            Some(line) => ("unmatched", "line", line),
                            None => {
                                events.push(copy);
                                copied.push((answers.len(), id, body));
                                ("copied", "", String::new())
                            }
                        }
                    } else {
                        broken("the file holds no text".to_owned())
                    }
                }
            };
            let mut answer = json!({ "id": file.id, "path": file.path, "verdict": word });
            if !field.is_empty() {
                answer[field] = json!(said);
            }
            answers.push(answer);
        }
        if !check && !events.is_empty() {
            let mut view = view.clone();
            for batch in events.chunks(COPY_BATCH) {
                view = self.append_text(&view, batch)?;
            }
            let after = self.log.text_rows()?;
            for (at, id, body) in copied {
                let row = after.get(id).cloned().unwrap_or_default();
                if let Some(line) = unmatched_line(body, &row) {
                    answers[at]["verdict"] = json!("unmatched");
                    answers[at]["line"] = json!(line);
                }
            }
        }
        let count = |word: &str| answers.iter().filter(|a| a["verdict"] == word).count();
        let counts = json!({
            "copied": count("copied"),
            "already": count("already"),
            "unmatched": count("unmatched"),
            "broken": count("broken"),
        });
        Ok(json!({ "check": check, "counts": counts, "rows": answers }))
    }
}

/// What the fields of an imported file write.
struct FieldImport {
    /// The `imported` event of every valid field but a status move; none when there is no such field, since the
    /// event contract takes no empty `fields`.
    event: Option<Part<'static>>,
    /// The status change, written as `set` writes it.
    moved: Option<SetItem>,
}

/// What the text of an imported file writes.
enum TextImport {
    /// The one-time copy of a row the record holds no text of.
    Copy(Box<Event>),
    Change(Part<'static>),
}

/// Turns the verdict of `field`, when the file changed it, into `refusal`.
fn refuse_field(verdicts: &mut [(&str, String)], field: &str, refusal: &Refusal) {
    if let Some((_, word)) = verdicts.iter_mut().find(|(name, _)| *name == field) {
        *word = format!("refused:{}", refusal.code);
    }
}

/// The one `imported` event of a file's fields.
fn imported(id: &str, fields: BTreeMap<String, Value>, file_text: &str) -> Part<'static> {
    let (target, sha) = (id.to_owned(), blob_sha(file_text));
    Box::new(move |envelope| {
        Event::Imported(Imported {
            target,
            source: "file".to_owned(),
            fields,
            blob_sha: Some(sha),
            legacy_id: None,
            envelope,
        })
    })
}

/// A facts event that writes only text.
fn text_event(
    id: &str,
    text: Option<BTreeMap<Section, SectionChange>>,
    note_append: Option<String>,
    copied: bool,
    envelope: Envelope,
) -> Event {
    Event::FactsSet(FactsSet {
        host: None,
        prefer_host: None,
        id: id.to_owned(),
        title: None,
        domain: None,
        work_type: None,
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        value: None,
        intent: None,
        text,
        note_append,
        copied,
        envelope,
    })
}

/// The digest of the text of both rows of an edge: what a proposal was judged on, so a later look can tell that
/// either row changed since. A row's text in the record is its id and title.
fn pair_digest(view: &View, from: &str, to: &str) -> String {
    let title = |id: &str| {
        view.items
            .get(id)
            .map_or("", |i| i.title.as_str())
            .to_owned()
    };
    let text = format!("{from}\n{}\n{to}\n{}", title(from), title(to));
    fgos_store_core::envelope::sha256(text.as_bytes())
}

/// Marks each proposed edge of `item` in the shown facts `stale` when either row's text moved since it was written.
fn mark_stale_proposals(view: &View, item: &fgos_work_item::model::item::Item, out: &mut Value) {
    let Some(shown) = out
        .get_mut("links")
        .and_then(|links| links.get_mut("proposed"))
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    for (entry, proposal) in shown.iter_mut().zip(&item.links.proposed) {
        entry["stale"] = json!(pair_digest(view, &item.id, &proposal.to) != proposal.pair_digest);
    }
}

/// A status fact carries the claim epoch the writer saw, so the fold can hold it out when a takeover has moved the
/// claim on. Writing it never needs origin: the epoch is the local record's.
fn stamp_claim_epoch(view: &View, event: &mut Event) {
    if let Event::ArtifactStatusSet(status) = event {
        let base = status
            .artifact
            .split('#')
            .next()
            .unwrap_or(&status.artifact);
        status.envelope.claim_epoch = view.claim_of(base).map(|claim| claim.epoch);
    }
}

/// The caller's key bound to the plan a close closes, the stem of every event key the close writes: the same key
/// given to another plan, or to another write of this one, finds none of them.
fn close_key(opts: &WriteOpts, address: &str) -> Option<String> {
    opts.key.as_ref().map(|key| format!("{key}@{address}"))
}

/// What the close of `address` that first used this key wrote, when the record holds it: the answer of its repeat.
pub fn closed_by_key(view: &View, address: &str, opts: &WriteOpts) -> Option<Value> {
    let key = close_key(opts, address)?;
    let claimed = view.claim_address(address).unwrap_or(address);
    let closed: Vec<&str> = view
        .items
        .keys()
        .filter(|id| view.key_seen(id, &format!("{key}@{id}")))
        .map(String::as_str)
        .collect();
    let release = format!("{key}@release");
    let versions: Vec<&str> = [(address, key.as_str()), (claimed, release.as_str())]
        .into_iter()
        .filter(|(target, key)| view.key_seen(target, key))
        .map(|(_, key)| key)
        .collect();
    (!closed.is_empty() || !versions.is_empty())
        .then(|| json!({ "target": address, "versions": versions, "closed": closed }))
}

/// The rows of `cited` that `view` still holds open: what a plan that is `done` left behind.
pub fn open_rows(view: &View, cited: &[CitedRow]) -> Vec<String> {
    cited
        .iter()
        .filter(|row| {
            view.items
                .get(&row.id)
                .is_some_and(|item| !is_closed(&item.status))
        })
        .map(|row| row.id.clone())
        .collect()
}

/// Whether a close has nothing to write for a row at `status`.
fn is_closed(status: &str) -> bool {
    matches!(status, "done" | "wontfix")
}

/// The command that settles a row a close refuses at `status`.
fn settles(id: &str, status: &str) -> String {
    let keep = "or list it under keepOpen in the plan.md and land that";
    match status {
        "awaiting-human" | "blocked" => format!("fgos backlog set {id} --status todo ({keep})"),
        "awaiting-approval" => {
            format!("fgos backlog set {id} --status todo --reason <why> ({keep})")
        }
        "paused" => format!("the owner runs `fgos backlog set {id} --status todo` ({keep})"),
        _ => format!("fgos backlog show {id} ({keep})"),
    }
}

/// The claim of `address` this status write ends, with the reason its release records. A plan handed to `ready`
/// by the writer holding its claim ends it (`handed-to-ready`; a holder is a role whole, `lead:S6A` or
/// `head:lead-<handle>-<plan>`, so the writer's role is its leading word). A plan or discussion that goes `done`
/// or `withdrawn` ends the claim this machine holds, whoever writes the status, and so does a discussion that goes
/// `settled` or `paused` for a shaper's claim.
fn ends_claim(
    view: &View,
    address: &str,
    status: &str,
    who: &CallerInfo,
) -> Option<(String, &'static str)> {
    use fgos_work_item::model::artifact::ArtifactKind;
    let kind = kind_of(address)?;
    let claim = view.claim_of(address)?;
    match status {
        "settled" | "paused" if kind == ArtifactKind::Discussion => (claim.host == who.machine
            && fgos_supervision::portfolio::shaper_claim_ended(&claim.holder, Some(status)))
        .then(|| {
            (
                claim.holder.clone(),
                if status == "settled" {
                    "settled"
                } else {
                    "paused"
                },
            )
        }),
        "done" | "withdrawn" if matches!(kind, ArtifactKind::Plan | ArtifactKind::Discussion) => {
            (claim.host == who.machine).then(|| {
                (
                    claim.holder.clone(),
                    if status == "done" {
                        "done"
                    } else {
                        "withdrawn"
                    },
                )
            })
        }
        "ready" if kind == ArtifactKind::Plan => {
            let word = claim.holder.strip_prefix("head:").unwrap_or(&claim.holder);
            who.roles
                .iter()
                .any(|role| {
                    word.strip_prefix(role.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '-']))
                })
                .then(|| (claim.holder.clone(), "handed-to-ready"))
        }
        _ => None,
    }
}

/// One claim release event part.
fn claim_released(
    address: &str,
    holder: String,
    host: &str,
    reason: &str,
) -> Box<dyn FnOnce(Envelope) -> Event> {
    let (a, host, reason) = (address.to_owned(), host.to_owned(), reason.to_owned());
    Box::new(move |envelope| {
        Event::ArtifactClaimReleased(ArtifactClaimReleased {
            artifact: a,
            holder,
            host,
            reason: Some(reason),
            envelope,
        })
    })
}

/// The refusal of a claim another holder already has: another machine's gives `held-other-machine` (the host is
/// printed as `held-other-machine:<host>`), the same machine's gives `held-claimed` (`held-claimed:<role>`).
fn refuse_held(held: &ClaimHolder, host: &str) -> Refusal {
    if held.host != host {
        Refusal::new("held-other-machine")
            .with("host", held.host.clone())
            .with("holder", held.holder.clone())
    } else {
        Refusal::new("held-claimed").with("holder", held.holder.clone())
    }
}

/// The text a refusal prints: the door-owned claim refusals carry their host or role after a colon.
pub fn refusal_text(refusal: &Refusal) -> String {
    let field = |name: &str| {
        refusal
            .carries
            .get(name)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    match refusal.code.as_str() {
        "held-other-machine" => {
            fgos_work_item::held_other_machine_text(&field("host").unwrap_or_default())
        }
        "held-claimed" => fgos_work_item::held_claimed_text(&field("holder").unwrap_or_default()),
        "claim-lost" => format!("claim-lost:{}", field("host").unwrap_or_default()),
        // The current section is printed as it reads, so the writer can write the command again from it.
        code @ ("text-moved" | "text-ambiguous") => format!(
            "{code}: nothing was written; the {} section of {} now reads:\n{}",
            field("section").unwrap_or_default(),
            field("id").unwrap_or_default(),
            field("current").unwrap_or_default()
        ),
        _ => refusal.to_string(),
    }
}

/// What a `ClaimRef::create` answers when another holder's ref already exists (a lost compare-and-swap).
pub const CLAIM_EXISTS: &str = "claim-exists";

/// Whether a pending file is the item's own: its frontmatter names the id exactly, or its file name is the row's
/// (`<id>-<slug>.md` or `<id>.md`, the name `add` gives a row file).
fn file_names_id(file: &PendingFile, id: &str) -> bool {
    let name = file.path.rsplit('/').next().unwrap_or_default();
    if name == format!("{id}.md") || name.starts_with(&format!("{id}-")) {
        return true;
    }
    let Ok(text) = std::str::from_utf8(&file.bytes) else {
        return false;
    };
    let Some(front) = text
        .strip_prefix("---\n")
        .and_then(|body| body.split("\n---").next())
    else {
        return false;
    };
    front.lines().any(|line| {
        line.strip_prefix("id:")
            .is_some_and(|v| v.trim().trim_matches(|c| c == '"' || c == '\'') == id)
    })
}

/// Whether an active claim of a plan or discussion cites the item: a `todo` item a claim already works on is not
/// ready. A claim cites an item when the item is the claimed plan or discussion's own: `plan:<id>` or
/// `discussion:<id>` with the item's id exactly (a phase address `plan:<id>#phase-<n>` cites its plan's item).
fn claimed(view: &View, id: &str) -> bool {
    view.artifacts.values().any(|a| {
        a.claim.is_some() && {
            let item = a
                .address
                .split_once(':')
                .map_or(a.address.as_str(), |(_, rest)| rest);
            item.split('#').next() == Some(id)
        }
    })
}

/// `now` minus `days`, as a UTC timestamp, by civil-day arithmetic on the date part.
fn days_before(now: &str, days: u64) -> String {
    let parse = |s: &str| -> Option<(i64, i64, i64)> {
        Some((
            s.get(0..4)?.parse().ok()?,
            s.get(5..7)?.parse().ok()?,
            s.get(8..10)?.parse().ok()?,
        ))
    };
    let Some((y, m, d)) = parse(now) else {
        return now.to_owned();
    };
    let Some(today) = u32::try_from(m)
        .ok()
        .zip(u32::try_from(d).ok())
        .and_then(|(m, d)| fgos_host_runtime::civil_time::days_from_civil(y, m, d))
    else {
        return now.to_owned();
    };
    let (year, month, day) =
        fgos_host_runtime::civil_time::civil_from_days(today - i64::try_from(days).unwrap_or(0));
    format!(
        "{year:04}-{month:02}-{day:02}T{}",
        now.get(11..).unwrap_or("00:00:00Z")
    )
}

// ---- adapters -----------------------------------------------------------------------------------------------

/// Wall-clock UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> String {
        fgos_identity::text::iso_utc_now()
    }
}

/// The claim adapter of [`ClaimRef`]: one signed ref per plan or discussion, read and written through [`OriginRef`].
pub struct GitClaims<'a> {
    origin: OriginRef<'a>,
    machine: String,
    /// The calling session's Identity handle, as the door resolved it; written into the ref.
    handle: String,
}

/// The claim refs' own families: a claim is one ref per plan or discussion, published and released on origin. Local
/// writes of it are made holding `claim-ref`; earlier releases made them holding `event-seal`.
const fn claim_family(prefix: &'static str) -> RefFamily {
    RefFamily {
        retired_lock: Some("event-seal"),
        remote: true,
        remote_delete: true,
        ..RefFamily::local(prefix, "claim-ref")
    }
}
pub const PLAN_CLAIMS: RefFamily = claim_family("refs/fgos/claims/plan/");
pub const DISCUSSION_CLAIMS: RefFamily = claim_family("refs/fgos/claims/discussion/");

/// The families this adapter publishes.
const CLAIM_FAMILIES: &[RefFamily] = &[PLAN_CLAIMS, DISCUSSION_CLAIMS];

/// The signature domain of a claim ref: a claim signature is never a valid signature of anything else.
const CLAIM_DOMAIN: &str = "fgos-claim/1\n";

/// The next value of a claim ref: who holds it (role and machine), from which epoch, and, for a handoff, the machine
/// that gives it away and signs it.
struct Next<'a> {
    holder: &'a str,
    host: &'a str,
    handed_by: Option<&'a str>,
    base: &'a str,
    epoch: u64,
    /// The claim this value continues; none makes a new claim, named by the commit that makes it.
    claim: Option<&'a str>,
}

/// The claim a ref holds now: who, the ref's tip to publish over, and the ref's own name.
struct Held {
    holder: ClaimHolder,
    tip: fgos_git::Oid,
    reference: fgos_git::RefName,
}

/// The short address `discussion:ds-<id>` of a discussion claimed by its directory address, when that is another one.
fn short_form(artifact: &str) -> Option<String> {
    let short = fgos_work_item::model::view::short_address(artifact)?;
    (short != artifact).then_some(short)
}

impl<'a> GitClaims<'a> {
    /// Carry the host's work-item mutex into every Git admission and seal acquisition.
    pub fn with_held_lock(mut self, held: &'a fgos_holder_lock::Handle) -> Self {
        self.origin = self.origin.with_held_lock(held);
        self
    }

    /// The Identity handle of the calling session, written into every ref this adapter publishes.
    pub fn with_handle(mut self, handle: &str) -> Self {
        self.handle = handle.to_owned();
        self
    }

    pub fn open(
        root: &std::path::Path,
        state: &std::path::Path,
        machine: &str,
        writer: &str,
    ) -> Result<Self, Refusal> {
        Ok(Self::over(
            OriginRef::open(root, state, writer, CLAIM_FAMILIES)?,
            machine,
        ))
    }

    /// Uses the supplied Git spawn door, including its trusted program and state root.
    pub fn open_with_driver(
        root: &std::path::Path,
        driver: fgos_git::GitDriver,
        state: &std::path::Path,
        machine: &str,
        writer: &str,
    ) -> Result<Self, Refusal> {
        Ok(Self::over(
            OriginRef::open_with_driver(root, driver, state, writer, CLAIM_FAMILIES)?,
            machine,
        ))
    }

    fn over(origin: OriginRef<'a>, machine: &str) -> Self {
        Self {
            origin,
            machine: machine.into(),
            handle: String::new(),
        }
    }

    fn reference(artifact: &str) -> Result<fgos_git::RefName, Refusal> {
        let (kind, id) = artifact
            .split_once(':')
            .ok_or_else(|| Refusal::new("unknown-item"))?;
        if !matches!(kind, "plan" | "discussion") || id.is_empty() || id.contains(['/', '#']) {
            return Err(Refusal::new("unknown-item").with("id", artifact));
        }
        fgos_git::RefName::parse(&format!("refs/fgos/claims/{kind}/{id}"))
            .map_err(|_| Refusal::new("unknown-item").with("id", artifact))
    }

    /// The claim one ref holds, its signature judged.
    fn holder_at(&self, reference: fgos_git::RefName) -> Result<Option<Held>, Refusal> {
        match self.origin.read_signed(&reference, CLAIM_DOMAIN)? {
            Some((doc, tip)) => Self::held_from(doc, tip, reference).map(Some),
            None => Ok(None),
        }
    }

    /// The claim a document of a claim ref states.
    fn held_from(
        doc: Value,
        tip: fgos_git::Oid,
        reference: fgos_git::RefName,
    ) -> Result<Held, Refusal> {
        let field = |key: &str| {
            doc[key]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| Refusal::new("claim-unreadable"))
        };
        Ok(Held {
            holder: ClaimHolder {
                holder: field("holder")?,
                host: field("host")?,
                handle: doc["handle"].as_str().unwrap_or_default().into(),
                epoch: doc["epoch"].as_u64().unwrap_or(0),
                base: doc["base"].as_str().unwrap_or_default().into(),
                claim_ref: reference.as_str().into(),
                id: doc["claim"].as_str().unwrap_or(tip.as_str()).into(),
            },
            tip,
            reference,
        })
    }

    /// The claims origin holds of the addresses `wanted` picks, read together. A ref that cannot be judged (a forged
    /// or foreign one) is left out: it is no claim to act on.
    pub fn claims_on_origin(
        &self,
        wanted: impl Fn(&str) -> bool,
    ) -> Result<Vec<(String, ClaimHolder)>, Refusal> {
        Ok(self
            .claim_refs_on_origin(wanted)?
            .into_iter()
            .filter_map(|(address, held)| Some((address, held?)))
            .collect())
    }

    /// [`Self::claims_on_origin`] that also names each ref that cannot be judged, with no holder: for a caller to
    /// which an unreadable claim differs from none.
    pub fn claim_refs_on_origin(
        &self,
        wanted: impl Fn(&str) -> bool,
    ) -> Result<Vec<(String, Option<ClaimHolder>)>, Refusal> {
        let address = |name: &str| {
            let (kind, id) = name.strip_prefix("refs/fgos/claims/")?.split_once('/')?;
            Some(format!("{kind}:{id}"))
        };
        let families: Vec<&RefFamily> = CLAIM_FAMILIES.iter().collect();
        let found = self
            .origin
            .read_listed_signed(&families, CLAIM_DOMAIN, |name| {
                address(name).is_some_and(|address| wanted(&address))
            })?;
        Ok(found
            .into_iter()
            .filter_map(|(reference, found)| {
                let found_at = address(reference.as_str())?;
                let held = found.and_then(|(doc, tip)| Self::held_from(doc, tip, reference));
                Some((found_at, held.ok().map(|held| held.holder)))
            })
            .collect())
    }

    /// The claim of `artifact`: under its own ref, else, for a discussion, under the short-address ref, which is
    /// honoured and released under its own name.
    fn standing(&self, artifact: &str) -> Result<Option<Held>, Refusal> {
        if let Some(held) = self.holder_at(Self::reference(artifact)?)? {
            return Ok(Some(held));
        }
        match short_form(artifact) {
            Some(short) => self.holder_at(Self::reference(&short)?),
            None => Ok(None),
        }
    }

    fn publish(
        &self,
        reference: &fgos_git::RefName,
        next: Next<'_>,
        parent: Option<fgos_git::Oid>,
    ) -> Result<ClaimHolder, Refusal> {
        if next.holder.is_empty() {
            return Err(Refusal::new("claim-not-held"));
        }
        let mut doc = json!({"holder": next.holder, "host": next.host, "handle": self.handle, "epoch": next.epoch,
                   "base": next.base, "at": SystemClock.now(), "nonce": self.origin.operation()});
        if let Some(from) = next.handed_by {
            doc["from"] = from.into();
        }
        if let Some(claim) = next.claim {
            doc["claim"] = claim.into();
        }
        let (remote, commit) = self
            .origin
            .publish_signed(reference, CLAIM_DOMAIN, doc, parent)?;
        match remote {
            fgos_git::Remote::Acknowledged => Ok(ClaimHolder {
                holder: next.holder.into(),
                host: next.host.into(),
                handle: self.handle.clone(),
                epoch: next.epoch,
                base: next.base.into(),
                claim_ref: reference.as_str().into(),
                id: next.claim.unwrap_or(commit.as_str()).into(),
            }),
            fgos_git::Remote::Rejected => Err(match self.holder_at(reference.clone())? {
                Some(held) => refuse_held(&held.holder, &self.machine),
                None => Refusal::new("claim-push-rejected"),
            }),
            _ => Err(Refusal::new("claim-outcome-unknown")),
        }
    }
}

impl ClaimRef for GitClaims<'_> {
    fn create(
        &self,
        artifact: &str,
        holder: &str,
        host: &str,
        base: &str,
    ) -> Result<ClaimHolder, Refusal> {
        if host != self.machine {
            return Err(Refusal::new("claim-machine-mismatch"));
        }
        // The new ref's own compare-and-swap excludes its own name only.
        if let Some(short) = short_form(artifact) {
            if let Some(held) = self.holder_at(Self::reference(&short)?)? {
                return Err(refuse_held(&held.holder, &self.machine));
            }
        }
        self.publish(
            &Self::reference(artifact)?,
            Next {
                holder,
                host,
                handed_by: None,
                base,
                epoch: 1,
                claim: None,
            },
            None,
        )
    }
    fn advance(&self, artifact: &str, holder: &str, base: &str) -> Result<ClaimHolder, Refusal> {
        let held = self
            .standing(artifact)?
            .ok_or_else(|| Refusal::new("claim-not-held"))?;
        if held.holder.host != self.machine {
            return Err(refuse_held(&held.holder, &self.machine));
        }
        let next = Next {
            holder,
            host: &self.machine,
            handed_by: None,
            base,
            epoch: held.holder.epoch,
            claim: Some(&held.holder.id),
        };
        self.publish(&held.reference, next, Some(held.tip))
    }
    fn handoff(&self, artifact: &str, holder: &str, to: &str) -> Result<ClaimHolder, Refusal> {
        let held = self
            .standing(artifact)?
            .ok_or_else(|| Refusal::new("claim-not-held"))?;
        if held.holder.host != self.machine || held.holder.holder != holder {
            return Err(refuse_held(&held.holder, &self.machine));
        }
        let next = Next {
            holder,
            host: to,
            handed_by: Some(&self.machine),
            base: &held.holder.base,
            epoch: held.holder.epoch + 1,
            claim: Some(&held.holder.id),
        };
        self.publish(&held.reference, next, Some(held.tip))
    }
    fn take_over(
        &self,
        artifact: &str,
        holder: &str,
        from: &ClaimHolder,
    ) -> Result<ClaimHolder, Refusal> {
        let held = self
            .standing(artifact)?
            .ok_or_else(|| Refusal::new("claim-not-held"))?;
        // The tip the caller judged must still be the tip: a claim that moved since was taken by someone else.
        if held.holder.host != from.host
            || held.holder.epoch != from.epoch
            || held.holder.holder != from.holder
        {
            return Err(refuse_held(&held.holder, &self.machine));
        }
        let next = Next {
            holder,
            host: &self.machine,
            handed_by: None,
            base: &held.holder.base,
            epoch: held.holder.epoch + 1,
            claim: Some(&held.holder.id),
        };
        self.publish(&held.reference, next, Some(held.tip))
    }
    fn read_holder(&self, artifact: &str) -> Result<Option<ClaimHolder>, Refusal> {
        Ok(self.standing(artifact)?.map(|held| held.holder))
    }
    fn delete(&self, artifact: &str, holder: &str) -> Result<(), Refusal> {
        let held = self
            .standing(artifact)?
            .ok_or_else(|| Refusal::new("claim-not-held"))?;
        if held.holder.host != self.machine || held.holder.holder != holder {
            return Err(refuse_held(&held.holder, &self.machine));
        }
        match self.origin.delete(&held.reference, &held.tip)? {
            fgos_git::Remote::Acknowledged => Ok(()),
            fgos_git::Remote::Rejected => Err(match self.holder_at(held.reference)? {
                Some(now) => refuse_held(&now.holder, &self.machine),
                None => Refusal::new("claim-not-held"),
            }),
            _ => Err(Refusal::new("claim-outcome-unknown")),
        }
    }
}

/// The domain registry read from `domains/<domain>/compiled.json` under `root`: workTypes from the classification's
/// `kind` list, layer b from `statusLayerB`, the default workflow left to the model's one-stage fallback.
pub struct CompiledRegistry {
    pub root: PathBuf,
}

impl Registry for CompiledRegistry {
    fn domain(&self, domain: &str) -> Option<fgos_work_item::DomainSpec> {
        if domain.is_empty() || domain.contains(['/', '\\', '.']) {
            return None;
        }
        let bytes = fs::read(self.root.join("domains").join(domain).join("compiled.json")).ok()?;
        let doc: Value = serde_json::from_slice(&bytes).ok()?;
        let registry = doc.get("registry")?;
        let strings = |v: Option<&Value>| -> Vec<String> {
            v.and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut work_types = strings(registry.pointer("/classification/kind"));
        if !work_types.iter().any(|w| w == "goal") {
            work_types.push("goal".to_owned());
        }
        let layer_b = registry
            .get("statusLayerB")
            .and_then(Value::as_object)
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_owned())))
                    .collect()
            })
            .unwrap_or_default();
        Some(fgos_work_item::DomainSpec {
            work_types,
            layer_b,
            ..Default::default()
        })
    }
}
