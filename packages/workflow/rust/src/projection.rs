//! The pure fold from a case's events to what an agent reads. The legacy step events of a stored run fold as a
//! playbook case (its guide read from the start event, or rebuilt from its steps); the case events (`case.opened`,
//! `binding`, `route`, `reservation`, `settle`, `case.closed`, and `gate.answer` carrying a subject digest) add the
//! frame, the reservations and the milestone digests. Nothing is read from disk in [`project_case`]: the digest a
//! subject has now is passed in, so replaying the same events with the same digests always gives the same projection.
//! [`read_case_projection`] is the reader that computes those digests.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fgos_execution::js::truthy;
use fgos_execution::outcome::NOT_STARTED_OUTCOME;
use serde_json::{json, Map, Value};

use crate::admission::consent;
use crate::digests;
use crate::ledger::state::{assign, key_of, or_null};
use crate::ledger::{self, event_type, payload, project_workflow_state, LedgerError};

/// Who may name a receipt. Worker prose and a self-reported `verifiedSha` are never one.
pub const RECEIPT_EVALUATORS: [&str; 3] = ["harness-verify", "reviewer-verdict", "gate-answer"];

/// The subject digest of a milestone as it is now: `None` (JSON null) when it cannot be known, which fails closed.
pub type CurrentDigests = BTreeMap<String, Option<String>>;

/// A receipt of a named evaluator that passed and says which milestone and which subject digest it covers.
pub fn is_valid_receipt(receipt: &Value, milestone: &str, subject_digest: Option<&Value>) -> bool {
    receipt
        .get("evaluator")
        .and_then(Value::as_str)
        .is_some_and(|e| RECEIPT_EVALUATORS.contains(&e))
        && receipt.get("passed") == Some(&Value::Bool(true))
        && receipt.get("milestone").and_then(Value::as_str) == Some(milestone)
        && receipt.get("subjectDigest").is_some_and(Value::is_string)
        && receipt.get("subjectDigest") == subject_digest
}

/// A delivery milestone needs `pass` plus a current verify receipt; every other one accepts `findings`.
pub fn is_delivery_milestone(guide: &Value, milestone: &str) -> bool {
    items(guide.get("must")).iter().any(|row| {
        row.get("guard") == Some(&json!("verify-receipt"))
            && row.get("subject").and_then(Value::as_str) == Some(milestone)
    })
}

pub(crate) fn items(value: Option<&Value>) -> &[Value] {
    value.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    items(value).iter().map(|v| key_of(Some(v))).collect()
}

/// The guide a ledger's start event carries (or its steps rebuild), null when it has none.
pub fn guide_of_events(events: &[Value]) -> Value {
    let Some(start) = events.iter().find(|e| event_type(e) == "workflow.start") else {
        return Value::Null;
    };
    let start = payload(start);
    let Some(workflow) = start.get("workflow").filter(|w| truthy(Some(w))) else {
        return Value::Null;
    };
    if let Some(guide) = workflow.get("guide").filter(|g| truthy(Some(g))) {
        return guide.clone();
    }
    let id = match workflow.get("id").filter(|v| !v.is_null()) {
        Some(id) => key_of(Some(id)),
        None => key_of(start.get("workflowId")),
    };
    let steps = items(workflow.get("steps")).to_vec();
    crate::definition::normalize_guide(workflow, &id, &steps).unwrap_or(Value::Null)
}

/// The work type the case was started with, `None` when it records none.
pub fn work_type_of(events: &[Value]) -> Option<&str> {
    let start = events.iter().find(|e| event_type(e) == "workflow.start")?;
    payload(start).get("workType")?.as_str()
}

