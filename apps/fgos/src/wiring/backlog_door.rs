//! The grown `fgos backlog` door: `add`, `set`, `link`, `show`, `query`, `import` and `claim` over the work-item
//! record. The pure rules live in `fgos-work-item`; this file wires its ports (the Event Store stream, Identity,
//! the clock, the domain registry, the claim ref) and keeps the per-machine view at `.fgos/cache/work-items.json`.
//! A write appends events and renders nothing: frontmatter and `plans/backlog.md` are rendered into the next land
//! that touches the portfolio, and a new row's file waits in the pending-file store until then.
//!
//! This file compiles standalone (test binaries include it by path), so it names only external crates.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use fgos_supervision::pending::{PendingFile, PendingFileStore};
use fgos_work_item::model::artifact::{
    check_artifact_status, check_claim_fact_path, kind_of, WritePath,
};
use fgos_work_item::model::checks::{
    check_base_version, check_classification, check_idempotency, check_item_exists, check_link,
};
use fgos_work_item::model::event::{
    ArtifactClaimReleased, ArtifactClaimSet, ArtifactStatusSet, CeilingSet, Created, Envelope,
    Event, FactsSet, GoalListSet, Imported, LayerCSet, LinkChange, StageSet, StatusSet, Writer,
};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::stage::{check_ceiling, derive_stage, is_last_stage, StageInput};
use fgos_work_item::model::transition::{check_status_transition, TransitionCtx};
use fgos_work_item::model::view::View;
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::render::{blob_sha, classify, diff, render_item, Scope, Verdict};
use fgos_work_item::{
    query, Caller, CallerInfo, ClaimHolder, ClaimRef, Clock, ItemLog, Refusal, Registry,
};
use serde_json::{json, Value};

/// The relations `link` adds or removes.
pub const RELATIONS: [&str; 5] = [
    "source",
    "dependsOn",
    "discoveredFrom",
    "parent",
    "mergedInto",
];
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
    pub status: Option<String>,
    pub reason: Option<String>,
    pub status_c: Option<String>,
    pub work_type: Option<String>,
    pub ceiling: Option<String>,
    pub goal_rank: Option<u64>,
    pub reviewed: Option<String>,
    pub active: Option<bool>,
    pub not_before: Option<String>,
    pub waiting_on: Option<String>,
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

