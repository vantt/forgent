//! Every rule of the plan contract (`core/skills/_shared/plan-contract.md`) over one plan directory: the
//! frontmatter keys, the named sections, the phase table, the Authority map, the Unattended run section, the
//! Reality check section, the fast-lane rules and the warnings, each with the date gate the contract set for it. A plan without the
//! `contract: plan-v1` marker is legacy: it fails only on a legacy or missing status.

use super::fast_lane::{broken_rules, path_kind};
use super::port::{ModelIds, PlanPort, Record, Verdict};
use super::read::{
    acceptance_lines, authority_map_lines, cells, column, count_steps, find_ci, has_entries,
    has_section, has_word_ci, id_list, model_row_tokens, phase_rows, phase_table, plain,
    read_frontmatter, reality_check, split_frontmatter, starts_with_none, table_and_prose,
    top_level_item, unattended_run, vocabulary, word_ends, word_starts, Intent, PhaseTable,
    PLAN_SECTIONS,
};
use crate::authority::check::PlanRow;
use crate::authority::QuestionState;
use serde::Serialize;
use serde_json::{Map, Value};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const CONTRACT_MARKER: &str = "plan-v1";
/// Plans created from this day cite a backlog id in `source`.
pub const BACKLOG_SOURCE_REQUIRED_FROM: &str = "2026-11-22";
/// Plans created from this day carry an Authority map.
pub const AUTHORITY_MAP_REQUIRED_FROM: &str = "2026-11-24";
/// A plan created from this day carries the Unattended run section to be `ready`.
pub const UNATTENDED_RUN_REQUIRED_FROM: &str = "2026-11-28";
/// A plan created from this day carries the Reality check section to be `ready`, unless it is `lane: fast`.
pub const REALITY_CHECK_REQUIRED_FROM: &str = "2026-12-23";
/// A plan created from this day carries a footprint at every status.
pub const FOOTPRINT_REQUIRED_FROM: &str = "2026-12-01";
/// A done plan created from this day lists in `keepOpen` every source row its closing report names as debt.
pub const KEEP_OPEN_REQUIRED_FROM: &str = "2026-12-09";
/// A plan created from this day holds a backlog row only through `source`; an older plan warns.
pub const ROW_BY_SOURCE_REQUIRED_FROM: &str = "2026-12-20";
/// A phase file with more numbered steps than this draws a warning.
pub const PHASE_STEP_LIMIT: usize = 8;

/// The fast-lane rule's code, kept by every caller that refuses a fast plan that is too large.
pub const FAST_LANE_NOT_SMALL: &str = "fast-lane-not-small";

/// One error or warning: the rule family that found it and its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    pub code: &'static str,
    pub message: String,
}

impl Note {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The note as one line of the text report.
    pub fn line(&self) -> String {
        if self.code == FAST_LANE_NOT_SMALL {
            format!("{FAST_LANE_NOT_SMALL}: {}", self.message)
        } else {
            self.message.clone()
        }
    }
}

/// What one plan directory gave.
#[derive(Debug, Clone)]
pub struct PlanResult {
    pub dir: PathBuf,
    /// No `contract: plan-v1` marker.
    pub legacy: bool,
    /// A frontmatter the YAML door refused.
    pub unparseable: bool,
    /// The status judged, when it is a string.
    pub status: Option<String>,
    /// The contract errors (for a legacy plan: what it would fail once marked).
    pub errors: Vec<Note>,
    /// A legacy plan's own errors: a legacy or missing status.
    pub legacy_errors: Vec<Note>,
    pub warnings: Vec<Note>,
    /// The plan's Outcome and Non-goals text; empty when its frontmatter could not be read.
    pub intent: Intent,
}

impl PlanResult {
    /// The plan's directory name.
    pub fn name(&self) -> String {
        self.dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// The errors that fail the plan: the contract errors, or a legacy plan's own.
    pub fn failing(&self) -> &[Note] {
        if self.legacy {
            &self.legacy_errors
        } else {
            &self.errors
        }
    }
}

/// The plan check over a port, which it reads at most once per question for the whole run.
pub struct Checker<'a> {
    pub port: &'a dyn PlanPort,
    /// The project a plan's code paths are read against when its plans directory is not named `plans`.
    pub project: PathBuf,
    model: OnceCell<Result<Option<ModelIds>, String>>,
    machines: OnceCell<Option<BTreeSet<String>>>,
    machines_warned: Cell<bool>,
    generated: OnceCell<Result<Vec<String>, String>>,
    questions: RefCell<BTreeMap<String, Result<QuestionState, String>>>,
    records: RefCell<BTreeMap<String, Result<Option<Record>, String>>>,
}

const HISTORICAL: [&str; 2] = ["done", "withdrawn"];

fn historical(status: &str) -> bool {
    HISTORICAL.contains(&status)
}

/// A value as JavaScript's template text shows it, for the words of an error.
fn shown(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_owned(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| shown(Some(v)))
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".to_owned(),
        Some(other) => other.to_string(),
    }
}

/// The items of a list of non-blank strings; `None` for any other value.
fn strings(value: Option<&Value>) -> Option<Vec<String>> {
    value?
        .as_array()?
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
        })
        .collect()
}

fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// A backlog id minted by Identity: `p-` plus 10 lowercase base32 characters.
pub fn is_backlog_id(text: &str) -> bool {
    text.strip_prefix("p-").is_some_and(|rest| {
        rest.len() == 10
            && rest
                .bytes()
                .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
    })
}

