//! `fgos internal outside-text <scan|capture|check> --protocol 1 [--root <dir>]`: the outside instruction text of a
//! project (text another tool wrote into a file an agent CLI reads whole), found, held by the context engine and
//! removed from the file it was read from.
//!
//! The scan and the cut are `fgos_distribution::outside_text` (pure); the held store is
//! `fgos_agent_context_engine::outside`. This module is the host wiring that joins them and the only writer of
//! project instruction files. The answer is one framed line on stdout behind [`PREFIX`]:
//! `{ v, protocol, op, result }`, or `{ v, protocol, op, error: { code, message } }`.
//!
//! * `scan`: the units found, each with its state against the held store (`unheld`, `changed`, `held-but-present`),
//!   the held units no file carries any more (`held`), the files above the project, the problems, and the
//!   tool's own switch to write less. Reads only.
//! * `capture`: holds every unit that is not held (or whose digest changed, or that is held but still present),
//!   then cuts it from each file in a fixed order: hold (fsynced and read back by the store), re-read the file and
//!   compare its digest with the scan's (a changed file is refused and left untouched), write through a temporary
//!   file and rename keeping the mode. A source the repository does not track is cut only when an equal unit is
//!   held. Idempotent: a second run changes nothing, and a run after a crash between hold and cut converges the
//!   units that are `held-but-present`. Answers `{ held, unchanged, changed, refused, problems, cut }`.
//! * `check`: `scan` reduced to the units that are not held or changed, one entry each (tool, file, bytes,
//!   digest). Never writes; exit 1 when it lists any.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use fgos_agent_context_engine::outside::{hold, read_held, HeldUnit, HoldInput};
use fgos_distribution::agent_hooks::{BoundedRunner, ProcessRunner};
use fgos_distribution::outside_text::{
    scan, strip, Ancestors, FsPort, Problem, ProblemKind, Readers, Scan, Source, Span, StripError,
    Tools, Unit,
};
use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use serde_json::{json, Value};

/// The protocol this route speaks.
pub const PROTOCOL: u64 = 1;
/// The prefix of the answer line; any other stdout line is stray output.
pub const PREFIX: &str = "\u{1e}FGOS-OUTSIDE-TEXT ";
pub const EXIT_REFUSED: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_VERSION_MISMATCH: i32 = 3;
/// The machinery failed: the held store or the project could not be read.
pub const EXIT_FAILED: i32 = 70;

/// The operations this route serves.
pub const OPS: [&str; 3] = ["scan", "capture", "check"];

const TOOLS_JSON: &str =
    include_str!("../../../../packages/distribution/contracts/outside-tools.v1.json");
/// The one version pattern the tool rows carry; a row with another pattern reads as an unknown version.
const SEMVER_PATTERN: &str = "([0-9]+\\.[0-9]+\\.[0-9]+[^\\s]*)";
const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Run the route with the args after `outside-text`; returns the exit code.
pub fn main(args: &[String]) -> i32 {
    let (code, line) = run(args);
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(format!("{PREFIX}{line}\n").as_bytes());
    let _ = out.flush();
    code
}

fn answer(op: &str, body: Value) -> Value {
    let mut line = json!({ "v": PROTOCOL, "protocol": PROTOCOL, "op": op });
    if let (Some(line), Value::Object(body)) = (line.as_object_mut(), body) {
        line.extend(body);
    }
    line
}

fn error(op: &str, code: &str, message: &str, exit: i32) -> (i32, Value) {
    (
        exit,
        answer(op, json!({ "error": { "code": code, "message": message } })),
    )
}

