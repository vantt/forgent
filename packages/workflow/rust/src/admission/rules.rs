//! May this proposed activity run now? A pure answer over recorded state.
//!
//! The agent (or the Playbook proposer) proposes; this decides whether the proposal is allowed against the projection
//! of the case, the binding answers of the worktrees it would write, and the live reservations. Nothing here reads a
//! file, a lock or the clock; the one question asked outside is the human gate door's `require`, through the
//! [`ConsentPort`] the caller passes. A refusal is an answer for the proposer that names every hard rule the proposal
//! breaks; it is not a question for the owner.
//!
//! Golden vectors: `packages/workflow/contracts/admission/rules.v1.json`.

use fgos_execution::js;
use serde_json::{json, Map, Value};

use super::consent::{workflow_step_subject, ConsentPort, ConsentRefusal};
use crate::definition::guide::RIGOR_ORDER;
use crate::projection::items;
use crate::runtime::GATE_RUN_PREFIX;

/// The door's refusal names admission passes through; every other door answer reads as a missing approval.
const DOOR_CONSENT_CODES: [&str; 2] = ["consent-stale", "consent-subject-unknown"];

/// The refusals that mean "what this admission stood on is no longer true". Frame, route and overlap answers belong
/// to the moment of admission and are not asked again.
const RECHECK_CODES: [&str; 11] = [
    "consent-stale",
    "consent-missing",
    "consent-subject-unknown",
    "entry-milestone-stale",
    "entry-milestone-unmet",
    "entry-milestone-blocked",
    "milestone-not-reached",
    "receipt-stale",
    "receipt-missing",
    "independence-not-encapsulated",
    "independence-blind-handoff",
];

/// What admission answers a proposal.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// The reservation and the `route` and `reservation` events to append for it.
    Admitted {
        reservation: Value,
        events: Vec<Value>,
    },
    /// `{ code, condition, violations }`: the first violation's code and condition, and every violation.
    Refused(Value),
}

impl Verdict {
    /// `{ reservation, events }` or `{ refused }`, as the vectors hold it.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Admitted {
                reservation,
                events,
            } => json!({ "reservation": reservation, "events": events }),
            Self::Refused(refused) => json!({ "refused": refused }),
        }
    }
}

/// The write scope of a proposal is not one the write-scope door can read.
pub type ScopeError = fgos_write_scope::ScopeError;

fn violation(code: &str, rule: &str, condition: String, milestone: Option<&str>) -> Value {
    let mut out = Map::new();
    out.insert("code".into(), json!(code));
    out.insert("rule".into(), json!(rule));
    out.insert("condition".into(), json!(condition));
    if let Some(m) = milestone {
        out.insert("milestone".into(), json!(m));
    }
    Value::Object(out)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    items(value)
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn is_zero(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64) == Some(0.0)
}

fn is_null(value: Option<&Value>) -> bool {
    value == Some(&Value::Null)
}

/// `value == null` in JavaScript: absent or null.
fn nullish(value: Option<&Value>) -> bool {
    value.is_none_or(Value::is_null)
}

fn listed(routes: Option<&Value>, id: &str) -> bool {
    strings(routes)
        .iter()
        .any(|route| route == id || route.starts_with(&format!("{id} ")))
}

fn producers_of<'a>(guide: &'a Value, milestone: &str) -> Vec<&'a Value> {
    items(guide.get("activities"))
        .iter()
        .filter(|a| strings(a.get("produces")).iter().any(|p| p == milestone))
        .collect()
}

/// Activities whose result the given activity builds on, directly or through the milestones it needs.
fn ancestors_of(guide: &Value, activity: &Value) -> Vec<String> {
    fn walk(guide: &Value, activity: &Value, seen: &mut Vec<String>) {
        for milestone in strings(activity.get("entry")) {
            for producer in producers_of(guide, &milestone) {
                let id = js::text(producer.get("id"));
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
                walk(guide, producer, seen);
            }
        }
    }
    let mut seen = Vec::new();
    walk(guide, activity, &mut seen);
    seen
}