/// An Identity role: `<kind>:<name>`.
fn is_lead_role(text: &str) -> bool {
    let Some((kind, name)) = text.split_once(':') else {
        return false;
    };
    !kind.is_empty()
        && kind.bytes().all(|b| b.is_ascii_lowercase())
        && name
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// An Identity machine id; mirrors `fgos_identity::machine::valid_machine_id`.
fn is_machine_id(text: &str) -> bool {
    let b = text.as_bytes();
    (2..=63).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b[1..]
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// The contract status a legacy status word is rewritten to.
pub fn resolve_legacy_status(status: &str) -> Option<&'static str> {
    const LEGACY: [(&str, &str); 13] = [
        ("pending", "draft"),
        ("proposed", "draft"),
        ("todo", "ready"),
        ("in-progress", "running"),
        ("completed", "done"),
        ("complete", "done"),
        ("landed", "done"),
        ("done", "done"),
        ("approved", "ready"),
        ("cancelled", "withdrawn"),
        ("archived", "withdrawn"),
        ("partial", "draft"),
        ("deferred", "withdrawn"),
    ];
    let find = |word: &str| LEGACY.iter().find(|(k, _)| *k == word).map(|(_, v)| *v);
    let s = status.trim();
    find(s).or_else(|| find(s.split(|c: char| c.is_whitespace() || c == '(').next()?))
}

fn status_error(status: Option<&Value>) -> String {
    let mapped = status
        .and_then(Value::as_str)
        .and_then(resolve_legacy_status)
        .map(|m| format!("; write \"{m}\""))
        .unwrap_or_default();
    format!(
        "status \"{}\" is not one of {}{mapped}",
        shown(status),
        vocabulary().statuses.join(", ")
    )
}

fn legacy_status_errors(status: Option<&Value>) -> Vec<Note> {
    let missing = match status {
        None | Some(Value::Null) | Some(Value::Bool(false)) => true,
        Some(Value::String(s)) => s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        _ => false,
    };
    if missing {
        return vec![Note::new(
            "frontmatter",
            "status is missing; write \"draft\"",
        )];
    }
    let known = status
        .and_then(Value::as_str)
        .is_some_and(|s| vocabulary().statuses.iter().any(|v| v == s));
    if known {
        Vec::new()
    } else {
        vec![Note::new("frontmatter", status_error(status))]
    }
}

/// A file's text, `None` when it cannot be read.
fn read_if_file(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Whether the plan file's frontmatter states a status a plan ends on.
fn states_end(file: &Path) -> bool {
    read_if_file(file)
        .and_then(|raw| read_frontmatter(&raw, &file.to_string_lossy()).ok())
        .is_some_and(|(meta, _)| {
            meta.get("status")
                .and_then(Value::as_str)
                .is_some_and(historical)
        })
}

impl<'a> Checker<'a> {
    pub fn new(port: &'a dyn PlanPort, project: PathBuf) -> Self {
        Self {
            port,
            project,
            model: OnceCell::new(),
            machines: OnceCell::new(),
            machines_warned: Cell::new(false),
            generated: OnceCell::new(),
            questions: RefCell::new(BTreeMap::new()),
            records: RefCell::new(BTreeMap::new()),
        }
    }

    /// The project a plan in `plans_root` reads its code paths against: the parent of a directory named `plans`.
    pub fn project_of(&self, plans_root: &Path) -> PathBuf {
        match plans_root.file_name() {
            Some(name) if name == "plans" => plans_root
                .parent()
                .map_or_else(|| self.project.clone(), Path::to_path_buf),
            _ => self.project.clone(),
        }
    }

    fn generated(&self) -> Result<Vec<String>, String> {
        self.generated
            .get_or_init(|| self.port.generated_files())
            .clone()
    }

    fn question(&self, id: &str) -> Result<QuestionState, String> {
        self.questions
            .borrow_mut()
            .entry(id.to_owned())
            .or_insert_with(|| self.port.question(id))
            .clone()
    }

    fn record(&self, name: &str) -> Result<Option<Record>, String> {
        self.records
            .borrow_mut()
            .entry(name.to_owned())
            .or_insert_with(|| self.port.record(name))
            .clone()
    }

    /// Lays the record's facts of a plan over its file's: the status (unless `as_status` asks for one) and, of the
    /// claim, its holder and base. A plan the record does not know keeps its file's lines.
    fn lay_record(
        &self,
        result: &mut PlanResult,
        meta: &mut Map<String, Value>,
        as_status: Option<&str>,
    ) {
        let name = result.name();
        let record = match self.record(&name) {
            Ok(Some(record)) => record,
            Ok(None) => return,
            Err(why) => {
                result.errors.push(Note::new(
                    "read-failed",
                    format!("cannot read plan:{name} from the record: {why}"),
                ));
                return;
            }
        };
        if let (Some(status), None) = (record.status.as_ref(), as_status) {
            meta.insert("status".to_owned(), Value::String(status.clone()));
            result.status = Some(status.clone());
        }
        // The holder is a fact of the claim: the file's line says nothing once the record knows the plan.
        meta.remove("lead");
        match record.claim {
            Some(claim) => {
                match claim.base.filter(|base| !base.is_empty()) {
                    Some(base) => meta.insert("base".to_owned(), Value::String(base)),
                    None => meta.remove("base"),
                };
            }
            None if as_status.is_none() && record.status.as_deref() == Some("running") => {
                result.errors.push(Note::new(
                    "record",
                    format!(
                        "the record calls plan:{name} running but holds no claim for it: claim it with `fgos backlog claim plan:{name} --holder <role> --claim-base <sha>`"
                    ),
                ));
            }
            None => {}
        }
    }

    /// Checks one plan directory. `as_status` judges the plan as if its status were that word (the status fact lives
    /// in the record, the file may still say `draft`).
    pub fn check_plan_dir(&self, dir: &Path, as_status: Option<&str>) -> PlanResult {
        let plans_root = dir.parent().unwrap_or(dir).to_path_buf();
        let file = dir.join("plan.md");
        let mut result = PlanResult {
            dir: dir.to_path_buf(),
            legacy: false,
            unparseable: false,
            status: None,
            errors: Vec::new(),
            legacy_errors: Vec::new(),
            warnings: Vec::new(),
            intent: Intent::default(),
        };
        let raw = match std::fs::read_to_string(&file) {
            Ok(raw) => raw,
            Err(e) => {
                result
                    .errors
                    .push(Note::new("read-failed", format!("{}: {e}", file.display())));
                return result;
            }
        };
        let (mut meta, body) = match read_frontmatter(&raw, &file.to_string_lossy()) {
            Ok(parsed) => parsed,
            Err(why) => return self.unparseable(result, &raw, as_status, why),
        };
        result.intent = super::read::intent(&body);
        if let Some(status) = as_status {
            meta.insert("status".to_owned(), Value::String(status.to_owned()));
        }
        result.status = meta
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if meta.get("contract").and_then(Value::as_str) != Some(CONTRACT_MARKER) {
            result.legacy = true;
            result.errors.push(Note::new(
                "frontmatter",
                format!("no `contract: {CONTRACT_MARKER}` marker"),
            ));
            result.legacy_errors = legacy_status_errors(meta.get("status"));
            return result;
        }
        self.lay_record(&mut result, &mut meta, as_status);
        self.check_marked(&mut result, &meta, &body, &plans_root);
        result
    }

    fn unparseable(
        &self,
        mut result: PlanResult,
        raw: &str,
        as_status: Option<&str>,
        why: String,
    ) -> PlanResult {
        // A block the YAML door refuses is a contract error only for a plan that claims the contract.
        let claims = raw.split('\n').any(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            line.strip_prefix("contract:")
                .is_some_and(|rest| rest.trim() == CONTRACT_MARKER)
        });
        let source = split_frontmatter(raw).map_or("", |(source, _)| source);
        let status = as_status.map(str::to_owned).or_else(|| {
            source.split('\n').find_map(|line| {
                let rest = line.strip_prefix("status:")?;
                let value = rest.split(['\r', '#']).next()?.trim();
                let value = value.strip_prefix(['\'', '"']).unwrap_or(value);
                let value = value.strip_suffix(['\'', '"']).unwrap_or(value);
                (!value.is_empty()).then(|| value.to_owned())
            })
        });
        result.legacy = !claims;
        result.unparseable = true;
        result.errors.push(Note::new(
            "frontmatter",
            format!("frontmatter is not valid YAML: {why}"),
        ));
        if !claims {
            result.legacy_errors = legacy_status_errors(status.clone().map(Value::String).as_ref());
        }
        result.status = status;
        result
    }

    fn check_marked(
        &self,
        result: &mut PlanResult,
        meta: &Map<String, Value>,
        body: &str,
        plans_root: &Path,
    ) {
        let errors = &mut result.errors;
        let vocabulary = vocabulary();
        let get = |key: &str| meta.get(key);
        let status = get("status").and_then(Value::as_str).unwrap_or_default();
        let ready_or_running = status == "ready" || status == "running";
        let created = get("created").and_then(Value::as_str);
        let created_from = |day: &str| created.is_some_and(|c| c >= day);
        let fm = |message: String| Note::new("frontmatter", message);

        if !get("title")
            .and_then(Value::as_str)
            .is_some_and(|t| !t.trim().is_empty())
        {
            errors.push(fm("title must be a non-empty string".to_owned()));
        }
        if !vocabulary.statuses.iter().any(|s| s == status) {
            errors.push(fm(status_error(get("status"))));
        }
        if strings(get("blockedBy")).is_none() {
            errors.push(fm(
                "blockedBy must be a list of plan directory names".to_owned()
            ));
        }
        let source = strings(get("source"));
        match &source {
            None => errors.push(fm(
                "source must be a list of paths or backlog ids".to_owned()
            )),
            Some(source) => {
                if created.is_some_and(is_date)
                    && created_from(BACKLOG_SOURCE_REQUIRED_FROM)
                    && !source.iter().any(|s| is_backlog_id(s))
                {
                    errors.push(fm(
                        "source must cite at least one backlog id (p-...)".to_owned()
                    ));
                }
            }
        }
        if status == "ready" {
            if let Some(source) = &source {
                for id in done_backlog_rows(source, &plans_root.join("backlog")) {
                    errors.push(fm(format!(
                        "source cites backlog row {id}, which is already done"
                    )));
                }
            }
        }
        let keep_open = strings(get("keepOpen"));
        if get("keepOpen").is_some() && keep_open.is_none() {
            errors.push(fm("keepOpen must be a list of backlog ids".to_owned()));
        }
        if status == "done" && created_from(KEEP_OPEN_REQUIRED_FROM) {
            if let Some(source) = &source {
                errors.extend(keep_open_errors(
                    &result.dir,
                    source,
                    keep_open.as_deref().unwrap_or_default(),
                ));
            }
        }
        if !created.is_some_and(is_date) {
            errors.push(fm("created must be a YYYY-MM-DD string".to_owned()));
        }
        if get("footprint").is_some() && strings(get("footprint")).is_none() {
            errors.push(fm(
                "footprint must be a list of repo-relative paths or globs".to_owned(),
            ));
        }
        if get("base").is_some()
            && !get("base").and_then(Value::as_str).is_some_and(|b| {
                b.len() == 40
                    && b.bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            })
        {
            errors.push(fm("base must be a full 40-character commit sha".to_owned()));
        }
        if get("lead").is_some()
            && !get("lead")
                .and_then(Value::as_str)
                .is_some_and(is_lead_role)
        {
            errors.push(fm(
                "lead must be an Identity role such as lead:S6A or head:lead-<handle>-<plan>"
                    .to_owned(),
            ));
        }
        let host = get("host")
            .and_then(Value::as_str)
            .filter(|h| is_machine_id(h));
        if get("host").is_some() && host.is_none() {
            errors.push(fm(
                "host must be an Identity machine id (2-63 characters of a-z, 0-9 and -)"
                    .to_owned(),
            ));
        }
        let footprint_missing = get("footprint")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty);
        if created_from(FOOTPRINT_REQUIRED_FROM) && footprint_missing {
            errors.push(fm(format!(
                "footprint is required at every status for a plan created on or after {FOOTPRINT_REQUIRED_FROM}"
            )));
        } else if ready_or_running && footprint_missing {
            errors.push(fm(format!("footprint is required when status is {status}")));
        }
        if ready_or_running && get("base").is_none() {
            errors.push(fm(format!("base is required when status is {status}")));
        }
        for (name, _) in PLAN_SECTIONS {
            if !has_section(body, name) {
                errors.push(Note::new(
                    "section-missing",
                    format!("missing section: {name}"),
                ));
            }
        }
        self.check_phase_table(body, errors, status, &result.dir);
        if (status == "draft" || status == "ready") && created_from(AUTHORITY_MAP_REQUIRED_FROM) {
            self.check_authority_map(body, errors);
        }
        if status == "ready" && created_from(UNATTENDED_RUN_REQUIRED_FROM) {
            self.check_unattended_run(body, errors);
        }
        if status == "ready"
            && created_from(REALITY_CHECK_REQUIRED_FROM)
            && get("lane").and_then(Value::as_str) != Some("fast")
        {
            check_reality_check(body, errors);
        }
        if let Some(lane) = get("lane") {
            match lane
                .as_str()
                .filter(|l| vocabulary.lanes.iter().any(|v| v == l))
            {
                None => errors.push(fm(format!(
                    "lane \"{}\" is not one of {}",
                    shown(Some(lane)),
                    vocabulary.lanes.join(", ")
                ))),
                Some("fast") => {
                    errors.extend(self.fast_lane(&result.dir, meta, body, plans_root));
                }
                Some(_) => {}
            }
        }
        let mut warnings = phase_size_warnings(body, status, &result.dir);
        if matches!(status, "draft" | "ready" | "running") {
            let held = footprint_rows_outside_source(
                &strings(get("footprint")).unwrap_or_default(),
                &source.clone().unwrap_or_default(),
            );
            for id in held {
                let message = format!(
                    "footprint names backlog row {id} that source does not list: a plan holds a row only through source"
                );
                if created_from(ROW_BY_SOURCE_REQUIRED_FROM) {
                    result.errors.push(fm(message));
                } else {
                    warnings.push(fm(message));
                }
            }
        }
        if let (Some(host), true) = (host, ready_or_running) {
            warnings.extend(self.host_warning(host));
        }
        result.warnings = warnings;
    }

    /// The fast-lane errors of one plan (`--only fast-lane` asks this alone).
    pub fn fast_lane(
        &self,
        dir: &Path,
        meta: &Map<String, Value>,
        body: &str,
        plans_root: &Path,
    ) -> Vec<Note> {
        let generated = match self.generated() {
            Ok(generated) => generated,
            Err(why) => {
                return vec![Note::new(
                    "read-failed",
                    format!("fast-lane: cannot read verify.regenerate.files: {why}"),
                )]
            }
        };
        let project = self.project_of(plans_root);
        let own = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let footprint = strings(meta.get("footprint"));
        broken_rules(&own, footprint.as_deref(), body, &generated, &|entry| {
            path_kind(&project, entry)
        })
        .into_iter()
        .map(|message| Note::new(FAST_LANE_NOT_SMALL, message))
        .collect()
    }

    fn host_warning(&self, host: &str) -> Option<Note> {
        let known = self.machines.get_or_init(|| self.port.machines().ok());
        match known {
            Some(machines) if machines.contains(host) => None,
            Some(_) => Some(Note::new(
                "host-unknown",
                format!("host {host} is not a machine Identity knows (not this machine, and no machine whose key it pinned)"),
            )),
            None if self.machines_warned.replace(true) => None,
            None => Some(Note::new(
                "read-failed",
                "Identity could not be read, so host was not checked against known machines",
            )),
        }
    }

    /// The phase table, as the supervisor's reader refuses it: a table that exists is read strictly whatever the
    /// plan's status; a missing table is an error only for a plan that is `ready` or `running`. A table that passes
    /// and still has a phase that can run is judged by the referee.
    fn check_phase_table(&self, body: &str, errors: &mut Vec<Note>, status: &str, dir: &Path) {
        let start = errors.len();
        let strict = status == "ready" || status == "running";
        let shape = |message: String| Note::new("phase-table", message);
        let (header, rows) = match phase_table(body) {
            PhaseTable::None => {
                if strict {
                    errors.push(shape("no phase table with a footprint column".to_owned()));
                }
                return;
            }
            PhaseTable::Ambiguous(n) => {
                errors.push(shape(format!(
                    "{n} tables have a footprint column: a plan has one phase table"
                )));
                return;
            }
            PhaseTable::One { header, rows } => (header, rows),
        };
        let vocabulary = vocabulary();
        let missing: Vec<&str> = vocabulary
            .table_columns
            .iter()
            .filter(|c| !vocabulary.optional_columns.contains(c) && !header.contains(c))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            errors.push(shape(format!(
                "phase table lacks columns: {}",
                missing.join(", ")
            )));
            return;
        }
        if rows.is_empty() {
            errors.push(shape("phase table has no rows".to_owned()));
            return;
        }
        let phases = phase_rows(&header, &rows);
        let mut ids = BTreeSet::new();
        for (phase, row) in phases.iter().zip(&rows) {
            let id = &phase.id;
            if id.is_empty() {
                errors.push(shape("phase row without an id".to_owned()));
            } else if !ids.insert(id.clone()) {
                errors.push(shape(format!("phase id {id} appears twice")));
            }
            // An empty wave is computed by the referee; a written one is an integer from 1.
            let wave = plain(column(&header, row, "wave"));
            if !wave.is_empty() && !valid_wave(&wave) {
                errors.push(shape(format!("phase {id}: wave must be an integer from 1")));
            }
            if !has_entries(column(&header, row, "footprint")) {
                errors.push(shape(format!("phase {id}: footprint is empty")));
            }
            if !vocabulary.phase_statuses.contains(&phase.status) {
                errors.push(shape(format!(
                    "phase {id}: status \"{}\" is not one of {}",
                    phase.status,
                    vocabulary.phase_statuses.join(", ")
                )));
            }
        }
        for (phase, row) in phases.iter().zip(&rows) {
            for dep in id_list(column(&header, row, "dependson")) {
                if !ids.contains(&dep) {
                    errors.push(shape(format!(
                        "phase {}: depends on unknown phase {dep}",
                        phase.id
                    )));
                }
            }
        }
        // Order, layers, overlap and footprint entries are the referee's judgement, for phases that can still run:
        // a finished or withdrawn phase, and every phase of a finished or withdrawn plan, is history. A table the
        // shape rules above already refuse is not sent.
        if historical(status)
            || errors.len() > start
            || phases.iter().all(|p| historical(&p.status))
        {
            return;
        }
        match self.port.referee_plan(dir) {
            Ok(mut answer) => {
                // A footprint entry that is not a repo-relative path or glob fails a plan only once it is ready or
                // running.
                if !strict {
                    answer
                        .findings
                        .retain(|f| f.code != "footprint-entry-invalid");
                    if !answer.findings.iter().any(|f| f.class == "blocking") {
                        answer.verdict = "accept".to_owned();
                    }
                }
                errors.extend(blocking_errors(&answer, "phases"));
            }
            Err(why) => errors.push(Note::new(
                "read-failed",
                format!("cannot judge the phases: {why}"),
            )),
        }
    }

    /// The Authority-map rule for a `draft` or `ready` plan: the section exists, each row names a row of the model
    /// or a `declare: <kind> <id>` line, an overlap names its survivor, and a row whose Note carries `at: <path>` is
    /// placed by the placement check. Skipped where the project has no model.
    fn check_authority_map(&self, body: &str, errors: &mut Vec<Note>) {
        let model = self.model.get_or_init(|| self.port.model_ids());
        let ids = match model {
            Err(why) => {
                errors.push(Note::new(
                    "read-failed",
                    format!("cannot read the authority model: {why}"),
                ));
                return;
            }
            Ok(None) => return,
            Ok(Some(ids)) => ids,
        };
        let map = |message: String| Note::new("authority-map", message);
        let Some(lines) = authority_map_lines(body) else {
            errors.push(Note::new(
                "section-missing",
                "missing section: authority map",
            ));
            return;
        };
        let table: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| l.trim_start().starts_with('|'))
            .collect();
        let rows: Vec<Vec<String>> = table.iter().map(|l| cells(l)).skip(2).collect();
        for row in &rows {
            let tokens: Vec<String> = model_row_tokens(row.get(1).map_or("", String::as_str))
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect();
            for token in &tokens {
                if token
                    .get(..8)
                    .is_some_and(|h| h.eq_ignore_ascii_case("declare:"))
                {
                    if !is_declare_line(token) {
                        errors.push(map(format!(
                            "authority map: \"{token}\" is not \"declare: component|door|contract <id>\""
                        )));
                    }
                } else if !ids.all.contains(token) {
                    errors.push(map(format!("authority map names \"{token}\", which is not a row of the model and not a declare: line")));
                }
            }
            if tokens.is_empty() {
                errors.push(map(format!(
                    "authority map: the row for \"{}\" names no model row",
                    plain(row.first().map_or("", String::as_str))
                )));
            }
        }
        for line in &table {
            if has_word_ci(line, "overlaps") && find_ci(line, "survivor:", 0).is_none() {
                errors.push(map(format!(
                    "authority map: an overlap names no survivor (write \"survivor: <id>; retired: <path>\"): {}",
                    plain(line).chars().take(80).collect::<String>()
                )));
            }
        }
        let placements = placement_rows(&rows, ids);
        if !placements.is_empty() {
            self.check_placements(&placements, errors);
        }
    }

    fn check_placements(&self, rows: &[(String, PlanRow)], errors: &mut Vec<Note>) {
        let sent: Vec<PlanRow> = rows.iter().map(|(_, row)| row.clone()).collect();
        let placement = match self.port.placement(&sent) {
            Ok(placement) => placement,
            Err(why) => {
                errors.push(Note::new(
                    "read-failed",
                    format!("cannot check the authority placement: {why}"),
                ));
                return;
            }
        };
        let row_for = |text: &str| {
            rows.iter()
                .find(|(_, row)| text.contains(&row.path))
                .or_else(|| (rows.len() == 1).then(|| &rows[0]))
        };
        let name = |found: Option<&(String, PlanRow)>| match found {
            Some((thing, row)) => format!("authority map row \"{thing}\" (at: {})", row.path),
            None => "authority map".to_owned(),
        };
        for v in &placement.violations {
            errors.push(Note::new(
                "authority-map",
                format!(
                    "{}: [{}/{}] {} ({}) -> {} ({})",
                    name(row_for(&format!("{} {}", v.from, v.to))),
                    v.layering,
                    v.rule,
                    v.from,
                    v.from_value,
                    v.to,
                    v.to_value
                ),
            ));
        }
        for p in &placement.problems {
            errors.push(Note::new(
                "authority-map",
                format!("{}: [{}] {}", name(row_for(&p.detail)), p.code, p.detail),
            ));
        }
    }

    /// The Unattended-run rule for a `ready` plan: the section exists; Host steps is `None.` or a table whose rows
    /// each name an argv starting with `fgos ` and an executor; every top-level acceptance criterion starts `[core]`
    /// or `[debt-ok]` (a live-proof one `[core][live-proof: <owner>]`); Beyond the rule is `None.` or a table whose
    /// rows each name an answered `q-` id.
    fn check_unattended_run(&self, body: &str, errors: &mut Vec<Note>) {
        let run = |message: String| Note::new("unattended-run", message);
        let Some(section) = unattended_run(body) else {
            errors.push(Note::new(
                "section-missing",
                "missing section: unattended run",
            ));
            return;
        };
        match &section.host_steps {
            None => errors.push(run("unattended run: missing subsection \"Host steps\" (write `None.` or a table of step, argv, executor)".to_owned())),
            Some(lines) => {
                let (rows, prose) = table_and_prose(lines);
                if rows.is_empty() && !starts_with_none(&prose) {
                    errors.push(run("unattended run: Host steps is neither `None.` nor a table of step, argv, executor".to_owned()));
                }
                for row in &rows {
                    let cell = |i: usize| plain(row.get(i).map_or("", String::as_str));
                    let step = Some(cell(0)).filter(|s| !s.is_empty()).unwrap_or_else(|| "(unnamed step)".to_owned());
                    let argv = cell(1);
                    let fgos = argv.strip_prefix("fgos").is_some_and(|rest| {
                        rest.starts_with(char::is_whitespace) && !rest.trim_start().is_empty()
                    });
                    if !fgos {
                        errors.push(run(format!("unattended run: host step \"{step}\" has no argv starting with \"fgos \"")));
                    }
                    if cell(2).is_empty() {
                        errors.push(run(format!("unattended run: host step \"{step}\" has no executor")));
                    }
                }
            }
        }
        for line in acceptance_lines(body).unwrap_or_default() {
            let Some(item) = top_level_item(line) else {
                continue;
            };
            let short: String = item.chars().take(80).collect();
            let marked = item.starts_with("[core]") || item.starts_with("[debt-ok]");
            if !marked {
                errors.push(run(format!(
                    "unattended run: acceptance criterion is not marked [core] or [debt-ok]: {short}"
                )));
            } else if asks_live_proof(item) && !names_live_proof_owner(item) {
                errors.push(run(format!(
                    "unattended run: a live-proof criterion must be [core][live-proof: <owner>]: {short}"
                )));
            }
        }
        let Some(beyond) = &section.beyond_the_rule else {
            errors.push(run("unattended run: missing subsection \"Beyond the rule\" (write `None.` or a table of item, question)".to_owned()));
            return;
        };
        let (rows, prose) = table_and_prose(beyond);
        // Prose after `None.` explains the answer; only a section with no table must lead with the word.
        if rows.is_empty() && !starts_with_none(&prose) {
            errors.push(run(
                "unattended run: Beyond the rule is neither `None.` nor a table of item, question"
                    .to_owned(),
            ));
        }
        for row in &rows {
            let item = Some(plain(row.first().map_or("", String::as_str)))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "(unnamed item)".to_owned());
            let Some(id) = question_id(&row.iter().skip(1).cloned().collect::<Vec<_>>().join(" "))
            else {
                errors.push(run(format!(
                    "unattended run: beyond-the-rule item \"{item}\" names no q- question id"
                )));
                continue;
            };
            match self.question(&id) {
                Err(why) => errors.push(run(format!("unattended run: beyond-the-rule item \"{item}\" ({id}): cannot read the question store: {why}"))),
                Ok(QuestionState::Answered) => {}
                Ok(state) => {
                    let word = match state {
                        QuestionState::Open => "open",
                        QuestionState::Cancelled => "cancelled",
                        _ => "unknown to the question store",
                    };
                    errors.push(run(format!(
                        "unattended run: beyond-the-rule item \"{item}\" ({id}) is not answered ({word})"
                    )));
                }
            }
        }
    }

    /// Every plan directory under `plans_root` checked, with the referee's verdict over all of them read once:
    /// blocking findings fail each marked plan they name; a finding naming no plan is a run error; an overlap of two
    /// active plans is a warning.
    pub fn check_all(&self, plans_root: &Path) -> All {
        let mut names: Vec<String> = std::fs::read_dir(plans_root)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|e| e.path().join("plan.md").is_file())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        // Only a plan whose file states no ended status is asked for: an ended file says what the record says.
        let (ended, open): (Vec<String>, Vec<String>) = names
            .iter()
            .cloned()
            .partition(|name| states_end(&plans_root.join(name).join("plan.md")));
        let mut records = self.port.records(&open);
        records.extend(ended.into_iter().map(|name| (name, Ok(None))));
        self.records.borrow_mut().extend(records);
        let mut results: Vec<PlanResult> = names
            .iter()
            .map(|name| self.check_plan_dir(&plans_root.join(name), None))
            .collect();
        let mut all = All {
            results: Vec::new(),
            errors: Vec::new(),
            overlaps: Vec::new(),
        };
        match self.port.referee_portfolio(plans_root, None) {
            Err(why) => all.errors.push(Note::new(
                "read-failed",
                format!("cannot judge the plans together: {why}"),
            )),
            Ok(answer) => {
                all.overlaps = answer
                    .collisions
                    .iter()
                    .map(|c| (c.a.clone(), c.b.clone(), c.shared.clone()))
                    .collect();
                let blocking: Vec<_> = answer
                    .findings
                    .iter()
                    .filter(|f| f.class == "blocking")
                    .collect();
                for finding in &blocking {
                    let error = finding_error(finding, "plans");
                    if finding.nodes.is_empty() {
                        all.errors.push(error.clone());
                    }
                    for r in results
                        .iter_mut()
                        .filter(|r| !r.legacy && finding.nodes.contains(&r.name()))
                    {
                        r.errors.push(error.clone());
                    }
                }
                if answer.verdict == "reject" && blocking.is_empty() {
                    all.errors.extend(blocking_errors(&answer, "plans"));
                }
            }
        }
        all.results = results;
        all
    }

    /// One plan as `--plan` judges it: its own rules, then the referee about this plan against every other one. A
    /// blocking finding fails it only when it names this plan or names no plan; another plan's finding is a warning.
    pub fn check_one(&self, dir: &Path, as_status: Option<&str>) -> PlanResult {
        let mut r = self.check_plan_dir(dir, as_status);
        if r.legacy {
            let legacy: Vec<Note> = r
                .errors
                .iter()
                .map(|e| Note::new("legacy", format!("legacy plan: {}", e.message)))
                .collect();
            r.warnings.extend(legacy);
            return r;
        }
        let name = r.name();
        let plans_root = dir.parent().unwrap_or(dir);
        match self.port.referee_portfolio(plans_root, Some(&name)) {
            Err(why) => r.errors.push(Note::new(
                "read-failed",
                format!("cannot judge the plans together: {why}"),
            )),
            Ok(answer) => {
                let holds = |f: &&super::port::RefereeFinding| {
                    f.nodes.is_empty() || f.nodes.contains(&name)
                };
                let blocking: Vec<_> = answer
                    .findings
                    .iter()
                    .filter(|f| f.class == "blocking")
                    .collect();
                let verdict = if !blocking.is_empty() && !blocking.iter().any(holds) {
                    "accept".to_owned()
                } else {
                    answer.verdict.clone()
                };
                let held = Verdict {
                    verdict,
                    findings: answer.findings.iter().filter(holds).cloned().collect(),
                    collisions: Vec::new(),
                };
                r.errors.extend(blocking_errors(&held, "plans"));
                for f in blocking.iter().filter(|f| !holds(f)) {
                    let error = finding_error(f, "plans");
                    r.warnings.push(Note::new(
                        "other-plan",
                        format!("another plan's finding, not this plan's: {}", error.message),
                    ));
                }
                for c in answer
                    .collisions
                    .iter()
                    .filter(|c| c.a == name || c.b == name)
                {
                    let other = if c.a == name { &c.b } else { &c.a };
                    r.warnings.push(Note::new(
                        "overlap",
                        format!(
                            "footprint overlaps another active plan {other} on {}",
                            c.shared.join(", ")
                        ),
                    ));
                }
            }
        }
        r
    }
}