/// The route without a process around it: the exit code and the answer line, which the caller frames.
pub fn run(args: &[String]) -> (i32, Value) {
    let parsed = match parse_args(&args.iter().map(OsString::from).collect::<Vec<_>>()) {
        Ok(parsed) => parsed,
        Err(err) => return error("", "usage", &err.to_string(), EXIT_USAGE),
    };
    let op = parsed.positional.first().map(String::as_str).unwrap_or("");
    if let Some(extra) = parsed.positional.get(1) {
        return error(
            op,
            "usage",
            &format!("unknown argument {extra}"),
            EXIT_USAGE,
        );
    }
    if let Some((name, _)) = parsed
        .flags
        .iter()
        .find(|(name, _)| name != "protocol" && name != "root")
    {
        return error(
            op,
            "usage",
            &format!("unknown argument --{name}"),
            EXIT_USAGE,
        );
    }
    let flag = |name: &str| match parsed.flag(name) {
        None => Ok(None),
        Some(FlagValue::One(FlagScalar::Str(value))) => Ok(Some(value.clone())),
        Some(_) => Err(format!("--{name} needs a value")),
    };
    let (protocol, root_flag) = match (flag("protocol"), flag("root")) {
        (Ok(protocol), Ok(root)) => (protocol, root),
        (Err(message), _) | (_, Err(message)) => return error(op, "usage", &message, EXIT_USAGE),
    };
    if protocol.as_deref() != Some(PROTOCOL.to_string().as_str()) {
        return error(
            op,
            "host-version-mismatch",
            &format!("needs --protocol {PROTOCOL}"),
            EXIT_VERSION_MISMATCH,
        );
    }
    if !OPS.contains(&op) {
        return error(
            op,
            "usage",
            &format!("unknown op \"{op}\"; one of {}", OPS.join(", ")),
            EXIT_USAGE,
        );
    }
    let root = match root_flag {
        Some(root) => PathBuf::from(root),
        None => match std::env::current_dir() {
            Ok(dir) => dir,
            Err(e) => {
                return error(
                    op,
                    "failed",
                    &format!("the working directory cannot be read: {e}"),
                    EXIT_FAILED,
                )
            }
        },
    };
    let root = match std::fs::canonicalize(&root) {
        Ok(root) => root,
        Err(e) => {
            return error(
                op,
                "failed",
                &format!("{}: the project root cannot be read: {e}", root.display()),
                EXIT_FAILED,
            )
        }
    };
    let result = match op {
        "scan" => scan_answer(&root),
        "check" => check_answer(&root),
        _ => capture(&root),
    };
    match result {
        Ok(result) => {
            let failing = match op {
                "check" => result["units"].as_array().is_some_and(|u| !u.is_empty()),
                "capture" => result["refused"].as_array().is_some_and(|r| !r.is_empty()),
                _ => false,
            };
            (
                if failing { EXIT_REFUSED } else { 0 },
                answer(op, json!({ "result": result })),
            )
        }
        Err(message) => error(op, "failed", &message, EXIT_FAILED),
    }
}

// ---------------------------------------------------------------------------------------------------------
// The scan of a project
// ---------------------------------------------------------------------------------------------------------

/// The folders above the project and the account folder, as the scan reads them.
fn ancestors_of(root: &Path) -> Ancestors {
    Ancestors {
        folders: root
            .ancestors()
            .skip(1)
            .map(Path::to_path_buf)
            .filter(|p| !p.as_os_str().is_empty())
            .collect(),
        repository_root: root.join(".git").exists().then(|| root.to_path_buf()),
        home: std::env::var_os("HOME").map(PathBuf::from),
        codex_home: std::env::var_os("CODEX_HOME").map(PathBuf::from),
    }
}

/// The outside-text scan of the project, read-only.
pub fn scan_project(root: &Path) -> Scan {
    scan(
        root,
        &Readers::builtin(),
        &Tools::builtin(),
        &ancestors_of(root),
        &FsPort,
    )
}

/// Where a scanned unit stands against the held store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Unheld,
    Changed,
    HeldButPresent,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Unheld => "unheld",
            State::Changed => "changed",
            State::HeldButPresent => "held-but-present",
        }
    }
}

fn held_of<'a>(held: &'a [HeldUnit], unit: &Unit) -> Option<&'a HeldUnit> {
    held.iter()
        .find(|h| h.entry.tool == unit.tool && h.entry.unit == unit.name)
}

fn state_of(held: &[HeldUnit], unit: &Unit) -> State {
    match held_of(held, unit) {
        None => State::Unheld,
        Some(h) if h.entry.digest == unit.digest => State::HeldButPresent,
        Some(_) => State::Changed,
    }
}