/// A guide decision's row as an item of `work_type` takes it: the variant the decision has for that work type
/// replaces its `should`, `mayInstead` and `reason`; without one it is the row itself. A lookup by key.
pub fn decision_for(decision: &Value, work_type: Option<&str>) -> Value {
    let mut row = decision.clone();
    let variant = work_type.and_then(|t| decision.get("variants")?.get(t));
    if let (Some(variant), Some(map)) = (variant, row.as_object_mut()) {
        for key in ["should", "mayInstead", "reason"] {
            map.insert(key.into(), or_null(variant.get(key)));
        }
    }
    row
}

/// The fold's working state; [`consent`] folds a gate answer into it.
pub(crate) struct Ctx<'a> {
    pub guide: &'a Value,
    pub legacy: &'a Value,
    pub milestones: Map<String, Value>,
    reservations: Map<String, Value>,
    bindings: Map<String, Value>,
    routes: Vec<Value>,
    blind_unit_runs: Map<String, Value>,
    refused_achievements: Vec<Value>,
    closed: Option<Value>,
    frame_exhausted: bool,
    /// Steps whose latest park is a worker's wrong brief: its answer is the lead's, not a gate's.
    wrong_brief_parks: BTreeSet<String>,
}

impl Ctx<'_> {
    pub(crate) fn produces(&self, step_id: Option<&Value>) -> Vec<String> {
        let id = key_of(step_id);
        items(self.guide.get("activities"))
            .iter()
            .find(|a| a.get("id").and_then(Value::as_str) == Some(id.as_str()))
            .map(|a| strings(a.get("produces")))
            .unwrap_or_default()
    }

    /// A milestone reached again for the same subject keeps what an earlier guard left on it: the receipts of a
    /// settle and of a gate answer sit side by side, and consent once given is not dropped by a later receipt.
    /// `fields` are the extra fields in order; a `receipt` among them is added to the receipts, never kept itself.
    pub(crate) fn achieve(
        &mut self,
        id: &str,
        digest: Option<&Value>,
        fields: Vec<(&str, Option<Value>)>,
    ) {
        let Some(prior) = self.milestones.get(id).cloned() else {
            return;
        };
        let digest = or_null(digest);
        let same =
            prior.get("state") == Some(&json!("achieved")) && prior.get("digest") == Some(&digest);
        let mut receipt = None;
        let mut rest = Vec::new();
        for (key, value) in fields {
            if key == "receipt" {
                receipt = value;
            } else {
                rest.push((key, value));
            }
        }
        let field = |key: &str| rest.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone());
        let field_receipts = field("receipts").flatten();
        let field_consent = field("consent").flatten();
        let mut receipts: Vec<Value> = if same {
            items(prior.get("receipts")).to_vec()
        } else {
            Vec::new()
        };
        receipts.extend(items(field_receipts.as_ref()).iter().cloned());
        receipts.extend(receipt.filter(|r| truthy(Some(r))));
        let consent = (same && prior.get("consent") == Some(&Value::Bool(true)))
            || field_consent == Some(Value::Bool(true));

        let mut entry = if same {
            prior.as_object().cloned().unwrap_or_default()
        } else {
            Map::new()
        };
        entry.insert("state".into(), json!("achieved"));
        entry.insert("digest".into(), digest);
        for (key, value) in &rest {
            assign(&mut entry, key, value.clone());
        }
        if !receipts.is_empty() || field_receipts.is_some() {
            entry.insert("receipts".into(), Value::Array(receipts));
        }
        if field_consent.is_some() || (same && prior.get("consent").is_some()) {
            entry.insert("consent".into(), json!(consent));
        }
        self.milestones.insert(id.to_string(), Value::Object(entry));
    }

    fn apply(&mut self, event: &Value) {
        let p = payload(event);
        match event_type(event) {
            "case.opened" => {
                self.achieve("request-received", p.get("requestDigest"), vec![]);
                // Taken over from a closed case of the same plan; the source and its receipts stay on the milestone.
                let inherits = p.get("inherits");
                for item in items(inherits.and_then(|i| i.get("milestones"))) {
                    let from_case = inherits.and_then(|i| i.get("fromCase")).cloned();
                    let mut inherited = Map::new();
                    assign(&mut inherited, "fromCase", from_case);
                    assign(
                        &mut inherited,
                        "checkedCommit",
                        item.get("checkedCommit").cloned(),
                    );
                    self.achieve(
                        &key_of(item.get("milestone")),
                        item.get("subjectDigest"),
                        vec![
                            (
                                "receipts",
                                Some(
                                    item.get("receipts")
                                        .filter(|v| !v.is_null())
                                        .cloned()
                                        .unwrap_or(json!([])),
                                ),
                            ),
                            ("outcome", Some(or_null(item.get("outcome")))),
                            ("inherited", Some(Value::Object(inherited))),
                            ("subjectRoot", item.get("subjectRoot").cloned()),
                            ("subjectPlan", item.get("subjectPlan").cloned()),
                        ],
                    );
                }
            }
            "step.complete" => {
                // The step's own milestone; a digest recorded by the settle of its units is already there and stays.
                for id in self.produces(p.get("stepId")) {
                    if self.milestones.get(&id).and_then(|m| m.get("state"))
                        == Some(&json!("unreached"))
                    {
                        self.achieve(&id, p.get("subjectDigest"), vec![]);
                    }
                }
            }
            "gate.park" => {
                let step = key_of(p.get("stepId"));
                if p.get("reason") == Some(&json!("wrong-brief")) {
                    self.wrong_brief_parks.insert(step);
                } else {
                    self.wrong_brief_parks.remove(&step);
                }
            }
            "gate.answer" => {
                if !self.wrong_brief_parks.contains(&key_of(p.get("stepId"))) {
                    consent::fold_gate_answer(self, p)
                }
            }
            "reservation" => {
                let mut r = p.as_object().cloned().unwrap_or_default();
                r.insert("settled".into(), json!(false));
                self.reservations
                    .insert(key_of(p.get("reservationId")), Value::Object(r));
            }
            "settle" => self.settle(p),
            "route" => {
                let mut r = p.as_object().cloned().unwrap_or_default();
                assign(&mut r, "seq", event.get("seq").cloned());
                self.routes.push(Value::Object(r));
            }
            "binding" => {
                let key = match p.get("key").filter(|v| !v.is_null()) {
                    Some(k) => key_of(Some(k)),
                    None => key_of(p.get("worktreeRoot")),
                };
                if p.get("state") == Some(&json!("unbound")) {
                    self.bindings.shift_remove(&key);
                } else {
                    self.bindings.insert(key, p.clone());
                }
            }
            "case.closed" => {
                self.closed = Some(
                    json!({ "closedAt": or_null(p.get("closedAt")), "reason": or_null(p.get("reason")) }),
                );
            }
            _ => {}
        }
    }

    /// A real outcome of a run answers the claim its earlier reservations carry, and that of the run it replaces;
    /// a reservation given back answers nothing.
    fn clear_answered_briefs(&mut self, reservation_id: &str, settle: &Value) {
        let outcome = settle.get("outcome").and_then(Value::as_str);
        if matches!(outcome, Some("refunded" | NOT_STARTED_OUTCOME)) {
            return;
        }
        let Some(settled) = self.reservations.get(reservation_id) else {
            return;
        };
        let runs: Vec<Value> = ["unitRunId", "replaces"]
            .iter()
            .filter_map(|key| settled.get(*key).filter(|v| v.is_string()).cloned())
            .collect();
        for (id, reservation) in self.reservations.iter_mut() {
            if id != reservation_id
                && reservation
                    .get("unitRunId")
                    .is_some_and(|run| runs.contains(run))
            {
                if let Some(reservation) = reservation.as_object_mut() {
                    reservation.shift_remove("wrongBrief");
                }
            }
        }
    }

    fn settle(&mut self, p: &Value) {
        let reservation_id = key_of(p.get("reservationId"));
        let mut activity = None;
        if let Some(r) = self
            .reservations
            .get_mut(&reservation_id)
            .and_then(Value::as_object_mut)
        {
            r.insert("settled".into(), json!(true));
            assign(r, "outcome", p.get("outcome").cloned());
            r.insert(
                "seatLaunchesUsed".into(),
                or_null(p.get("seatLaunchesUsed")),
            );
            let unit_run = p
                .get("unitRunId")
                .filter(|v| !v.is_null())
                .or_else(|| r.get("unitRunId").filter(|v| !v.is_null()))
                .cloned()
                .unwrap_or(Value::Null);
            r.insert("unitRunId".into(), unit_run);
            if truthy(p.get("wrongBrief")) {
                r.insert("wrongBrief".into(), json!(true));
            } else {
                r.shift_remove("wrongBrief");
            }
            activity = r.get("activity").cloned();
        }
        self.clear_answered_briefs(&reservation_id, p);
        if truthy(p.get("frameExhausted")) {
            self.frame_exhausted = true;
        }
        if truthy(p.get("blind")) && truthy(p.get("unitRunId")) {
            let on = p
                .get("activity")
                .filter(|v| !v.is_null())
                .cloned()
                .or(activity)
                .unwrap_or(Value::Null);
            self.blind_unit_runs.insert(key_of(p.get("unitRunId")), on);
        }
        // A delivery milestone the port could not prove (no tested digest) arrives here already named.
        for item in items(p.get("refused")) {
            let mut row = Map::new();
            assign(&mut row, "milestone", item.get("milestone").cloned());
            assign(&mut row, "reservationId", p.get("reservationId").cloned());
            assign(&mut row, "reason", item.get("reason").cloned());
            self.refused_achievements.push(Value::Object(row));
        }
        let outcome = p.get("outcome").and_then(Value::as_str);
        let receipts = items(p.get("receipts"));
        for item in items(p.get("achieved")) {
            let milestone = key_of(item.get("milestone"));
            let delivery = is_delivery_milestone(self.guide, &milestone);
            let accepted = (outcome == Some("pass")
                && (!delivery
                    || receipts
                        .iter()
                        .any(|r| is_valid_receipt(r, &milestone, item.get("subjectDigest")))))
                || (outcome == Some("findings") && !delivery);
            if accepted {
                self.achieve(
                    &milestone,
                    item.get("subjectDigest"),
                    vec![
                        (
                            "receipts",
                            Some(
                                p.get("receipts")
                                    .filter(|v| !v.is_null())
                                    .cloned()
                                    .unwrap_or(json!([])),
                            ),
                        ),
                        ("outcome", p.get("outcome").cloned()),
                        ("reservationId", p.get("reservationId").cloned()),
                        ("subjectRoot", item.get("subjectRoot").cloned()),
                        ("subjectPlan", item.get("subjectPlan").cloned()),
                    ],
                );
            } else {
                let reason = if delivery && outcome == Some("pass") {
                    "receipt-missing".to_string()
                } else {
                    format!("outcome-{}", fgos_execution::js::text(p.get("outcome")))
                };
                let mut row = Map::new();
                assign(&mut row, "milestone", item.get("milestone").cloned());
                assign(&mut row, "reservationId", p.get("reservationId").cloned());
                row.insert("reason".into(), json!(reason));
                self.refused_achievements.push(Value::Object(row));
            }
        }
    }
}