/// What `--all` gave: every plan, the run's own errors and the overlaps of active plans.
pub struct All {
    pub results: Vec<PlanResult>,
    pub errors: Vec<Note>,
    pub overlaps: Vec<(String, String, Vec<String>)>,
}

fn valid_wave(wave: &str) -> bool {
    let digits = wave.strip_prefix('+').unwrap_or(wave);
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && digits
            .parse::<u64>()
            .is_ok_and(|n| (1..=0xffff_ffff).contains(&n))
}

fn shown_evidence(evidence: &Value) -> String {
    let text = match evidence {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    text.chars().take(200).collect()
}

/// The error of one referee finding: its scope, code, nodes and evidence.
fn finding_error(f: &super::port::RefereeFinding, scope: &str) -> Note {
    let nodes = if f.nodes.is_empty() {
        String::new()
    } else {
        format!(" ({})", f.nodes.join(", "))
    };
    let evidence = f
        .evidence
        .as_ref()
        .map(|e| format!(": {}", shown_evidence(e)))
        .unwrap_or_default();
    Note::new(
        if scope == "phases" { "phases" } else { "plans" },
        format!("{scope}: {}{nodes}{evidence}", f.code),
    )
}

/// The errors of a referee answer: one per blocking finding; a bare reject still fails.
fn blocking_errors(answer: &Verdict, scope: &str) -> Vec<Note> {
    let mut errors: Vec<Note> = answer
        .findings
        .iter()
        .filter(|f| f.class == "blocking")
        .map(|f| finding_error(f, scope))
        .collect();
    if answer.verdict == "reject" && errors.is_empty() {
        errors.push(Note::new(
            if scope == "phases" { "phases" } else { "plans" },
            format!("{scope}: the referee rejected without naming a finding"),
        ));
    }
    errors
}

/// One warning per linked phase file with more than [`PHASE_STEP_LIMIT`] numbered steps.
fn phase_size_warnings(body: &str, status: &str, dir: &Path) -> Vec<Note> {
    let PhaseTable::One { header, rows } = phase_table(body) else {
        return Vec::new();
    };
    if historical(status) {
        return Vec::new();
    }
    phase_rows(&header, &rows)
        .into_iter()
        .filter(|p| !historical(&p.status))
        .filter_map(|p| {
            let file = p.file?;
            let steps = count_steps(&read_if_file(&dir.join(&file))?);
            (steps > PHASE_STEP_LIMIT).then(|| {
                Note::new(
                    "phase-size",
                    format!("phase file {file} has {steps} numbered steps (more than {PHASE_STEP_LIMIT}): split the phase"),
                )
            })
        })
        .collect()
}

/// The backlog ids among `source` whose row file under `backlog` says `status: done`.
/// Backlog row ids a footprint entry names under `plans/backlog/` that `source` does not list.
fn footprint_rows_outside_source(footprint: &[String], source: &[String]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for entry in footprint {
        let id = entry
            .strip_prefix("plans/backlog/")
            .and_then(|rest| rest.get(..12))
            .filter(|id| is_backlog_id(id));
        if let Some(id) = id {
            if !source.iter().any(|s| s == id) && !ids.iter().any(|i| i == id) {
                ids.push(id.to_owned());
            }
        }
    }
    ids
}

fn done_backlog_rows(source: &[String], backlog: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(backlog) else {
        return Vec::new();
    };
    let mut files: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    source
        .iter()
        .filter(|id| is_backlog_id(id))
        .filter(|id| {
            let Some(name) = files
                .iter()
                .find(|f| f.starts_with(&format!("{id}-")) || **f == format!("{id}.md"))
            else {
                return false;
            };
            let file = backlog.join(name);
            read_if_file(&file)
                .and_then(|text| read_frontmatter(&text, &file.to_string_lossy()).ok())
                .is_some_and(|(meta, _)| meta.get("status").and_then(Value::as_str) == Some("done"))
        })
        .cloned()
        .collect()
}

/// The backlog ids named under a `## Named debt` heading of one closing report, up to the next heading.
fn named_debt_ids(text: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let mut inside = false;
    for line in super::read::lines(text) {
        if let Some(heading) = super::read::heading_text(line).filter(|h| !h.is_empty()) {
            let name = heading.trim_end_matches('#').trim_end();
            inside = name.eq_ignore_ascii_case("named debt");
            continue;
        }
        if inside {
            for id in backlog_ids_in(line) {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
    }
    ids
}

/// Every whole-word backlog id in `line`.
fn backlog_ids_in(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find("p-").map(|i| from + i) {
        let candidate = line.get(at..at + 12);
        if word_starts(line, at) && candidate.is_some_and(is_backlog_id) && word_ends(line, at + 12)
        {
            out.push(line[at..at + 12].to_owned());
            from = at + 12;
        } else {
            from = at + 2;
        }
    }
    out
}

/// Errors for a source row a closing report names as debt while `keepOpen` does not list it.
fn keep_open_errors(dir: &Path, source: &[String], keep_open: &[String]) -> Vec<Note> {
    let reports = dir.join("reports");
    let Ok(entries) = std::fs::read_dir(&reports) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| {
            let lower = f.to_lowercase();
            lower
                .find("closing")
                .is_some_and(|at| lower[at..].ends_with(".md"))
        })
        .collect();
    names.sort();
    let mut errors = Vec::new();
    for name in names {
        let Some(text) = read_if_file(&reports.join(&name)) else {
            continue;
        };
        for id in named_debt_ids(&text) {
            if source.contains(&id) && !keep_open.contains(&id) {
                errors.push(Note::new(
                    "keep-open",
                    format!("reports/{name} names source row {id} under Named debt, but keepOpen does not list it"),
                ));
            }
        }
    }
    errors
}

/// `declare: component|door|contract <id>`.
fn is_declare_line(token: &str) -> bool {
    let Some(rest) = token.strip_prefix("declare:") else {
        return false;
    };
    let rest = rest.trim_start();
    let Some(id) = ["component", "door", "contract"]
        .iter()
        .find_map(|kind| rest.strip_prefix(kind))
    else {
        return false;
    };
    let id_part = id.trim_start();
    id.len() > id_part.len()
        && id_part
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && id_part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// The Reality check rule for a `ready` plan: the section names its reader, the worst case and what was not
/// checked, and says `None.` or gives each finding a disposition with its change, evidence or record.
fn check_reality_check(body: &str, errors: &mut Vec<Note>) {
    let note = |message: String| Note::new("reality-check", format!("reality check: {message}"));
    let Some(section) = reality_check(body) else {
        errors.push(note("missing section \"Reality check\"".to_owned()));
        return;
    };
    for (label, text, holds) in [
        ("Reader", &section.reader, "who read the plan"),
        ("Worst case", &section.worst_case, "the worst result"),
        (
            "Not checked",
            &section.not_checked,
            "what was not checked, or `None.`",
        ),
    ] {
        if text.is_empty() {
            errors.push(note(format!("no \"{label}:\" line saying {holds}")));
        }
    }
    if section.findings.is_empty() && !section.none_found {
        errors.push(note(
            "neither `None.` nor a table of finding, disposition".to_owned(),
        ));
    }
    for row in &section.findings {
        let cell = |i: usize| plain(row.get(i).map_or("", String::as_str));
        let disposition = cell(1);
        let disposed = ["accepted:", "rejected:", "deferred:"].iter().any(|word| {
            disposition
                .strip_prefix(word)
                .is_some_and(|rest| !rest.trim().is_empty())
        });
        if !disposed {
            errors.push(note(format!(
                "finding \"{}\" has no disposition (`accepted:`, `rejected:` or `deferred:` and its reason)",
                cell(0)
            )));
        }
    }
}

/// Whether a criterion carries a live-proof qualifier after its base mark.
fn asks_live_proof(item: &str) -> bool {
    let rest = item
        .strip_prefix("[core]")
        .or_else(|| item.strip_prefix("[debt-ok]"))
        .unwrap_or("");
    rest.strip_prefix("[live-proof")
        .is_some_and(|after| !after.chars().next().is_some_and(super::read::is_word))
}

/// `[core][live-proof: <owner>]`.
fn names_live_proof_owner(item: &str) -> bool {
    let Some(rest) = item.strip_prefix("[core][live-proof:") else {
        return false;
    };
    let rest = rest.trim_start();
    let Some(end) = rest.find(']') else {
        return false;
    };
    rest[..end]
        .chars()
        .next()
        .is_some_and(|c| !c.is_whitespace())
}

/// The first whole-word `q-` question id of `text`, case ignored.
fn question_id(text: &str) -> Option<String> {
    let mut from = 0;
    while let Some(at) = find_ci(text, "q-", from) {
        let run = text[at + 2..]
            .bytes()
            .take_while(u8::is_ascii_alphanumeric)
            .count();
        if word_starts(text, at) && run > 0 && word_ends(text, at + 2 + run) {
            return Some(text[at..at + 2 + run].to_owned());
        }
        from = at + 1;
    }
    None
}

/// The rows an Authority map asks the placement check about: each row whose Note carries `at: <path>`, with the
/// component it names, a declared component's layering values (`stack=..., hexagon=...`) and `uses: <paths>`.
fn placement_rows(rows: &[Vec<String>], ids: &ModelIds) -> Vec<(String, PlanRow)> {
    let mut out = Vec::new();
    for row in rows {
        let note = plain(row.get(2).map_or("", String::as_str));
        let Some((at, at_span)) = note_value(&note, "at:", |c| {
            c.is_whitespace() || matches!(c, ',' | ';' | '`')
        })
        .filter(|(v, _)| !v.is_empty()) else {
            continue;
        };
        let tokens = model_row_tokens(row.get(1).map_or("", String::as_str));
        let declared = tokens.iter().find_map(|t| declared_component(t));
        let component = declared
            .clone()
            .or_else(|| tokens.iter().find(|t| ids.components.contains(*t)).cloned());
        let uses = note_value(&note, "uses:", |c| matches!(c, ';' | '`'));
        let mut placed = PlanRow {
            path: at,
            component,
            ..PlanRow::default()
        };
        if declared.is_some() {
            let mut rest = note.clone();
            rest.replace_range(at_span, "");
            if let Some((_, span)) = note_value(&rest, "uses:", |c| matches!(c, ';' | '`')) {
                rest.replace_range(span, "");
            }
            placed.layerings = layering_values(&rest);
        }
        if let Some((uses, _)) = uses {
            placed.uses = uses
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
        }
        out.push((plain(row.first().map_or("", String::as_str)), placed));
    }
    out
}

/// The value after the first whole-word `key` of `note` (case ignored, whitespace skipped) up to a character `stop`
/// accepts, and the byte span of the whole match.
fn note_value(
    note: &str,
    key: &str,
    stop: impl Fn(char) -> bool,
) -> Option<(String, std::ops::Range<usize>)> {
    let mut from = 0;
    while let Some(at) = find_ci(note, key, from) {
        if word_starts(note, at) {
            let after = &note[at + key.len()..];
            let skipped = after.len() - after.trim_start().len();
            let value: String = after[skipped..].chars().take_while(|c| !stop(*c)).collect();
            let end = at + key.len() + skipped + value.len();
            return Some((value, at..end));
        }
        from = at + 1;
    }
    None
}

/// The id of a `declare: component <id>` token.
fn declared_component(token: &str) -> Option<String> {
    let rest = token
        .get(..8)
        .filter(|h| h.eq_ignore_ascii_case("declare:"))
        .map(|_| token[8..].trim_start())?;
    let id = rest
        .get(..9)
        .filter(|k| k.eq_ignore_ascii_case("component"))
        .map(|_| &rest[9..])?;
    let trimmed = id.trim_start();
    (id.len() > trimmed.len() && !trimmed.is_empty() && !trimmed.contains(char::is_whitespace))
        .then(|| trimmed.to_owned())
}

/// The `name=value` pairs of a note (`name` lower-case letters and `-`, starting a word).
fn layering_values(note: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let chars: Vec<(usize, char)> = note.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        if !(c.is_ascii_lowercase() && word_starts(note, at)) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < chars.len() && (chars[j].1.is_ascii_lowercase() || chars[j].1 == '-') {
            j += 1;
        }
        let value_start = j + 1;
        if j < chars.len()
            && chars[j].1 == '='
            && value_start < chars.len()
            && chars[value_start].1.is_ascii_alphanumeric()
        {
            let mut k = value_start + 1;
            while k < chars.len()
                && (chars[k].1.is_ascii_alphanumeric() || matches!(chars[k].1, '.' | '_' | '-'))
            {
                k += 1;
            }
            let key: String = chars[i..j].iter().map(|(_, c)| c).collect();
            let value: String = chars[value_start..k].iter().map(|(_, c)| c).collect();
            out.insert(key, value);
            i = k;
        } else {
            i += 1;
        }
    }
    out
}
