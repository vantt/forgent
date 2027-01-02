//! The brief of one worker start: the start request of the assignment the engine is about to launch, composed over
//! the rule set pinned for its unit run. The engine renders the assignment block (data only) and passes it here as the
//! `assignment` payload; a start that cannot be composed is refused, and the worker is not launched.

use std::path::Path;

use fgos_agent_context_engine::when_keys::ValueSource;
use fgos_agent_start_context::{Refusal, RefusalCode, StartRequest};
use fgos_execution::executor_model::tool_for_entries;
use fgos_execution::loops::verify_command_of;
use fgos_execution_engine::assignment::builder::{
    is_read_only_assignment, is_runner_committed, PromptOptions,
};
use serde_json::{json, Map, Value};

use super::{
    compose_start, fill_language, outside_adapters, project_rule_bytes, session_rules, Failure,
    LiveValues, ObserveSink, SHIPPED_RULES,
};

/// The file of a unit run (or of a lone assignment) that holds the rule sets its workers are composed over.
pub(crate) const PIN_FILE: &str = "start-rules.json";

/// The live values, plus the worker's own: a role hint, persona, CLI or workflow the assignment already carries is a
/// value of its key for this start, so no list of the project's tree refuses the worker that has it.
struct WorkerValues<'a> {
    live: &'a LiveValues,
    own: &'a Map<String, Value>,
}

impl ValueSource for WorkerValues<'_> {
    fn values(&self, key: &str) -> Option<Vec<String>> {
        let mut values = self.live.values(key)?;
        values.extend(self.own.get(key).and_then(Value::as_str).map(str::to_owned));
        Some(values)
    }
}

fn invalid(why: &str) -> Refusal {
    Refusal::new(RefusalCode::StartRuleSetInvalid, why)
}

fn json_of(bytes: &[u8]) -> Result<Value, Refusal> {
    serde_json::from_slice(bytes).map_err(|e| invalid(&format!("the rule set is not JSON: {e}")))
}

/// The project's set (absent for a project that compiled none) and the shipped set of every worker of `pin_dir`:
/// written by the first start, read unchanged by every later one, a resume included.
fn pinned_sets(root: &Path, pin_dir: &Path) -> Result<(Option<Vec<u8>>, Vec<u8>), Refusal> {
    let pin = pin_dir.join(PIN_FILE);
    if !pin.exists() {
        let project = project_rule_bytes(root);
        // Only sets that verify are pinned.
        session_rules(project.as_deref(), SHIPPED_RULES)?;
        let sets = json!({
            "project": project.as_deref().map(json_of).transpose()?,
            "shipped": json_of(SHIPPED_RULES)?,
        });
        // An install never replaces: of two seats starting at once, the first pin is the one both read.
        let written = std::fs::create_dir_all(pin_dir)
            .map_err(|e| e.to_string())
            .and_then(|()| {
                fgos_durable_file::install_once_with_mode(
                    pin_dir,
                    PIN_FILE,
                    sets.to_string().as_bytes(),
                    0o644,
                )
                .map_err(|e| e.to_string())
            });
        written.map_err(|e| {
            invalid(&format!(
                "cannot pin the rule sets at {}: {e}",
                pin.display()
            ))
        })?;
    }
    let bytes =
        std::fs::read(&pin).map_err(|e| invalid(&format!("cannot read {}: {e}", pin.display())))?;
    let mut sets = json_of(&bytes)?;
    let of = |v: Value| v.to_string().into_bytes();
    let project = Some(sets["project"].take())
        .filter(|v| !v.is_null())
        .map(of);
    Ok((project, of(sets["shipped"].take())))
}

/// The record of the unit run of `pin_dir`; absent for a lone assignment.
fn unit_record_of(pin_dir: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(pin_dir.join("unit.json")).ok()?).ok()
}

