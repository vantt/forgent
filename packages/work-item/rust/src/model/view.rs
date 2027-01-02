//! The fold: events -> view state. Deterministic and total: an accepted event never fails to apply. A reader folds
//! the whole stream on every read; a position in the stream is no identity, only the order the fold applies in.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::event::{EdgeNote, Event, LinkChange, Links, ProposedEdge, Widen, WidenOp};
use super::item::{Artifact, Claim, Item, LiveWiden};
use super::refusal::{code, Refusal};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub items: BTreeMap<String, Item>,
    pub artifacts: BTreeMap<String, Artifact>,
    /// Target -> idempotency key of the last accepted event on it: the base version a writer must present. A
    /// target with no accepted event has none (the empty version).
    pub versions: BTreeMap<String, String>,
    /// Target -> idempotency keys already recorded.
    pub keys: BTreeMap<String, BTreeSet<String>>,
    /// Target -> keys of its appends and copies: recorded, so a replay adds nothing, and outside the version chain.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub appended_keys: BTreeMap<String, BTreeSet<String>>,
    /// Sequence of the last event applied.
    pub sequence: u64,
    /// Every take that differed from the order's advice, in event order (`query deviations`).
    #[serde(default)]
    pub deviations: Vec<RecordedDeviation>,
    /// The status facts the fold held out because they were written under an older claim epoch by a machine that
    /// is not the claim's current holder, in event order. Review entries: nothing in the view reflects them.
    #[serde(default)]
    pub stale_epoch_events: Vec<StaleEpochEvent>,
}

/// A status fact held out of the fold: written under claim epoch `claim_epoch`, when the artifact's claim was at
/// `current_epoch` and held by `holder_host`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaleEpochEvent {
    pub artifact: String,
    pub status: String,
    pub writer: String,
    pub machine: String,
    pub at: String,
    pub claim_epoch: u64,
    pub current_epoch: u64,
    pub holder_host: String,
}

/// One recorded deviation with the claim that carried it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedDeviation {
    pub artifact: String,
    pub holder: String,
    pub at: String,
    pub advised: String,
    pub chosen: String,
    pub why: String,
}

/// `ds-<id>` of a discussion directory name `ds-<id>-<slug>` or of a short id `ds-<id>`; `None` without one.
pub fn discussion_id(dir: &str) -> Option<String> {
    let mut parts = dir.splitn(3, '-');
    let (ds, id) = (parts.next()?, parts.next()?);
    (ds == "ds" && !id.is_empty()).then(|| format!("ds-{id}"))
}

/// The short address `discussion:ds-<id>` of a discussion named by either of its address forms.
pub fn short_address(address: &str) -> Option<String> {
    let id = discussion_id(address.strip_prefix("discussion:")?)?;
    Some(format!("discussion:{id}"))
}

/// Whether two addresses name one artifact: the same text, or two forms (`discussion:ds-<id>`,
/// `discussion:ds-<id>-<topic>`) of one discussion.
pub fn same_artifact(a: &str, b: &str) -> bool {
    a == b || short_address(a).is_some_and(|short| short_address(b) == Some(short))
}

impl View {
    /// The facts of `address`: its own entry, else, for a discussion, the short address's, else any form's.
    pub fn artifact(&self, address: &str) -> Option<&Artifact> {
        self.artifacts
            .get(address)
            .or_else(|| self.artifacts.get(&short_address(address)?))
            .or_else(|| {
                self.artifacts
                    .iter()
                    .find_map(|(key, a)| same_artifact(key, address).then_some(a))
            })
    }

    /// The address the claim of the artifact `address` names is recorded under: its own when it holds one, else
    /// the other form of the same discussion that does.
    pub fn claim_address(&self, address: &str) -> Option<&str> {
        let claimed = |key: &str, a: &Artifact| a.claim.is_some() && same_artifact(key, address);
        self.artifacts
            .get_key_value(address)
            .filter(|(key, a)| claimed(key, a))
            .or_else(|| self.artifacts.iter().find(|(key, a)| claimed(key, a)))
            .map(|(key, _)| key.as_str())
    }

