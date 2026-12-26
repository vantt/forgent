//! `fgos internal start-context table [--json] [--root <dir>]`: what every start costs in outside text, per start kind,
//! persona or role, agent CLI and tool, before and after the units are held (docs/platform/agent-start-context/spec.md
//! section 8.1). Nothing is started and nothing is written: each row is a dry compose through the same function a real
//! start uses, with a record sink that does nothing.
//!
//! * before: what the CLI reads whole when nothing is held: every held unit, counted once per source file the CLI's
//!   reader rows cover (capped at the CLI's `maxBytes` per file), plus the units in files above the project.
//! * after: what the composer places for that start (inline and skill lines), plus the standing and skill lines the
//!   setup projection writes into `AGENTS.md` (once, for a CLI that reads it), plus the files above the project, plus
//!   any unit still sitting in a project file.
//! * tokens are bytes / 4.
//!
//! Each unit also carries `copies`: how many times the CLI loads it across the files it reads, the composed text, the
//! `AGENTS.md` lines and the files above the project. One is the most a unit may have.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use fgos_agent_context_engine::outside::read_held;
use fgos_agent_start_context::{
    AceRules, OutsideSummary, PersonaLookup, Personas, RecordSink, StartContext, StartRecord,
    StartRequest, UnitOutcome,
};
use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use serde_json::{json, Value};

use super::outside::{reader_rows, reads, ReaderRow};
use super::{compose_start, fgos_dir, outside_adapters, Failure, HostPersonas, LiveValues, RULES};
use fgos_agent_context_engine::when_keys::ValueSource;

const EXIT_USAGE: i32 = 2;
const EXIT_FAILED: i32 = 70;

pub fn main(args: &[String]) -> i32 {
    let parsed = match parse_args(&args.iter().map(OsString::from).collect::<Vec<_>>()) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            return EXIT_USAGE;
        }
    };
    if parsed.positional.len() > 1
        || parsed
            .flags
            .iter()
            .any(|(name, _)| name != "json" && name != "root")
    {
        eprintln!("usage: fgos internal start-context table [--json] [--root <dir>]");
        return EXIT_USAGE;
    }
    let root = match parsed.flag("root") {
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        Some(FlagValue::One(FlagScalar::Str(dir))) => PathBuf::from(dir),
        Some(_) => {
            eprintln!("--root needs a directory");
            return EXIT_USAGE;
        }
    };
    let root = root.canonicalize().unwrap_or(root);
    match build(&root) {
        Ok(table) => {
            if parsed.flag("json").is_some() {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&table).unwrap_or_default()
                );
            } else {
                print!("{}", text(&table));
            }
            0
        }
        Err(message) => {
            eprintln!("{message}");
            EXIT_FAILED
        }
    }
}

/// The record sink of a dry compose.
struct NoRecord;

impl RecordSink for NoRecord {
    fn append(&self, _record: &StartRecord) -> String {
        String::new()
    }
}

/// One held unit as the table sees it.
struct Held {
    id: String,
    tool: String,
    unit: String,
    digest: String,
    bytes: u64,
    sources: Vec<String>,
}

/// A bytes-and-tokens pair (tokens = bytes / 4).
fn size(bytes: u64) -> Value {
    json!({ "bytes": bytes, "tokens": bytes / 4 })
}

/// A start of the table.
struct Start {
    kind: &'static str,
    persona: Option<String>,
    role: Option<String>,
}

fn request_of(start: &Start, cli: &str) -> Value {
    let mut facts = json!({ "project": "table", "agentCli": cli });
    match start.kind {
        "head" => {
            facts["sessionType"] = json!("head");
            facts["persona"] = json!(start.persona);
            facts["agentLifecycle"] = json!("start");
        }
        "worker" => {
            facts["sessionType"] = json!("worker");
            facts["role"] = json!(start.role);
        }
        "hand-opened" => facts["sessionType"] = json!("hand-opened"),
        _ => {
            facts = json!({ "project": "table" });
        }
    }
    let delivery = match start.kind {
        "head" => "opening",
        "setup" => "agent-file",
        _ => "prompt-arg",
    };
    json!({ "facts": facts, "payloads": [], "delivery": delivery })
}

