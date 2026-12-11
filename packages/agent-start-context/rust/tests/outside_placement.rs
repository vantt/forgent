//! How compose places the held outside units of the effective set (docs/platform/agent-start-context/spec.md
//! section 3.1): inline, as one skill line, or not at all, by start kind, label, tool presence and unselectable twins.
//! The contract vector of a setup answer runs here too. Fgos rules, payloads and budgets are owned by
//! `compose_vectors.rs`.

use fgos_agent_context_engine::when_keys::ValueSource;
use fgos_agent_start_context::{
    compose, AceFacts, AceRules, OutsideLoad, Ports, RecordSink, Rule, RuleOrigin, RuleSet,
    StartContext, StartRecord, StartRequest, ToolPresence, Twin, UnselectableSources,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

struct Live;
impl ValueSource for Live {
    fn values(&self, key: &str) -> Option<Vec<String>> {
        let list: &[&str] = match key {
            "persona" => &["lead", "shaper"],
            "project" => &["forgent"],
            "agentCli" => &["claude", "codex"],
            "role" => &["producer"],
            "workType" => &["feature"],
            _ => return None,
        };
        Some(list.iter().map(|s| (*s).to_owned()).collect())
    }
}

struct Rules(Vec<Rule>);
impl RuleSet for Rules {
    fn digest(&self) -> &str {
        "d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0"
    }
    fn rules(&self) -> &[Rule] {
        &self.0
    }
}

struct NoRecord;
impl RecordSink for NoRecord {
    fn append(&self, _record: &StartRecord) -> String {
        "start-1".into()
    }
}

/// Every tool but the named ones is present.
struct Absent(&'static [&'static str]);
impl ToolPresence for Absent {
    fn present(&self, tool: &str) -> bool {
        !self.0.contains(&tool)
    }
}