/// Whether `activity` comes after milestone `id`: it needs it, or builds on an activity that produces it.
fn is_downstream(guide: &Value, activity: &Value, id: &str) -> bool {
    if strings(activity.get("entry")).iter().any(|e| e == id) {
        return true;
    }
    let ancestors = ancestors_of(guide, activity);
    producers_of(guide, id)
        .iter()
        .any(|p| ancestors.contains(&js::text(p.get("id"))))
}

struct Route {
    kind: &'static str,
    governing: Vec<Value>,
    swapped_from: Option<String>,
}

fn route_kind_of(projection: &Value, activity: &Value, proposal: &Value) -> Route {
    let id = js::text(activity.get("id"));
    let entry = strings(activity.get("entry"));
    let decision_point = proposal.get("decisionPoint");
    let governing: Vec<Value> = items(projection.get("routePoints"))
        .iter()
        .filter(|point| {
            js::truthy(point.get("open"))
                && decision_point.is_none_or(|d| point.get("at") == Some(d))
                && (listed(point.get("should"), &id)
                    || listed(point.get("mayInstead"), &id)
                    || point
                        .get("at")
                        .and_then(Value::as_str)
                        .is_some_and(|at| entry.iter().any(|e| e == at)))
        })
        .cloned()
        .collect();
    let route = |kind, governing| Route {
        kind,
        governing,
        swapped_from: None,
    };
    if str_of(projection, "kind") == Some("playbook")
        && str_of(proposal, "proposer") == Some("playbook")
    {
        // The Playbook proposer is the guide's single SHOULD among the eligible activities.
        return route("should", governing);
    }
    // Running the activity under another pattern than the one it declares leaves the listed routes.
    let declared = activity
        .get("unit")
        .and_then(|u| u.get("pattern"))
        .and_then(Value::as_str);
    if let (Some(declared), Some(pattern)) = (declared, str_of(proposal, "pattern")) {
        if pattern != declared {
            return Route {
                kind: "unlisted",
                governing,
                swapped_from: Some(declared.to_string()),
            };
        }
    }
    if governing.iter().any(|p| listed(p.get("should"), &id)) {
        return route("should", governing);
    }
    if governing.iter().any(|p| listed(p.get("mayInstead"), &id)) {
        return route("may-instead", governing);
    }
    let kind = if governing.is_empty() {
        "eligible"
    } else {
        "unlisted"
    };
    route(kind, governing)
}

struct Ctx<'a> {
    projection: &'a Value,
    proposal: &'a Value,
    guide: &'a Value,
    activity: &'a Value,
    activity_id: String,
    writes: Vec<String>,
    writing: bool,
    binding_answers: &'a Value,
    route: Route,
    again: Option<AskedAgain>,
    consent: &'a dyn ConsentPort,
}

/// A run that asks again: an earlier reservation of this case and activity carries its Unit run id.
struct AskedAgain {
    /// An earlier reservation of the run spent its dispatch, so this one costs nothing.
    spent: bool,
    unit_id: Option<Value>,
}

/// The reservations of `projection` made for the Unit run `unit_run_id` in `activity`, oldest first.
pub(crate) fn reservations_of_run<'a>(
    projection: &'a Value,
    activity: Option<&Value>,
    unit_run_id: Option<&Value>,
) -> Vec<&'a Value> {
    let Some(run) = unit_run_id.filter(|id| id.as_str().is_some_and(|id| !id.is_empty())) else {
        return Vec::new();
    };
    items(projection.get("reservations"))
        .iter()
        .filter(|r| r.get("activity") == activity && r.get("unitRunId") == Some(run))
        .collect()
}

/// A reservation given back (refunded, or its run never started) spent nothing.
fn spent_dispatch(reservation: &Value) -> bool {
    !matches!(
        str_of(reservation, "outcome"),
        Some("refunded" | "not-started")
    ) && !is_zero(reservation.pointer("/counters/dispatches"))
}

fn asked_again(projection: &Value, proposal: &Value) -> Option<AskedAgain> {
    let earlier = reservations_of_run(
        projection,
        proposal.get("activity"),
        proposal.get("unitRunId"),
    );
    (!earlier.is_empty()).then(|| AskedAgain {
        spent: earlier.iter().any(|r| spent_dispatch(r)),
        unit_id: earlier
            .iter()
            .find_map(|r| r.get("unitId").filter(|v| !v.is_null()))
            .cloned(),
    })
}