    /// The claim of the artifact `address` names, under whichever form of it holds one.
    pub fn claim_of(&self, address: &str) -> Option<&Claim> {
        self.artifacts
            .get(self.claim_address(address)?)?
            .claim
            .as_ref()
    }

    /// A discussion is one item under either form of its address: what was just recorded on `address` (status and
    /// pin) stands on every form, and the short address holds it for a form that has no entry yet.
    fn mirror(&mut self, address: &str) {
        let Some(short) = short_address(address) else {
            return;
        };
        let Some(from) = self.artifacts.get(address).cloned() else {
            return;
        };
        self.artifact_mut(&short);
        for (key, a) in &mut self.artifacts {
            if key != address && same_artifact(key, address) {
                a.status.clone_from(&from.status);
                a.reason.clone_from(&from.reason);
                a.lifts.clone_from(&from.lifts);
                a.host.clone_from(&from.host);
                a.prefer_host.clone_from(&from.prefer_host);
            }
        }
    }

    /// A view rebuilt from zero.
    pub fn fold<I: IntoIterator<Item = (u64, Event)>>(events: I) -> Self {
        let mut view = Self::default();
        for (sequence, event) in events {
            view.apply(sequence, &event);
        }
        view
    }

    /// The fold of a stream the store ordered across machines: an event whose base version is not its target's
    /// version at that point, or whose key the target already recorded, lost a race with an earlier event and is
    /// dropped, so every machine converges on one winner. The stream is folded whole on every read: a position in
    /// it is not an identity, since an event fetched later can sort before events already read.
    pub fn fold_converging<I: IntoIterator<Item = (u64, Event)>>(events: I) -> Self {
        let mut view = Self::default();
        for (sequence, event) in events {
            view.apply_converging(sequence, &event);
        }
        view
    }

    /// Applies `event` unless it lost a race (see [`Self::fold_converging`]); answers whether it was applied.
    pub fn apply_converging(&mut self, sequence: u64, event: &Event) -> bool {
        let target = event.target();
        let envelope = event.envelope();
        if event.is_append() {
            let fresh = !self.key_seen(target, &envelope.idempotency_key);
            if fresh {
                self.apply(sequence, event);
            }
            self.sequence = self.sequence.max(sequence);
            return fresh;
        }
        // Only the chain's own keys judge a write of the chain: a release that knows no append records none.
        if envelope.base_version != self.version(target)
            || self
                .keys
                .get(target)
                .is_some_and(|keys| keys.contains(&envelope.idempotency_key))
        {
            self.sequence = self.sequence.max(sequence);
            return false;
        }
        let before = self.version(target).to_owned();
        self.apply(sequence, event);
        self.version(target) != before
    }

    /// Applies `events` in order, each judged as [`Self::apply_converging`] judges it, or none of them: the view is
    /// left as it was when any one would be dropped.
    pub fn apply_all_converging(&mut self, events: &[Event]) -> bool {
        let mut next = self.clone();
        for event in events {
            if !next.apply_converging(next.sequence + 1, event) {
                return false;
            }
        }
        *self = next;
        true
    }

    /// The target's version: the key of the last accepted event on it, empty before the first.
    pub fn version(&self, target: &str) -> &str {
        self.versions.get(target).map_or("", String::as_str)
    }

    pub fn key_seen(&self, target: &str, key: &str) -> bool {
        [&self.keys, &self.appended_keys]
            .iter()
            .any(|held| held.get(target).is_some_and(|keys| keys.contains(key)))
    }