/// Twins keyed by the CLI that reads them; a start with no CLI gets the union.
struct Twins(BTreeMap<&'static str, Vec<Twin>>);
impl UnselectableSources for Twins {
    fn twins(&self, agent_cli: Option<&str>) -> Vec<Twin> {
        self.0
            .iter()
            .filter(|(cli, _)| agent_cli.is_none_or(|a| a == **cli))
            .flat_map(|(_, twins)| twins.clone())
            .collect()
    }
}

fn unit(tool: &str, name: &str, load: OutsideLoad, when: &[(&str, &str)]) -> Rule {
    Rule {
        id: format!("outside:{}/{name}", tool.replace(':', "-")),
        owner: "outside".into(),
        kind: "preference".into(),
        body: format!("# {name}\n\nText of {name}.\n"),
        when: when
            .iter()
            .map(|(k, v)| ((*k).to_owned(), vec![(*v).to_owned()]))
            .collect(),
        origin: Some(RuleOrigin {
            tool: tool.into(),
            version: None,
            digest: format!("{:0>64}", name.len()),
            load,
            job: format!("Job of {name}."),
            held_path: format!(".fgos/instructions/outside/{tool}/{name}.md"),
            requires_tool: None,
        }),
    }
}

fn needs(mut rule: Rule, tool: &str) -> Rule {
    rule.origin.as_mut().unwrap().requires_tool = Some(tool.into());
    rule
}

fn request(facts: Value, delivery: &str) -> StartRequest {
    StartRequest::from_json(&json!({ "facts": facts, "payloads": [], "delivery": delivery }))
        .unwrap()
}

fn start(
    rules: Vec<Rule>,
    request: &StartRequest,
    tools: Option<&dyn ToolPresence>,
    twins: Option<&dyn UnselectableSources>,
    budget: Option<usize>,
) -> StartContext {
    let rules = Rules(rules);
    let facts = AceFacts::new(&Live);
    compose(
        request,
        &Ports {
            rules: &rules,
            facts: &facts,
            record: &NoRecord,
            personas: None,
            contributors: Vec::new(),
            budget_bytes: budget,
            tools,
            twins,
        },
    )
    .unwrap()
}

fn worker() -> StartRequest {
    request(
        json!({"sessionType": "worker", "role": "producer", "project": "forgent", "agentCli": "claude"}),
        "prompt-arg",
    )
}

fn setup() -> StartRequest {
    request(json!({"project": "forgent"}), "agent-file")
}

fn hand_opened(extra: Value) -> StartRequest {
    let mut facts =
        json!({"sessionType": "hand-opened", "project": "forgent", "agentCli": "claude"});
    for (k, v) in extra.as_object().into_iter().flatten() {
        facts[k] = v.clone();
    }
    request(facts, "prompt-arg")
}

fn sources(context: &StartContext) -> Vec<&str> {
    context.blocks.iter().map(|b| b.source.as_str()).collect()
}

#[test]
fn an_inline_unit_is_placed_when_its_when_matches_and_a_standing_one_only_at_setup() {
    let rules = || {
        vec![
            unit(
                "agentkit",
                "scoped",
                OutsideLoad::Inline,
                &[("sessionType", "worker")],
            ),
            unit("agentkit", "standing", OutsideLoad::Inline, &[]),
        ]
    };
    let at_worker = start(rules(), &worker(), None, None, None);
    assert_eq!(sources(&at_worker), ["outside:agentkit/scoped"]);
    assert_eq!(at_worker.matched, ["outside:agentkit/scoped"]);
    assert_eq!(at_worker.blocks[0].text, "# scoped\n\nText of scoped.\n");
    assert!(at_worker.outside_blocks.is_empty());

    let at_setup = start(rules(), &setup(), None, None, None);
    assert!(at_setup.blocks.is_empty() && at_setup.matched.is_empty());
    let ids: Vec<&str> = at_setup
        .outside_blocks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(ids, ["outside:agentkit/standing"]);
    assert_eq!(at_setup.outside_blocks[0].load, OutsideLoad::Inline);
    assert_eq!(
        at_setup.outside_blocks[0].text,
        "# standing\n\nText of standing.\n"
    );
}

#[test]
fn a_skill_unit_is_one_line_written_at_setup_and_never_repeated_by_another_start() {
    // A pending unit of a tool no adapter knows (no label: when empty, load skill) still gets its line.
    let rules = || {
        vec![
            unit("unknown:acme", "acme", OutsideLoad::Skill, &[]),
            unit(
                "agentkit",
                "howto",
                OutsideLoad::Skill,
                &[("sessionType", "worker")],
            ),
        ]
    };
    let at_setup = start(rules(), &setup(), None, None, None);
    let texts: Vec<&str> = at_setup
        .outside_blocks
        .iter()
        .map(|b| b.text.as_str())
        .collect();
    assert_eq!(
        texts,
        [
            "- Job of acme. (held outside text of unknown:acme; read .fgos/instructions/outside/unknown:acme/acme.md when it applies)\n",
            "- Job of howto. (held outside text of agentkit; read .fgos/instructions/outside/agentkit/howto.md when it applies)\n",
        ]
    );
    assert!(at_setup
        .outside_blocks
        .iter()
        .all(|b| b.load == OutsideLoad::Skill));
    let at_worker = start(rules(), &worker(), None, None, None);
    assert!(at_worker.blocks.is_empty() && at_worker.outside_blocks.is_empty());
}

#[test]
fn a_clash_unit_is_placed_only_for_a_hand_opened_start_with_no_persona() {
    let clash = || {
        vec![unit(
            "agentkit",
            "primary-workflow",
            OutsideLoad::Off,
            &[("sessionType", "hand-opened")],
        )]
    };
    let plain = start(clash(), &hand_opened(json!({})), None, None, None);
    assert_eq!(sources(&plain), ["outside:agentkit/primary-workflow"]);
    for refused in [
        hand_opened(json!({"persona": "shaper"})),
        worker(),
        setup(),
        request(
            json!({"sessionType": "head", "persona": "lead", "project": "forgent", "agentCli": "claude", "agentLifecycle": "start"}),
            "opening",
        ),
    ] {
        let context = start(clash(), &refused, None, None, None);
        assert!(
            context
                .blocks
                .iter()
                .all(|b| !b.source.starts_with("outside:")),
            "{:?}",
            refused.facts
        );
        assert!(context.outside_blocks.is_empty());
    }
}

#[test]
fn a_unit_whose_tool_is_missing_is_not_placed_and_counts_as_skipped() {
    let rules = || {
        vec![needs(
            unit(
                "gitnexus",
                "gitnexus",
                OutsideLoad::Inline,
                &[("sessionType", "worker")],
            ),
            "gitnexus",
        )]
    };
    let present = start(rules(), &worker(), Some(&Absent(&[])), None, None);
    assert_eq!(sources(&present), ["outside:gitnexus/gitnexus"]);
    let absent = start(rules(), &worker(), Some(&Absent(&["gitnexus"])), None, None);
    assert!(absent.blocks.is_empty());
    assert_eq!(absent.outside[0].tool, "gitnexus");
    assert_eq!(absent.outside[0].skipped_bytes, rules()[0].body.len());
    assert_eq!(absent.outside[0].inline_bytes, 0);
}

#[test]
fn the_setup_projection_places_a_unit_whether_or_not_its_tool_is_on_this_machine() {
    let rules = || {
        vec![needs(
            unit("mdview", "mdview", OutsideLoad::Skill, &[]),
            "mdview",
        )]
    };
    let at_setup = |tools: &Absent| start(rules(), &setup(), Some(tools), None, None);
    let present = at_setup(&Absent(&[]));
    let absent = at_setup(&Absent(&["mdview"]));
    assert_eq!(present.outside_blocks, absent.outside_blocks);
    assert_eq!(absent.outside_blocks.len(), 1);
}

#[test]
fn a_unit_the_cli_already_reads_as_a_twin_is_not_placed_for_that_cli_but_the_setup_projection_ignores_twins(
) {
    let twin = |tool: &str, unit: &str, digest: &str| Twin {
        tool: tool.into(),
        unit: unit.into(),
        digest: digest.into(),
    };
    let twins = Twins(BTreeMap::from([(
        "claude",
        vec![
            twin("agentkit", "scoped", "f".repeat(64).as_str()),
            twin("other", "other", &format!("{:0>64}", "acme".len())),
        ],
    )]));
    let rules = || {
        vec![
            unit(
                "agentkit",
                "scoped",
                OutsideLoad::Inline,
                &[("sessionType", "worker")],
            ),
            unit(
                "unknown:acme",
                "acme",
                OutsideLoad::Inline,
                &[("sessionType", "worker")],
            ),
        ]
    };
    let claude = start(rules(), &worker(), None, Some(&twins), None);
    assert!(
        claude.blocks.is_empty(),
        "a twin by name and a twin by digest"
    );
    assert_eq!(
        claude
            .outside
            .iter()
            .map(|s| s.unselectable_bytes)
            .sum::<usize>(),
        rules().iter().map(|r| r.body.len()).sum::<usize>()
    );
    let mut facts = json!({"sessionType": "worker", "role": "producer", "project": "forgent", "agentCli": "codex"});
    let codex = start(
        rules(),
        &request(facts.take(), "prompt-arg"),
        None,
        Some(&twins),
        None,
    );
    assert_eq!(
        codex.blocks.len(),
        2,
        "codex does not read the ancestor folder"
    );
    let at_setup = start(
        vec![unit("agentkit", "scoped", OutsideLoad::Skill, &[])],
        &setup(),
        None,
        Some(&twins),
        None,
    );
    assert_eq!(
        at_setup.outside_blocks.len(),
        1,
        "the setup projection is a tracked file and does not depend on the files this machine has above the project"
    );
}

#[test]
fn an_agent_file_places_no_outside_unit_and_a_placed_one_is_optional_for_the_budget() {
    let rules = || {
        vec![unit(
            "agentkit",
            "scoped",
            OutsideLoad::Inline,
            &[("sessionType", "worker")],
        )]
    };
    let kept = start(rules(), &worker(), None, None, Some(1000));
    assert_eq!(kept.blocks.len(), 1);
    let cut = start(rules(), &worker(), None, None, Some(5));
    assert!(cut.blocks.is_empty() && cut.matched.is_empty());
    assert_eq!(cut.dropped[0].id, "outside:agentkit/scoped");
    assert_eq!(
        cut.outside[0].inline_bytes, 0,
        "a dropped unit is not counted as placed"
    );
    assert_eq!(cut.outside[0].skipped_bytes, rules()[0].body.len());

    let file = request(
        json!({"persona": "lead", "project": "forgent"}),
        "agent-file",
    );
    let rules = Rules(rules());
    let facts = AceFacts::new(&Live);
    let personas = OnePersona;
    let composed = compose(
        &file,
        &Ports {
            rules: &rules,
            facts: &facts,
            record: &NoRecord,
            personas: Some(&personas),
            contributors: Vec::new(),
            budget_bytes: None,
            tools: None,
            twins: None,
        },
    )
    .unwrap();
    assert!(composed.outside.is_empty() && composed.outside_blocks.is_empty());
}

struct OnePersona;
impl fgos_agent_start_context::Personas for OnePersona {
    fn lookup(&self, _persona: &str) -> fgos_agent_start_context::PersonaLookup {
        fgos_agent_start_context::PersonaLookup::Found(fgos_agent_start_context::PersonaFields {
            description: "d".into(),
            voice: "v".into(),
            style: "s".into(),
            archetype: "a".into(),
            skills: Vec::new(),
            can_decide: Vec::new(),
            must_escalate: Vec::new(),
            on_wake: String::new(),
            summary: "r".into(),
            tools: vec!["Read".into()],
            source: "core/agents/lead.yaml".into(),
        })
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
fn the_setup_vector_comes_back_as_its_outside_blocks_and_none_in_the_blocks() {
    let path = repo()
        .join("packages/agent-start-context/contracts/vectors/outside/setup-outside-blocks.json");
    let vector: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let rules = AceRules::read(&serde_json::to_vec(&vector["ruleSet"]).unwrap()).unwrap();
    let facts = AceFacts::new(&Live);
    let context = compose(
        &StartRequest::from_json(&vector["request"]).unwrap(),
        &Ports {
            rules: &rules,
            facts: &facts,
            record: &NoRecord,
            personas: None,
            contributors: Vec::new(),
            budget_bytes: None,
            tools: None,
            twins: None,
        },
    )
    .unwrap();
    assert!(context.blocks.is_empty() && context.matched.is_empty());
    let got: Vec<Value> = context
        .outside_blocks
        .iter()
        .map(|b| json!({"id": b.id, "source": b.source, "load": match b.load { OutsideLoad::Inline => "inline", _ => "skill" }, "text": b.text, "bytes": b.bytes}))
        .collect();
    assert_eq!(Value::Array(got), vector["expect"]["outsideBlocks"]);
    assert_eq!(
        context.rule_set_digest,
        vector["expect"]["ruleSetDigest"].as_str().unwrap()
    );
}