fn held_store(root: &Path) -> Result<Vec<HeldUnit>, String> {
    read_held(root).map_err(|r| format!("{}: {}", r.code.as_str(), r.message))
}

fn problem_kind(kind: ProblemKind) -> &'static str {
    match kind {
        ProblemKind::Unreadable => "unreadable",
        ProblemKind::UnpairedStart => "unpaired-start",
        ProblemKind::UnpairedEnd => "unpaired-end",
        ProblemKind::Symlink => "symlink",
        ProblemKind::OutsideRoot => "outside-root",
        ProblemKind::SluggedName => "slugged-name",
        ProblemKind::BadPattern => "bad-pattern",
    }
}

fn problem_json(p: &Problem) -> Value {
    json!({ "path": p.path, "kind": problem_kind(p.kind), "detail": p.detail })
}

/// The paths the repository tracks; `None` when the project is not inside one (every file is then the project's).
fn tracked_set(root: &Path) -> Result<Option<BTreeSet<String>>, String> {
    let Some((driver, repo)) = fgos_git::GitDriver::open_at(root).map_err(|e| e.cause)? else {
        return Ok(None);
    };
    let mut tracked = BTreeSet::new();
    let mut cursor = None;
    loop {
        let page = driver
            .tracked_paths(&repo, cursor, 4096)
            .map_err(|e| e.cause)?;
        tracked.extend(
            page.entries
                .iter()
                .map(|p| String::from_utf8_lossy(p).into_owned()),
        );
        if page.complete {
            return Ok(Some(tracked));
        }
        cursor = page.next_cursor;
    }
}

fn is_tracked(tracked: Option<&BTreeSet<String>>, path: &str) -> bool {
    tracked.is_none_or(|set| set.contains(path))
}

fn tool_rows() -> Vec<Value> {
    serde_json::from_str::<Value>(TOOLS_JSON)
        .ok()
        .and_then(|doc| doc["tools"].as_array().cloned())
        .unwrap_or_default()
}