    /// Apply one event. An event at or before the view's sequence is already folded and is skipped, so reading
    /// a stream twice cannot double-apply.
    pub fn apply(&mut self, sequence: u64, event: &Event) {
        if sequence <= self.sequence {
            return;
        }
        self.sequence = sequence;
        if event.is_append() {
            self.appended_keys
                .entry(event.target().to_string())
                .or_default()
                .insert(event.envelope().idempotency_key.clone());
            return;
        }
        let touched = match event {
            Event::Created(e) => self.create(e),
            Event::ArtifactStatusSet(e) => {
                // A held-out fact still takes its place in the target's version chain: the writer's later events
                // name it as their base, and an event that lost the chain would be dropped with it.
                match self.stale_epoch(e) {
                    Some(stale) => self.stale_epoch_events.push(stale),
                    None => {
                        let a = self.artifact_mut(&e.artifact);
                        a.status = Some(e.status.clone());
                        a.reason = e.reason.clone();
                        a.lifts = e.lifts.clone();
                        self.mirror(&e.artifact);
                    }
                }
                true
            }
            Event::ArtifactClaimSet(e) => {
                self.artifact_mut(&e.artifact).claim = Some(Claim {
                    holder: e.holder.clone(),
                    host: e.host.clone(),
                    base: e.base.clone(),
                    claim_ref: e.claim_ref.clone(),
                    epoch: e.epoch.unwrap_or(0),
                    id: e.claim_id.clone(),
                });
                self.mirror(&e.artifact);
                if let Some(d) = &e.deviation {
                    self.deviations.push(RecordedDeviation {
                        artifact: e.artifact.clone(),
                        holder: e.holder.clone(),
                        at: e.envelope.at.clone(),
                        advised: d.advised.clone(),
                        chosen: d.chosen.clone(),
                        why: d.why.clone(),
                    });
                }
                true
            }
            Event::ArtifactClaimReleased(e) => {
                self.artifact_mut(&e.artifact).claim = None;
                true
            }
            Event::ArtifactHostSet(e) => {
                let a = self.artifact_mut(&e.artifact);
                if let Some(v) = &e.host {
                    a.host = v.clone();
                }
                if let Some(v) = &e.prefer_host {
                    a.prefer_host = v.clone();
                }
                if let Some(widen) = &e.widen {
                    apply_widen(&mut a.widens, widen);
                }
                self.mirror(&e.artifact);
                true
            }
            Event::Imported(e) => self.import(e),
            other => self.edit_item(other),
        };
        if touched {
            let target = event.target().to_string();
            // A version is the key of the last accepted event on the target, never a count or a position: an event
            // written on top of one that lost the race names a version that is never reached, so it is dropped too.
            let key = event.envelope().idempotency_key.clone();
            self.versions.insert(target.clone(), key.clone());
            self.keys.entry(target).or_default().insert(key);
        }
    }

    /// The review entry of `e` when it was written under an older claim epoch than its artifact's claim now has, by a
    /// machine other than that claim's holder; `None` when it applies.
    fn stale_epoch(&self, e: &super::event::ArtifactStatusSet) -> Option<StaleEpochEvent> {
        let seen = e.envelope.claim_epoch?;
        let base = e.artifact.split('#').next().unwrap_or(&e.artifact);
        let claim = self.claim_of(base)?;
        (seen < claim.epoch && e.envelope.writer.machine != claim.host).then(|| StaleEpochEvent {
            artifact: e.artifact.clone(),
            status: e.status.clone(),
            writer: e.envelope.writer.handle.clone(),
            machine: e.envelope.writer.machine.clone(),
            at: e.envelope.at.clone(),
            claim_epoch: seen,
            current_epoch: claim.epoch,
            holder_host: claim.host.clone(),
        })
    }

    fn artifact_mut(&mut self, address: &str) -> &mut Artifact {
        // A form that enters the view after the other one starts from what the discussion already holds.
        let known = short_address(address)
            .and_then(|short| self.artifacts.get(&short))
            .filter(|_| !self.artifacts.contains_key(address))
            .map(|a| Artifact {
                address: address.to_string(),
                claim: None,
                imported_blob: None,
                ..a.clone()
            });
        self.artifacts
            .entry(address.to_string())
            .or_insert_with(|| {
                known.unwrap_or_else(|| Artifact {
                    address: address.to_string(),
                    status: None,
                    reason: None,
                    lifts: None,
                    claim: None,
                    imported_blob: None,
                    host: None,
                    prefer_host: None,
                    widens: Vec::new(),
                })
            })
    }