impl Door<'_> {
    // ---- the view -------------------------------------------------------------------------------------------

    /// The view: the whole stream folded on every read, with the events that lost a race dropped. No position in the
    /// stream is kept between reads: the store orders events across machines, so an event fetched later can sort
    /// before events already read.
    pub fn view(&self) -> Result<View, Refusal> {
        Ok(View::fold_converging(self.log.read_since(0)?))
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
            let event = make(self.envelope(&view, &who, target, &step_opts, part)?);
            let key = event.envelope().idempotency_key.clone();
            self.log.append(&event)?;
            view = self.view()?;
            if !view.key_seen(target, &key) {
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

    /// `add`: one `created` event and the row's file as a pending portfolio file. No commit, no merge-slot wait.
    pub fn add(&self, row: &NewRow, opts: &WriteOpts) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        if view.items.contains_key(&row.id) {
            return Err(Refusal::new("item-exists").with("id", row.id.clone()));
        }
        check_classification(self.registry, &row.domain, &row.work_type, None)?;
        let spec = self.registry.domain(&row.domain).unwrap_or_default();
        let status = spec
            .a_of_b("proposed")
            .unwrap_or_else(|| "backlog".to_owned());
        let status_b = Some(if spec.layer_b.is_empty() {
            status.clone()
        } else {
            "proposed".to_owned()
        });
        let category = category_of(&status);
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
            links: None,
            origin: None,
            created: now.get(..10).unwrap_or(&now).to_owned(),
            created_by: Some(format!(
                "{}:{}",
                who.roles.first().map_or("", String::as_str),
                who.handle
            )),
            envelope,
        }));
        // The file first: a failed pending write leaves no item without its file, and a failed append takes the
        // file back.
        let file = PendingFile {
            path: row.path.clone(),
            bytes: row.prose.clone().into_bytes(),
        };
        if let Err(why) = self.pending.record(&file) {
            return Err(Refusal::new("pending-file-write-failed").with("detail", why));
        }
        let key = event.envelope().idempotency_key.clone();
        let appended = self.log.append(&event).and_then(|()| {
            // A concurrent add of the same id wins in the fold; this one is then a stale write.
            if self.view()?.key_seen(&row.id, &key) {
                Ok(())
            } else {
                Err(Refusal::new(code::STALE_BASE_VERSION).with("id", row.id.clone()))
            }
        });
        if let Err(refusal) = appended {
            let _ = self.pending.clear(&[file]);
            return Err(refusal);
        }
        Ok(json!({ "id": row.id, "path": row.path, "version": key, "pending": true }))
    }

    /// `set <id>`: one event per fact changed, in a fixed order. Never a stage: the door derives it.
    pub fn set(&self, id: &str, what: &SetItem, opts: &WriteOpts) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        check_item_exists(&view, id)?;
        let item = view.items[id].clone();
        let spec = self.registry.domain(&item.domain).ok_or_else(|| {
            Refusal::new(code::UNKNOWN_DOMAIN).with("domain", item.domain.clone())
        })?;
        let id_s = id.to_owned();
        let mut build: Vec<Box<dyn FnOnce(Envelope) -> Event + '_>> = Vec::new();
        let mut status_now = item.status.clone();

        if let Some(work_type) = &what.work_type {
            check_classification(self.registry, &item.domain, work_type, None)?;
            let (id, work_type) = (id_s.clone(), work_type.clone());
            build.push(Box::new(move |envelope| {
                Event::FactsSet(FactsSet {
                    id,
                    title: None,
                    domain: None,
                    work_type: Some(work_type),
                    priority: None,
                    area: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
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
                .get(&item.work_type)
                .unwrap_or(&spec.default_workflow);
            let after_last = item
                .stage
                .as_deref()
                .is_some_and(|s| is_last_stage(workflow, s));
            check_status_transition(
                &item.status,
                &to,
                &TransitionCtx {
                    caller_holds_claim: false,
                    reason: what.reason.as_deref(),
                    caller_is_person: !who.is_agent,
                    after_last_stage: after_last,
                },
            )?;
            let status_c = match &what.status_c {
                Some(c) => {
                    spec.check_layer_c(&item.work_type, c, &to)?;
                    Some(c.clone())
                }
                None => Some(spec.default_layer_c(&item.work_type, &to)),
            };
            let derived = derive_stage(
                workflow,
                &StageInput {
                    domain: &item.domain,
                    work_type: &item.work_type,
                    status: &to,
                    recorded_stage: item.stage.as_deref(),
                    step: item.step.as_deref(),
                    ceiling: what.ceiling.as_deref().or(item.ceiling.as_deref()),
                    ..StageInput::default()
                },
            )?;
            let (id, wanted, to_s, reason) = (
                id_s.clone(),
                wanted.clone(),
                to.clone(),
                what.reason.clone(),
            );
            let (not_before, waiting_on) = (what.not_before.clone(), what.waiting_on.clone());
            build.push(Box::new(move |envelope| {
                Event::StatusSet(StatusSet {
                    id,
                    status: to_s.clone(),
                    status_b: Some(wanted),
                    status_c,
                    status_category: category_of(&to_s),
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
                spec.check_layer_c(&item.work_type, c, &status_now)?;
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
                        id,
                        title: None,
                        domain: None,
                        work_type: None,
                        priority: None,
                        area: None,
                        park_reason: None,
                        not_before: not_before.map(Some),
                        waiting_on: waiting_on.map(Some),
                        envelope,
                    })
                }));
            }
        }
        let _ = status_now;
        if let Some(ceiling) = &what.ceiling {
            check_ceiling(ceiling)?;
            let (id, ceiling) = (id_s.clone(), ceiling.clone());
            build.push(Box::new(move |envelope| {
                Event::CeilingSet(CeilingSet {
                    id,
                    ceiling: Some(ceiling),
                    envelope,
                })
            }));
        }
        if what.goal_rank.is_some() || what.reviewed.is_some() || what.active.is_some() {
            let (id, rank, reviewed, active) = (
                id_s.clone(),
                what.goal_rank,
                what.reviewed.clone(),
                what.active,
            );
            build.push(Box::new(move |envelope| {
                Event::GoalListSet(GoalListSet {
                    id,
                    goal: None,
                    goal_rank: rank.map(Some),
                    reviewed,
                    active,
                    envelope,
                })
            }));
        }
        if build.is_empty() {
            return Err(Refusal::new("nothing-to-set").with("id", id));
        }
        self.append_all(id, opts, build)
    }

    /// `link <id>`: add or remove one relation.
    pub fn link(
        &self,
        id: &str,
        relation: &str,
        target: &str,
        remove: bool,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let view = self.view()?;
        if !RELATIONS.contains(&relation) {
            return Err(Refusal::new("unknown-relation").with("relation", relation));
        }
        if remove {
            check_item_exists(&view, id)?;
        } else {
            check_link(&view, id, relation, target)?;
        }
        let (id_s, relation_s, target_s) = (id.to_owned(), relation.to_owned(), target.to_owned());
        self.append_all(
            id,
            opts,
            vec![Box::new(move |envelope| {
                let change = LinkChange {
                    id: id_s,
                    relation: relation_s,
                    target: target_s,
                    envelope,
                };
                if remove {
                    Event::LinkRemoved(change)
                } else {
                    Event::LinkAdded(change)
                }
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
        let (a, s, r, l) = (
            address.to_owned(),
            status.to_owned(),
            reason.map(str::to_owned),
            lifts.map(str::to_owned),
        );
        self.append_all(
            address,
            opts,
            vec![Box::new(move |envelope| {
                Event::ArtifactStatusSet(ArtifactStatusSet {
                    artifact: a,
                    status: s,
                    reason: r,
                    lifts: l,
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
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        if !matches!(kind_of(address), Some(k) if k != fgos_work_item::model::artifact::ArtifactKind::Phase)
        {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", address));
        }
        let who = self.writer()?;
        let held = match self
            .claims
            .create(address, holder, &who.machine, base.unwrap_or(""))
        {
            Ok(held) => held,
            Err(lost) if lost.code == CLAIM_EXISTS => {
                return Err(match self.claims.read_holder(address)? {
                    Some(held) => refuse_held(&held, &who.machine),
                    None => lost,
                });
            }
            Err(other) => return Err(other),
        };
        check_claim_fact_path(address, holder, WritePath::Claim)?;
        let (a, h) = (address.to_owned(), held.clone());
        self.append_all(
            address,
            opts,
            vec![Box::new(move |envelope| {
                Event::ArtifactClaimSet(ArtifactClaimSet {
                    artifact: a,
                    holder: h.holder,
                    host: h.host,
                    base: Some(h.base).filter(|b| !b.is_empty()),
                    claim_ref: Some(h.claim_ref),
                    envelope,
                })
            })],
        )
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
        self.claims.delete(address, holder)?;
        let (a, h, host, r) = (
            address.to_owned(),
            holder.to_owned(),
            who.machine.clone(),
            reason.map(str::to_owned),
        );
        self.append_all(
            address,
            opts,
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
    /// `imported` event attributed to the caller. Answers each field's verdict.
    pub fn import(
        &self,
        id: &str,
        last_render: &str,
        file_text: &str,
        opts: &WriteOpts,
    ) -> Result<Value, Refusal> {
        let who = self.writer()?;
        let view = self.view()?;
        let scope = if view.items.contains_key(id) {
            Scope::Item
        } else {
            return Err(Refusal::new(code::UNKNOWN_ITEM).with("id", id));
        };
        let changes = diff(scope, last_render, file_text)
            .map_err(|e| Refusal::new("invalid-field").with("detail", e.0))?;
        let ctx = TransitionCtx {
            caller_is_person: !who.is_agent,
            ..TransitionCtx::default()
        };
        let classified = classify(&view, self.registry, id, &changes, &[], &ctx)?;
        let mut fields: BTreeMap<String, Value> = BTreeMap::new();
        let mut verdicts = Vec::new();
        for c in &classified {
            let (name, word) = match &c.verdict {
                Verdict::Import => {
                    fields.insert(
                        c.change.field.clone(),
                        c.change
                            .now
                            .as_ref()
                            .map_or(Value::Null, |f| Value::String(f.display())),
                    );
                    (&c.change.field, "import".to_owned())
                }
                Verdict::Refuse(r) => (&c.change.field, format!("refused:{}", r.code)),
                Verdict::BothSides => (&c.change.field, "both-sides".to_owned()),
            };
            verdicts.push(json!({ "field": name, "verdict": word }));
        }
        if !fields.is_empty() {
            let (target, sha) = (id.to_owned(), blob_sha(file_text));
            self.append_all(
                id,
                opts,
                vec![Box::new(move |envelope| {
                    Event::Imported(Imported {
                        target,
                        source: "file".to_owned(),
                        fields,
                        blob_sha: Some(sha),
                        legacy_id: None,
                        envelope,
                    })
                })],
            )?;
        }
        Ok(json!({ "id": id, "fields": verdicts }))
    }

    // ---- reads ----------------------------------------------------------------------------------------------

    /// `show <id>`: the item's facts, its pending file when a land has not carried it yet, and a plan or
    /// discussion's facts and claim.
    pub fn show(&self, id: &str) -> Result<Value, Refusal> {
        let view = self.view()?;
        if let Some(item) = view.items.get(id) {
            let mut out = serde_json::to_value(item).unwrap_or(Value::Null);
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
        if let Some(artifact) = view.artifacts.get(id) {
            let mut out = serde_json::to_value(artifact).unwrap_or(Value::Null);
            out["version"] = json!(view.version(id));
            return Ok(out);
        }
        Err(Refusal::new(code::UNKNOWN_ITEM).with("id", id))
    }

    /// `query <ready|order|what-if|stale-blocked|top-unblock|goal|goals>`. `ready` leaves out an item an active
    /// claim already works on, and `stale-blocked` takes a cutoff of [`STALE_DAYS`] days before `now`.
    pub fn query(&self, which: &str, arg: Option<&str>) -> Result<Value, Refusal> {
        let view = self.view()?;
        let now = self.clock.now();
        let known = |id: &str| check_item_exists(&view, id);
        Ok(match which {
            "ready" => {
                let ids: Vec<String> = query::ready(&view, &now)
                    .into_iter()
                    .filter(|id| !claimed(&view, id))
                    .collect();
                json!({ "ready": ids })
            }
            "order" => match query::order(&view) {
                Ok(o) => {
                    json!({ "layers": o.layers, "cyclic": o.cyclic, "cycleMembers": o.cycle_members })
                }
                Err(e) => return Err(Refusal::new("cycle").with("detail", format!("{e:?}"))),
            },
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
            "goals" => {
                let rows: Vec<Value> = query::goals(&view).into_iter().map(|g| json!({"id": g.id, "title": g.title, "goalRank": g.goal_rank, "reviewed": g.reviewed, "active": g.active})).collect();
                json!({ "goals": rows })
            }
            other => return Err(Refusal::new("unknown-query").with("query", other)),
        })
    }

    /// The rendered file of an item over the prose the pending store or the caller holds.
    pub fn render(&self, id: &str, prose: &str) -> Result<String, Refusal> {
        Ok(render_item(&self.view()?, id, prose)?.text)
    }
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
        "held-other-machine" => format!("held-other-machine:{}", field("host").unwrap_or_default()),
        "held-claimed" => format!("held-claimed:{}", field("holder").unwrap_or_default()),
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

fn category_of(status: &str) -> String {
    vocabulary()
        .layer_a_statuses
        .get(status)
        .map_or_else(|| "todo".to_owned(), |l| l.category.clone())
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
    // days from civil (Howard Hinnant) and back.
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mm + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let z = era * 146_097 + doe - 719_468 - days as i64;
    let z2 = z + 719_468;
    let era = z2.div_euclid(146_097);
    let doe = z2 - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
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