/// What the project declares for the unit, as data lines under the assignment block: the unit's verify command and
/// every tool executor with the capabilities it serves, both read from the config the unit run pinned. Empty when
/// the project declares neither. How a worker uses them is a rule unit (`worker-project-tools`), never text here.
fn project_lines(record: &Value) -> String {
    let runner = &record["configSnapshot"]["runner"];
    let mut lines = Vec::new();
    if let Some(command) = verify_command_of(&record["unit"], runner) {
        lines.push(format!("- Verify command: {command}"));
    }
    for tool in tool_for_entries(runner, None) {
        let mut line = format!("- Tool for {}: {}", tool.capability, tool.executor_id);
        if let Some(what) = runner["executors"][&tool.executor_id]["description"].as_str() {
            line += &format!(" ({what})");
        }
        if let Some(name) = &tool.mcp_tool {
            line += &format!(", MCP tool {name}");
        }
        if let Some(command) = &tool.command {
            line += &format!(", command {command}");
        }
        lines.push(line);
    }
    if lines.is_empty() {
        return String::new();
    }
    format!("\nProject commands and tools:\n{}", lines.join("\n"))
}

/// The workflow the unit run of `record` belongs to: its own, else that of the case it runs for.
fn workflow_of(root: &Path, record: &Value) -> Option<String> {
    if let Some(id) = record["workflowId"].as_str() {
        return Some(id.to_owned());
    }
    let case = record["workflow"]["caseId"].as_str()?;
    let events = fgos_workflow::ledger::read_events(root, case, true).ok()?;
    let start = events.iter().find(|e| e["type"] == "workflow.start")?;
    start["payload"]["workflowId"].as_str().map(str::to_owned)
}

/// The facts of the worker `assignment` starts as.
fn facts_of(
    root: &Path,
    assignment: &Value,
    options: &PromptOptions,
    record: Option<&Value>,
) -> Map<String, Value> {
    let text = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let writes = if is_read_only_assignment(assignment) {
        "read-only"
    } else if is_runner_committed(assignment) {
        "runner-committed"
    } else {
        "open"
    };
    let project = root.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut facts = Map::new();
    for (key, value) in [
        ("sessionType", Some("worker".to_owned())),
        ("role", text(assignment.get("role"))),
        ("project", project),
        (
            "agentCli",
            Some(
                options
                    .agent_cli
                    .clone()
                    .unwrap_or_else(|| "generic".into()),
            ),
        ),
        ("seatWrites", Some(writes.to_owned())),
        (
            "persona",
            text(options.persona.as_ref().and_then(|p| p.get("value"))),
        ),
        ("domain", text(assignment.get("domain"))),
        ("stage", text(assignment.get("stage"))),
        ("workflow", record.and_then(|r| workflow_of(root, r))),
    ] {
        if let Some(value) = value {
            facts.insert(key.to_owned(), Value::String(value));
        }
    }
    facts
}