fn is_count(value: Option<&Value>) -> bool {
    value
        .and_then(fgos_execution::js::integer)
        .is_some_and(|n| n >= 0.0)
}

fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        json!(n as i64)
    } else {
        json!(n)
    }
}

fn remaining(limit: Option<&Value>, used: f64) -> Value {
    match limit.filter(|_| is_count(limit)).and_then(Value::as_f64) {
        Some(limit) => number((limit - used).max(0.0)),
        None => Value::Null,
    }
}

/// The frame a case runs under: `case.opened` carries it; a stored run takes its guide's defaults.
fn frame_of(opened: Option<&Value>, guide: &Value) -> Value {
    if let Some(frame) = opened
        .map(payload)
        .and_then(|p| p.get("frame"))
        .filter(|f| truthy(Some(f)))
    {
        return frame.clone();
    }
    match guide.get("frameDefaults").filter(|f| truthy(Some(f))) {
        Some(defaults) => defaults.clone(),
        None => Value::Null,
    }
}

/// Fold a case's events. `current_digests` holds the subject digest of a milestone as it is now; a milestone with
/// no entry is not rechecked. `state` and `guide` are the fold of `project_workflow_state` and the guide of
/// [`guide_of_events`].
pub fn project_case(
    events: &[Value],
    current_digests: &CurrentDigests,
    state: &Value,
    guide: &Value,
) -> Value {
    let opened = events.iter().find(|e| event_type(e) == "case.opened");
    let kind = opened
        .map(payload)
        .and_then(|p| p.get("kind"))
        .filter(|v| !v.is_null())
        .or_else(|| guide.get("kind").filter(|v| !v.is_null()))
        .cloned()
        .unwrap_or(json!("playbook"));
    let frame = frame_of(opened, guide);

    let mut milestones = Map::new();
    for m in items(guide.get("milestones")) {
        milestones.insert(key_of(m.get("id")), json!({ "state": "unreached" }));
    }
    let mut ctx = Ctx {
        guide,
        legacy: state,
        milestones,
        reservations: Map::new(),
        bindings: Map::new(),
        routes: Vec::new(),
        blind_unit_runs: Map::new(),
        refused_achievements: Vec::new(),
        closed: None,
        frame_exhausted: false,
        wrong_brief_parks: BTreeSet::new(),
    };
    for event in events {
        ctx.apply(event);
    }
    block_parked_gates(&mut ctx);
    mark_stale(&mut ctx.milestones, current_digests);

    let all: Vec<Value> = ctx.reservations.values().cloned().collect();
    let (used, deviations, frame_remaining) = frame_use(&frame, &all, &ctx.routes);
    let eligible: Vec<Value> = if ctx.closed.is_some() {
        Vec::new()
    } else {
        items(guide.get("activities"))
            .iter()
            .filter(|a| {
                items(a.get("entry")).iter().all(|id| {
                    ctx.milestones
                        .get(&key_of(Some(id)))
                        .and_then(|m| m.get("state"))
                        == Some(&json!("achieved"))
                })
            })
            .map(|a| a.get("id").cloned().unwrap_or(Value::Null))
            .collect()
    };
    let points = route_points(&ctx, work_type_of(events));
    let closure = closure_reasons(&ctx);
    let refused_at: Vec<Value> = points
        .iter()
        .filter(|d| truthy(d.get("listedRoutesOnly")))
        .map(|d| d.get("at").cloned().unwrap_or(Value::Null))
        .collect();
    let live: Vec<Value> = all
        .iter()
        .filter(|r| !truthy(r.get("settled")) && !truthy(r.get("nested")))
        .cloned()
        .collect();

    let mut out = Map::new();
    out.insert("caseId".into(), or_null(state.get("workflowRunId")));
    out.insert("kind".into(), kind);
    out.insert("guide".into(), guide.clone());
    out.insert(
        "guideRef".into(),
        or_null(opened.map(payload).and_then(|p| p.get("guide"))),
    );
    out.insert("frame".into(), frame);
    assign(&mut out, "status", state.get("status").cloned());
    out.insert("open".into(), json!(ctx.closed.is_none()));
    out.insert("closed".into(), ctx.closed.clone().unwrap_or(Value::Null));
    out.insert("milestones".into(), Value::Object(ctx.milestones));
    out.insert(
        "refusedAchievements".into(),
        Value::Array(ctx.refused_achievements),
    );
    out.insert("reservations".into(), Value::Array(all));
    // A nested case's charge spends frame but is no attempt that may still be running.
    out.insert("liveReservations".into(), Value::Array(live));
    out.insert("blindUnitRuns".into(), Value::Object(ctx.blind_unit_runs));
    out.insert("frameUsed".into(), used);
    out.insert("frameRemaining".into(), frame_remaining);
    out.insert("frameExhausted".into(), json!(ctx.frame_exhausted));
    out.insert("deviations".into(), number(deviations as f64));
    out.insert("routes".into(), Value::Array(ctx.routes));
    out.insert("eligible".into(), Value::Array(eligible));
    out.insert("routePoints".into(), Value::Array(points));
    // The way outside the list is always shown: it needs a reason, MUST rules still apply to it, and a
    // listed-routes-only point refuses it by name.
    out.insert(
        "unlistedPath".into(),
        json!({ "proposable": true, "requires": "reason", "refusedAt": refused_at }),
    );
    out.insert(
        "openGates".into(),
        state.get("questions").cloned().unwrap_or(json!([])),
    );
    out.insert(
        "bindings".into(),
        Value::Array(ctx.bindings.into_values().collect()),
    );
    out.insert(
        "closable".into(),
        json!({ "ok": closure.is_empty(), "reasons": closure }),
    );
    Value::Object(out)
}