fn scan_answer(root: &Path) -> Result<Value, String> {
    let scanned = scan_project(root);
    let held = held_store(root)?;
    let tracked = tracked_set(root)?;
    let rows = tool_rows();
    let mut units = Vec::new();
    let mut switches = BTreeMap::new();
    for unit in &scanned.units {
        let state = state_of(&held, unit);
        let mut one = json!({
            "tool": unit.tool,
            "unit": unit.name,
            "state": state.as_str(),
            "digest": unit.digest,
            "bytes": unit.bytes.len(),
            "digestSkipped": unit.digest_skipped,
            "sources": unit.sources.iter().map(|s| json!({
                "path": s.path,
                "tracked": is_tracked(tracked.as_ref(), &s.path),
                "span": [s.span.start, s.span.end],
            })).collect::<Vec<_>>(),
        });
        if let Some(h) = held_of(&held, unit) {
            one["heldDigest"] = json!(h.entry.digest);
        }
        units.push(one);
        if let Some(text) = rows
            .iter()
            .find(|r| r["id"] == unit.tool.as_str())
            .and_then(|r| r["writeLessSwitch"].as_str())
        {
            switches.insert(unit.tool.clone(), text.to_owned());
        }
    }
    let scanned_names: BTreeSet<(&str, &str)> = scanned
        .units
        .iter()
        .map(|u| (u.tool.as_str(), u.name.as_str()))
        .collect();
    let held_only: Vec<Value> = held
        .iter()
        .filter(|h| !scanned_names.contains(&(h.entry.tool.as_str(), h.entry.unit.as_str())))
        .map(|h| {
            json!({
                "tool": h.entry.tool, "unit": h.entry.unit, "state": "held",
                "digest": h.entry.digest, "bytes": h.entry.bytes, "sources": h.entry.sources,
            })
        })
        .collect();
    Ok(json!({
        "units": units,
        "held": held_only,
        "unselectable": scanned.unselectable.iter().map(|u| json!({
            "path": u.path, "clis": u.clis, "scope": u.scope, "bytes": u.bytes,
            "units": u.units.iter().map(|r| json!({"tool": r.tool, "unit": r.name, "digest": r.digest})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "projectText": scanned.project_text.iter().map(|p| json!({"path": p.path, "digest": p.digest})).collect::<Vec<_>>(),
        "problems": scanned.problems.iter().map(problem_json).collect::<Vec<_>>(),
        "writeLessSwitch": switches,
    }))
}

/// One outside unit the check reports: not held, or held under another digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedUnit {
    pub tool: String,
    pub file: String,
    pub bytes: usize,
    pub digest: String,
    pub state: &'static str,
}

/// The one read-only check: the scanned units that are unheld or changed against the held store, never held-but-present.
/// `with_ancestors` reads the folders above the project and the account folder too (they only add unselectable
/// sources, never units); the SessionStart hook and land read the project files only.
pub fn check_units(root: &Path, with_ancestors: bool) -> Result<Vec<CheckedUnit>, String> {
    let scanned = if with_ancestors {
        scan_project(root)
    } else {
        scan(
            root,
            &Readers::builtin(),
            &Tools::builtin(),
            &Ancestors::default(),
            &FsPort,
        )
    };
    let held = held_store(root)?;
    Ok(scanned
        .units
        .iter()
        .filter_map(|u| {
            let state = state_of(&held, u);
            (state != State::HeldButPresent).then(|| CheckedUnit {
                tool: u.tool.clone(),
                file: u
                    .sources
                    .first()
                    .map(|s| s.path.clone())
                    .unwrap_or_default(),
                bytes: u.bytes.len(),
                digest: u.digest.clone(),
                state: state.as_str(),
            })
        })
        .collect())
}

/// The lines the hook and land print for the check, project files only: one per unit (tool, file, bytes, digest), then
/// the hint. Nothing when the check is clean; a check that cannot run is one line naming why, never an error.
pub fn check_lines(root: &Path) -> Vec<String> {
    match check_units(root, false) {
        Ok(units) if units.is_empty() => Vec::new(),
        Ok(units) => units
            .iter()
            .map(|u| {
                format!(
                    "outside text ({}, {}): {} {} bytes {}",
                    u.tool, u.state, u.file, u.bytes, u.digest
                )
            })
            .chain(std::iter::once("run fgos init to hold them".to_owned()))
            .collect(),
        Err(why) => vec![format!("outside text check failed: {why}")],
    }
}

fn check_answer(root: &Path) -> Result<Value, String> {
    let units: Vec<Value> = check_units(root, true)?
        .iter()
        .map(|u| {
            json!({
                "tool": u.tool,
                "file": u.file,
                "bytes": u.bytes,
                "digest": u.digest,
                "state": u.state,
            })
        })
        .collect();
    Ok(json!({ "units": units }))
}

/// How many scanned units are not held (unheld, changed, or held but still in a file): what `fgos init` captures.
/// The doctor row's one question.
pub fn not_held_count(root: &Path) -> Result<usize, String> {
    held_store(root)?;
    Ok(scan_project(root).units.len())
}

// ---------------------------------------------------------------------------------------------------------
// Capture
// ---------------------------------------------------------------------------------------------------------

/// The version of a tool from its row's probe, or `None` (no row, not on the PATH, no answer, no match).
fn probe_version(tool: &str) -> Option<String> {
    let rows = tool_rows();
    let probe = &rows.iter().find(|r| r["id"] == tool)?["version"];
    if probe["pattern"].as_str()? != SEMVER_PATTERN {
        return None;
    }
    let argv: Vec<&str> = probe["argv"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let (program, rest) = argv.split_first()?;
    let path = std::env::var("PATH").unwrap_or_default();
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    let found = fgos_process::spawn::resolve_program(program, &path, &pathext, cfg!(windows))?;
    let env = super::process_env();
    let rest: Vec<String> = rest.iter().map(|a| (*a).to_owned()).collect();
    let outcome = BoundedRunner
        .run(
            found.as_os_str(),
            &rest,
            &env,
            None,
            None,
            VERSION_PROBE_TIMEOUT,
        )
        .ok()?;
    let fgos_process::spawn::Outcome::Exited(output) = outcome else {
        return None;
    };
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    semver_token(&text)
}

/// The leftmost `[0-9]+.[0-9]+.[0-9]+` of the text and the non-space characters that follow it.
fn semver_token(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        let mut at = from;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
        }
        at
    };
    for start in 0..bytes.len() {
        if !bytes[start].is_ascii_digit() {
            continue;
        }
        let mut at = start;
        let mut whole = true;
        for part in 0..3 {
            let end = digits(at);
            if end == at {
                whole = false;
                break;
            }
            at = end;
            if part < 2 {
                if bytes.get(at) != Some(&b'.') {
                    whole = false;
                    break;
                }
                at += 1;
            }
        }
        if whole {
            let tail = text[at..]
                .find(char::is_whitespace)
                .map_or(text.len(), |n| at + n);
            return Some(text[start..tail].to_owned());
        }
    }
    None
}

/// The cut of one marker block (or file unit) of one file.
struct Cut {
    file_digest: String,
    spans: Vec<Span>,
    /// A unit that shares this block was not held: cutting the block would lose its text.
    blocked: bool,
    /// The block is a whole file written by the tool (a file unit): an empty result removes the file.
    whole_file_unit: bool,
}

type CutKey = (String, usize, usize);

fn cut_key(source: &Source) -> CutKey {
    (source.path.clone(), source.block.start, source.block.end)
}

/// A project-relative path that is a regular file with no symlink on the way; the reason otherwise.
fn regular_file_under(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let mut at = root.to_path_buf();
    let parts: Vec<Component> = Path::new(relative).components().collect();
    if parts.is_empty() || !parts.iter().all(|c| matches!(c, Component::Normal(_))) {
        return Err("the path is not a project-relative path".to_owned());
    }
    for (i, part) in parts.iter().enumerate() {
        at.push(part);
        let meta = std::fs::symlink_metadata(&at).map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() {
            return Err("a symlink is on the path".to_owned());
        }
        if i + 1 == parts.len() && !meta.file_type().is_file() {
            return Err("not a regular file".to_owned());
        }
    }
    Ok(at)
}

fn file_unit_folders(rows: &[Value]) -> Vec<String> {
    rows.iter()
        .filter_map(|r| r["files"]["folder"].as_str().map(str::to_owned))
        .collect()
}

/// Writes `text` over `path` through a temporary file and a rename, keeping the file's mode.
fn rewrite_keeping_mode(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("the file has no folder")?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("the file name is not text")?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map_err(|e| e.to_string())?
            .permissions()
            .mode()
            & 0o7777
    };
    #[cfg(not(unix))]
    let mode = 0o644;
    fgos_durable_file::replace_durably_with_mode(dir, name, text.as_bytes(), mode)
        .map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The creation mode is filtered by the umask; the file keeps the mode it had.
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Holds and cuts the outside text of the project at `root`, and answers what happened.
pub fn capture(root: &Path) -> Result<Value, String> {
    let scanned = scan_project(root);
    let tracked = tracked_set(root)?;
    capture_scan(root, &scanned, tracked.as_ref(), &probe_version)
}

/// [`capture`] over a scan already taken: the order is hold, re-read and compare, write. `version` answers a
/// tool's version for a unit that is newly held.
fn capture_scan(
    root: &Path,
    scanned: &Scan,
    tracked: Option<&BTreeSet<String>>,
    version: &dyn Fn(&str) -> Option<String>,
) -> Result<Value, String> {
    let held_before = held_store(root)?;
    let rows = tool_rows();
    let file_folders = file_unit_folders(&rows);
    let (mut held, mut changed, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    let mut touched: BTreeSet<(String, String)> = BTreeSet::new();
    let mut cuts: BTreeMap<CutKey, Cut> = BTreeMap::new();
    let mut versions: BTreeMap<String, Option<String>> = BTreeMap::new();

    for unit in &scanned.units {
        let state = state_of(&held_before, unit);
        let ok = if state == State::HeldButPresent {
            true
        } else {
            let tracked_sources: Vec<String> = unit
                .sources
                .iter()
                .filter(|s| is_tracked(tracked, &s.path))
                .map(|s| s.path.clone())
                .collect();
            if tracked_sources.is_empty() {
                refused.push(json!({
                    "tool": unit.tool, "unit": unit.name, "reason": "untracked-source-not-held",
                    "paths": unit.sources.iter().map(|s| s.path.as_str()).collect::<Vec<_>>(),
                }));
                false
            } else {
                let found = versions
                    .entry(unit.tool.clone())
                    .or_insert_with(|| version(&unit.tool))
                    .clone();
                match hold(
                    root,
                    &HoldInput {
                        tool: &unit.tool,
                        unit: &unit.name,
                        text: &unit.bytes,
                        digest: &unit.digest,
                        version: found.as_deref(),
                        sources: &tracked_sources,
                    },
                ) {
                    Ok(entry) => {
                        let mut record = json!({
                            "tool": unit.tool, "unit": unit.name, "digest": entry.digest,
                            "bytes": entry.bytes, "was": state.as_str(),
                        });
                        if state == State::Changed {
                            if let Some(old) = held_of(&held_before, unit) {
                                record["previousDigest"] = json!(old.entry.digest);
                            }
                            changed.push(record);
                        } else {
                            held.push(record);
                        }
                        true
                    }
                    Err(refusal) => {
                        refused.push(json!({
                            "tool": unit.tool, "unit": unit.name, "reason": refusal.code.as_str(),
                            "message": refusal.message,
                        }));
                        false
                    }
                }
            }
        };
        if state == State::HeldButPresent {
            held.push(json!({
                "tool": unit.tool, "unit": unit.name, "digest": unit.digest,
                "bytes": unit.bytes.len(), "was": state.as_str(),
            }));
        }
        touched.insert((unit.tool.clone(), unit.name.clone()));
        for source in &unit.sources {
            let whole = source.block.start == 0
                && file_folders
                    .iter()
                    .any(|f| source.path.starts_with(&format!("{f}/")));
            let cut = cuts.entry(cut_key(source)).or_insert_with(|| Cut {
                file_digest: source.file_digest.clone(),
                spans: source.cut_spans(),
                blocked: false,
                whole_file_unit: whole,
            });
            if !ok {
                cut.blocked = true;
            }
        }
    }

    // Cut each file once, from every block that is safe to take.
    let mut by_file: BTreeMap<&str, Vec<&Cut>> = BTreeMap::new();
    for ((path, _, _), cut) in &cuts {
        by_file.entry(path.as_str()).or_default().push(cut);
    }
    let mut cut_paths = Vec::new();
    for (path, blocks) in by_file {
        let blocks: Vec<&Cut> = blocks.into_iter().filter(|c| !c.blocked).collect();
        if blocks.is_empty() {
            continue;
        }
        let refuse = |reason: &str, detail: String| json!({ "path": path, "reason": reason, "message": detail });
        let file = match regular_file_under(root, path) {
            Ok(file) => file,
            Err(why) => {
                refused.push(refuse("unsafe-path", why));
                continue;
            }
        };
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) => {
                refused.push(refuse("unreadable", e.to_string()));
                continue;
            }
        };
        let spans: Vec<Span> = blocks.iter().flat_map(|c| c.spans.clone()).collect();
        let next = match strip(&text, &blocks[0].file_digest, &spans) {
            Ok(next) => next,
            Err(StripError::FileChanged { .. }) => {
                refused.push(refuse(
                    "file-changed",
                    "the file changed since the scan; it was left untouched".to_owned(),
                ));
                continue;
            }
            Err(StripError::BadSpan(span)) => {
                refused.push(refuse(
                    "bad-span",
                    format!("span {}..{} lies outside the file", span.start, span.end),
                ));
                continue;
            }
        };
        let written = if next.is_empty() && blocks.iter().all(|c| c.whole_file_unit) {
            std::fs::remove_file(&file).map_err(|e| e.to_string())
        } else {
            rewrite_keeping_mode(&file, &next)
        };
        match written {
            Ok(()) => cut_paths.push(path.to_owned()),
            Err(why) => refused.push(refuse("write-failed", why)),
        }
    }

    let unchanged: Vec<Value> = held_before
        .iter()
        .filter(|h| !touched.contains(&(h.entry.tool.clone(), h.entry.unit.clone())))
        .map(|h| json!({ "tool": h.entry.tool, "unit": h.entry.unit, "digest": h.entry.digest }))
        .collect();
    Ok(json!({
        "held": held,
        "unchanged": unchanged,
        "changed": changed,
        "refused": refused,
        "problems": scanned.problems.iter().map(problem_json).collect::<Vec<_>>(),
        "cut": cut_paths,
    }))
}

/// What `fgos init` prints of a capture: `None` when nothing was held, changed, refused or reported.
pub fn init_summary(root: &Path) -> Result<Option<Value>, String> {
    let result = capture(root)?;
    let any = ["held", "changed", "refused", "problems"]
        .iter()
        .any(|key| result[key].as_array().is_some_and(|a| !a.is_empty()));
    Ok(any.then_some(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn project() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fgos-outside-text-unit-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const BLOCK: &str = "<!-- acme:start -->\n# Acme\n\nUse acme.\n<!-- acme:end -->\n";

    #[test]
    fn a_version_is_the_first_dotted_triple_and_what_follows_it() {
        assert_eq!(
            semver_token("gitnexus v1.4.2-beta.1 (x)"),
            Some("1.4.2-beta.1".into())
        );
        assert_eq!(semver_token("ak 0.9.10\n"), Some("0.9.10".into()));
        assert_eq!(semver_token("version 1.2 only"), None);
        assert_eq!(semver_token(""), None);
    }

    #[test]
    fn a_file_that_changes_between_the_scan_and_the_write_is_refused_and_left_byte_identical() {
        let root = project();
        let file = root.join("AGENTS.md");
        std::fs::write(&file, format!("# Mine\n\n{BLOCK}")).unwrap();
        let scanned = scan_project(&root);
        assert_eq!(scanned.units.len(), 1);
        let moved = format!("# Mine, edited\n\n{BLOCK}");
        std::fs::write(&file, &moved).unwrap();
        let answer = capture_scan(&root, &scanned, None, &|_| None).unwrap();
        assert_eq!(answer["refused"][0]["reason"], "file-changed", "{answer}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), moved);
        // The unit was held before the cut: the next run finds it held but present and converges it.
        let next = capture(&root).unwrap();
        assert_eq!(next["held"][0]["was"], "held-but-present", "{next}");
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "# Mine, edited\n\n\n"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_untracked_source_is_cut_only_when_an_equal_unit_is_held() {
        let root = project();
        std::fs::write(root.join("AGENTS.md"), BLOCK).unwrap();
        let scanned = scan_project(&root);
        let tracked: BTreeSet<String> = BTreeSet::new();
        let first = capture_scan(&root, &scanned, Some(&tracked), &|_| None).unwrap();
        assert_eq!(
            first["refused"][0]["reason"], "untracked-source-not-held",
            "{first}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            BLOCK
        );
        assert!(held_store(&root).unwrap().is_empty());
        // Once an equal unit is held (through a tracked twin), the untracked copy is cut by its exact path.
        let unit = &scanned.units[0];
        hold(
            &root,
            &HoldInput {
                tool: &unit.tool,
                unit: &unit.name,
                text: &unit.bytes,
                digest: &unit.digest,
                version: None,
                sources: &["twin/AGENTS.md".to_owned()],
            },
        )
        .unwrap();
        let second = capture_scan(&root, &scanned, Some(&tracked), &|_| None).unwrap();
        assert_eq!(second["refused"].as_array().unwrap().len(), 0, "{second}");
        assert_eq!(second["cut"][0], "AGENTS.md");
        let _ = std::fs::remove_dir_all(&root);
    }
}
