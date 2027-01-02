//! The door's operations over fakes of its three ports: `require` refuses by name until a grant covers the subject,
//! a policy grant and a human answer grant, a relayed or declined answer does not, one subject never asks twice, and
//! an agent channel never grants.

use fgos_human_gate::decide::{Decision, Verdict};
use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::log::{GateLog, LoggedEvent};
use fgos_human_gate::ops::{AskAnswer, Asker, Clock, Consent, Door, Policy};
use fgos_human_gate::project::{AskState, DeclineReason, GrantSource};
use fgos_human_gate::subject::{Subject, SubjectKind};
use fgos_human_gate::Refusal;
use serde_json::{json, Value};
use std::cell::RefCell;

#[derive(Default)]
struct MemLog {
    events: RefCell<Vec<LoggedEvent>>,
}

impl GateLog for MemLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.events.borrow_mut().push(LoggedEvent {
            event_type: event_type.to_owned(),
            payload,
            writer: Some("writer-1".into()),
            origin: Some("m-1".into()),
        });
        Ok(())
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(self.events.borrow().clone())
    }
}

/// An owner-question store in memory. `agent` makes the owner check fail, as the questions door does for a caller
/// with an agent CLI among its ancestors.
#[derive(Default)]
struct FakeQuestions {
    agent: bool,
    asked: RefCell<Vec<(String, Value)>>,
    states: RefCell<Vec<AskAnswer>>,
}

impl FakeQuestions {
    fn record(&self, id: &str, state: AskState) {
        let mut states = self.states.borrow_mut();
        states.retain(|a| a.ask_id != id);
        states.push(AskAnswer {
            ask_id: id.to_owned(),
            state,
        });
    }

    /// An answer recorded by the questions door through `via`, as a relay or channel would.
    fn answered(&self, id: &str, option: &str, via: Option<&str>, external: bool) {
        self.record(
            id,
            AskState::Answered {
                option: Some(option.into()),
                via: via.map(str::to_owned),
                external,
                at: "2026-12-14T10:00:00.000Z".into(),
            },
        );
    }
}

impl Asker for FakeQuestions {
    fn ask(&self, input: &Value) -> Result<String, Refusal> {
        let id = format!("q-t{}", self.asked.borrow().len());
        self.asked.borrow_mut().push((id.clone(), input.clone()));
        Ok(id)
    }

    fn answer_as_owner(&self, id: &str, option: &str) -> Result<(), Refusal> {
        if self.agent {
            return Err(Refusal::new(
                "answer-not-owner",
                "an agent CLI is among the ancestors",
            ));
        }
        self.answered(id, option, None, false);
        Ok(())
    }

    fn answers(&self, ids: &[String]) -> Result<Vec<AskAnswer>, Refusal> {
        Ok(self
            .states
            .borrow()
            .iter()
            .filter(|a| ids.contains(&a.ask_id))
            .cloned()
            .collect())
    }
}

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> String {
        "2026-12-14T09:00:00.000Z".into()
    }
}

/// A policy that always answers `verdict`, with every subject at `risk`.
struct FixedPolicy {
    verdict: Verdict,
    risk: RiskClass,
}

impl Policy for FixedPolicy {
    fn decide(&self, _subject: &Subject) -> Decision {
        Decision {
            decision: self.verdict,
            reasons: match self.verdict {
                Verdict::Auto => Vec::new(),
                Verdict::Ask => vec!["size-not-covered".into()],
                Verdict::Deny => vec!["work-facts-missing".into()],
            },
        }
    }

    fn risk(&self, _subject: &Subject) -> RiskClass {
        self.risk
    }
}

const ASKS: FixedPolicy = FixedPolicy {
    verdict: Verdict::Ask,
    risk: RiskClass::Low,
};

fn door<'a>(log: &'a MemLog, questions: &'a FakeQuestions, policy: &'a FixedPolicy) -> Door<'a> {
    Door {
        log,
        asker: questions,
        clock: &FixedClock,
        policy,
        channel: None,
    }
}

fn plan(writes: &[&str]) -> Subject {
    let mut subject = Subject::new(SubjectKind::Plan, "work:w-1");
    subject.facts.writes = writes.iter().map(|s| (*s).to_owned()).collect();
    subject
}