/// The brief of the worker: the matched rules, its persona, then `block` with what the project declares.
pub(crate) fn brief(
    assignment: &Value,
    block: &str,
    options: &PromptOptions,
) -> Result<String, Refusal> {
    let root = options
        .repo_root
        .as_deref()
        .or(options.cwd.as_deref())
        .ok_or_else(|| invalid("the worker has no project root"))?;
    let pin_dir = options
        .pin_dir
        .as_deref()
        .ok_or_else(|| invalid("the worker has no directory to pin its rule sets in"))?;
    let record = unit_record_of(pin_dir);
    let facts = facts_of(root, assignment, options, record.as_ref());
    let block = format!(
        "{block}{}",
        record.as_ref().map(project_lines).unwrap_or_default()
    );
    let mut request = StartRequest::from_json(&json!({
        "facts": facts,
        "payloads": [{ "kind": "assignment", "text": block }],
        "delivery": if options.terminal { "opening" } else { "prompt-arg" },
        "launch": assignment.get("assignmentId"),
    }))?;
    fill_language(root, &mut request);
    let (project, shipped) = pinned_sets(root, pin_dir)?;
    let rules = session_rules(project.as_deref(), &shipped)?;
    let live = LiveValues::read(root).map_err(|e| invalid(&e))?;
    let values = WorkerValues {
        live: &live,
        own: &facts,
    };
    let sink = ObserveSink {
        root: root.to_path_buf(),
        start: "worker",
        launch: request.launch.clone(),
    };
    let outside = outside_adapters(root, &rules);
    let pinned = options
        .persona
        .as_ref()
        .and_then(|p| p.get("pinnedText"))
        .and_then(Value::as_str);
    match compose_start(
        root,
        &request,
        &rules,
        &values,
        &sink,
        outside.as_ref(),
        true,
        pinned,
    ) {
        Ok(context) => Ok(context.text()),
        Err(Failure::Refused(refusal)) => Err(refusal),
        Err(Failure::Unwired(message)) => Err(invalid(&message)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn project(name: &str) -> (PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("fgos-worker-brief-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let run = root.join(".fgos/assignments/unit_1");
        std::fs::create_dir_all(&run).unwrap();
        (root, run)
    }

    /// Owns the pin under seats that start at once on threads of one process, as a panel's seats do.
    #[test]
    fn seats_starting_at_once_all_read_the_one_pin() {
        let (root, run) = project("pin-race");
        for round in 0..50 {
            let pin_dir = run.join(round.to_string());
            std::thread::scope(|scope| {
                let seats: Vec<_> = (0..8)
                    .map(|_| scope.spawn(|| pinned_sets(&root, &pin_dir).map(drop)))
                    .collect();
                for seat in seats {
                    assert!(seat.join().unwrap().is_ok(), "round {round}");
                }
            });
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    fn options(root: &Path, run: &Path) -> PromptOptions {
        PromptOptions {
            repo_root: Some(root.to_path_buf()),
            pin_dir: Some(run.to_path_buf()),
            persona: Some(
                json!({ "value": "gone", "pinnedText": "name: gone\ndescription: Pinned one.\n" }),
            ),
            // A wrapper program: no adapter, so no list of the project's knows the CLI.
            agent_cli: Some("generic".into()),
            ..PromptOptions::default()
        }
    }

    fn seat(mutation: &str) -> Value {
        json!({
            "assignmentId": "asgn_x_001", "role": "producer", "mutation": mutation,
            "provenance": { "kind": "unit-run" },
        })
    }

    /// A project that compiled no rule set still starts its workers with the release's worker rules, before the
    /// persona and the assignment block, and the start leaves its record.
    #[test]
    fn a_project_with_no_compiled_set_gets_the_shipped_worker_rules() {
        let (root, run) = project("shipped");
        let text = brief(&seat("mutating"), "THE BLOCK", &options(&root, &run)).unwrap();

        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{needle}: {text}"))
        };
        assert!(
            at("Do not call Work lifecycle verbs") < at("# Persona"),
            "{text}"
        );
        assert!(at("Do not run `git add`") < at("# Persona"), "{text}");
        assert!(at("Description: Pinned one.") < at("THE BLOCK"), "{text}");
        assert!(text.ends_with("THE BLOCK"), "{text}");
        assert!(!text.contains("This operation is read-only"), "{text}");

        let read_only = brief(&seat("read-only"), "B", &options(&root, &run)).unwrap();
        assert!(
            read_only.contains("This operation is read-only"),
            "{read_only}"
        );
        assert!(!read_only.contains("Do not run `git add`"), "{read_only}");

        let mut recorded = String::new();
        let mut dirs = vec![root.join(".fgos/observe")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                if entry.path().is_dir() {
                    dirs.push(entry.path());
                } else {
                    recorded += &std::fs::read_to_string(entry.path()).unwrap_or_default();
                }
            }
        }
        assert!(recorded.contains("worker-lifecycle-verbs"), "{recorded}");
        assert!(
            recorded.contains("fgos.start.context.shipped_ruleset"),
            "{recorded}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The first start of a unit run pins the rule sets: a later one, a resume, gets the same brief although the
    /// project compiled other rules meanwhile.
    #[test]
    fn a_later_start_of_a_unit_run_composes_over_the_sets_pinned_by_the_first() {
        let (root, run) = project("pin");
        let first = brief(&seat("mutating"), "B", &options(&root, &run)).unwrap();
        let rules = super::super::fgos_dir(&root).join(super::super::RULES);
        std::fs::create_dir_all(rules.parent().unwrap()).unwrap();
        std::fs::write(&rules, "not a set").unwrap();

        assert_eq!(
            brief(&seat("mutating"), "B", &options(&root, &run)).unwrap(),
            first
        );
        // A unit run with no pin reads the project's set now, and an invalid one starts no worker.
        let other = root.join(".fgos/assignments/unit_2");
        let refused = brief(&seat("mutating"), "B", &options(&root, &other)).unwrap_err();
        assert_eq!(refused.code, RefusalCode::StartRuleSetInvalid);
        assert!(!other.join(PIN_FILE).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A worker of a unit run is told what the project declares: the unit's verify command and its tools, under the
    /// assignment block, with the rule that says to use them.
    #[test]
    fn a_worker_is_told_the_projects_verify_command_and_tools() {
        let (root, run) = project("tools");
        let record = json!({
            "unit": { "id": "u", "capability": "code:implement" },
            "configSnapshot": { "runner": {
                "capabilities": { "code:implement": { "verify": "make all", "unitVerify": "make affected" } },
                "executors": {
                    "graph": { "kind": "tool", "description": "Blast radius", "for": ["impact-analysis"],
                               "invocations": [{ "via": "cli", "command": "graphctl" }] },
                    "claude": { "kind": "agent" },
                },
            } },
        });
        std::fs::write(run.join("unit.json"), record.to_string()).unwrap();

        let text = brief(&seat("mutating"), "THE BLOCK", &options(&root, &run)).unwrap();

        assert!(
            text.ends_with(
                "THE BLOCK\nProject commands and tools:\n- Verify command: make affected\n\
                 - Tool for impact-analysis: graph (Blast radius), command graphctl"
            ),
            "{text}"
        );
        assert!(text.contains("# Project commands and tools"), "{text}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The shipped set built into the binary is this tree's core rule units, no more and no less. A replaced unit
    /// whose last day has passed is out of force, so it counts on neither side, whenever the set was last built.
    #[test]
    fn the_shipped_set_is_the_core_rule_units_of_this_tree() {
        use fgos_agent_context_engine::rule::RuleFile;
        use fgos_agent_context_engine::set::{EffectiveRule, EffectiveSet};
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let today = fgos_observe::time::now_iso()[..10].to_owned();
        let mut expired = std::collections::BTreeSet::new();
        let mut units: Vec<EffectiveRule> = std::fs::read_dir(repo.join("core/instructions"))
            .unwrap()
            .flatten()
            .map(|entry| {
                let source = format!("core/instructions/{}", entry.file_name().to_string_lossy());
                let text = std::fs::read_to_string(entry.path()).unwrap();
                let mut parts = text.splitn(3, "---\n").skip(1);
                let yaml = parts.next().unwrap();
                let body = parts.next().unwrap().trim();
                let frontmatter =
                    fgos_yaml_doc::parse(yaml.as_bytes(), fgos_yaml_doc::Profile::Tool, &source)
                        .unwrap()
                        .to_json()
                        .unwrap();
                let file = RuleFile::read(&frontmatter, body, &source).unwrap();
                if file
                    .unit
                    .valid_to
                    .as_ref()
                    .is_some_and(|last| *last < today)
                {
                    expired.insert(file.unit.id.clone());
                }
                let mut unit = EffectiveRule::from_file(&file);
                unit.body = unit.body.trim().to_owned();
                unit
            })
            .collect();
        units.retain(|unit| !expired.contains(&unit.id));
        units.sort_by(|a, b| a.id.cmp(&b.id));
        let mut shipped = EffectiveSet::read(SHIPPED_RULES).unwrap().rules;
        shipped.retain(|rule| !expired.contains(&rule.id));
        shipped.sort_by(|a, b| a.id.cmp(&b.id));
        for rule in &mut shipped {
            rule.body = rule.body.trim().to_owned();
            // Nothing fills a slot in a rule body, so a path with one is a file no reader can open.
            assert!(
                !rule.body.contains("/<") && !rule.body.contains(">/"),
                "{}: a path holds an unfilled <...> token",
                rule.id
            );
        }
        assert!(
            shipped == units,
            "packages/agent-context-engine/shipped/core-rules.json is stale: run `npm run build:skills`"
        );
    }
}