/// A parked gate blocks the milestones its step produces, with the question that blocks it.
fn block_parked_gates(ctx: &mut Ctx) {
    for question in items(ctx.legacy.get("questions")) {
        for id in ctx.produces(question.get("stepId")) {
            if ctx.milestones.get(&id).and_then(|m| m.get("state")) == Some(&json!("unreached")) {
                let mut blocked = Map::new();
                blocked.insert("state".into(), json!("blocked"));
                assign(&mut blocked, "question", question.get("question").cloned());
                ctx.milestones.insert(id, Value::Object(blocked));
            }
        }
    }
}

/// A milestone recorded with a digest is stale once its subject has another one now.
fn mark_stale(milestones: &mut Map<String, Value>, current: &CurrentDigests) {
    for (id, entry) in milestones.iter_mut() {
        let Some(now) = current.get(id) else { continue };
        let digest = entry.get("digest").cloned().unwrap_or(Value::Null);
        if entry.get("state") != Some(&json!("achieved")) || digest.is_null() {
            continue;
        }
        let now_value = now.clone().map_or(Value::Null, Value::String);
        if now_value == digest {
            continue;
        }
        let mut stale = entry.as_object().cloned().unwrap_or_default();
        stale.insert("state".into(), json!("stale"));
        stale.insert("prior".into(), digest);
        stale.insert("current".into(), now_value);
        if now.is_none() {
            stale.insert("reason".into(), json!("current-digest-unknown"));
        }
        *entry = Value::Object(stale);
    }
}