fn merge(digest: Option<&str>) -> Subject {
    let mut subject = Subject::new(SubjectKind::Merge, "work:w-1");
    subject.digest = digest.map(str::to_owned);
    subject
}

fn question() -> Value {
    json!({
        "stage": "planning",
        "headline": "Approve the plan?",
        "blocks": "materialize",
        "parts": {
            "what": "w", "cause": "c",
            "options": [
                { "label": "go", "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": true },
                { "label": "stop", "does": "d", "gain": "g", "harm": "h", "cost": "c" }
            ],
            "recommendation": "go", "default": "waits",
            "scope": { "allows": "a", "forbids": "f" }
        }
    })
}

fn code(result: Result<impl std::fmt::Debug, Refusal>) -> (String, Option<String>) {
    let refusal = result.expect_err("refused");
    (refusal.code, refusal.pending)
}

#[test]
fn require_refuses_consent_missing_and_names_the_pending_ask() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    let subject = plan(&["docs/a.md"]);
    assert_eq!(
        code(door.require(&subject)),
        ("consent-missing".into(), None)
    );
    let id = door.ask(&subject, &question()).unwrap();
    assert_eq!(
        code(door.require(&subject)),
        ("consent-missing".into(), Some(id.clone()))
    );
    // The question asked carries the subject's ref, and its first option is the approving one.
    assert_eq!(questions.asked.borrow()[0].1["ref"], "work:w-1");
    assert_eq!(door.show(None).unwrap()[0].pending[0].approve_option, "go");
}

#[test]
fn a_grant_recorded_for_the_retired_context_gate_still_reads_and_no_new_subject_takes_it() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let old = json!({ "kind": "context", "ref": "work:w-1#contextApprove" });
    log.append(
        "human-gate.auto",
        json!({
            "subject": old,
            "frame": { "paths": [], "capabilities": [], "riskClass": "low" },
            "reasons": [],
            "at": "2026-12-14T10:00:00.000Z"
        }),
    )
    .unwrap();
    let state = door(&log, &questions, &ASKS)
        .show(Some("work:w-1#contextApprove"))
        .unwrap();
    assert_eq!(state[0].kind, SubjectKind::Context);
    assert_eq!(state[0].grants[0].source, GrantSource::Policy);
    assert_eq!(Subject::parse(&old).unwrap_err().code, "subject-invalid");
}

#[test]
fn a_policy_auto_is_a_grant_and_an_ask_verdict_records_nothing() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let subject = plan(&["docs/a.md"]);
    door(&log, &questions, &ASKS).decide(&subject).unwrap();
    assert!(log.events.borrow().is_empty());
    let auto = FixedPolicy {
        verdict: Verdict::Auto,
        risk: RiskClass::Low,
    };
    let door = door(&log, &questions, &auto);
    door.decide(&subject).unwrap();
    let grant = door.require(&subject).unwrap();
    assert_eq!(grant.source, GrantSource::Policy);
    assert_eq!(grant.origin.as_deref(), Some("m-1"));
}

#[test]
fn a_human_answer_grants_through_the_terminal_the_dashboard_and_the_claude_hook() {
    for via in [None, Some("gateway:dashboard"), Some("hook:claude")] {
        let (log, questions) = (MemLog::default(), FakeQuestions::default());
        let door = door(&log, &questions, &ASKS);
        let subject = plan(&["docs/a.md"]);
        let id = door.ask(&subject, &question()).unwrap();
        // The questions door records the owner's answer; the gate door only judges it.
        questions.answered(&id, "go", via, false);
        let grant = door.require(&subject).unwrap();
        assert_eq!(grant.ask_id.as_deref(), Some(id.as_str()));
        assert_eq!(grant.source, GrantSource::Answer, "via {via:?}");
        assert_eq!(grant.via.as_deref(), via);
    }
}

