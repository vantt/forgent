//! The owning proof of start text: compose every recorded head opening and compare it, byte for byte, with the
//! golden captured from the producers it replaced (packages/agent-start-context/goldens/, NOTES.md names the allowed
//! changes), and every recorded agent file. Rules come from the head rule units, personas from core/agents and
//! domains/*/agents; fact validation is the vector tests'.

use fgos_agent_start_context::{
    compose, registered_contributors, Contributor, ContributorError, FactRegistry, OutsideLoad,
    PersonaFields, PersonaLookup, Personas, Ports, RecordSink, Rule, RuleOrigin, RuleSet,
    StartRecord, StartRequest, ValueType,
};
use fgos_yaml_doc::Profile;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn yaml(path: &Path) -> Value {
    let bytes = std::fs::read(path).unwrap();
    fgos_yaml_doc::parse(&bytes, Profile::Tool, &path.to_string_lossy())
        .unwrap()
        .to_json()
        .unwrap()
}

fn text(v: Option<&Value>) -> String {
    v.and_then(Value::as_str)
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

fn list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|x| text(Some(x)))
        .filter(|t| !t.is_empty())
        .collect()
}

/// The head rule units, read from their files.
struct HeadRules(Vec<Rule>);

impl HeadRules {
    fn read() -> HeadRules {
        let dir = repo().join("core/instructions");
        let mut rules = Vec::new();
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        names.sort();
        for path in names.into_iter().filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("head-")
        }) {
            let file = std::fs::read_to_string(&path).unwrap();
            let rest = file.strip_prefix("---\n").unwrap();
            let (front, body) = rest.split_once("\n---\n").unwrap();
            let unit = fgos_yaml_doc::parse(front.as_bytes(), Profile::Tool, "unit")
                .unwrap()
                .to_json()
                .unwrap();
            let when = unit["when"]
                .as_object()
                .map(|m| m.iter().map(|(k, v)| (k.clone(), list(Some(v)))).collect())
                .unwrap_or_default();
            rules.push(Rule {
                id: text(unit.get("id")),
                owner: text(unit.get("owner")),
                kind: text(unit.get("kind")),
                body: body.trim_start_matches('\n').to_owned(),
                when,
                origin: None,
            });
        }
        HeadRules(rules)
    }
}

impl RuleSet for HeadRules {
    fn digest(&self) -> &str {
        "0000000000000000000000000000000000000000000000000000000000000000"
    }
    fn rules(&self) -> &[Rule] {
        &self.0
    }
}

struct AnyFacts;
impl FactRegistry for AnyFacts {
    fn value_type(&self, _key: &str) -> Option<ValueType> {
        Some(ValueType::String)
    }
    fn allowed(&self, _key: &str) -> Option<Vec<String>> {
        None
    }
}

/// The handoff a rotation successor's lineage holds, or none.
struct FixedHandoff(Option<String>);
impl Contributor for FixedHandoff {
    fn contribute(
        &self,
        _facts: &std::collections::BTreeMap<String, String>,
        _timeout: std::time::Duration,
    ) -> Result<Option<String>, ContributorError> {
        Ok(self.0.clone())
    }
}

struct NoRecord;
impl RecordSink for NoRecord {
    fn append(&self, _record: &StartRecord) -> String {
        "golden".into()
    }
}

/// The persona definitions of core/agents and domains/*/agents, read the way the host reads them.
struct RepoPersonas;