impl Ctx<'_> {
    fn milestone(&self, id: &str) -> Option<&Value> {
        self.projection.get("milestones").and_then(|m| m.get(id))
    }

    fn state_of(&self, id: &str) -> Option<&str> {
        self.milestone(id).and_then(|m| str_of(m, "state"))
    }

    fn produces(&self, id: &str) -> bool {
        strings(self.activity.get("produces"))
            .iter()
            .any(|p| p == id)
    }

    fn needs(&self, id: &str) -> bool {
        strings(self.activity.get("entry")).iter().any(|p| p == id)
    }
}

/// A run of this activity left a worker's claim that the brief is wrong: the lead answers it before another run.
fn guard_wrong_brief(ctx: &Ctx<'_>) -> Vec<Value> {
    // A run that asks again goes on with its own answer, and must not be locked out by another blocked unit of the
    // activity, which is answered and resumed on its own.
    if ctx.again.is_some() {
        return Vec::new();
    }
    let replaced = ctx.proposal.get("replaces").filter(|v| v.is_string());
    items(ctx.projection.get("reservations"))
        .iter()
        .filter(|r| {
            str_of(r, "activity") == Some(&ctx.activity_id)
                && r.get("wrongBrief") == Some(&json!(true))
                && (replaced.is_none() || r.get("unitRunId") != replaced)
        })
        .map(|r| {
            let run = js::text(r.get("unitRunId"));
            violation(
                "wrong-brief-unanswered",
                "wrong-brief",
                format!(
                    "unit run {run} of \"{}\" said the brief or a premise is wrong; answer it first: fgos run --resume {run} --reason \"<answer>\"",
                    ctx.activity_id
                ),
                None,
            )
        })
        .collect()
}

/// Guard 1, entry: a write needs a write-effect activity, and every milestone the activity needs holds for the subject
/// as it is now.
fn guard_entry(ctx: &Ctx<'_>) -> Vec<Value> {
    let mut out = Vec::new();
    if ctx.writing && str_of(ctx.activity, "effects") != Some("writes") {
        out.push(violation(
            "activity-has-no-write-effect",
            "guide",
            format!(
                "activity \"{}\" is declared without write effects, so it may not be given writes [{}]",
                ctx.activity_id,
                ctx.writes.join(", ")
            ),
            None,
        ));
    }
    for id in strings(ctx.activity.get("entry")) {
        let m = ctx.milestone(&id);
        match ctx.state_of(&id) {
            Some("achieved") => {}
            Some("stale") => {
                let reason = m
                    .and_then(|m| m.get("reason"))
                    .filter(|r| !r.is_null())
                    .map_or_else(|| "the subject changed".to_string(), |r| js::text(Some(r)));
                out.push(violation(
                    "entry-milestone-stale",
                    "milestone-reached",
                    format!("milestone \"{id}\" was reached for another version of its subject ({reason}); reach it again"),
                    Some(&id),
                ));
            }
            Some("blocked") => out.push(violation(
                "entry-milestone-blocked",
                "milestone-reached",
                format!(
                    "milestone \"{id}\" waits for an answer: {}",
                    js::text(m.and_then(|m| m.get("question")))
                ),
                Some(&id),
            )),
            _ => out.push(violation(
                "entry-milestone-unmet",
                "milestone-reached",
                format!("milestone \"{id}\" is not reached"),
                Some(&id),
            )),
        }
    }
    out
}

/// Why the door refuses the approval a consent milestone stands on, or `None` when a grant covers it. The subject is
/// the gate step of the last gate answer that reached the milestone, at the milestone's digest.
fn door_refusal(ctx: &Ctx<'_>, milestone: &Value) -> Option<ConsentRefusal> {
    let answered = items(milestone.get("receipts"))
        .iter()
        .rev()
        .find(|r| str_of(r, "kind") == Some("gate-answer") && js::truthy(r.get("stepId")));
    let Some(answered) = answered else {
        return Some(ConsentRefusal {
            code: "consent-missing".into(),
            detail: "no gate answer names the step it approved".into(),
        });
    };
    let subject = workflow_step_subject(
        &js::text(ctx.projection.get("caseId")),
        &js::text(answered.get("stepId")),
        str_of(milestone, "digest"),
    );
    let refused = ctx.consent.require(&subject).err()?;
    let code = if DOOR_CONSENT_CODES.contains(&refused.code.as_str()) {
        refused.code
    } else {
        "consent-missing".into()
    };
    Some(ConsentRefusal {
        code,
        detail: refused.detail,
    })
}

