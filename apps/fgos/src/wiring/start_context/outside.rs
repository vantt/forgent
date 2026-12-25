//! The host adapters of the two outside-text ports of the start composer, read-only: whether the tool a held unit
//! needs is present (`ToolPresence`, from the `presence` probes of `outside-tools.v1`) and which units a CLI already
//! reads from sources the composer cannot select from (`UnselectableSources`, from the outside-text scan over the
//! rows of `instruction-readers.v1`). The crate itself does no I/O.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fgos_agent_start_context::{ToolPresence, Twin, UnselectableSources};
use fgos_distribution::outside_text::{Scan, Unselectable};
use serde_json::Value;

const TOOLS_JSON: &str =
    include_str!("../../../../../packages/distribution/contracts/outside-tools.v1.json");
const READERS_JSON: &str =
    include_str!("../../../../../packages/distribution/contracts/instruction-readers.v1.json");

/// One probe of a tool's `presence` list (any-of).
enum Probe {
    Command(String),
    ProjectFile(String),
}

/// Whether a tool is present: its probes are tried against the PATH and the project; a tool with no row (an unknown
/// tool, or a name no row carries) is present.
pub struct HostPresence {
    root: PathBuf,
    probes: BTreeMap<String, Vec<Probe>>,
}

impl HostPresence {
    pub fn new(root: &Path) -> HostPresence {
        let doc: Value = serde_json::from_str(TOOLS_JSON).unwrap_or_default();
        let mut probes = BTreeMap::new();
        for tool in doc["tools"].as_array().into_iter().flatten() {
            let Some(id) = tool["id"].as_str() else {
                continue;
            };
            let list: Vec<Probe> = tool["presence"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    if let Some(c) = p["command"].as_str() {
                        Some(Probe::Command(c.to_owned()))
                    } else {
                        p["projectFile"]
                            .as_str()
                            .map(|f| Probe::ProjectFile(f.to_owned()))
                    }
                })
                .collect();
            probes.insert(id.to_owned(), list);
        }
        HostPresence {
            root: root.to_path_buf(),
            probes,
        }
    }
}

/// Whether `command` is on the PATH, through the process door's one program lookup.
fn on_path(command: &str) -> bool {
    let path = std::env::var("PATH").unwrap_or_default();
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    fgos_process::spawn::resolve_program(command, &path, &pathext, cfg!(windows)).is_some()
}

impl ToolPresence for HostPresence {
    fn present(&self, tool: &str) -> bool {
        match self.probes.get(tool) {
            None => true,
            Some(list) if list.is_empty() => true,
            Some(list) => list.iter().any(|probe| match probe {
                Probe::Command(c) => on_path(c),
                Probe::ProjectFile(f) => self.root.join(f).exists(),
            }),
        }
    }
}

/// The units each CLI reads from files above the project and in the account folder.
pub struct HostTwins {
    unselectable: Vec<Unselectable>,
}

impl HostTwins {
    pub fn new(scan: &Scan) -> HostTwins {
        HostTwins {
            unselectable: scan.unselectable.clone(),
        }
    }
}

impl UnselectableSources for HostTwins {
    fn twins(&self, agent_cli: Option<&str>) -> Vec<Twin> {
        self.unselectable
            .iter()
            .filter(|file| agent_cli.is_none_or(|cli| file.clis.iter().any(|c| c == cli)))
            .flat_map(|file| file.units.iter())
            .map(|unit| Twin {
                tool: unit.tool.clone(),
                unit: unit.name.clone(),
                digest: unit.digest.clone(),
            })
            .collect()
    }
}

/// Both adapters, built once per call and only when the rule set holds an outside unit: a set with none reads no
/// file beyond the rule set itself.
pub struct OutsideAdapters {
    pub presence: HostPresence,
    pub twins: HostTwins,
    /// The scan the twins came from: the table reads the unselectable files and the units still in project files.
    pub scan: Scan,
}

impl OutsideAdapters {
    pub fn new(root: &Path) -> OutsideAdapters {
        let scan = crate::wiring::outside_text::scan_project(root);
        OutsideAdapters {
            presence: HostPresence::new(root),
            twins: HostTwins::new(&scan),
            scan,
        }
    }
}

// ---------------------------------------------------------------------------------------------------------
// Which project files a CLI reads (the rows of instruction-readers.v1, project scope)
// ---------------------------------------------------------------------------------------------------------

/// The arguments of an agent fgOS opens in `cwd` with what its CLI loads by itself switched off, as the CLI's row of
/// `instruction-readers.v1` declares it. The project root is the checkout holding `cwd`, else `cwd` itself.
pub fn switched_off(agent_cli: &str, cwd: &Path, args: &[Value]) -> Result<Vec<Value>, String> {
    let readers: Value = serde_json::from_str(READERS_JSON).unwrap_or_default();
    let cwd = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let root = cwd
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .unwrap_or(&cwd);
    let above: Vec<String> = root
        .ancestors()
        .skip(1)
        .map(|dir| dir.to_string_lossy().into_owned())
        .collect();
    fgos_agent_start_context::apply(
        &fgos_agent_start_context::exclusion(&readers, agent_cli, &above),
        args,
    )
}