#[test]
fn a_relayed_attested_or_declining_answer_is_not_a_grant() {
    let rows: &[(&str, Option<&str>, bool, DeclineReason)] = &[
        (
            "go",
            Some("secretary"),
            false,
            DeclineReason::NotHumanChannel,
        ),
        ("go", Some("shaper"), false, DeclineReason::NotHumanChannel),
        ("go", Some("agent"), false, DeclineReason::NotHumanChannel),
        ("go", None, true, DeclineReason::NotHumanChannel),
        ("stop", None, false, DeclineReason::Declined),
    ];
    for (option, via, external, reason) in rows {
        let (log, questions) = (MemLog::default(), FakeQuestions::default());
        let door = door(&log, &questions, &ASKS);
        let subject = plan(&["docs/a.md"]);
        let id = door.ask(&subject, &question()).unwrap();
        questions.answered(&id, option, *via, *external);
        assert_eq!(
            code(door.require(&subject)).0,
            "consent-missing",
            "{option} via {via:?}"
        );
        let state = door.show(Some("work:w-1")).unwrap();
        assert_eq!(state[0].declines[0].reason, *reason);
        assert!(state[0].pending.is_empty() && state[0].grants.is_empty());
    }
    // A cancelled question is neither pending nor granted.
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    let id = door.ask(&plan(&[]), &question()).unwrap();
    questions.record(&id, AskState::Closed);
    assert_eq!(
        door.show(None).unwrap()[0].declines[0].reason,
        DeclineReason::Cancelled
    );
}

#[test]
fn one_subject_never_asks_twice_while_its_ask_waits() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    let subject = plan(&["docs/a.md"]);
    let id = door.ask(&subject, &question()).unwrap();
    assert_eq!(
        code(door.ask(&subject, &question())),
        ("ask-pending".into(), Some(id))
    );
    assert_eq!(questions.asked.borrow().len(), 1);
    // A subject that wants more than it asked for asks again.
    door.ask(&plan(&["docs/a.md", "docs/b.md"]), &question())
        .unwrap();
    // Granting the subject answers its pending ask rather than asking again.
    let granted = door.grant(&subject, None).unwrap();
    assert_eq!(granted.ask_id, "q-t0");
    assert_eq!(questions.asked.borrow().len(), 2);
}

#[test]
fn a_terminal_grants_a_subject_nobody_asked_about_by_asking_and_answering_at_once() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    let subject = plan(&["docs/a.md"]);
    let granted = door.grant(&subject, None).unwrap();
    assert_eq!(granted.option, "approve");
    assert_eq!(door.require(&subject).unwrap().ask_id, Some(granted.ask_id));
}

#[test]
fn an_agent_channel_or_an_agent_caller_cannot_grant() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let subject = plan(&["docs/a.md"]);
    let id = door(&log, &questions, &ASKS)
        .ask(&subject, &question())
        .unwrap();
    let written = log.events.borrow().len();
    let mcp = Door {
        channel: Some("mcp"),
        ..door(&log, &questions, &ASKS)
    };
    assert_eq!(
        code(mcp.grant(&subject, None)).0,
        "agent-channel-cannot-grant"
    );
    assert_eq!(
        code(mcp.grant(&plan(&["x"]), None)).0,
        "agent-channel-cannot-grant"
    );
    assert_eq!(
        log.events.borrow().len(),
        written,
        "an agent channel writes nothing"
    );
    assert!(questions.states.borrow().is_empty());

    let agent = FakeQuestions {
        agent: true,
        ..FakeQuestions::default()
    };
    let door = door(&log, &agent, &ASKS);
    assert_eq!(code(door.grant(&subject, None)).0, "answer-not-owner");
    assert_eq!(
        door.show(None).unwrap()[0].pending[0].ask_id,
        id,
        "an agent caller leaves the ask pending"
    );
}

#[test]
fn a_digest_bound_subject_refuses_without_a_digest_and_a_grant_for_another_digest_is_stale() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    assert_eq!(
        code(door.require(&merge(None))).0,
        "consent-subject-unknown"
    );
    assert_eq!(
        code(door.ask(&merge(None), &question())).0,
        "consent-subject-unknown"
    );
    door.grant(&merge(Some("d1")), None).unwrap();
    door.require(&merge(Some("d1"))).unwrap();
    assert_eq!(code(door.require(&merge(Some("d2")))).0, "consent-stale");
}