/// Guard 2, the guide's MUST rows, each by the one check it names.
fn guard_must_rows(ctx: &Ctx<'_>) -> Vec<Value> {
    let mut out = Vec::new();
    for row in items(ctx.guide.get("must")) {
        let id = js::text(row.get("id"));
        let subject = str_of(row, "subject").filter(|s| !s.is_empty());
        let subject_text = js::text(row.get("subject"));
        let milestone = subject.and_then(|s| ctx.milestone(s));
        let state = milestone.and_then(|m| str_of(m, "state"));
        let state_text = state.unwrap_or("unknown");
        let downstream = || is_downstream(ctx.guide, ctx.activity, &subject_text);
        match str_of(row, "guard") {
            Some("milestone-reached") => {
                if ctx.writing && !ctx.produces(&subject_text) && state != Some("achieved") {
                    out.push(violation(
                        "milestone-not-reached",
                        &id,
                        format!("rule \"{id}\": milestone \"{subject_text}\" must be reached (now {state_text}) before a writing activity"),
                        subject,
                    ));
                }
            }
            Some("human-consent") => {
                if !(ctx.writing && downstream()) {
                    continue;
                }
                let m = milestone.cloned().unwrap_or(Value::Null);
                if state == Some("stale") && str_of(&m, "reason") == Some("current-digest-unknown")
                {
                    out.push(violation(
                        "consent-subject-unknown",
                        &id,
                        format!("rule \"{id}\": what \"{subject_text}\" approved cannot be read now, so the approval cannot be compared"),
                        subject,
                    ));
                } else if state == Some("stale") {
                    out.push(violation(
                        "consent-stale",
                        &id,
                        format!(
                            "rule \"{id}\": the approval of \"{subject_text}\" was for another version (approved {}, now {}); it needs a new approval",
                            js::text(m.get("prior")),
                            js::text(m.get("current"))
                        ),
                        subject,
                    ));
                } else if state != Some("achieved") || m.get("consent") != Some(&Value::Bool(true))
                {
                    out.push(violation(
                        "consent-missing",
                        &id,
                        format!("rule \"{id}\": \"{subject_text}\" has no approval from a gate answer; nothing a worker wrote counts"),
                        subject,
                    ));
                } else if let Some(answer) = door_refusal(ctx, &m) {
                    // The milestone says a gate was approved; the door decides whether a human granted it.
                    out.push(violation(
                        &answer.code,
                        &id,
                        format!(
                            "rule \"{id}\": the human gate door holds no grant for \"{subject_text}\": {}",
                            answer.detail
                        ),
                        subject,
                    ));
                }
            }
            Some("verify-receipt") => {
                if !ctx.needs(&subject_text) && downstream() && state != Some("achieved") {
                    let code = if state == Some("stale") {
                        "receipt-stale"
                    } else {
                        "receipt-missing"
                    };
                    out.push(violation(
                        code,
                        &id,
                        format!("rule \"{id}\": \"{subject_text}\" needs a verify receipt for its current subject (now {state_text})"),
                        subject,
                    ));
                }
            }
            Some("independence-blind") => {
                if !ctx.produces(&subject_text) {
                    continue;
                }
                if ctx.proposal.get("blind") != Some(&Value::Bool(true)) {
                    out.push(violation(
                        "independence-not-encapsulated",
                        &id,
                        format!("rule \"{id}\": seats that produce \"{subject_text}\" must run as blind seats of one pattern or wave"),
                        None,
                    ));
                }
                let producers: Vec<String> = producers_of(ctx.guide, &subject_text)
                    .iter()
                    .map(|a| js::text(a.get("id")))
                    .collect();
                let earlier: Vec<String> = strings(ctx.proposal.get("handoffRefs"))
                    .into_iter()
                    .filter(|r| {
                        let run = r
                            .strip_prefix("unit-run:")
                            .map(|rest| rest.split('/').next().unwrap_or_default())
                            .filter(|run| !run.is_empty());
                        let owner = run.and_then(|run| {
                            ctx.projection.get("blindUnitRuns").and_then(|b| b.get(run))
                        });
                        owner.is_some_and(|o| producers.contains(&js::text(Some(o))))
                    })
                    .collect();
                if !earlier.is_empty() {
                    out.push(violation(
                        "independence-blind-handoff",
                        &id,
                        format!("rule \"{id}\": this dispatch is handed the output of blind seats ({}) that must stay unread by the later ones", earlier.join(", ")),
                        None,
                    ));
                }
            }
            // frame-allowance and write-scope-isolation are checked below for every proposal; platform guards are
            // enforced where they live.
            _ => {}
        }
    }
    out
}

