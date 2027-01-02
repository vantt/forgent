//! `fgos internal start-context compose --protocol 1` as a process over a temporary project: the wiring of the
//! binary (the compiled rule set, the host's live values, Observe's record door). What compose selects and refuses is
//! owned by the crate's vector tests (`packages/agent-start-context/rust/tests/`). The outside-text tests at the end
//! prove the wiring of held units: the host's tool-presence and twin adapters and the `table` op over a project
//! whose rule set carries them.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fgos_agent_context_engine::outside::{hold, rules, set_label, HoldInput, Writer};
use fgos_agent_context_engine::set::{sha256_hex, EffectiveSet};
use fgos_agent_context_engine::when_keys::ValueSource;
use serde_json::{json, Value};

const PREFIX: &str = "\u{1e}FGOS-START-CONTEXT ";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// A project with the agent context engine's vector rule set compiled in place and one domain whose registry
/// declares the role `producer`.
fn project(name: &str) -> PathBuf {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-start-context-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".fgos/instructions/effective")).unwrap();
    fs::copy(
        repo_root().join("packages/agent-context-engine/contracts/vectors/effective-set.json"),
        root.join(".fgos/instructions/effective/rules.json"),
    )
    .unwrap();
    fs::create_dir_all(root.join("domains/alpha")).unwrap();
    fs::write(
        root.join("domains/alpha/registry.yaml"),
        "roleGraph:\n  roles:\n    - producer\n",
    )
    .unwrap();
    root
}

fn compose(root: &PathBuf, request: &Value) -> (i32, Value) {
    compose_in(root, request, &[])
}

fn compose_in(root: &PathBuf, request: &Value, vars: &[(&str, &Path)]) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .envs(vars.iter().copied())
        .args([
            "internal",
            "start-context",
            "compose",
            "--protocol",
            "1",
            "--root",
        ])
        .arg(root)
        .env("FGOS_SESSION_ID", "start-context-test")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let line = stdout
        .lines()
        .find_map(|l| l.strip_prefix(PREFIX))
        .unwrap_or_else(|| panic!("no answer: {stdout}"));
    (
        out.status.code().unwrap(),
        serde_json::from_str(line).unwrap(),
    )
}

fn records(root: &std::path::Path) -> Vec<Value> {
    let dir = root.join(".fgos/observe/records");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    entries
        .flat_map(|e| {
            let text = fs::read_to_string(e.unwrap().path()).unwrap_or_default();
            text.lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect::<Vec<Value>>()
        })
        .filter(|r: &Value| r["kind"] == "fgos.start.context")
        .collect()
}