/// What the frame has spent and what is left of it.
fn frame_use(frame: &Value, all: &[Value], routes: &[Value]) -> (Value, usize, Value) {
    // A reservation given back (refunded, or its run never started) spends nothing of the frame.
    let counting = all.iter().filter(|r| {
        let outcome = r.get("outcome").and_then(Value::as_str);
        !(truthy(r.get("settled"))
            && (outcome == Some("refunded") || outcome == Some(NOT_STARTED_OUTCOME)))
    });
    let (mut dispatches, mut mutating) = (0.0, 0.0);
    for r in counting {
        let counters = r.get("counters");
        dispatches += counters
            .and_then(|c| c.get("dispatches"))
            .filter(|v| !v.is_null())
            .and_then(Value::as_f64)
            .unwrap_or(1.0);
        mutating += counters
            .and_then(|c| c.get("mutatingDispatches"))
            .filter(|v| !v.is_null())
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
    }
    let deviations = routes
        .iter()
        .filter(|r| r.get("routeKind") == Some(&json!("unlisted")))
        .count();
    let get = |key: &str| frame.get(key);
    let kept = |key: &str| {
        if is_count(get(key)) {
            get(key).cloned().unwrap_or(Value::Null)
        } else {
            Value::Null
        }
    };
    let frame_remaining = json!({
        "dispatches": remaining(get("dispatches"), dispatches),
        "mutatingDispatches": remaining(get("mutatingDispatches"), mutating),
        "deviationsBeforeAsk": remaining(get("deviationsBeforeAsk"), deviations as f64),
        "seatLaunchesPerDispatch": kept("seatLaunchesPerDispatch"),
        "fallbackPerSeat": kept("fallbackPerSeat"),
        "rigorFloor": or_null(get("rigorFloor")),
    });
    let used = json!({ "dispatches": number(dispatches), "mutatingDispatches": number(mutating) });
    (used, deviations, frame_remaining)
}