/// Guard 3, write scope: writes are disjoint from every live reservation of the case.
fn guard_write_scope(ctx: &Ctx<'_>) -> Result<Vec<Value>, ScopeError> {
    let mut out = Vec::new();
    if !ctx.writing {
        return Ok(out);
    }
    for other in items(ctx.projection.get("liveReservations")) {
        let theirs = strings(other.get("writes"));
        if theirs.is_empty() || !fgos_write_scope::scopes_overlap(&ctx.writes, &theirs)? {
            continue;
        }
        out.push(violation(
            "writes-overlap",
            "write-scope-isolation",
            format!(
                "writes [{}] can touch the same path as reservation {} (activity {}, writes [{}]); scopes are compared by their literal leading segments, so narrow an entry if the two are disjoint",
                ctx.writes.join(", "),
                js::text(other.get("reservationId")),
                js::text(other.get("activity")),
                theirs.join(", ")
            ),
            None,
        ));
    }
    Ok(out)
}

/// A run that asks again may not go on once a later run has delivered work on the same paths: its brief and its
/// recorded work are older than the branch now. A gate run delivers nothing.
fn guard_superseded(ctx: &Ctx<'_>) -> Result<Vec<Value>, ScopeError> {
    let mut out = Vec::new();
    let run = ctx.proposal.get("unitRunId");
    let all = items(ctx.projection.get("reservations"));
    let Some(first) = all
        .iter()
        .position(|r| ctx.again.is_some() && ctx.writing && r.get("unitRunId") == run)
    else {
        return Ok(out);
    };
    for later in &all[first + 1..] {
        let id = str_of(later, "unitRunId").unwrap_or_default();
        let theirs = strings(later.get("writes"));
        if later.get("unitRunId") == run
            || id.starts_with(GATE_RUN_PREFIX)
            || !matches!(str_of(later, "outcome"), Some("pass" | "findings"))
            || theirs.is_empty()
            || !fgos_write_scope::scopes_overlap(&ctx.writes, &theirs)?
        {
            continue;
        }
        out.push(violation(
            "run-superseded",
            "write-scope-isolation",
            format!(
                "unit run {id} ran later on the same paths and ended {}; this run is older than what is on them now, so start the work again as a new run",
                str_of(later, "outcome").unwrap_or_default()
            ),
            None,
        ));
        break;
    }
    Ok(out)
}

/// Guard 4, binding: a writing dispatch runs in a worktree that is this case's (unbound or already bound to it).
fn guard_binding(ctx: &Ctx<'_>) -> Vec<Value> {
    if !ctx.writing {
        return Vec::new();
    }
    let Some(worktree) = str_of(ctx.proposal, "worktree").filter(|w| !w.is_empty()) else {
        return vec![violation(
            "writes-need-worktree",
            "binding",
            "a writing dispatch names the worktree it runs in".into(),
            None,
        )];
    };
    let Some(answered) = ctx.binding_answers.get(worktree) else {
        return vec![violation(
            "binding-unresolved",
            "binding",
            format!("no binding answer for worktree {worktree}"),
            None,
        )];
    };
    let answer = js::text(answered.get("answer"));
    if answer == "unbound" || answer == "bound" {
        return Vec::new();
    }
    let owner = answered
        .get("record")
        .and_then(|r| r.get("caseId"))
        .filter(|c| js::truthy(Some(c)))
        .map_or_else(String::new, |c| format!(" (case {})", js::text(Some(c))));
    vec![violation(
        &answer,
        "binding",
        format!("worktree {worktree}: {answer}{owner}"),
        None,
    )]
}