#[test]
fn the_door_composes_a_worker_start_from_the_compiled_set_and_writes_one_start_context_record() {
    let root = project("worker");
    let (code, answer) = compose(
        &root,
        &json!({
            "facts": {"sessionType": "worker", "role": "producer", "project": "demo", "agentCli": "claude"},
            "payloads": [{"kind": "assignment", "text": "Objective: fix the parser."}],
            "delivery": "prompt-arg"
        }),
    );
    assert_eq!(code, 0, "{answer}");
    let result = &answer["result"];
    // The release's shipped worker rules join the project's own.
    assert_eq!(
        result["matched"],
        json!([
            "worker-lifecycle-verbs",
            "example-rule",
            "worker-project-tools",
            "worker-wrong-brief"
        ])
    );
    let sources: Vec<&str> = result["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["source"].as_str().unwrap())
        .collect();
    assert_eq!(
        sources,
        [
            "rule:worker-lifecycle-verbs",
            "rule:example-rule",
            "rule:worker-project-tools",
            "rule:worker-wrong-brief",
            "payload:assignment"
        ]
    );
    let written = records(&root);
    assert_eq!(written.len(), 1, "one record per start");
    assert_eq!(written[0]["id"], result["record"]);
    assert_eq!(
        written[0]["attrs"]["fgos.start.context.matched"],
        "worker-lifecycle-verbs,example-rule,worker-project-tools,worker-wrong-brief"
    );
    assert!(
        written[0]["refs"].as_array().is_none_or(Vec::is_empty),
        "no launch, no ref"
    );
    let (code, answer) = compose(
        &root,
        &json!({
            "facts": {"sessionType": "worker", "role": "producer", "project": "demo", "agentCli": "claude"},
            "payloads": [{"kind": "assignment", "text": "Objective: fix the parser."}],
            "delivery": "prompt-arg",
            "launch": "head-lead-a-1"
        }),
    );
    assert_eq!(code, 0, "{answer}");
    let launched = records(&root)
        .into_iter()
        .find(|r| r["id"] == answer["result"]["record"])
        .unwrap();
    assert_eq!(
        launched["refs"],
        json!([{"kind": "start", "id": "head-lead-a-1"}]),
        "a launch becomes the start ref"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A worker start in a project whose compiled set holds one rule with `when: {domain: [coding], language: [rust]}`.
fn places_language_rule(root: &PathBuf) -> bool {
    fs::create_dir_all(root.join("domains/coding")).unwrap();
    let mut when = std::collections::BTreeMap::new();
    when.insert("domain".to_owned(), vec!["coding".to_owned()]);
    when.insert("language".to_owned(), vec!["rust".to_owned()]);
    let set = EffectiveSet::new(vec![fgos_agent_context_engine::set::EffectiveRule {
        id: "rust-loop".into(),
        owner: "coding".into(),
        kind: "procedure".into(),
        scope: "repo".into(),
        specificity: 10,
        title: Some("rust-loop".into()),
        body: "cargo check first.".into(),
        sources: vec!["domains/coding/instructions/rust-loop.md".into()],
        when,
        origin: None,
    }]);
    fs::write(
        root.join(".fgos/instructions/effective/rules.json"),
        set.to_bytes(),
    )
    .unwrap();
    let (code, answer) = compose(
        root,
        &json!({
            "facts": {"sessionType": "worker", "role": "producer", "project": "demo", "agentCli": "claude", "domain": "coding"},
            "payloads": [],
            "delivery": "prompt-arg"
        }),
    );
    assert_eq!(code, 0, "{answer}");
    answer["result"]["matched"]
        .as_array()
        .unwrap()
        .contains(&json!("rust-loop"))
}

#[test]
fn the_door_fills_the_language_fact_from_the_project_markers_so_a_rust_rule_is_placed_only_where_cargo_toml_is(
) {
    let both = project("lang-both");
    fs::write(both.join("Cargo.toml"), "[package]\n").unwrap();
    fs::write(both.join("package.json"), "{}").unwrap();
    assert!(places_language_rule(&both), "Cargo.toml and package.json");
    let node = project("lang-node");
    fs::write(node.join("package.json"), "{}").unwrap();
    assert!(!places_language_rule(&node), "package.json alone");
    let _ = fs::remove_dir_all(&both);
    let _ = fs::remove_dir_all(&node);
}

#[test]
fn the_door_refuses_a_value_the_live_source_does_not_allow_and_writes_no_record() {
    let root = project("refused");
    let (code, answer) = compose(
        &root,
        &json!({
            "facts": {"sessionType": "worker", "role": "boss", "project": "demo", "agentCli": "claude"},
            "payloads": [],
            "delivery": "prompt-arg"
        }),
    );
    assert_eq!(code, 1);
    assert_eq!(
        answer["refusal"]["code"], "start-fact-value-invalid",
        "{answer}"
    );
    assert!(records(&root).is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_door_gives_a_rotation_successor_its_lineage_handoff_through_the_registered_contributor() {
    let root = project("handoff");
    fs::create_dir_all(root.join("core/agents")).unwrap();
    fs::copy(
        repo_root().join("core/agents/lead.yaml"),
        root.join("core/agents/lead.yaml"),
    )
    .unwrap();
    let lineage = root.join(".fgos/runtime/session-rotation/lead-alpha");
    fs::create_dir_all(&lineage).unwrap();
    fs::write(
        lineage.join("261127-0500-abcd1234.md"),
        "# Handoff\nwhere it stood\n",
    )
    .unwrap();
    fs::write(
        lineage.join("latest.json"),
        "{\"file\":\"261127-0500-abcd1234.md\",\"session\":\"s\",\"rotate\":\"soft\",\"writtenAt\":\"2026-11-27T00:00:00.000Z\"}\n",
    )
    .unwrap();
    let (code, answer) = compose(
        &root,
        &json!({
            "facts": {"sessionType": "head", "persona": "lead", "project": "demo", "agentCli": "claude", "agentLifecycle": "rotate"},
            "payloads": [{"kind": "session", "name": "alpha"}],
            "delivery": "opening"
        }),
    );
    assert_eq!(code, 0, "{answer}");
    let handoff: Vec<&Value> = answer["result"]["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["source"] == "contributor:rotation-handoff")
        .collect();
    assert_eq!(handoff.len(), 1, "{answer}");
    assert_eq!(handoff[0]["text"], "# Handoff\nwhere it stood\n");
    let _ = fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------------------------------------
// Held outside units
// ---------------------------------------------------------------------------------------------------------

/// Live values stand-in for the label door: it checks no `when:` value.
struct AnyValue;
impl ValueSource for AnyValue {
    fn values(&self, _key: &str) -> Option<Vec<String>> {
        None
    }
}

/// One held unit of the fixture: where it was read from, its label, and who wrote the label.
struct Unit<'a> {
    tool: &'a str,
    name: &'a str,
    sources: &'a [&'a str],
    label: Value,
    writer: Writer,
}

fn held_text(tool: &str, name: &str) -> String {
    format!("# {name} of {tool}\n\nOne rule of {name}.\n")
}

/// Holds and labels the units of the fixture in `root`, then writes the compiled rule set with them.
fn hold_units(root: &Path, units: &[Unit]) {
    let in_force = std::collections::BTreeSet::from(["head-start-ritual".to_owned()]);
    for unit in units {
        let text = held_text(unit.tool, unit.name);
        let digest = sha256_hex(text.as_bytes());
        let sources: Vec<String> = unit.sources.iter().map(|s| (*s).to_owned()).collect();
        hold(
            root,
            &HoldInput {
                tool: unit.tool,
                unit: unit.name,
                text: &text,
                digest: &digest,
                version: None,
                sources: &sources,
            },
        )
        .unwrap();
        let mut label = unit.label.clone();
        label["forDigest"] = json!(digest);
        set_label(
            root,
            &format!("{}/{}", unit.tool, unit.name),
            &label,
            unit.writer,
            &in_force,
            &AnyValue,
        )
        .unwrap_or_else(|e| panic!("{}/{}: {e}", unit.tool, unit.name));
    }
    let set = EffectiveSet::new(rules(root).unwrap());
    fs::write(
        root.join(".fgos/instructions/effective/rules.json"),
        set.to_bytes(),
    )
    .unwrap();
}

/// The fixture's units: a tool-dependent unit for one persona, AgentKit's reference text, a clash, a skill line and
/// the owner's standing text.
fn fixture_units() -> Vec<Unit<'static>> {
    let label = |kind: &str,
                 load: &str,
                 when: Value,
                 requires: Option<&str>,
                 clash: Option<&str>| {
        let mut l = json!({ "job": format!("Job of the {kind} unit."), "kind": kind, "when": when, "load": load });
        if let Some(t) = requires {
            l["requiresTool"] = json!(t);
        }
        if let Some(c) = clash {
            l["clashesWith"] = json!(c);
        }
        l
    };
    let coder = json!({"persona": ["fullstack-developer"]});
    vec![
        Unit {
            tool: "gitnexus",
            name: "gitnexus",
            sources: &["AGENTS.md", "CLAUDE.md"],
            label: label("how-to", "inline", coder.clone(), Some("gitnexus"), None),
            writer: Writer::Agent,
        },
        Unit {
            tool: "agentkit",
            name: "development-rules",
            sources: &[".claude/rules/development-rules.md", "AGENTS.md"],
            label: label("reference", "inline", coder, None, None),
            writer: Writer::Agent,
        },
        Unit {
            tool: "agentkit",
            name: "primary-workflow",
            sources: &[".claude/rules/primary-workflow.md", "AGENTS.md"],
            label: label(
                "clash",
                "off",
                json!({"sessionType": ["hand-opened"]}),
                None,
                Some("head-start-ritual"),
            ),
            writer: Writer::Agent,
        },
        Unit {
            tool: "agentkit",
            name: "skill-workflow-routing",
            sources: &[".claude/rules/skill-workflow-routing.md", "AGENTS.md"],
            label: label("reference", "skill", json!({}), None, None),
            writer: Writer::Agent,
        },
        Unit {
            tool: "mdview",
            name: "mdview",
            sources: &["AGENTS.md"],
            label: label("always-on", "inline", json!({}), None, None),
            writer: Writer::Owner,
        },
    ]
}

/// A project at `base/proj` (or, when `nested`, a linked-worktree-like checkout at `base/main/wt`) with the units
/// held and three personas, one unreadable. HOME and PATH are the fixture's, so nothing of this machine is read.
fn outside_project(name: &str, nested: bool) -> (PathBuf, PathBuf) {
    let base = fgos_process::test_support::temp_dir()
        .join(format!("fgos-start-outside-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let root = if nested {
        base.join("main/wt")
    } else {
        base.join("proj")
    };
    fs::create_dir_all(root.join(".fgos/instructions/effective")).unwrap();
    fs::create_dir_all(root.join("core/agents")).unwrap();
    for persona in ["shaper", "fullstack-developer"] {
        fs::copy(
            repo_root().join(format!("core/agents/{persona}.yaml")),
            root.join(format!("core/agents/{persona}.yaml")),
        )
        .unwrap();
    }
    // A definition the host cannot read: the table names it instead of counting it as zero.
    fs::write(root.join("core/agents/broken.yaml"), "name: [unclosed\n").unwrap();
    fs::create_dir_all(base.join("home")).unwrap();
    fs::create_dir_all(base.join("bin")).unwrap();
    if nested {
        fs::write(root.join(".git"), "gitdir: ../.git/worktrees/wt\n").unwrap();
    } else {
        fs::create_dir_all(root.join(".git")).unwrap();
    }
    hold_units(&root, &fixture_units());
    (base, root)
}

/// AgentKit's rule files as a folder above the project holds them (Claude Code reads that folder whole).
fn write_ancestor_rules(folder: &Path, names: &[&str]) {
    fs::create_dir_all(folder.join(".claude/rules")).unwrap();
    for name in names {
        fs::write(
            folder.join(format!(".claude/rules/{name}.md")),
            held_text("agentkit", name),
        )
        .unwrap();
    }
}

fn table(base: &Path, root: &Path) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["internal", "start-context", "table", "--json", "--root"])
        .arg(root)
        .env("HOME", base.join("home"))
        .env("PATH", base.join("bin"))
        .env_remove("CODEX_HOME")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn row<'a>(table: &'a Value, start: &str, who: &str, cli: &str) -> &'a Value {
    table["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["start"] == start
                && r["agentCli"] == cli
                && (who.is_empty() || r["persona"] == who || r["role"] == who)
        })
        .unwrap_or_else(|| panic!("no {start} {who} {cli} row in {table}"))
}

fn unit<'a>(row: &'a Value, id: &str) -> &'a Value {
    row["tools"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|t| t["units"].as_array().unwrap())
        .find(|u| u["unit"] == id)
        .unwrap_or_else(|| panic!("no unit {id} in {row}"))
}

