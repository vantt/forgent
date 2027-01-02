//! compose against the golden vectors of contracts/vectors/, the agent context engine's when-keys registry and its
//! effective-set vector, through test adapters of the four ports. Production adapters are the host's.

use fgos_agent_context_engine::set::{EffectiveRule, EffectiveSet};
use fgos_agent_context_engine::when_keys::ValueSource;
use fgos_agent_start_context::{
    compose, AceFacts, AceRules, Contributor, ContributorError, ContributorRow, DropReason,
    PersonaLookup, Personas, Ports, RecordSink, Rule, RuleSet, StartRecord, StartRequest,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The live values of a vector, as the host's ValueSource would answer them.
struct Live(BTreeMap<String, Vec<String>>);

impl Live {
    fn new(live: &Value) -> Live {
        Live(
            live.as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        v.as_array()
                            .unwrap()
                            .iter()
                            .map(|x| x.as_str().unwrap().to_owned())
                            .collect(),
                    )
                })
                .collect(),
        )
    }
}

impl ValueSource for Live {
    fn values(&self, key: &str) -> Option<Vec<String>> {
        self.0.get(key).cloned()
    }
}

struct Rules {
    digest: String,
    rules: Vec<Rule>,
}

impl RuleSet for Rules {
    fn digest(&self) -> &str {
        &self.digest
    }
    fn rules(&self) -> &[Rule] {
        &self.rules
    }
}

#[derive(Default)]
struct Records(RefCell<Vec<StartRecord>>);

impl RecordSink for Records {
    fn append(&self, record: &StartRecord) -> String {
        let mut records = self.0.borrow_mut();
        records.push(record.clone());
        format!("start-{}", records.len())
    }
}

fn vectors() -> Vec<(String, Value)> {
    let mut out = Vec::new();
    let dir = repo().join("packages/agent-start-context/contracts/vectors");
    for sub in [dir.clone(), dir.join("refusals")] {
        let mut names: Vec<_> = std::fs::read_dir(&sub)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        names.sort();
        for path in names {
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap(),
            ));
        }
    }
    out
}