/// Guard 5, frame: counters reserved before the dispatch; an unknown remainder refuses the next writing dispatch.
fn guard_frame(ctx: &Ctx<'_>) -> Vec<Value> {
    let frame = ctx.projection.get("frame").filter(|f| js::truthy(Some(f)));
    let Some(frame) = frame else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut add = |code: &str, condition: String| {
        out.push(violation(code, "frame-allowance", condition, None));
    };
    let null = Value::Null;
    let left = ctx.projection.get("frameRemaining").unwrap_or(&null);
    // A run whose dispatch is already paid asks for no other one; its launches and rigor are still judged.
    let paid = ctx.again.as_ref().is_some_and(|a| a.spent);
    if !paid && is_zero(left.get("dispatches")) {
        add(
            "frame-exhausted",
            "the approved frame has no dispatch left".into(),
        );
    }
    if ctx.writing && !paid {
        if is_null(left.get("dispatches")) || is_null(left.get("mutatingDispatches")) {
            add("frame-remaining-unknown", "what is left of the frame is not known (a count was left to the approver), so a writing dispatch is not admitted".into());
        } else if is_zero(left.get("mutatingDispatches")) {
            add(
                "frame-exhausted",
                "the approved frame has no writing dispatch left".into(),
            );
        }
    }
    let per_dispatch = left.get("seatLaunchesPerDispatch");
    if !is_null(per_dispatch) {
        let planned = ctx.proposal.get("seatLaunches");
        if nullish(planned) {
            if ctx.writing {
                add("frame-remaining-unknown", "the seat launches this dispatch plans are not known, so a writing dispatch is not admitted".into());
            }
        } else if planned.and_then(Value::as_f64) > per_dispatch.and_then(Value::as_f64) {
            add(
                "seat-launch-ceiling-exceeded",
                format!(
                    "the dispatch plans {} seat launches; the frame allows {} per dispatch",
                    js::text(planned),
                    js::text(per_dispatch)
                ),
            );
        } else if is_null(left.get("fallbackPerSeat")) && ctx.writing {
            add("frame-remaining-unknown", "the fallback allowance per seat was left to the approver, so a writing dispatch is not admitted".into());
        }
    }
    let rank = |v: Option<&str>| v.and_then(|r| RIGOR_ORDER.iter().position(|o| *o == r));
    let rigor = str_of(ctx.proposal, "rigor").filter(|r| !r.is_empty());
    let floor = str_of(frame, "rigorFloor");
    if let (Some(r), Some(f)) = (rank(rigor), rank(floor)) {
        if r < f {
            add(
                "rigor-below-floor",
                format!(
                    "rigor {} is below the frame's floor {}",
                    rigor.unwrap_or_default(),
                    floor.unwrap_or_default()
                ),
            );
        }
    }
    out
}

/// Guard 6, route: listed routes are named as such; the way outside the list needs a reason and is refused where the
/// point lists routes only. Every guard above still applies to it.
fn guard_route(ctx: &Ctx<'_>) -> Vec<Value> {
    // The route of a run that asks again was judged and recorded when it was first admitted.
    if ctx.again.is_some() || ctx.route.kind != "unlisted" {
        return Vec::new();
    }
    let mut out = Vec::new();
    let ats = |points: &[&Value]| {
        points
            .iter()
            .map(|p| js::text(p.get("at")))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let governing: Vec<&Value> = ctx.route.governing.iter().collect();
    let pattern = js::text(ctx.proposal.get("pattern"));
    let id = &ctx.activity_id;
    let where_ = match &ctx.route.swapped_from {
        Some(from) => {
            format!("\"{id}\" declares pattern \"{from}\" and this run uses \"{pattern}\"")
        }
        None => format!("\"{id}\" is not a listed route at {}", ats(&governing)),
    };
    let reason = ctx.proposal.get("reason");
    if !js::truthy(reason) || js::trim(&js::text(reason)).is_empty() {
        out.push(violation(
            "route-reason-required",
            "route",
            format!("{where_}; say why"),
            None,
        ));
    }
    let strict: Vec<&Value> = governing
        .iter()
        .copied()
        .filter(|p| js::truthy(p.get("listedRoutesOnly")))
        .collect();
    if !strict.is_empty() {
        let what = if ctx.route.swapped_from.is_some() {
            where_.clone()
        } else {
            format!("\"{id}\" is not a listed route")
        };
        out.push(violation(
            "unlisted-route-refused",
            "route",
            format!("{what} and {} lists routes only", ats(&strict)),
            None,
        ));
    }
    let left = ctx
        .projection
        .get("frameRemaining")
        .and_then(|l| l.get("deviationsBeforeAsk"));
    if is_zero(left) {
        out.push(violation(
            "deviation-limit-reached",
            "frame-allowance",
            "the frame allows no further deviation before asking the owner".into(),
            None,
        ));
    }
    out
}

fn refuse(violations: Vec<Value>) -> Verdict {
    let first = &violations[0];
    Verdict::Refused(json!({
        "code": first["code"],
        "condition": first["condition"],
        "violations": violations,
    }))
}

fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        json!(n as i64)
    } else {
        json!(n)
    }
}