#[test]
fn the_table_places_a_unit_only_for_the_persona_its_when_names_and_only_while_its_tool_is_present()
{
    let (base, root) = outside_project("persona", false);
    let without_tool = table(&base, &root);
    let shaper = row(&without_tool, "head", "shaper", "claude");
    for id in [
        "gitnexus/gitnexus",
        "agentkit/development-rules",
        "agentkit/primary-workflow",
    ] {
        assert_eq!(
            unit(shaper, id)["placed"],
            "skipped",
            "a shaper places {id}"
        );
    }
    // The coding persona gets AgentKit's reference text; GitNexus waits for its tool.
    let coder = row(&without_tool, "head", "fullstack-developer", "claude");
    assert_eq!(
        unit(coder, "agentkit/development-rules")["placed"],
        "inline"
    );
    assert_eq!(
        unit(coder, "gitnexus/gitnexus")["placed"],
        "skipped",
        "gitnexus is not installed"
    );

    fs::create_dir_all(root.join(".gitnexus")).unwrap();
    fs::write(root.join(".gitnexus/run.cjs"), "").unwrap();
    let with_tool = table(&base, &root);
    let coder = row(&with_tool, "head", "fullstack-developer", "claude");
    assert_eq!(
        unit(coder, "gitnexus/gitnexus")["placed"],
        "inline",
        "its project file proves the tool"
    );

    // Before: Claude Code reads GitNexus in AGENTS.md and again in CLAUDE.md, Codex only in AGENTS.md. After: a shaper
    // places none of it.
    let gitnexus = held_text("gitnexus", "gitnexus").len() as u64;
    let bytes_of = |row: &Value, tool: &str, side: &str| {
        row["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["tool"] == tool)
            .unwrap()[side]["bytes"]
            .as_u64()
            .unwrap()
    };
    assert_eq!(bytes_of(shaper, "gitnexus", "before"), 2 * gitnexus);
    assert_eq!(
        bytes_of(
            row(&without_tool, "head", "shaper", "codex"),
            "gitnexus",
            "before"
        ),
        gitnexus
    );
    assert_eq!(bytes_of(shaper, "gitnexus", "after"), 0);
    assert_eq!(
        shaper["total"]["after"]["tokens"],
        shaper["total"]["after"]["bytes"].as_u64().unwrap() / 4
    );

    // A persona the host cannot resolve is named, never counted as zero.
    let skipped = without_tool["skipped"].as_array().unwrap();
    assert!(
        skipped
            .iter()
            .any(|s| s["persona"] == "broken" && s["reason"].as_str().unwrap().contains("persona")),
        "{skipped:?}"
    );
    // Only the hand-opened start without a persona places the clash unit.
    let hand = row(&without_tool, "hand-opened", "", "claude");
    assert_eq!(unit(hand, "agentkit/primary-workflow")["placed"], "inline");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn no_cli_loads_a_held_unit_twice_in_a_main_checkout_or_a_linked_worktree() {
    for nested in [false, true] {
        let (base, root) = outside_project(if nested { "worktree" } else { "main" }, nested);
        // AgentKit's files sit in a folder above the project: the main checkout's own `.claude/rules` for a worktree
        // nested in it, a parent folder's otherwise. Claude Code reads it whole and the composer cannot select from it.
        let above = if nested {
            base.join("main")
        } else {
            base.clone()
        };
        write_ancestor_rules(
            &above,
            &[
                "development-rules",
                "skill-workflow-routing",
                "primary-workflow",
            ],
        );
        let table = table(&base, &root);

        for row in table["rows"].as_array().unwrap() {
            for tool in row["tools"].as_array().unwrap() {
                for unit in tool["units"].as_array().unwrap() {
                    // The setup projection writes a tracked `AGENTS.md` that is the same on every machine, so it
                    // never looks for a twin above the project: its one pointer line may sit beside such a file.
                    let setup_line = if row["start"] == "setup" {
                        unit["by"]["composed"].as_u64().unwrap()
                    } else {
                        unit["by"]["agentsMd"].as_u64().unwrap()
                    };
                    let pointer_beside_ancestor_file = setup_line == 1
                        && unit["by"]["aboveProject"] == 1
                        && unit["by"]["projectFiles"] == 0
                        && unit["by"]["composed"].as_u64().unwrap()
                            + unit["by"]["agentsMd"].as_u64().unwrap()
                            == 1;
                    assert!(
                        unit["copies"].as_u64().unwrap() <= 1 || pointer_beside_ancestor_file,
                        "{} {} {} loads {} {} times: {}",
                        row["start"],
                        row["persona"],
                        row["agentCli"],
                        unit["unit"],
                        unit["copies"],
                        unit["by"]
                    );
                }
            }
        }
        let coder = row(&table, "head", "fullstack-developer", "claude");
        let dev = unit(coder, "agentkit/development-rules");
        assert_eq!(
            dev["placed"], "unselectable",
            "claude reads the ancestor twin"
        );
        assert_eq!(dev["by"]["aboveProject"], 1);
        let codex = row(&table, "head", "fullstack-developer", "codex");
        assert_eq!(
            unit(codex, "agentkit/development-rules")["placed"],
            "inline",
            "codex never reads that folder"
        );
        // AGENTS.md carries the owner's standing unit once for every CLI that reads it; composed text never repeats it.
        for cli in ["claude", "codex", "pi", "agy"] {
            let r = row(&table, "head", "shaper", cli);
            assert_eq!(unit(r, "mdview/mdview")["by"]["agentsMd"], 1, "{cli}");
            assert_eq!(unit(r, "mdview/mdview")["by"]["composed"], 0, "{cli}");
        }
        let _ = fs::remove_dir_all(&base);
    }
}

#[test]
fn a_setup_start_answers_its_outside_blocks_and_the_record_carries_the_outside_summary() {
    let (base, root) = outside_project("setup", false);
    let home = base.join("home");
    let bin = base.join("bin");
    let (code, answer) = compose_in(
        &root,
        &json!({ "facts": {"project": "demo"}, "payloads": [], "delivery": "agent-file" }),
        &[("HOME", &home), ("PATH", &bin)],
    );
    assert_eq!(code, 0, "{answer}");
    let blocks = answer["result"]["outsideBlocks"].as_array().unwrap();
    let ids: Vec<&str> = blocks.iter().map(|b| b["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            "outside:agentkit/skill-workflow-routing",
            "outside:mdview/mdview"
        ]
    );
    assert_eq!(blocks[0]["load"], "skill");
    assert_eq!(blocks[1]["text"], held_text("mdview", "mdview"));
    assert_eq!(answer["result"]["blocks"], json!([]));

    let (code, answer) = compose_in(
        &root,
        &json!({
            "facts": {"sessionType": "hand-opened", "project": "demo", "agentCli": "claude"},
            "payloads": [], "delivery": "prompt-arg"
        }),
        &[("HOME", &home), ("PATH", &bin)],
    );
    assert_eq!(code, 0, "{answer}");
    assert!(
        answer["result"].get("outsideBlocks").is_none(),
        "only a setup start answers them"
    );
    let sources: Vec<&str> = answer["result"]["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["source"].as_str().unwrap())
        .collect();
    let outside: Vec<&str> = sources
        .into_iter()
        .filter(|s| s.starts_with("outside:"))
        .collect();
    assert_eq!(outside, ["outside:agentkit/primary-workflow"]);
    let written = records(&root);
    let last = written
        .iter()
        .find(|r| r["id"] == answer["result"]["record"])
        .unwrap();
    assert!(last["attrs"]["fgos.start.context.outside"]
        .as_str()
        .unwrap()
        .contains("agentkit="));
    assert!(
        last["measures"]["fgos.start.context.outside_inline_bytes"]
            .as_u64()
            .unwrap()
            > 0
    );
    let _ = fs::remove_dir_all(&base);
}
