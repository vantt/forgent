//! `fgos internal context-engine <op> --protocol 1`: the rule units of a project, checked and compiled by
//! `fgos-agent-context-engine`, one operation per process.
//!
//! The request is the first line of stdin, one JSON object `{ root, asOf? }`: the project root, and the day the
//! rules in force are judged at (`YYYY-MM-DD`, today in UTC when absent). The answer is one framed line on stdout,
//! behind [`PREFIX`]: `{ v, protocol, op, result }`, or `{ v, protocol, op, error: { code, message } }` for a
//! failure of the machinery.
//!
//! Ops:
//!
//! * `check [--paths <unit paths>]`: reads the three rule roots, indexes them in the search space `rules` and checks
//!   them, then asks that space for the rule nearest to each unit (`rule-near-duplicate`, or `rule-search-unavailable` without
//!   the embedding model; never skipped). `--paths` names the units to search, repository paths separated by
//!   newlines, as one value (the flag parser takes one value per flag; an empty value names none): the pre-commit
//!   hook passes the staged units. Without it every unit is searched. Result `{ ok, refusals, advisories, rules }`,
//!   where `advisories` are candidates below the refusal threshold and never fail the check; exit 1 when `ok` is
//!   false.
//! * `compile`: the structural check (no semantic search, so no model), and when it is clean, writes the compiled
//!   set to `.fgos/instructions/effective/rules.json`. Result `{ ok, refusals, rules, digest?, path? }`; exit 1, and
//!   nothing written, when `ok` is false.
//!
//! * `label [--as agent|owner] [--prompt <toolDir>/<unit>]`: the label door of the held outside units
//!   (`.fgos/instructions/outside/`). With `--prompt` it answers `{ ok, prompt }`, the text an agent answers to label
//!   that unit (the unit text as quoted data, the registry, the nearest in-force rules as clash candidates). Without
//!   it the request also carries `unit` (`<toolDir>/<unit>`) and `label` (the label object), and the door validates
//!   the label and stores it beside the unit; result `{ ok, refusals, unit, stored, kept?, label? }`, exit 1 when
//!   refused. The writer of the stored label is the `--as` channel (default `agent`), never a field of the body.
//!
//! The index of the search space `rules` is a view of the unit files, kept by `fgos-semantic-search` under the
//! project's `.fgos` and rebuilt when stale; this route names the project root and never an index path.

mod label;
mod owners;
pub(crate) mod values;

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use fgos_agent_context_engine::check::Advisory;
use fgos_agent_context_engine::outside::{self, Writer};
use fgos_agent_context_engine::refusal::Refusal;
use fgos_agent_context_engine::store::{
    check_repository, compile_repository, EmbedderChoice, Nearest, StoreHome,
};
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_host_runtime::civil_time::format_system_time_utc;
use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use serde_json::{json, Value};

use owners::DirectoryOwners;
use values::LiveValues;

use super::unit_run_host::machine::fgos_dir;

/// The protocol this route speaks.
pub const PROTOCOL: u64 = 1;
/// The prefix of the answer line; any other stdout line is stray output.
pub const PREFIX: &str = "\u{1e}FGOS-CONTEXT-ENGINE ";
pub const EXIT_REFUSED: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_VERSION_MISMATCH: i32 = 3;
/// The request on stdin is not valid JSON or does not match the contract.
pub const EXIT_INVALID_REQUEST: i32 = 65;
/// The machinery failed: the model, the config, the index or the output could not be read or written.
pub const EXIT_FAILED: i32 = 70;

/// The operations this route serves.
pub const OPS: [&str; 3] = ["compile", "check", "label"];

const COMPILED: &str = "instructions/effective";
const COMPILED_FILE: &str = "rules.json";

/// Run the route with the args after `context-engine`; returns the exit code.
pub fn main(args: &[String]) -> i32 {
    let (code, line) = run(args, Box::new(BufReader::new(std::io::stdin())));
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(frame(&line).as_bytes());
    let _ = out.flush();
    code
}

/// The framed answer line.
pub fn frame(line: &Value) -> String {
    format!("{PREFIX}{line}\n")
}