/// The decision points of the guide, each open once the milestone it stands at is achieved.
fn route_points(ctx: &Ctx, work_type: Option<&str>) -> Vec<Value> {
    items(ctx.guide.get("decisions"))
        .iter()
        .map(|d| decision_for(d, work_type))
        .map(|d| {
            let at = key_of(d.get("at"));
            let mut point = Map::new();
            assign(&mut point, "at", d.get("at").cloned());
            point.insert(
                "open".into(),
                json!(
                    ctx.milestones.get(&at).and_then(|m| m.get("state"))
                        == Some(&json!("achieved"))
                ),
            );
            for key in ["should", "mayInstead", "reason", "listedRoutesOnly"] {
                assign(&mut point, key, d.get(key).cloned());
            }
            if truthy(d.get("gate")) {
                point.insert("gate".into(), d["gate"].clone());
            }
            Value::Object(point)
        })
        .collect()
}

/// Why the case cannot be closed now, empty when it can.
fn closure_reasons(ctx: &Ctx) -> Vec<String> {
    let mut reasons = Vec::new();
    if ctx.closed.is_some() {
        reasons.push("case-closed".to_string());
    }
    for id in strings(ctx.guide.get("closure")) {
        if ctx.milestones.get(&id).and_then(|m| m.get("state")) == Some(&json!("stale")) {
            reasons.push(format!("closure-milestone-stale:{id}"));
        }
    }
    for question in items(ctx.legacy.get("questions")) {
        let step = key_of(question.get("stepId"));
        let mode = ctx
            .legacy
            .get("steps")
            .and_then(|s| s.get(&step))
            .and_then(|s| s.get("gate"))
            .and_then(|g| g.get("mode"))
            .filter(|m| !m.is_null())
            .and_then(Value::as_str)
            .unwrap_or("consent");
        if mode == "consent" {
            reasons.push(format!("consent-gate-parked:{step}"));
        }
    }
    reasons
}