fn definition_path(persona: &str) -> Option<String> {
    let file = format!("{persona}.yaml");
    let core = format!("core/agents/{file}");
    if repo().join(&core).exists() {
        return Some(core);
    }
    let mut domains: Vec<_> = std::fs::read_dir(repo().join("domains"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    domains.sort();
    domains
        .into_iter()
        .map(|d| format!("domains/{d}/agents/{file}"))
        .find(|rel| repo().join(rel).exists())
}

impl Personas for RepoPersonas {
    fn lookup(&self, persona: &str) -> PersonaLookup {
        let Some(source) = definition_path(persona) else {
            return PersonaLookup::NotFound;
        };
        let d = yaml(&repo().join(&source));
        PersonaLookup::Found(PersonaFields {
            description: text(d.get("description")),
            voice: text(d.pointer("/persona/voice")),
            style: text(d.pointer("/persona/style")),
            archetype: text(d.pointer("/persona/archetype")),
            skills: list(d.get("skills")),
            can_decide: list(d.pointer("/decision_boundary/can_decide")),
            must_escalate: list(d.pointer("/decision_boundary/must_escalate")),
            on_wake: text(d.get("on_wake")),
            summary: text(d.get("summary")),
            tools: list(d.get("tool-scope")),
            source,
        })
    }
}

fn cases() -> Value {
    let goldens = repo().join("packages/agent-start-context/goldens");
    serde_json::from_str(&std::fs::read_to_string(goldens.join("cases.json")).unwrap()).unwrap()
}

#[test]
fn every_head_opening_golden_is_composed_byte_for_byte() {
    let goldens = repo().join("packages/agent-start-context/goldens");
    let cases = cases();
    let rules = HeadRules::read();
    let mut checked = 0;
    for case in cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["delivery"] == "opening")
    {
        let persona = case["persona"].as_str().unwrap();
        let mut payloads = vec![json!({"kind": "session", "name": case["name"]})];
        if let Some(task) = case.get("task") {
            payloads.push(json!({"kind": "task", "path": task["path"], "itemKind": "plan"}));
        }
        let handoff = case.get("handoff");
        if let Some(handoff) = handoff {
            payloads.push(json!({"kind": "handoff", "path": handoff["path"]}));
        }
        let lifecycle = if handoff.is_some() { "rotate" } else { "start" };
        if let Some(q) = case.get("forQuestion") {
            payloads.push(json!({"kind": "for-question", "questionId": q}));
        }
        let mut facts = json!({"sessionType": "head", "persona": persona, "project": "forgent", "agentCli": "claude", "agentLifecycle": lifecycle});
        if let Some(domain) = case.get("domain") {
            facts["domain"] = domain.clone();
        }
        let request = StartRequest::from_json(&json!({
            "facts": facts,
            "payloads": payloads,
            "delivery": "opening"
        }))
        .unwrap();
        // The registered handoff row, fed the case's fixture text: what the session-host adapter reads from the lineage.
        let fixture = FixedHandoff(handoff.and_then(|h| h["text"].as_str()).map(str::to_owned));
        let ports = Ports {
            rules: &rules,
            facts: &AnyFacts,
            record: &NoRecord,
            personas: Some(&RepoPersonas),
            contributors: registered_contributors()
                .into_iter()
                .map(|row| (row, &fixture as &dyn Contributor))
                .collect(),
            budget_bytes: None,
            tools: None,
            twins: None,
        };
        let composed = compose(&request, &ports).unwrap().text() + "\n";
        let id = case["id"].as_str().unwrap();
        let golden = std::fs::read_to_string(goldens.join(format!("opening/{id}.txt"))).unwrap();
        assert_eq!(composed, golden, "{id}");
        checked += 1;
    }
    assert_eq!(checked, 21, "every recorded head opening");
}

/// A held outside unit whose `when:` names the persona comes after the start ritual, as its own text, in the opening
/// of that persona only; the other personas' openings stay what the goldens above record.
#[test]
fn a_head_opening_carrying_a_held_outside_unit_is_composed_byte_for_byte() {
    let goldens = repo().join("packages/agent-start-context/goldens");
    let mut rules = HeadRules::read().0;
    rules.push(Rule {
        id: "outside:agentkit/development-rules".into(),
        owner: "outside".into(),
        kind: "preference".into(),
        body: "# Development Rules\n\nRun the checks before you edit.\n".into(),
        when: [("persona".to_owned(), vec!["shaper".to_owned()])].into(),
        origin: Some(RuleOrigin {
            tool: "agentkit".into(),
            version: None,
            digest: "0".repeat(64),
            load: OutsideLoad::Inline,
            job: "How to edit.".into(),
            held_path: ".fgos/instructions/outside/agentkit/development-rules.md".into(),
            requires_tool: None,
        }),
    });
    let rules = HeadRules(rules);
    let compose_for = |persona: &str| {
        let request = StartRequest::from_json(&json!({
            "facts": {"sessionType": "head", "persona": persona, "project": "forgent", "agentCli": "claude", "agentLifecycle": "start"},
            "payloads": [{"kind": "session", "name": "golden"}],
            "delivery": "opening"
        }))
        .unwrap();
        let ports = Ports {
            rules: &rules,
            facts: &AnyFacts,
            record: &NoRecord,
            personas: Some(&RepoPersonas),
            contributors: Vec::new(),
            budget_bytes: None,
            tools: None,
            twins: None,
        };
        compose(&request, &ports).unwrap().text() + "\n"
    };
    let golden = std::fs::read_to_string(goldens.join("opening/shaper-plain-outside.txt")).unwrap();
    assert_eq!(compose_for("shaper"), golden);
    let plain = std::fs::read_to_string(goldens.join("opening/lead-plain.txt")).unwrap();
    assert_eq!(
        compose_for("lead"),
        plain,
        "another persona's opening has no outside text"
    );
}

#[test]
fn a_task_with_a_workflow_tells_the_head_the_command_that_shows_it() {
    let rules = HeadRules::read();
    let compose_with = |task: Value| {
        let request = StartRequest::from_json(&json!({
            "facts": {"sessionType": "head", "persona": "lead", "project": "forgent", "agentCli": "claude", "agentLifecycle": "start", "domain": "coding"},
            "payloads": [task],
            "delivery": "opening"
        }))
        .unwrap();
        let ports = Ports {
            rules: &rules,
            facts: &AnyFacts,
            record: &NoRecord,
            personas: Some(&RepoPersonas),
            contributors: Vec::new(),
            budget_bytes: None,
            tools: None,
            twins: None,
        };
        compose(&request, &ports).unwrap().text()
    };
    let bound = json!({"kind": "task", "path": "plans/x/plan.md", "itemKind": "plan"});
    let mut routed = bound.clone();
    routed["workflow"] = json!("coding/deliver");
    let named =
        "Its workflow is coding/deliver: read it with `fgos workflow show coding/deliver`.\n";
    assert_eq!(
        compose_with(routed).replacen(named, "", 1),
        compose_with(bound),
        "the workflow adds its one line and changes nothing else"
    );
}

#[test]
fn every_agent_file_golden_is_composed_byte_for_byte_with_no_rule_in_it() {
    let goldens = repo().join("packages/agent-start-context/goldens");
    let rules = HeadRules::read();
    let mut checked = 0;
    for case in cases()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["delivery"] == "agent-file")
    {
        let request = StartRequest::from_json(&json!({
            "facts": {"persona": case["persona"], "project": "forgent"},
            "payloads": [],
            "delivery": "agent-file"
        }))
        .unwrap();
        let ports = Ports {
            rules: &rules,
            facts: &AnyFacts,
            record: &NoRecord,
            personas: Some(&RepoPersonas),
            contributors: Vec::new(),
            budget_bytes: None,
            tools: None,
            twins: None,
        };
        let composed = compose(&request, &ports).unwrap();
        assert!(composed.matched.is_empty(), "an agent file carries no rule");
        let id = case["id"].as_str().unwrap();
        let golden = std::fs::read_to_string(goldens.join(format!("agent-file/{id}.md"))).unwrap();
        assert_eq!(composed.text(), golden, "{id}");
        checked += 1;
    }
    assert_eq!(checked, 18, "every recorded agent file");
}

#[test]
fn an_agent_file_for_a_persona_no_definition_names_is_refused() {
    let rules = HeadRules::read();
    let request = StartRequest::from_json(&json!({
        "facts": {"persona": "no-such-persona", "project": "forgent"},
        "payloads": [],
        "delivery": "agent-file"
    }))
    .unwrap();
    let ports = Ports {
        rules: &rules,
        facts: &AnyFacts,
        record: &NoRecord,
        personas: Some(&RepoPersonas),
        contributors: Vec::new(),
        budget_bytes: None,
        tools: None,
        twins: None,
    };
    let refusal = compose(&request, &ports).unwrap_err();
    assert_eq!(refusal.code.as_str(), "start-fact-value-invalid");
}