#[test]
fn every_golden_vector_gets_its_expected_context_or_refusal() {
    let mut ran = 0;
    for (name, vector) in vectors() {
        let expect = &vector["expect"];
        let rule_set_bytes = match &vector["ruleSet"] {
            Value::String(rel) => std::fs::read(repo().join(rel)).unwrap(),
            inline => serde_json::to_vec(inline).unwrap(),
        };
        let live = Live::new(&vector["liveValues"]);
        let facts = AceFacts::new(&live);
        let records = Records::default();
        let answer = AceRules::read(&rule_set_bytes).and_then(|rules| {
            let ports = Ports {
                rules: &rules,
                facts: &facts,
                record: &records,
                personas: None,
                contributors: Vec::new(),
                budget_bytes: None,
                tools: None,
                twins: None,
            };
            StartRequest::from_json(&vector["request"])
                .and_then(|request| compose(&request, &ports))
        });
        match expect["refusal"].as_str() {
            Some(code) => {
                let refusal = answer.expect_err(&format!("{name}: expected the refusal {code}"));
                assert_eq!(refusal.code.as_str(), code, "{name}: {refusal}");
                if let Some(missing) = expect["missing"].as_array() {
                    let want: Vec<String> = missing
                        .iter()
                        .map(|m| m.as_str().unwrap().to_owned())
                        .collect();
                    assert_eq!(refusal.missing, want, "{name}");
                }
                assert!(
                    records.0.borrow().is_empty(),
                    "{name}: a refused start writes no record"
                );
            }
            None => {
                let context = answer.unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
                let sources: Vec<&str> = context.blocks.iter().map(|b| b.source.as_str()).collect();
                let want: Vec<&str> = expect["blockSources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap())
                    .collect();
                assert_eq!(sources, want, "{name}");
                let matched: Vec<&str> = expect["matched"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap())
                    .collect();
                assert_eq!(context.matched, matched, "{name}");
                assert_eq!(
                    context.rule_set_digest,
                    expect["ruleSetDigest"].as_str().unwrap(),
                    "{name}"
                );
                assert!(
                    context.blocks.iter().all(|b| b.bytes == b.text.len()),
                    "{name}: bytes is the UTF-8 length"
                );
                assert_eq!(records.0.borrow().len(), 1, "{name}: one record per start");
                assert_eq!(context.record, "start-1", "{name}");
            }
        }
        ran += 1;
    }
    assert_eq!(ran, 11, "every vector ran");
}

/// A rule scoped to worker starts, so the worker start below places it.
fn rule(id: &str, kind: &str, body: &str) -> Rule {
    Rule {
        id: id.into(),
        owner: "core".into(),
        kind: kind.into(),
        body: body.into(),
        when: BTreeMap::from([("sessionType".to_owned(), vec!["worker".to_owned()])]),
        origin: None,
    }
}

fn head_request() -> StartRequest {
    // A worker start: the generic order (rules, then payloads, then contributors) is what these tests prove.
    let raw = serde_json::json!({
        "facts": {"sessionType": "worker", "role": "producer", "project": "forgent", "agentCli": "claude"},
        "payloads": [{"kind": "assignment", "text": "Objective: fix the parser."}],
        "delivery": "prompt-arg"
    });
    StartRequest::from_json(&raw).unwrap()
}

fn live() -> Value {
    serde_json::json!({"persona": ["lead"], "project": ["forgent"], "agentCli": ["claude"], "role": ["producer"]})
}

struct Fixed(Result<Option<String>, ContributorError>);
impl Contributor for Fixed {
    fn contribute(
        &self,
        _facts: &BTreeMap<String, String>,
        _timeout: Duration,
    ) -> Result<Option<String>, ContributorError> {
        self.0.clone()
    }
}

fn row(id: &str) -> ContributorRow {
    ContributorRow {
        id: id.into(),
        when: BTreeMap::new(),
        owner: "session-host".into(),
        budget_bytes: 1000,
        timeout_ms: 50,
    }
}

#[test]
fn blocks_come_in_rule_then_payload_then_contributor_order_and_the_budget_drops_contributors_then_late_rules_never_laws_or_payloads(
) {
    let rules = Rules {
        digest: "d".repeat(64),
        rules: vec![
            rule("law-a", "law", "LAW"),
            rule("proc-b", "procedure", "PROCEDURE-B"),
            rule("proc-c", "procedure", "PROCEDURE-C"),
        ],
    };
    let live_values = Live::new(&live());
    let registry = AceFacts::new(&live_values);
    let records = Records::default();
    let live_ctx = Fixed(Ok(Some("LIVE".into())));
    let request = head_request();

    let ports = Ports {
        rules: &rules,
        facts: &registry,
        record: &records,
        personas: None,
        contributors: vec![(row("handoff"), &live_ctx)],
        budget_bytes: None,
        tools: None,
        twins: None,
    };
    let all = compose(&request, &ports).unwrap();
    let ids: Vec<&str> = all.blocks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["law-a", "proc-b", "proc-c", "assignment", "handoff"]);

    // Room for the law, the task and one procedure only: the contributor goes first, then the latest rule.
    let task_bytes = all.blocks[3].bytes;
    let budget = 3 + 11 + task_bytes;
    let ports = Ports {
        rules: &rules,
        facts: &registry,
        record: &records,
        personas: None,
        contributors: vec![(row("handoff"), &live_ctx)],
        budget_bytes: Some(budget),
        tools: None,
        twins: None,
    };
    let cut = compose(&request, &ports).unwrap();
    let ids: Vec<&str> = cut.blocks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["law-a", "proc-b", "assignment"]);
    let dropped: Vec<(&str, DropReason)> = cut
        .dropped
        .iter()
        .map(|d| (d.id.as_str(), d.reason))
        .collect();
    assert_eq!(
        dropped,
        [
            ("handoff", DropReason::OverBudget),
            ("proc-c", DropReason::OverBudget)
        ]
    );
    assert_eq!(
        cut.matched,
        ["law-a", "proc-b"],
        "a dropped rule is not reported as matched"
    );

    // A budget below the required blocks keeps them all: laws and payloads are never dropped.
    let ports = Ports {
        rules: &rules,
        facts: &registry,
        record: &records,
        personas: None,
        contributors: Vec::new(),
        budget_bytes: Some(1),
        tools: None,
        twins: None,
    };
    let floor = compose(&request, &ports).unwrap();
    let ids: Vec<&str> = floor.blocks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["law-a", "assignment"]);
    let last = records.0.borrow().last().cloned().unwrap();
    assert_eq!(last.dropped.len(), 2, "every drop is in the record");
}