/// Decide a proposal against the projection of its case (`project_case` with the current subject digests applied).
///
/// `proposal` carries `activity`, and may carry `unitId`, `decisionPoint` (where the choice is made), `pattern` (one
/// other than the activity's declared pattern is an unlisted route), `reason`, `writes` (repo-relative; empty for a
/// read-only dispatch), `worktree`, `blind`, `handoffRefs` (`unit-run:<id>/<role>`), `rigor`, `seatLaunches` (planned
/// before any fallback; null when not known), `unitRunId`, `proposer` (`playbook` or `agent`) and `claimedRoute`.
/// `binding_answers` holds `{ answer, record? }` by worktree path; `now` is the time recorded on the reservation.
pub fn admit_proposal(
    projection: &Value,
    proposal: &Value,
    binding_answers: &Value,
    reservation_id: &str,
    now: &str,
    consent: &dyn ConsentPort,
) -> Result<Verdict, ScopeError> {
    let guide = match projection.get("guide").filter(|g| js::truthy(Some(g))) {
        Some(guide) => guide,
        None => {
            return Ok(refuse(vec![violation(
                "no-guide",
                "guide",
                "the case has no guide to admit against".into(),
                None,
            )]))
        }
    };
    if !js::truthy(projection.get("open")) {
        return Ok(refuse(vec![violation(
            "case-closed",
            "case",
            "the case is closed; no activity is admitted into it".into(),
            None,
        )]));
    }
    let wanted = proposal.get("activity");
    let Some(activity) = items(guide.get("activities"))
        .iter()
        .find(|a| a.get("id").is_some() && a.get("id") == wanted)
    else {
        return Ok(refuse(vec![violation(
            "unknown-activity",
            "guide",
            format!("the guide has no activity \"{}\"", js::text(wanted)),
            None,
        )]));
    };
    let writes = fgos_write_scope::canonicalize_all(&strings(proposal.get("writes")))?;
    let ctx = Ctx {
        projection,
        proposal,
        guide,
        activity,
        activity_id: js::text(activity.get("id")),
        writing: !writes.is_empty(),
        writes,
        binding_answers,
        route: route_kind_of(projection, activity, proposal),
        again: asked_again(projection, proposal),
        consent,
    };
    let mut violations = guard_entry(&ctx);
    violations.extend(guard_wrong_brief(&ctx));
    violations.extend(guard_must_rows(&ctx));
    violations.extend(guard_write_scope(&ctx)?);
    violations.extend(guard_superseded(&ctx)?);
    violations.extend(guard_binding(&ctx));
    violations.extend(guard_frame(&ctx));
    violations.extend(guard_route(&ctx));
    if !violations.is_empty() {
        return Ok(refuse(violations));
    }

    let left = projection.get("frameRemaining");
    let fallback = left.and_then(|l| l.get("fallbackPerSeat"));
    let planned = proposal.get("seatLaunches");
    // The ceiling handed to the Unit: planned launches times the fallback allowance of a seat.
    let ceiling = if js::truthy(projection.get("frame")) && !nullish(planned) && !is_null(fallback)
    {
        match (
            planned.and_then(Value::as_f64),
            fallback.and_then(Value::as_f64),
        ) {
            (Some(p), Some(f)) => number(p * f),
            _ => Value::Null,
        }
    } else {
        Value::Null
    };
    let or_null = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
    let unit_id = proposal
        .get("unitId")
        .filter(|v| !v.is_null())
        .cloned()
        .or_else(|| ctx.again.as_ref().and_then(|a| a.unit_id.clone()));
    let spent = ctx.again.as_ref().is_some_and(|a| a.spent);
    let mut reservation = json!({
        "reservationId": reservation_id,
        "activity": ctx.activity_id,
        "unitId": or_null(unit_id.as_ref()),
        "writes": ctx.writes,
        "worktree": or_null(proposal.get("worktree").filter(|v| !v.is_null())),
        "counters": {
            "dispatches": if spent { 0 } else { 1 },
            "mutatingDispatches": if ctx.writing && !spent { 1 } else { 0 },
        },
        "seatLaunchCeiling": ceiling,
        "blind": proposal.get("blind") == Some(&Value::Bool(true)),
        "unitRunId": or_null(proposal.get("unitRunId").filter(|v| !v.is_null())),
        "createdAt": now,
    });
    if let Some(replaced) = proposal.get("replaces").filter(|v| v.is_string()) {
        reservation["replaces"] = replaced.clone();
    }
    let mut route = Map::new();
    route.insert(
        "decisionPoint".into(),
        or_null(ctx.route.governing.first().and_then(|p| p.get("at"))),
    );
    route.insert("activity".into(), json!(ctx.activity_id));
    route.insert("unitId".into(), or_null(unit_id.as_ref()));
    route.insert("routeKind".into(), json!(ctx.route.kind));
    for key in ["reason", "claimedRoute"] {
        if let Some(v) = proposal.get(key).filter(|v| js::truthy(Some(v))) {
            route.insert(key.into(), v.clone());
        }
    }
    route.insert(
        "guideVersion".into(),
        or_null(
            projection
                .get("guideRef")
                .and_then(|g| g.get("sha256"))
                .filter(|v| !v.is_null()),
        ),
    );
    route.insert("reservationId".into(), json!(reservation_id));
    let mut events = Vec::new();
    if ctx.again.is_none() {
        events.push(json!({ "type": "route", "payload": Value::Object(route) }));
    }
    events.push(json!({ "type": "reservation", "payload": reservation }));
    Ok(Verdict::Admitted {
        events,
        reservation,
    })
}