/// A case as a reader sees it: its events, their run state and the projection with the digests its subjects have now.
#[derive(Debug, Clone)]
pub struct CaseRead {
    pub events: Vec<Value>,
    pub state: Value,
    pub projection: Value,
}

/// Read a case: the ledger, its fold, and the projection with the digests a playbook's subjects and a delivery
/// milestone's subject have now. A reader that does not hold `advance` passes `retry_tail`.
pub fn read_case_projection(
    main_root: &Path,
    case_id: &str,
    retry_tail: bool,
) -> Result<CaseRead, LedgerError> {
    let events = ledger::read_events(main_root, case_id, retry_tail)?;
    let state = project_workflow_state(&events);
    let guide = guide_of_events(&events);
    // The fold the projection itself runs says which settle each delivery milestone was accepted from.
    let accepted = project_case(&events, &CurrentDigests::new(), &state, &guide);
    let mut current = digests::playbook_subject_digests(&state, &guide, main_root);
    current.extend(digests::delivery_subject_digests(
        &events,
        &accepted["milestones"],
        &guide,
        main_root,
    ));
    current.extend(digests::pinned_plan_digests(
        &accepted["milestones"],
        main_root,
    ));
    let projection = project_case(&events, &current, &state, &guide);
    Ok(CaseRead {
        events,
        state,
        projection,
    })
}