/// `runner` with [`switched_off`] laid over the arguments of the invocation a start launches (the pinned one, else
/// every invocation of `executor_id`).
pub fn switch_off_in(
    runner: &Value,
    executor_id: &str,
    invocation_id: Option<&str>,
    agent_cli: &str,
    cwd: &Path,
) -> Result<Value, String> {
    let mut out = runner.clone();
    let list = out
        .get_mut("executors")
        .and_then(|e| e.get_mut(executor_id))
        .and_then(|e| e.get_mut("invocations"))
        .and_then(Value::as_array_mut);
    for invocation in list.into_iter().flatten() {
        if invocation_id.is_some_and(|id| invocation["id"].as_str() != Some(id)) {
            continue;
        }
        let args = invocation["args"].as_array().cloned().unwrap_or_default();
        let new = switched_off(agent_cli, cwd, &args)?;
        if new != args {
            invocation["args"] = Value::Array(new);
        }
    }
    Ok(out)
}

/// A row of `instruction-readers.v1` the table reads: where, what, the CLI's cut and the files it pulls in.
#[derive(Debug, Clone)]
pub struct ReaderRow {
    pub path: String,
    pub folder: bool,
    pub project: bool,
    pub max_bytes: Option<u64>,
    pub imports: Vec<String>,
    pub group: Option<String>,
}

/// The rows of each agent CLI, in listed order.
pub fn reader_rows() -> BTreeMap<String, Vec<ReaderRow>> {
    let doc: Value = serde_json::from_str(READERS_JSON).unwrap_or_default();
    let mut out = BTreeMap::new();
    for (cli, row) in doc["cli"].as_object().into_iter().flatten() {
        let rows = row["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| {
                Some(ReaderRow {
                    path: f["path"].as_str()?.to_owned(),
                    folder: f["kind"] == "folder",
                    project: f["scope"] == "project",
                    max_bytes: f["maxBytes"].as_u64(),
                    imports: f["imports"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|i| i.as_str().map(str::to_owned))
                        .collect(),
                    group: f["oneOfGroup"].as_str().map(str::to_owned),
                })
            })
            .collect();
        out.insert(cli.clone(), rows);
    }
    out
}

/// The rows of one CLI that read a file of the project root: a `oneOfGroup` is read as its first existing member.
fn live_rows<'a>(rows: &'a [ReaderRow], root: &Path) -> Vec<&'a ReaderRow> {
    let mut won: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for row in rows.iter().filter(|r| r.project) {
        if let Some(group) = row.group.as_deref() {
            if won.contains(&group) {
                continue;
            }
            // `AGENTS.md` is the file the setup projection writes, so a CLI that reads it counts as reading it before
            // the file exists.
            if row.path != "AGENTS.md" && std::fs::symlink_metadata(root.join(&row.path)).is_err() {
                continue;
            }
            won.push(group);
        }
        out.push(row);
    }
    out
}

/// Whether a CLI reads the project file `rel` (relative to the root), and with which cut (`Some(None)`: no cut).
pub fn reads(rows: &[ReaderRow], root: &Path, rel: &str) -> Option<Option<u64>> {
    live_rows(rows, root).into_iter().find_map(|row| {
        let direct = if row.folder {
            rel.strip_prefix(&format!("{}/", row.path)).is_some()
        } else {
            rel == row.path
        };
        (direct || row.imports.iter().any(|i| i == rel)).then_some(row.max_bytes)
    })
}

#[cfg(test)]
mod switch_off_tests {
    use super::*;

    /// The shipped rows reach the launched invocation: a claude agent fgOS opens gets its account connectors and the
    /// folders above its checkout excluded, never the checkout's own files; a CLI with no switch keeps its arguments.
    #[test]
    fn the_shipped_rows_switch_off_the_launched_invocation() {
        let base = std::env::temp_dir().join(format!("fgos-switch-off-{}", std::process::id()));
        let checkout = base.join("project");
        std::fs::create_dir_all(checkout.join(".git")).unwrap();
        let base = std::fs::canonicalize(&base).unwrap();
        let runner = serde_json::json!({ "executors": { "claude": { "invocations": [
            { "id": "pane", "args": ["--model", "m"] },
        ] } } });
        let out = switch_off_in(&runner, "claude", Some("pane"), "claude", &checkout).unwrap();
        let args = &out["executors"]["claude"]["invocations"][0]["args"];
        assert_eq!(args[2], "--settings");
        let settings: Value = serde_json::from_str(args[3].as_str().unwrap()).unwrap();
        assert_eq!(settings["disableClaudeAiConnectors"], true);
        assert_eq!(settings["syncClaudeAiSkills"], false);
        let excludes = settings["claudeMdExcludes"].as_array().unwrap();
        let rules = |dir: &Path| Value::String(format!("{}/.claude/rules/**", dir.display()));
        assert!(excludes.contains(&rules(&base)), "{excludes:?}");
        assert!(
            !excludes.contains(&rules(&base.join("project"))),
            "{excludes:?}"
        );
        assert_eq!(
            switch_off_in(&runner, "claude", Some("pane"), "pi", &checkout).unwrap(),
            runner
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