/// Whether the consent, entry milestones and receipts a live reservation was admitted on still hold for the subjects
/// as they are now; asked just before a writing round is committed. The violations that no longer hold, or `None`
/// when all still do.
pub fn recheck_reservation(
    projection: &Value,
    reservation: &Value,
    consent: &dyn ConsentPort,
) -> Result<Option<Vec<Value>>, ScopeError> {
    let id = reservation.get("reservationId");
    let mut view = projection.clone();
    if let Some(out) = view.as_object_mut() {
        out.insert("frame".into(), Value::Null);
        let others: Vec<Value> = items(projection.get("liveReservations"))
            .iter()
            .filter(|r| r.get("reservationId") != id)
            .cloned()
            .collect();
        out.insert("liveReservations".into(), Value::Array(others));
    }
    let worktree = reservation.get("worktree").filter(|w| js::truthy(Some(w)));
    let mut proposal = json!({
        "activity": reservation.get("activity").cloned().unwrap_or(Value::Null),
        "writes": reservation.get("writes").cloned().unwrap_or(json!([])),
        "blind": reservation.get("blind") == Some(&Value::Bool(true)),
        "reason": "recheck",
    });
    let mut answers = Map::new();
    if let Some(worktree) = worktree {
        proposal["worktree"] = worktree.clone();
        answers.insert(js::text(Some(worktree)), json!({ "answer": "bound" }));
    }
    let verdict = admit_proposal(
        &view,
        &proposal,
        &Value::Object(answers),
        &js::text(id),
        "",
        consent,
    )?;
    let Verdict::Refused(refused) = verdict else {
        return Ok(None);
    };
    let broken: Vec<Value> = items(refused.get("violations"))
        .iter()
        .filter(|v| str_of(v, "code").is_some_and(|c| RECHECK_CODES.contains(&c)))
        .cloned()
        .collect();
    Ok((!broken.is_empty()).then_some(broken))
}