fn build(root: &Path) -> Result<Value, String> {
    let bytes = std::fs::read(fgos_dir(root).join(RULES)).unwrap_or_default();
    let rules = AceRules::read(&bytes).map_err(|refusal| refusal.to_string())?;
    let live = LiveValues::read(root)?;
    let adapters = outside_adapters(root, &rules);
    let held: Vec<Held> = read_held(root)
        .map_err(|refusal| format!("{}: {}", refusal.code.as_str(), refusal.message))?
        .into_iter()
        .map(|unit| Held {
            id: unit.rule_id(),
            tool: unit.entry.tool.clone(),
            unit: unit.entry.unit.clone(),
            digest: unit.entry.digest.clone(),
            bytes: unit.entry.bytes,
            sources: unit.entry.sources.clone(),
        })
        .collect();
    let empty_scan = Default::default();
    let scan = adapters.as_ref().map_or(&empty_scan, |a| &a.scan);
    let readers = reader_rows();

    let dry = |request: &Value| -> Result<StartContext, String> {
        let request = StartRequest::from_json(request).map_err(|refusal| refusal.to_string())?;
        compose_start(
            root,
            &request,
            &rules,
            &live,
            &NoRecord,
            adapters.as_ref(),
            false,
            None,
        )
        .map_err(|failure| match failure {
            Failure::Refused(refusal) => refusal.to_string(),
            Failure::Unwired(message) => message,
        })
    };

    // The setup projection composes once: it has no CLI, so every CLI reading AGENTS.md counts its lines once.
    let setup_start = Start {
        kind: "setup",
        persona: None,
        role: None,
    };
    let setup = dry(&request_of(&setup_start, ""))?;

    let allowed_clis = live.values("agentCli").unwrap_or_default();
    let mut skipped: Vec<Value> = Vec::new();
    let clis: Vec<&String> = readers
        .keys()
        .filter(|cli| {
            let known = allowed_clis.contains(cli);
            if !known {
                skipped.push(json!({
                    "agentCli": cli,
                    "reason": "the reader data names this CLI but no agent-protocol adapter does"
                }));
            }
            known
        })
        .collect();

    let mut starts: Vec<Start> = Vec::new();
    let host_personas = HostPersonas {
        project: root.to_path_buf(),
        install: crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf()),
        domain: None,
        pinned: None,
    };
    // The personas of the agent-definition tiers (`core/agents/` first among them), as the host lists them.
    for persona in live.values("persona").unwrap_or_default() {
        match host_personas.lookup(&persona) {
            PersonaLookup::Found(_) => starts.push(Start {
                kind: "head",
                persona: Some(persona),
                role: None,
            }),
            PersonaLookup::NotFound => skipped.push(json!({
                "start": "head", "persona": persona,
                "reason": "persona-unresolved: no agent definition names it"
            })),
            PersonaLookup::Failed(line) => skipped.push(json!({
                "start": "head", "persona": persona,
                "reason": format!("persona-unresolved: {line}")
            })),
        }
    }
    for role in live.values("role").unwrap_or_default() {
        starts.push(Start {
            kind: "worker",
            persona: None,
            role: Some(role),
        });
    }
    starts.push(Start {
        kind: "hand-opened",
        persona: None,
        role: None,
    });
    starts.push(setup_start);

    let mut rows = Vec::new();
    for cli in &clis {
        let cli_rows = &readers[*cli];
        for start in &starts {
            let request = request_of(start, cli);
            let composed = if start.kind == "setup" {
                Ok(setup.clone())
            } else {
                dry(&request)
            };
            let context = match composed {
                Ok(context) => context,
                Err(reason) => {
                    skipped.push(json!({
                        "start": start.kind, "persona": start.persona, "role": start.role,
                        "agentCli": cli, "reason": reason
                    }));
                    continue;
                }
            };
            rows.push(row(
                root, start, cli, cli_rows, &held, scan, &context, &setup,
            ));
        }
    }
    Ok(json!({
        "tokensPerByte": "1/4",
        "rows": rows,
        "skipped": skipped,
    }))
}

/// A file's cut and the (tool, bytes) of each held unit it carries.
type FileUnits<'a> = (Option<u64>, Vec<(&'a str, u64)>);