#[test]
fn a_step_outside_the_granted_frame_or_above_its_risk_class_is_refused() {
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let door = door(&log, &questions, &ASKS);
    door.grant(&plan(&["docs/**"]), None).unwrap();
    door.require(&plan(&["docs/a.md"])).unwrap();
    assert_eq!(
        code(door.require(&plan(&["src/a.mjs"]))).0,
        "grant-outside-frame"
    );
    let higher = FixedPolicy {
        verdict: Verdict::Ask,
        risk: RiskClass::High,
    };
    let door = Door {
        policy: &higher,
        ..door
    };
    assert_eq!(
        code(door.require(&plan(&["docs/a.md"]))).0,
        "grant-outside-frame"
    );
}

/// The door is the only writer of its events: no code outside this crate names a `human-gate.` event type.
#[test]
fn no_code_outside_the_crate_appends_a_human_gate_event() {
    let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut offenders = Vec::new();
    let mut stack: Vec<std::path::PathBuf> = ["apps", "packages", "src", "bin"]
        .iter()
        .map(|d| workspace.join(d))
        .collect();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if path.is_dir() {
                let skipped = name.starts_with('.')
                    || matches!(
                        name.as_ref(),
                        "node_modules"
                            | "target"
                            | "human-gate"
                            | "dist"
                            | "third-party"
                            | "fixtures"
                            | "goldens"
                    );
                if !skipped {
                    stack.push(path);
                }
            } else if [".rs", ".mjs", ".js", ".ts", ".tsx"]
                .iter()
                .any(|ext| name.ends_with(ext))
            {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                if text.contains("\"human-gate.asked\"") || text.contains("\"human-gate.auto\"") {
                    offenders.push(path.display().to_string());
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "human-gate events named outside the crate: {offenders:?}"
    );
}

#[test]
fn merge_consent_runs_on_auto_or_a_same_digest_grant_lets_the_owner_consent_and_asks_an_agent_once()
{
    let auto = FixedPolicy {
        verdict: Verdict::Auto,
        risk: RiskClass::Low,
    };
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    assert_eq!(
        door(&log, &questions, &auto).merge_consent(&merge(Some("d1"))),
        Ok(Consent::Policy)
    );
    assert!(questions.asked.borrow().is_empty(), "auto asks nothing");
    assert_eq!(
        code(door(&log, &questions, &auto).merge_consent(&merge(None))).0,
        "consent-subject-unknown"
    );

    // An agent caller: the door asks once, names the ask, and asks no second time for the same digest.
    let (log, agent) = (
        MemLog::default(),
        FakeQuestions {
            agent: true,
            ..FakeQuestions::default()
        },
    );
    let first = door(&log, &agent, &ASKS)
        .merge_consent(&merge(Some("d1")))
        .expect_err("refused");
    // The refusal names the one verb that answers the ask, with its approving option's label.
    assert!(
        first
            .detail
            .contains(r#"fgos questions answer q-t0 --option "approve""#),
        "{}",
        first.detail
    );
    let refused = (first.code, first.pending);
    assert_eq!(
        refused,
        ("merge-consent-missing".into(), Some("q-t0".into()))
    );
    assert_eq!(
        code(door(&log, &agent, &ASKS).merge_consent(&merge(Some("d1")))),
        refused
    );
    assert_eq!(
        agent.asked.borrow().len(),
        1,
        "one subject never asks twice"
    );
    // The owner answers it (dashboard); the merge of that digest then runs, another digest asks again.
    agent.answered("q-t0", "approve", Some("gateway:owner"), false);
    assert!(matches!(
        door(&log, &agent, &ASKS).merge_consent(&merge(Some("d1"))),
        Ok(Consent::Grant { .. })
    ));
    assert_eq!(
        code(door(&log, &agent, &ASKS).merge_consent(&merge(Some("d2")))),
        ("merge-consent-missing".into(), Some("q-t1".into()))
    );

    // The MCP channel never consents, even where the owner check would pass.
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let mcp = Door {
        channel: Some(fgos_human_gate::channel::MCP),
        ..door(&log, &questions, &ASKS)
    };
    assert_eq!(
        code(mcp.merge_consent(&merge(Some("d1")))).0,
        "merge-consent-missing"
    );

    // The owner on a terminal: running the merge is the consent, recorded as a grant of that digest.
    let (log, questions) = (MemLog::default(), FakeQuestions::default());
    let owner = door(&log, &questions, &ASKS);
    assert_eq!(
        owner.merge_consent(&merge(Some("d1"))),
        Ok(Consent::Caller {
            ask_id: "q-t0".into(),
            option: "approve".into()
        })
    );
    owner.require(&merge(Some("d1"))).unwrap();
    assert_eq!(code(owner.require(&merge(Some("d2")))).0, "consent-stale");
}

// New record: no other test runs a merge granted on an approved scope through the door. Its `human-gate.auto` names
// the basis, `show` displays it on the policy grant, and an ordinary policy grant carries no reason.
#[test]
fn a_merge_granted_on_its_approved_scope_records_and_shows_the_basis() {
    use fgos_human_gate::log::AUTO;
    use fgos_human_gate::ops::LevelPolicy;
    use fgos_human_gate::risk::classes_from_config;
    use fgos_human_gate::subject::ApprovedScope;
    let policy = LevelPolicy {
        level: "off".into(),
        classes: classes_from_config(&json!({
            "riskPaths": { "classes": {
                "gate": { "risk": "high", "patterns": ["packages/human-gate/**"] }
            } }
        })),
    };
    let (log, questions) = (
        MemLog::default(),
        FakeQuestions {
            agent: true,
            ..FakeQuestions::default()
        },
    );
    let door = Door {
        log: &log,
        asker: &questions,
        clock: &FixedClock,
        policy: &policy,
        channel: None,
    };
    let mut subject = merge(Some("d1"));
    subject.facts.writes = vec!["packages/human-gate/rust/src/decide.rs".into()];
    subject.hint.approved_scope = Some(ApprovedScope {
        paths: vec!["packages/human-gate/rust/src/**".into()],
        source: "plan:plans/261218-1049-x@abc123".into(),
    });
    assert_eq!(door.merge_consent(&subject), Ok(Consent::Policy));
    assert!(questions.asked.borrow().is_empty(), "nothing is asked");
    let events = log.events.borrow().clone();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_type, AUTO);
    assert_eq!(
        events[0].payload["reasons"],
        json!(["approved-scope:plan:plans/261218-1049-x@abc123"])
    );
    // The scope itself is never recorded: the subject is recorded without its hint.
    assert!(!events[0].payload.to_string().contains("rust/src/**"));
    let shown = door.show(None).unwrap();
    assert_eq!(shown[0].grants[0].source, GrantSource::Policy);
    assert_eq!(
        shown[0].grants[0].reasons,
        vec!["approved-scope:plan:plans/261218-1049-x@abc123".to_owned()]
    );
    assert_eq!(
        serde_json::to_value(&shown[0].grants[0]).unwrap()["reasons"],
        json!(["approved-scope:plan:plans/261218-1049-x@abc123"])
    );

    // An ordinary low merge: a policy grant with no reason, and none shown.
    let low_log = MemLog::default();
    let low_door = Door {
        log: &low_log,
        ..door
    };
    let mut low = merge(Some("d2"));
    low.facts.writes = vec!["docs/a.md".into()];
    assert_eq!(low_door.merge_consent(&low), Ok(Consent::Policy));
    let low_shown = low_door.show(None).unwrap();
    assert!(low_shown[0].grants[0].reasons.is_empty());
    assert!(serde_json::to_value(&low_shown[0].grants[0])
        .unwrap()
        .get("reasons")
        .is_none());
}

#[test]
fn a_click_a_confined_head_forwarded_never_grants_a_merge_and_every_other_channel_still_does() {
    let granted = |subject: Subject, via: &str| {
        let (log, questions) = (MemLog::default(), FakeQuestions::default());
        let door = door(&log, &questions, &ASKS);
        let id = door.ask(&subject, &question()).unwrap();
        questions.answered(&id, "go", Some(via), false);
        let state = door.show(None).unwrap().remove(0);
        let declined = state.declines.first().map(|d| d.reason);
        (!state.grants.is_empty(), declined)
    };
    for via in ["hook:claude-forwarded", "hook:claude-forwarded-unchecked"] {
        assert_eq!(
            granted(merge(Some("d1")), via),
            (false, Some(DeclineReason::NotHumanChannel)),
            "{via}"
        );
        assert!(granted(plan(&["docs/a.md"]), via).0, "{via}");
    }
    for via in ["hook:claude", "gateway:dashboard"] {
        assert!(granted(merge(Some("d1")), via).0, "{via}");
    }
}