/// The route without a process around it. Returns the exit code and the answer line, which the caller frames.
pub fn run(args: &[String], mut input: Box<dyn BufRead>) -> (i32, Value) {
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
    if let Some((name, _)) = parsed.flags.iter().find(|(name, _)| {
        name != "protocol"
            && !(name == "paths" && op == "check")
            && !((name == "as" || name == "prompt") && op == "label")
    }) {
        return error(
            op,
            "usage",
            &format!("unknown argument --{name}"),
            EXIT_USAGE,
        );
    }
    let paths = match parsed.flag("paths") {
        None => None,
        Some(FlagValue::One(FlagScalar::Str(list))) => Some(
            list.lines()
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>(),
        ),
        Some(_) => {
            return error(
                op,
                "usage",
                "--paths needs a value: unit paths separated by newlines",
                EXIT_USAGE,
            )
        }
    };
    let text_flag = |name: &str| match parsed.flag(name) {
        None => Ok(None),
        Some(FlagValue::One(FlagScalar::Str(value))) => Ok(Some(value.clone())),
        Some(_) => Err(format!("--{name} needs a value")),
    };
    let channel = match text_flag("as") {
        Ok(None) => Writer::Agent,
        Ok(Some(name)) => match Writer::parse(&name) {
            Some(writer) => writer,
            None => return error(op, "usage", "--as is agent or owner", EXIT_USAGE),
        },
        Err(message) => return error(op, "usage", &message, EXIT_USAGE),
    };
    let prompt = match text_flag("prompt") {
        Ok(prompt) => prompt,
        Err(message) => return error(op, "usage", &message, EXIT_USAGE),
    };
    let protocol = match parsed.flag("protocol") {
        None => None,
        Some(FlagValue::One(FlagScalar::Str(value))) => Some(value.as_str()),
        Some(_) => return error(op, "usage", "--protocol needs a value", EXIT_USAGE),
    };
    if protocol != Some(PROTOCOL.to_string().as_str()) {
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
    let mut first = String::new();
    // A missing or unreadable stdin is an empty request, refused below.
    let _ = input.read_line(&mut first);
    let request: Value = match serde_json::from_str(first.trim()) {
        Ok(Value::Object(map)) => Value::Object(map),
        Ok(_) => return invalid(op, "the request is not a JSON object"),
        Err(err) => return invalid(op, &format!("the request is not JSON: {err}")),
    };
    let (root, as_of) = match read_request(&request) {
        Ok(read) => read,
        Err(message) => return invalid(op, &message),
    };
    let judged = if op == "label" {
        match label::run(&root, &as_of, &request, channel, prompt.as_deref()) {
            Err(label::Failure::Invalid(message)) => return invalid(op, &message),
            Err(label::Failure::Failed(message)) => Err(message),
            Ok(result) => Ok(result),
        }
    } else {
        judge(op == "compile", &root, &as_of, paths.as_deref())
    };
    match judged {
        Ok(result) => {
            let ok = result["ok"] == json!(true);
            (
                if ok { 0 } else { EXIT_REFUSED },
                answer(op, json!({ "result": result })),
            )
        }
        Err(message) => error(op, "failed", &message, EXIT_FAILED),
    }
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

fn invalid(op: &str, message: &str) -> (i32, Value) {
    error(op, "invalid-request", message, EXIT_INVALID_REQUEST)
}

fn read_request(request: &Value) -> Result<(PathBuf, String), String> {
    let root = request
        .get("root")
        .and_then(Value::as_str)
        .filter(|root| !root.is_empty())
        .ok_or("root must be a non-empty string")?;
    let as_of = match request.get("asOf") {
        None | Some(Value::Null) => today(),
        Some(Value::String(day)) if fgos_agent_context_engine::rule::is_date(day) => day.clone(),
        Some(_) => return Err("asOf must be a date, YYYY-MM-DD".to_string()),
    };
    Ok((PathBuf::from(root), as_of))
}

/// Today's date in UTC, `YYYY-MM-DD`.
fn today() -> String {
    format_system_time_utc(std::time::SystemTime::now())
        .chars()
        .take(10)
        .collect()
}

fn refusal_json(refusal: &Refusal) -> Value {
    json!({
        "code": refusal.code.as_str(),
        "category": refusal.code.category().as_str(),
        "phase": refusal.code.phase().as_str(),
        "ids": refusal.ids,
        "source": refusal.source,
        "message": refusal.message,
    })
}

/// A project opened for the rule store: the owners and live `when:` values read from it, its `.fgos`, and what the
/// store is handed (the root and the embedding model).
struct Project {
    owners: DirectoryOwners,
    live: LiveValues,
    fgos: PathBuf,
    home: StoreHome,
}

fn open_project(root: &Path) -> Result<Project, String> {
    let root = std::fs::canonicalize(root).map_err(|error| {
        format!(
            "{}: the project root cannot be read: {error}",
            root.display()
        )
    })?;
    let owners = DirectoryOwners::read(&root);
    let live = LiveValues::read(&root)?;
    let fgos = fgos_dir(&root);
    let home = StoreHome {
        outside_root: held_store_root(&root),
        project_root: root,
        model_dir: fgos_holder_lock::state_root::model_root(),
        embedder: EmbedderChoice::Model,
    };
    Ok(Project {
        owners,
        live,
        fgos,
        home,
    })
}

/// Where the held outside store is read from when it is not the project's own: a linked worktree the worktree door
/// stripped (`.fgos` is tracked there but skip-worktree) holds no `held.json`, and a compile that read none would drop
/// every outside rule, and with it the `Outside tools` section of the files rendered from the set. Such a worktree
/// reads the store of its main checkout, the same place `authority.modelDir` is read from. A project root that holds
/// its own `held.json` (the main checkout, or a worktree that kept its store) reads its own.
fn held_store_root(root: &Path) -> Option<PathBuf> {
    let own = root.join(outside::STORE_DIR).join(outside::HELD_FILE);
    if own.is_file() {
        return None;
    }
    let main = resolve_invocation_root(&RootRequest {
        cwd: root,
        dir: None,
        policy: RootPolicy::MainCheckout,
        home: None,
    })
    .ok()?
    .root;
    (main != root).then_some(main)
}

/// Checks the project's rule units and, when `write` is set and the check is clean, writes the compiled set.
/// `units` are the paths the nearest-rule search looks at; `None` is every unit.
fn judge(write: bool, root: &Path, as_of: &str, units: Option<&[String]>) -> Result<Value, String> {
    let Project {
        owners,
        live,
        fgos,
        home,
    } = open_project(root)?;
    if !write {
        let scope = units.map_or(Nearest::All, Nearest::Units);
        return Ok(
            match check_repository(&home, as_of, &owners, &live, scope) {
                Ok(checked) => {
                    let mut result = report(&checked.refusals, checked.corpus.len(), None);
                    result["advisories"] = advisories_json(&checked.advisories);
                    result
                }
                Err(refusals) => report(&refusals, 0, None),
            },
        );
    }
    match compile_repository(&home, as_of, &owners, &live) {
        Err(refusals) => Ok(report(&refusals, 0, None)),
        Ok(set) => {
            let dir = fgos.join(COMPILED);
            std::fs::create_dir_all(&dir)
                .map_err(|error| format!("{}: cannot be created: {error}", dir.display()))?;
            fgos_durable_file::replace_durably_with_mode(
                &dir,
                COMPILED_FILE,
                &set.to_bytes(),
                0o644,
            )
            .map_err(|error| format!("{}: cannot be written: {error}", dir.display()))?;
            Ok(report(
                &[],
                set.rules.len(),
                Some((&set.digest, &dir.join(COMPILED_FILE))),
            ))
        }
    }
}

fn advisories_json(advisories: &[Advisory]) -> Value {
    Value::Array(
        advisories
            .iter()
            .map(|a| {
                json!({
                    "id": a.id,
                    "source": a.source,
                    "nearest": a.nearest,
                    "score": (f64::from(a.score) * 1000.0).round() / 1000.0,
                })
            })
            .collect(),
    )
}

fn report(refusals: &[Refusal], rules: usize, written: Option<(&str, &Path)>) -> Value {
    let mut result = json!({
        "ok": refusals.is_empty(),
        "refusals": refusals.iter().map(refusal_json).collect::<Vec<_>>(),
        "rules": rules,
    });
    if let Some((digest, path)) = written {
        result["digest"] = json!(digest);
        result["path"] = json!(path.to_string_lossy());
    }
    result
}