    fn create(&mut self, e: &super::event::Created) -> bool {
        if self.items.contains_key(&e.id) {
            return false;
        }
        let item = Item {
            id: e.id.clone(),
            title: e.title.clone(),
            domain: e.domain.clone(),
            work_type: e.work_type.clone(),
            priority: super::item::held_priority(&e.priority),
            area: e.area.clone(),
            status: e.status.clone(),
            status_b: e.status_b.clone(),
            status_c: e.status_c.clone(),
            status_category: e.status_category.clone(),
            reason: None,
            stage: e.stage.clone(),
            step: e.step.clone(),
            workflow: e.workflow.clone(),
            workflow_digest: e.workflow_digest.clone(),
            goal: e.goal.clone(),
            goal_rank: e.goal_rank,
            strategic_theme: None,
            reviewed: e.reviewed.clone(),
            active: e.active,
            ceiling: e.ceiling.clone(),
            park_reason: e.park_reason.clone(),
            not_before: e.not_before.clone(),
            waiting_on: e.waiting_on.clone(),
            links: e.links.clone().unwrap_or_default(),
            origin: e.origin.clone(),
            created: e.created.clone(),
            created_by: e.created_by.clone(),
            imported_blob: None,
            value: Default::default(),
            host: None,
            prefer_host: None,
            intent: None,
        };
        self.items.insert(e.id.clone(), item);
        true
    }