/// A unit read from a file above the project: tool, unit name, digest.
type AboveUnit = (String, String, String);

/// Bytes a CLI reads of each held unit's source files, per tool, with each file's total cut at the CLI's `maxBytes`
/// (every unit of that file scaled by the same share).
fn before_bytes(root: &Path, cli_rows: &[ReaderRow], held: &[Held]) -> BTreeMap<String, u64> {
    let mut per_file: BTreeMap<&str, FileUnits> = BTreeMap::new();
    for unit in held {
        for source in &unit.sources {
            if let Some(cap) = reads(cli_rows, root, source) {
                let entry = per_file.entry(source).or_insert((cap, Vec::new()));
                entry.1.push((&unit.tool, unit.bytes));
            }
        }
    }
    let mut out: BTreeMap<String, u64> = BTreeMap::new();
    for (_, (cap, units)) in per_file {
        let total: u64 = units.iter().map(|(_, b)| b).sum();
        for (tool, bytes) in units {
            let counted = match cap {
                Some(cap) if total > cap => bytes * cap / total,
                _ => bytes,
            };
            *out.entry(tool.to_owned()).or_default() += counted;
        }
    }
    out
}

/// The bytes of the files above the project that a CLI reads, split among the tools whose units they hold (even
/// shares: the scan reports a file's size, not each unit's), and how many such files hold each unit.
fn above_bytes(
    scan: &fgos_distribution::outside_text::Scan,
    cli: &str,
) -> (BTreeMap<String, u64>, Vec<AboveUnit>) {
    let mut bytes: BTreeMap<String, u64> = BTreeMap::new();
    let mut units = Vec::new();
    for file in scan
        .unselectable
        .iter()
        .filter(|f| f.clis.iter().any(|c| c == cli))
    {
        let share = file.bytes / file.units.len().max(1) as u64;
        for unit in &file.units {
            *bytes.entry(unit.tool.clone()).or_default() += share;
            units.push((unit.tool.clone(), unit.name.clone(), unit.digest.clone()));
        }
    }
    (bytes, units)
}