#[test]
fn a_contributor_that_fails_or_times_out_is_left_out_and_recorded_and_the_start_goes_on() {
    let rules = Rules {
        digest: "d".repeat(64),
        rules: vec![rule("law-a", "law", "LAW")],
    };
    let live_values = Live::new(&live());
    let registry = AceFacts::new(&live_values);
    let records = Records::default();
    let broken = Fixed(Err(ContributorError::Failed("socket closed".into())));
    let slow = Fixed(Err(ContributorError::Timeout));
    let ok = Fixed(Ok(Some("LIVE".into())));
    let mut scoped = row("heads-only");
    scoped
        .when
        .insert("sessionType".into(), vec!["head".into()]);
    let ports = Ports {
        rules: &rules,
        facts: &registry,
        record: &records,
        personas: None,
        contributors: vec![
            (row("broken"), &broken),
            (row("slow"), &slow),
            (scoped, &ok),
            (row("ok"), &ok),
        ],
        budget_bytes: None,
        tools: None,
        twins: None,
    };
    let context = compose(&head_request(), &ports).unwrap();
    let ids: Vec<&str> = context.blocks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(
        ids,
        ["law-a", "assignment", "ok"],
        "a contributor whose when: does not match is not called"
    );
    let dropped: Vec<(&str, DropReason)> = context
        .dropped
        .iter()
        .map(|d| (d.id.as_str(), d.reason))
        .collect();
    assert_eq!(
        dropped,
        [
            ("broken", DropReason::ContributorFailed),
            ("slow", DropReason::ContributorTimeout)
        ]
    );
    assert_eq!(records.0.borrow()[0].dropped, context.dropped);
}