    fn import(&mut self, e: &super::event::Imported) -> bool {
        // An artifact enters the view at its first event, which may be this import; an item row does not.
        if !self.items.contains_key(&e.target) && super::artifact::kind_of(&e.target).is_some() {
            let artifact = self.artifact_mut(&e.target);
            if e.blob_sha.is_some() {
                artifact.imported_blob = e.blob_sha.clone();
            }
            return true;
        }
        // Initial load: the import of a row the record does not hold yet creates the item, and the patch below
        // fills it from the file's fields. Every later import is an edit of the item it created.
        let item = self
            .items
            .entry(e.target.clone())
            .or_insert_with(|| Item::blank(&e.target));
        let text = |key: &str| {
            e.fields
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        let patch = |slot: &mut String, key: &str| {
            if let Some(v) = text(key) {
                *slot = v;
            }
        };
        patch(&mut item.title, "title");
        patch(&mut item.priority, "priority");
        item.priority = super::item::held_priority(&item.priority);
        patch(&mut item.area, "area");
        patch(&mut item.domain, "domain");
        patch(&mut item.work_type, "workType");
        patch(&mut item.status, "status");
        patch(&mut item.status_category, "statusCategory");
        patch(&mut item.created, "created");
        for (key, slot) in [
            ("statusB", &mut item.status_b),
            ("statusC", &mut item.status_c),
            ("goal", &mut item.goal),
            ("strategicTheme", &mut item.strategic_theme),
            ("ceiling", &mut item.ceiling),
            ("reviewed", &mut item.reviewed),
            ("notBefore", &mut item.not_before),
            ("waitingOn", &mut item.waiting_on),
            ("parkReason", &mut item.park_reason),
            ("createdBy", &mut item.created_by),
            ("step", &mut item.step),
            ("stage", &mut item.stage),
        ] {
            match e.fields.get(key) {
                Some(Value::Null) => *slot = None,
                Some(Value::String(v)) => *slot = Some(v.clone()),
                _ => {}
            }
        }
        match e.fields.get("goalRank") {
            Some(Value::Null) => item.goal_rank = None,
            Some(v) => item.goal_rank = v.as_u64().or(item.goal_rank),
            None => {}
        }
        match e.fields.get("active") {
            Some(Value::Null) => item.active = None,
            Some(v) => item.active = v.as_bool().or(item.active),
            None => {}
        }
        // The links the file carries stay under their rendered names: a list relation, or one target. A null
        // clears its link, since the file said it holds none: keeping the old target would render the link back
        // and rewrite it on every later import of the same file.
        let targets = |text: &str| -> Vec<String> {
            text.split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect()
        };
        // An array, or the one comma-joined string an older import wrote for a list relation.
        let list = |key: &str| -> Option<Vec<String>> {
            match e.fields.get(key)? {
                Value::Null => Some(Vec::new()),
                Value::Array(items) => Some(
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .flat_map(&targets)
                        .collect(),
                ),
                Value::String(text) => Some(targets(text)),
                _ => None,
            }
        };
        let one = |key: &str| -> Option<Option<String>> {
            match e.fields.get(key)? {
                Value::Null => Some(None),
                Value::String(text) => Some(targets(text).into_iter().next()),
                _ => None,
            }
        };
        for (key, slot) in [
            ("source", &mut item.links.source),
            ("dependsOn", &mut item.links.depends_on),
        ] {
            if let Some(v) = list(key) {
                *slot = v;
            }
        }
        for (key, slot) in [
            ("discoveredFrom", &mut item.links.discovered_from),
            ("parent", &mut item.links.parent),
            ("mergedInto", &mut item.links.merged_into),
        ] {
            if let Some(v) = one(key) {
                *slot = v;
            }
        }
        if e.blob_sha.is_some() {
            item.imported_blob = e.blob_sha.clone();
        }
        true
    }

    /// A claim is released only by its current holder.
    pub fn check_claim_release(&self, address: &str, holder: &str) -> Result<(), Refusal> {
        match self.artifacts.get(address).and_then(|a| a.claim.as_ref()) {
            Some(claim) if claim.holder == holder => Ok(()),
            _ => Err(Refusal::new(code::CLAIM_NOT_HELD)
                .with("ref", address)
                .with("holder", holder)),
        }
    }

    fn edit_item(&mut self, event: &Event) -> bool {
        let Some(item) = self.items.get_mut(event.target()) else {
            return false;
        };
        match event {
            Event::StatusSet(e) => {
                item.status = e.status.clone();
                item.status_b = e.status_b.clone();
                item.status_c = e.status_c.clone();
                item.status_category = e.status_category.clone();
                item.reason = e.reason.clone();
                if e.park_reason.is_some() {
                    item.park_reason = e.park_reason.clone();
                }
                if let Some(v) = &e.not_before {
                    item.not_before = v.clone();
                }
                if let Some(v) = &e.waiting_on {
                    item.waiting_on = v.clone();
                }
            }
            Event::StageSet(e) => {
                item.stage = Some(e.stage.clone());
                item.step = e.step.clone();
                if e.workflow.is_some() {
                    item.workflow = e.workflow.clone();
                    item.workflow_digest = e.workflow_digest.clone();
                }
            }
            Event::LayerCSet(e) => {
                item.status_c = Some(e.status_c.clone());
                if e.status_b.is_some() {
                    item.status_b = e.status_b.clone();
                }
            }
            Event::LinkAdded(e) if e.proposed => propose_link(&mut item.links, e),
            Event::LinkAdded(e) => {
                let kept = take_proposed(&mut item.links, &e.relation, &e.target);
                add_link(&mut item.links, &e.relation, &e.target);
                let evidence = e.evidence.clone().or(kept);
                if let Some(evidence) = evidence {
                    note_edge(&mut item.links, &e.relation, &e.target, evidence);
                }
            }
            Event::LinkRemoved(e) => {
                take_proposed(&mut item.links, &e.relation, &e.target);
                remove_link(&mut item.links, &e.relation, &e.target);
                item.links
                    .edge_evidence
                    .retain(|n| !(n.relation == e.relation && n.to == e.target));
            }
            Event::GoalListSet(e) => {
                if let Some(v) = &e.goal {
                    item.goal = v.clone();
                }
                if let Some(v) = &e.goal_rank {
                    item.goal_rank = *v;
                }
                if let Some(v) = &e.strategic_theme {
                    item.strategic_theme = v.clone();
                }
                if e.reviewed.is_some() {
                    item.reviewed = e.reviewed.clone();
                }
                if e.active.is_some() {
                    item.active = e.active;
                }
            }
            Event::CeilingSet(e) => item.ceiling = e.ceiling.clone(),
            Event::FactsSet(e) => {
                let set = |slot: &mut String, v: &Option<String>| {
                    if let Some(v) = v {
                        *slot = v.clone();
                    }
                };
                set(&mut item.title, &e.title);
                set(&mut item.domain, &e.domain);
                set(&mut item.work_type, &e.work_type);
                set(&mut item.priority, &e.priority);
                item.priority = super::item::held_priority(&item.priority);
                set(&mut item.area, &e.area);
                if let Some(v) = &e.park_reason {
                    item.park_reason = v.clone();
                }
                if let Some(v) = &e.not_before {
                    item.not_before = v.clone();
                }
                if let Some(v) = &e.waiting_on {
                    item.waiting_on = v.clone();
                }
                if let Some(v) = &e.value {
                    item.value.apply(v);
                }
                if let Some(v) = &e.host {
                    item.host = v.clone();
                }
                if let Some(v) = &e.prefer_host {
                    item.prefer_host = v.clone();
                }
                if let Some(v) = &e.intent {
                    item.intent = v.clone();
                }
            }
            _ => return false,
        }
        true
    }
}

/// The live widens: an add replaces the earlier one of the same phase and path, a withdrawal removes it.
fn apply_widen(live: &mut Vec<LiveWiden>, widen: &Widen) {
    for path in &widen.paths {
        live.retain(|held| !(held.phase == widen.phase && held.path == *path));
        if widen.op == WidenOp::Add {
            live.push(LiveWiden {
                phase: widen.phase.clone(),
                path: path.clone(),
                reason: widen.reason.clone(),
            });
        }
    }
}

fn add_link(links: &mut Links, relation: &str, target: &str) {
    let target = target.to_string();
    match relation {
        "source" => push_unique(&mut links.source, target),
        "dependsOn" => push_unique(&mut links.depends_on, target),
        "discoveredFrom" => links.discovered_from = Some(target),
        "parent" => links.parent = Some(target),
        "mergedInto" => links.merged_into = Some(target),
        "waitsFor" => push_unique(&mut links.waits_for, target),
        "related" => push_unique(&mut links.related, target),
        "supersedes" => links.supersedes = Some(target),
        _ => {}
    }
}

/// Whether the relation already holds `target`.
fn is_held(links: &Links, relation: &str, target: &str) -> bool {
    match relation {
        "source" => links.source.iter().any(|t| t == target),
        "dependsOn" => links.depends_on.iter().any(|t| t == target),
        "discoveredFrom" => links.discovered_from.as_deref() == Some(target),
        "parent" => links.parent.as_deref() == Some(target),
        "mergedInto" => links.merged_into.as_deref() == Some(target),
        "waitsFor" => links.waits_for.iter().any(|t| t == target),
        "related" => links.related.iter().any(|t| t == target),
        "supersedes" => links.supersedes.as_deref() == Some(target),
        _ => false,
    }
}

/// A proposal of an edge the item already holds changes nothing; a repeat replaces the earlier evidence.
fn propose_link(links: &mut Links, e: &LinkChange) {
    if is_held(links, &e.relation, &e.target) {
        return;
    }
    take_proposed(links, &e.relation, &e.target);
    links.proposed.push(ProposedEdge {
        relation: e.relation.clone(),
        to: e.target.clone(),
        evidence: e.evidence.clone().unwrap_or_default(),
        pair_digest: e.pair_digest.clone().unwrap_or_default(),
    });
}

/// Drops the proposal of (`relation`, `target`) and answers its evidence.
fn take_proposed(links: &mut Links, relation: &str, target: &str) -> Option<String> {
    let at = links
        .proposed
        .iter()
        .position(|p| p.relation == relation && p.to == target)?;
    Some(links.proposed.remove(at).evidence).filter(|e| !e.is_empty())
}

fn note_edge(links: &mut Links, relation: &str, target: &str, evidence: String) {
    links
        .edge_evidence
        .retain(|n| !(n.relation == relation && n.to == target));
    links.edge_evidence.push(EdgeNote {
        relation: relation.to_string(),
        to: target.to_string(),
        evidence,
    });
}

fn remove_link(links: &mut Links, relation: &str, target: &str) {
    match relation {
        "source" => links.source.retain(|t| t != target),
        "dependsOn" => links.depends_on.retain(|t| t != target),
        "discoveredFrom" => clear_if(&mut links.discovered_from, target),
        "parent" => clear_if(&mut links.parent, target),
        "mergedInto" => clear_if(&mut links.merged_into, target),
        "waitsFor" => links.waits_for.retain(|t| t != target),
        "related" => links.related.retain(|t| t != target),
        "supersedes" => clear_if(&mut links.supersedes, target),
        _ => {}
    }
}

fn push_unique(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

fn clear_if(slot: &mut Option<String>, target: &str) {
    if slot.as_deref() == Some(target) {
        *slot = None;
    }
}