#[allow(clippy::too_many_arguments)]
fn row(
    root: &Path,
    start: &Start,
    cli: &str,
    cli_rows: &[ReaderRow],
    held: &[Held],
    scan: &fgos_distribution::outside_text::Scan,
    context: &StartContext,
    setup: &StartContext,
) -> Value {
    let is_setup = start.kind == "setup";
    let reads_agents = reads(cli_rows, root, "AGENTS.md").is_some();
    let before = before_bytes(root, cli_rows, held);
    let (above, above_units) = above_bytes(scan, cli);
    let by_tool = |summary: &[OutsideSummary]| -> BTreeMap<String, OutsideSummary> {
        summary
            .iter()
            .map(|s| (s.tool.clone(), s.clone()))
            .collect()
    };
    let this = by_tool(&context.outside);
    let at_setup = by_tool(&setup.outside);

    // Units still sitting in a project file this CLI reads (held but present, or not held yet).
    let mut in_files: BTreeMap<String, u64> = BTreeMap::new();
    let mut in_files_units: Vec<(String, String)> = Vec::new();
    for unit in &scan.units {
        for source in &unit.sources {
            if reads(cli_rows, root, &source.path).is_some() {
                *in_files.entry(unit.tool.clone()).or_default() +=
                    (source.span.end - source.span.start) as u64;
                in_files_units.push((unit.tool.clone(), unit.name.clone()));
            }
        }
    }

    let mut tools: Vec<String> = held.iter().map(|u| u.tool.clone()).collect();
    tools.extend(above.keys().cloned());
    tools.extend(in_files.keys().cloned());
    tools.sort();
    tools.dedup();

    let mut tool_rows = Vec::new();
    let (mut tot_before, mut tot_after) = (0u64, 0u64);
    for tool in &tools {
        let (inline, skill) = this
            .get(tool)
            .map_or((0, 0), |s| (s.inline_bytes as u64, s.skill_bytes as u64));
        // The standing and skill lines of the setup projection: once per CLI that reads AGENTS.md. A setup row's own
        // compose is that projection.
        let (setup_inline, setup_skill) = at_setup
            .get(tool)
            .map_or((0, 0), |s| (s.inline_bytes as u64, s.skill_bytes as u64));
        let agents_lines = if reads_agents && !is_setup {
            setup_inline + setup_skill
        } else {
            0
        };
        let composed = if is_setup && !reads_agents {
            0
        } else {
            inline + skill
        };
        let unselectable = above.get(tool).copied().unwrap_or(0);
        let present = in_files.get(tool).copied().unwrap_or(0);
        let before_tool = before.get(tool).copied().unwrap_or(0) + unselectable;
        let after_tool = composed + agents_lines + unselectable + present;
        tot_before += before_tool;
        tot_after += after_tool;

        let units: Vec<Value> = held
            .iter()
            .filter(|u| &u.tool == tool)
            .map(|u| {
                let outcome = |m: &BTreeMap<String, OutsideSummary>| {
                    m.get(tool)
                        .and_then(|s| s.units.iter().find(|(id, _)| id == &u.id))
                        .map(|(_, o)| *o)
                };
                let here = outcome(&this);
                let line = outcome(&at_setup);
                let placed = |o: Option<UnitOutcome>| {
                    matches!(o, Some(UnitOutcome::Inline | UnitOutcome::Skill)) as u64
                };
                let composed_copies = if is_setup {
                    placed(here) * reads_agents as u64
                } else {
                    placed(here)
                };
                let setup_copies = if is_setup {
                    0
                } else {
                    placed(line) * reads_agents as u64
                };
                let twin_copies = above_units
                    .iter()
                    .filter(|(t, name, digest)| {
                        if u.tool.starts_with("unknown:") {
                            digest == &u.digest
                        } else {
                            t == &u.tool && name == &u.unit
                        }
                    })
                    .count() as u64;
                let file_copies = in_files_units
                    .iter()
                    .filter(|(t, name)| t == &u.tool && name == &u.unit)
                    .count() as u64;
                json!({
                    "unit": u.id.trim_start_matches("outside:"),
                    "placed": here.map_or("skipped", UnitOutcome::as_str),
                    "copies": composed_copies + setup_copies + twin_copies + file_copies,
                    "by": {
                        "composed": composed_copies,
                        "agentsMd": setup_copies,
                        "aboveProject": twin_copies,
                        "projectFiles": file_copies,
                    },
                })
            })
            .collect();
        tool_rows.push(json!({
            "tool": tool,
            "before": size(before_tool),
            "after": {
                "bytes": after_tool, "tokens": after_tool / 4,
                "placed": composed, "agentsMd": agents_lines,
                "aboveProject": unselectable, "projectFiles": present,
            },
            "units": units,
        }));
    }
    json!({
        "start": start.kind,
        "persona": start.persona,
        "role": start.role,
        "agentCli": cli,
        "tools": tool_rows,
        "total": { "before": size(tot_before), "after": size(tot_after) },
    })
}

/// One line per row and tool.
fn text(table: &Value) -> String {
    let mut out = String::new();
    for row in table["rows"].as_array().into_iter().flatten() {
        let who = row["persona"]
            .as_str()
            .or_else(|| row["role"].as_str())
            .unwrap_or("-");
        for tool in row["tools"].as_array().into_iter().flatten() {
            out.push_str(&format!(
                "{:<12} {:<22} {:<7} {:<14} before {:>7} B {:>6} tok   after {:>7} B {:>6} tok\n",
                row["start"].as_str().unwrap_or(""),
                who,
                row["agentCli"].as_str().unwrap_or(""),
                tool["tool"].as_str().unwrap_or(""),
                tool["before"]["bytes"],
                tool["before"]["tokens"],
                tool["after"]["bytes"],
                tool["after"]["tokens"],
            ));
        }
    }
    for skipped in table["skipped"].as_array().into_iter().flatten() {
        out.push_str(&format!(
            "skipped {} {}: {}\n",
            skipped["start"].as_str().unwrap_or("-"),
            skipped["persona"]
                .as_str()
                .or_else(|| skipped["role"].as_str())
                .or_else(|| skipped["agentCli"].as_str())
                .unwrap_or("-"),
            skipped["reason"].as_str().unwrap_or("")
        ));
    }
    out
}