#[test]
fn every_contributor_row_the_contract_registers_is_read_in_registration_order() {
    let contract: serde_json::Value =
        serde_json::from_str(include_str!("../../contracts/start-contributors.v1.json")).unwrap();
    let ids: Vec<String> = contract["contributors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect();
    let read: Vec<String> = fgos_agent_start_context::registered_contributors()
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(
        read, ids,
        "a row that does not read is left out of every start"
    );
}

#[test]
fn a_standing_rule_with_no_when_is_placed_only_by_the_setup_projection_never_again_in_a_start() {
    let standing = Rule {
        when: BTreeMap::new(),
        ..rule("standing", "law", "STANDING")
    };
    let rules = Rules {
        digest: "d".repeat(64),
        rules: vec![standing, rule("scoped", "procedure", "SCOPED")],
    };
    let live = Live::new(&live());
    let facts = AceFacts::new(&live);
    let records = Records::default();
    let ports = Ports {
        rules: &rules,
        facts: &facts,
        record: &records,
        personas: None,
        contributors: Vec::new(),
        budget_bytes: None,
        tools: None,
        twins: None,
    };
    let worker = compose(&head_request(), &ports).unwrap();
    assert_eq!(
        worker.matched,
        ["scoped"],
        "a worker start repeats no AGENTS.md rule"
    );
    let setup = StartRequest::from_json(&serde_json::json!({
        "facts": {"project": "forgent"}, "payloads": [], "delivery": "agent-file"
    }))
    .unwrap();
    assert_eq!(
        compose(&setup, &ports).unwrap().matched,
        ["standing"],
        "the setup projection writes the standing rule"
    );
}

#[test]
fn a_request_names_its_launch_only_as_a_non_empty_string_and_without_one_it_has_none() {
    let raw = |launch: serde_json::Value| {
        let mut request = serde_json::json!({
            "facts": {"sessionType": "hand-opened", "project": "forgent", "agentCli": "claude"},
            "payloads": [],
            "delivery": "hook-context"
        });
        if !launch.is_null() {
            request["launch"] = launch;
        }
        StartRequest::from_json(&request)
    };
    assert_eq!(raw(serde_json::Value::Null).unwrap().launch, None);
    assert_eq!(
        raw(serde_json::json!("head-lead-a-1")).unwrap().launch,
        Some("head-lead-a-1".to_owned())
    );
    assert!(raw(serde_json::json!("")).is_err());
    assert!(raw(serde_json::json!(7)).is_err());
}

struct Lead;
impl Personas for Lead {
    fn lookup(&self, _: &str) -> PersonaLookup {
        PersonaLookup::NotFound
    }
}

/// A worker's persona stands between its rules and its assignment, and like the assignment no budget cuts it.
#[test]
fn a_workers_persona_stands_between_rules_and_assignment_and_no_budget_cuts_the_task_part() {
    let rules = Rules {
        digest: "d".repeat(64),
        rules: vec![rule("proc-b", "procedure", "PROCEDURE-B")],
    };
    let live_values = Live::new(&live());
    let registry = AceFacts::new(&live_values);
    let records = Records::default();
    let mut request = head_request();
    request.facts.insert("persona".into(), "lead".into());
    let compose_with = |budget_bytes| {
        let ports = Ports {
            rules: &rules,
            facts: &registry,
            record: &records,
            personas: Some(&Lead),
            contributors: Vec::new(),
            budget_bytes,
            tools: None,
            twins: None,
        };
        compose(&request, &ports)
            .unwrap()
            .blocks
            .into_iter()
            .map(|b| b.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(compose_with(None), ["proc-b", "lead", "assignment"]);
    assert_eq!(compose_with(Some(1)), ["lead", "assignment"]);
}

fn effective(id: &str, owner: &str, kind: &str, body: &str) -> EffectiveRule {
    EffectiveRule {
        id: id.into(),
        owner: owner.into(),
        kind: kind.into(),
        scope: "repo".into(),
        specificity: 10,
        title: None,
        body: body.into(),
        sources: vec![format!("core/instructions/{id}.md")],
        when: BTreeMap::new(),
        origin: None,
    }
}

fn read_set(rules: Vec<EffectiveRule>) -> AceRules {
    AceRules::read(&EffectiveSet::new(rules).to_bytes()).unwrap()
}

/// The shipped set under a project's: only the platform's own copy with the same kind replaces a shipped rule; a
/// narrower owner or a weaker kind never does, and both cases are listed.
#[test]
fn a_project_never_drops_a_shipped_rule_and_only_a_core_copy_of_the_same_kind_replaces_its_text() {
    let shipped = read_set(vec![
        effective("same", "core", "boundary", "SAME"),
        effective("newer", "core", "boundary", "OLD"),
        effective("weakened", "core", "boundary", "SHIPPED-W"),
        effective("narrower", "core", "law", "SHIPPED-N"),
    ]);
    let merged = read_set(vec![
        effective("own", "coding", "preference", "OWN"),
        effective("same", "core", "boundary", "SAME"),
        effective("newer", "core", "boundary", "NEW"),
        effective("weakened", "core", "preference", "PROJECT-W"),
        effective("narrower", "coding", "law", "PROJECT-N"),
    ])
    .with_shipped(shipped);

    let bodies: Vec<&str> = merged.rules().iter().map(|r| r.body.as_str()).collect();
    assert_eq!(bodies, ["SHIPPED-N", "SAME", "NEW", "SHIPPED-W", "OWN"]);
    let shipped = merged.shipped().unwrap();
    assert_eq!(shipped.replaced, ["newer"]);
    assert_eq!(shipped.refused, ["weakened", "narrower"]);
    assert_ne!(shipped.digest, merged.digest());
}
