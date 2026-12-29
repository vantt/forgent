//! The compiled form of a project's Workflow definitions: the one data file of each domain (`compiled.json`), and of
//! `core/` when it has workflows, that the engine reads. The YAML beside it is the source: [`compile`] checks all of
//! it, and only when everything passes writes the files, so an edit is in force once it compiles and lands, never
//! before. A file that would loosen the form in force is refused without an owner's approval, and the approval is
//! kept in the file beside the loosening it allows.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution::declared_stamp::READ_ONLY_ROLES;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::catalog::{routes_of, workflow_files_in, WorkflowFile, NO_ROUTE};
use super::checked::validate_workflow_checked;
use super::laws::{owner_bound_runner, weakenings, APPROVER_LOST};
use super::units::{describe_yaml_refusal, parse_yaml, resolve};
use super::validate::Source;

/// The command that puts an edit in force; every refusal of an uncompiled file names it.
pub const COMPILE_COMMAND: &str = "fgos workflow compile";
/// The compiled file of one unit directory (`core/`, `domains/<domain>/`).
pub const COMPILED_FILE: &str = "compiled.json";
/// The contract a compiled file carries; a reader of its `registry` refuses another major version.
const CONTRACT_ID: &str = "domain-compiled";
const CONTRACT_VERSION: u64 = 1;

/// One directory that compiles into one file: `core/` (no domain) or `domains/<domain>/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub domain: Option<String>,
    pub dir: PathBuf,
}

impl Unit {
    /// The unit's directory relative to its root: `core` or `domains/<domain>`.
    pub fn rel(&self) -> String {
        match &self.domain {
            None => "core".to_string(),
            Some(domain) => format!("domains/{domain}"),
        }
    }

    pub fn compiled_path(&self) -> PathBuf {
        self.dir.join(COMPILED_FILE)
    }

    fn registry_path(&self) -> Option<PathBuf> {
        let path = self.dir.join("registry.yaml");
        (self.domain.is_some() && path.is_file()).then_some(path)
    }

    pub(crate) fn files(&self) -> Vec<WorkflowFile> {
        workflow_files_in(&self.dir.join("workflows"))
    }

    /// Whether the unit has a source the compiler reads.
    pub fn has_sources(&self) -> bool {
        self.registry_path().is_some() || !self.files().is_empty()
    }
}

/// The units of one root: `core/` when it holds workflows or a compiled file, then every domain by name that holds a
/// registry, workflows or a compiled file.
pub fn source_units(root: &Path) -> Vec<Unit> {
    let mut units = Vec::new();
    let mut consider = |domain: Option<String>, dir: PathBuf| {
        let unit = Unit { domain, dir };
        if unit.has_sources() || unit.compiled_path().is_file() {
            units.push(unit);
        }
    };
    consider(None, root.join("core"));
    let domains = root.join("domains");
    for name in super::catalog::domain_names(&domains) {
        let dir = domains.join(&name);
        consider(Some(name), dir);
    }
    units
}

/// What a unit's compiled file holds.
#[derive(Debug, Clone, PartialEq)]
pub enum CompiledFile {
    Absent,
    /// Present and not a compiled form this binary reads, with why.
    Uncompiled(String),
    Compiled(Value),
}

/// Reads a unit's compiled file. A file without source digests was written by something other than [`compile`] and
/// counts as not compiled.
pub fn read_compiled(dir: &Path) -> CompiledFile {
    let path = dir.join(COMPILED_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return CompiledFile::Absent,
        Err(e) => return CompiledFile::Uncompiled(format!("{COMPILED_FILE} cannot be read: {e}")),
    };
    let doc: Value = match serde_json::from_slice(&bytes) {
        Ok(doc) => doc,
        Err(e) => return CompiledFile::Uncompiled(format!("{COMPILED_FILE} is not JSON: {e}")),
    };
    if doc.pointer("/contract/id").and_then(Value::as_str) != Some(CONTRACT_ID)
        || doc.pointer("/contract/version").and_then(Value::as_u64) != Some(CONTRACT_VERSION)
    {
        return CompiledFile::Uncompiled(format!(
            "{COMPILED_FILE} has no {CONTRACT_ID} version {CONTRACT_VERSION} contract this binary reads"
        ));
    }
    if !doc.get("sources").is_some_and(Value::is_object) {
        return CompiledFile::Uncompiled(format!("{COMPILED_FILE} carries no source digests"));
    }
    CompiledFile::Compiled(doc)
}

/// The key a workflow file has in the compiled form: a packaged workflow's directory name, else the file's stem.
pub(crate) fn key_of_file(file: &WorkflowFile) -> String {
    match &file.workflow_dir {
        Some(dir) => dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        None => match file.file_name.rfind('.') {
            Some(dot) if dot > 0 => file.file_name[..dot].to_string(),
            _ => file.file_name.clone(),
        },
    }
}

/// The id a definition has: its own, else `<domain>/<key>` for a domain file.
pub(crate) fn id_of(raw: &Value, domain: Option<&str>, key: &str) -> String {
    match raw.get("id") {
        id if fgos_execution::js::truthy(id) => fgos_execution::js::text(id),
        _ => match domain {
            Some(domain) => format!("{domain}/{key}"),
            None => key.to_string(),
        },
    }
}

/// `raw` as the validator and the catalog read it: a domain file without an id carries the id it is given.
pub(crate) fn with_id(mut raw: Value, domain: Option<&str>, key: &str) -> Value {
    if let (Some(domain), Some(map)) = (domain, raw.as_object_mut()) {
        if !fgos_execution::js::truthy(map.get("id")) {
            map.insert("id".into(), Value::String(format!("{domain}/{key}")));
        }
    }
    raw
}

/// The raw definition a workflow file's text holds: JSON for `.json`, the YAML door otherwise; the refusal is the
/// one-line reason a doctor names.
pub(crate) fn parse_workflow_text(text: &str, path: &Path) -> Result<Value, String> {
    let shown = path.display().to_string();
    if shown.ends_with(".json") {
        serde_json::from_str(text).map_err(|error| error.to_string())
    } else {
        parse_yaml(text, &shown).map_err(|refusal| describe_yaml_refusal(&refusal))
    }
}

/// `path` below `root`, written with `/` on every host.
pub(super) fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The new form of one unit, before the loosenings it is allowed are added: `None` when the unit has no source left.
struct Draft {
    unit: Unit,
    doc: Option<Map<String, Value>>,
}

/// Checks every source under `root` and builds each unit's new form, or names every bad file. Nothing is written.
/// What a workflow file names that the engine loads for a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedKind {
    TaskSpec,
    Skill,
    Persona,
}

/// One name a workflow file gives, with what its lookup needs.
pub struct Named<'a> {
    pub kind: NamedKind,
    pub name: &'a str,
    pub domain: Option<&'a str>,
    pub workflow_dir: Option<&'a Path>,
}

fn add<'a>(
    out: &mut Vec<(NamedKind, &'static str, &'a str)>,
    kind: NamedKind,
    value: &'a Value,
    key: &'static str,
) {
    if let Some(name) = value.get(key).and_then(Value::as_str) {
        out.push((kind, key, name));
    }
}

/// Every name the file itself writes (a task-spec that validation fills in from an operation's id is not one),
/// with where in the file it stands.
fn named_of(raw: &Value) -> Vec<(NamedKind, &'static str, &str)> {
    let mut out = Vec::new();
    for step in rows(raw, "steps") {
        add(&mut out, NamedKind::Skill, step, "skill");
        for operation in rows(step, "operations") {
            add(&mut out, NamedKind::TaskSpec, operation, "taskSpec");
            for name in rows(operation, "skills").iter().filter_map(Value::as_str) {
                out.push((NamedKind::Skill, "skills", name));
            }
        }
        for unit in rows(step, "units") {
            let template = &unit["template"];
            add(&mut out, NamedKind::TaskSpec, template, "taskSpec");
            add(&mut out, NamedKind::Persona, template, "persona");
            for seat in rows(template, "seats") {
                add(&mut out, NamedKind::Persona, seat, "persona");
            }
        }
    }
    let head = raw.get("guide").filter(|g| g.is_object()).unwrap_or(raw);
    for activity in rows(head, "activities") {
        add(&mut out, NamedKind::Persona, &activity["unit"], "persona");
        for name in seat_personas(activity).filter_map(|(_, name)| name.as_str()) {
            out.push((NamedKind::Persona, "seatPersonas", name));
        }
    }
    if raw["runner"]["kind"] == "role" {
        add(&mut out, NamedKind::Persona, &raw["runner"], "ref");
    }
    out
}

/// The `unit.seatPersonas` of an activity: checker seat to persona.
fn seat_personas(activity: &Value) -> impl Iterator<Item = (&String, &Value)> {
    activity["unit"]["seatPersonas"]
        .as_object()
        .into_iter()
        .flatten()
}

const OPERATION_KEYS: [&str; 8] = [
    "id", "primary", "taskSpec", "role", "reason", "dispatch", "skills", "policy",
];
const ACTIVITY_KEYS: [&str; 9] = [
    "id",
    "entry",
    "produces",
    "effects",
    "proof",
    "operation",
    "unit",
    "verify",
    "scope",
];
const ACTIVITY_UNIT_KEYS: [&str; 10] = [
    "pattern",
    "params",
    "persona",
    "capability",
    "kind",
    "step",
    "units",
    "seats",
    "roleTasks",
    "seatPersonas",
];

/// The keys of an operation, an activity or an activity's `unit` that nothing reads: a misspelt key would
/// silently declare nothing. Judged at compile only, so a compiled file already in force still loads.
fn unread_keys(raw: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |value: &Value, keys: &[&str], at: String| {
        for key in value.as_object().into_iter().flat_map(|m| m.keys()) {
            if !keys.contains(&key.as_str()) {
                out.push(format!(
                    "{at} has a key nothing reads: \"{key}\" (allowed: {})",
                    keys.join(", ")
                ));
            }
        }
    };
    for step in rows(raw, "steps") {
        for operation in rows(step, "operations") {
            let at = format!(
                "operation \"{}/{}\"",
                text(step, "id"),
                text(operation, "id")
            );
            check(operation, &OPERATION_KEYS, at);
        }
    }
    let head = raw.get("guide").filter(|g| g.is_object()).unwrap_or(raw);
    for activity in rows(head, "activities") {
        let id = text(activity, "id");
        check(activity, &ACTIVITY_KEYS, format!("activity \"{id}\""));
        if let Some(unit) = activity.get("unit") {
            check(unit, &ACTIVITY_UNIT_KEYS, format!("activity \"{id}\" unit"));
        }
    }
    out
}

/// The strings of a list.
fn names(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// What a guide declares that nothing can ever use, and a closure it can never reach. A file without activities
/// has neither.
fn dead_declarations(raw: &Value) -> Vec<String> {
    let head = raw.get("guide").filter(|g| g.is_object()).unwrap_or(raw);
    let activities = rows(head, "activities");
    if activities.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for step in rows(raw, "steps") {
        for operation in rows(step, "operations") {
            let name = format!("{}/{}", text(step, "id"), text(operation, "id"));
            if !activities.iter().any(|a| text(a, "operation") == name) {
                out.push(format!(
                    "operation \"{name}\" is named by no activity, so its task-spec and skills are never used"
                ));
            }
        }
    }
    for activity in activities {
        let (id, unit) = (text(activity, "id"), &activity["unit"]);
        if seat_personas(activity).next().is_some() && proof(activity) != Some("review-verdict") {
            out.push(format!(
                "activity \"{id}\" declares seatPersonas, which are read only on the review activity (proof: review-verdict)"
            ));
        }
        if unit.get("persona").is_some() && text(unit, "kind") == "integrate" {
            out.push(format!(
                "activity \"{id}\" declares a persona, and an integrate activity runs no worker"
            ));
        }
    }
    // The first milestone is what the case is started with; every other one needs a producer that can be entered.
    let milestones = rows(head, "milestones");
    let mut reached: BTreeSet<&str> = milestones.iter().take(1).map(|m| text(m, "id")).collect();
    reached.extend(
        milestones
            .iter()
            .filter(|m| m.get("settledBy").is_some())
            .map(|m| text(m, "id")),
    );
    loop {
        let before = reached.len();
        for activity in activities {
            if names(&activity["entry"]).all(|m| reached.contains(m)) {
                reached.extend(names(&activity["produces"]));
            }
        }
        if reached.len() == before {
            break;
        }
    }
    for milestone in names(&head["closure"]) {
        if !reached.contains(milestone) {
            out.push(format!(
                "closure milestone \"{milestone}\" is unreachable: no activity that can be entered produces it"
            ));
        }
    }
    out
}

fn drafts(
    root: &Path,
    payload: Option<&Path>,
    resolves: &dyn Fn(&Named) -> Result<(), String>,
) -> Result<Vec<Draft>, Vec<String>> {
    let mut problems = Vec::new();
    let mut drafts = Vec::new();
    // Every id of the root with the file that first defined it, and its domain.
    let mut ids: BTreeMap<String, (String, Option<String>)> = BTreeMap::new();
    let mut registries: Vec<(Option<String>, String, Value)> = Vec::new();
    for unit in source_units(root) {
        if !unit.has_sources() {
            drafts.push(Draft { unit, doc: None });
            continue;
        }
        let mut doc = headed();
        if let Some(path) = unit.registry_path() {
            let rel = relative(root, &path);
            match fs::read_to_string(&path)
                .map_err(|e| format!("cannot be read: {e}"))
                .and_then(|text| {
                    parse_yaml(&text, &rel)
                        .map_err(|r| format!("cannot be parsed: {}", describe_yaml_refusal(&r)))
                }) {
                Ok(registry) => {
                    let registry = if registry.is_null() {
                        json!({})
                    } else {
                        registry
                    };
                    registries.push((unit.domain.clone(), rel, registry.clone()));
                    doc.insert("registry".into(), registry);
                }
                Err(why) => problems.push(format!("{rel}: {why}")),
            }
        }
        let mut workflows = Map::new();
        let mut sources = Map::new();
        for file in unit.files() {
            let rel = relative(root, &file.path);
            let key = key_of_file(&file);
            let bytes = match fs::read(&file.path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    problems.push(format!("{rel}: cannot be read: {e}"));
                    continue;
                }
            };
            let parsed = String::from_utf8(bytes.clone())
                .map_err(|e| e.to_string())
                .and_then(|text| parse_workflow_text(&text, &file.path));
            let raw = match parsed {
                Ok(raw) => raw,
                Err(why) => {
                    problems.push(format!("{rel}: cannot be parsed: {why}"));
                    continue;
                }
            };
            let checked = with_id(raw.clone(), unit.domain.as_deref(), &key);
            let id = match validate_workflow_checked(&checked, Source::Registered) {
                Ok(workflow) => workflow["id"].as_str().unwrap_or_default().to_string(),
                Err(error) => {
                    problems.push(format!("{rel}: cannot be validated: {}", error.message));
                    continue;
                }
            };
            let mut unread = unread_keys(&raw);
            unread.extend(dead_declarations(&raw));
            if !unread.is_empty() {
                problems.extend(unread.into_iter().map(|why| format!("{rel}: {why}")));
                continue;
            }
            let mut unresolved = false;
            for (kind, key, name) in named_of(&raw) {
                let named = Named {
                    kind,
                    name,
                    domain: unit.domain.as_deref(),
                    workflow_dir: file.workflow_dir.as_deref(),
                };
                if let Err(why) = resolves(&named) {
                    problems.push(format!("{rel}: {key} \"{name}\" does not resolve: {why}"));
                    unresolved = true;
                }
            }
            if unresolved {
                continue;
            }
            if let Some((other, _)) = ids.get(&id) {
                problems.push(format!(
                    "{rel}: workflow \"{id}\" is defined twice, here and in {other}; keep one"
                ));
                continue;
            }
            ids.insert(id, (rel.clone(), unit.domain.clone()));
            if workflows.contains_key(&key) {
                problems.push(format!(
                    "{rel}: two files of one directory have the name \"{key}\"; keep one"
                ));
                continue;
            }
            let mut source = Map::new();
            source.insert("path".into(), json!(rel));
            source.insert("sha256".into(), json!(hex_sha256(&bytes)));
            if let Some(dir) = &file.workflow_dir {
                source.insert("dir".into(), json!(relative(root, dir)));
            }
            sources.insert(key.clone(), Value::Object(source));
            workflows.insert(key, raw);
        }
        doc.insert("workflows".into(), Value::Object(workflows));
        doc.insert("sources".into(), Value::Object(sources));
        drafts.push(Draft {
            unit,
            doc: Some(doc),
        });
    }
    // Route tables, against this root's definitions and, for a domain's routes, the ones the payload ships.
    let shipped: Vec<(String, Option<String>)> = payload.map(shipped_ids).unwrap_or_default();
    for (domain, rel, registry) in &registries {
        let domain = domain.clone().unwrap_or_default();
        let declared = |route: &str| {
            route == NO_ROUTE
                || ids
                    .get(route)
                    .is_some_and(|(_, d)| d.as_deref() == Some(domain.as_str()))
                || shipped
                    .iter()
                    .any(|(id, d)| id == route && d.as_deref() == Some(domain.as_str()))
        };
        if let Err(error) = routes_of(registry, rel, &domain, &declared) {
            problems.push(error.message);
        }
    }
    if problems.is_empty() {
        Ok(drafts)
    } else {
        Err(problems)
    }
}

/// `(id, domain)` of every definition the payload's compiled files hold.
fn shipped_ids(payload: &Path) -> Vec<(String, Option<String>)> {
    source_units(payload)
        .into_iter()
        .flat_map(|unit| match read_compiled(&unit.dir) {
            CompiledFile::Compiled(doc) => form_of(&doc, unit.domain.as_deref())
                .into_keys()
                .map(|id| (id, unit.domain.clone()))
                .collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// The definitions a compiled document holds, by id.
fn form_of(doc: &Value, domain: Option<&str>) -> BTreeMap<String, Value> {
    doc.get("workflows")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(key, raw)| (id_of(raw, domain, key), raw.clone()))
        .collect()
}

// ---- loosening --------------------------------------------------------------------------------------------------

/// One way a new form asks less of its followers than the form in force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loosening {
    pub workflow: String,
    /// The activity, or for `must-removed` the MUST row.
    pub activity: String,
    /// `proof-lost:<kind>`, `gains-writes`, `removed`, `role-writes`, `must-removed` or `approver-lost`, for which
    /// `activity` is the persona.
    pub change: String,
}

impl Loosening {
    pub fn describe(&self) -> String {
        let (workflow, activity) = (&self.workflow, &self.activity);
        match self.change.as_str() {
            "gains-writes" => format!("{workflow}: activity \"{activity}\" gains effects: writes"),
            "removed" => {
                format!("{workflow}: activity \"{activity}\", which owed a proof, is removed")
            }
            "role-writes" => {
                format!("{workflow}: activity \"{activity}\" no longer has a read-only role")
            }
            "must-removed" => format!("{workflow}: must row \"{activity}\" is removed"),
            APPROVER_LOST => {
                format!("{workflow}: persona \"{activity}\" no longer needs the owner")
            }
            change => format!(
                "{workflow}: activity \"{activity}\" loses its proof {}",
                change.trim_start_matches("proof-lost:")
            ),
        }
    }
}

pub(super) fn rows<'a>(raw: &'a Value, key: &str) -> &'a [Value] {
    raw.get(key)
        .and_then(Value::as_array)
        .or_else(|| {
            raw.pointer(&format!("/guide/{key}"))
                .and_then(Value::as_array)
        })
        .map(Vec::as_slice)
        .unwrap_or_default()
}

fn row<'a>(raw: &'a Value, key: &str, id: &str) -> Option<&'a Value> {
    rows(raw, key)
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some(id))
}

pub(super) fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn proof(activity: &Value) -> Option<&str> {
    Some(text(activity, "proof").trim()).filter(|p| !p.is_empty() && *p != "none")
}

/// Whether the operation an activity names runs under a role that never writes.
fn read_only(raw: &Value, activity: &Value) -> bool {
    let Some((step, operation)) = text(activity, "operation").split_once('/') else {
        return false;
    };
    raw.get("steps")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|s| text(s, "id") == step)
        .flat_map(|s| {
            s.get("operations")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .any(|o| text(o, "id") == operation && READ_ONLY_ROLES.contains(&text(o, "role")))
}

fn pairs(form: &BTreeMap<String, Value>) -> Vec<(&str, &Value)> {
    form.iter().map(|(id, w)| (id.as_str(), w)).collect()
}

/// The approvals `new` takes from the `shipped` form, judged as `needs_owner` judges them.
fn taken_from(shipped: &BTreeMap<String, Value>, new: &BTreeMap<String, Value>) -> Vec<Loosening> {
    weakenings(&pairs(new), &pairs(shipped))
        .into_iter()
        .map(|(workflow, persona)| Loosening {
            workflow: workflow.to_string(),
            activity: persona.to_string(),
            change: APPROVER_LOST.into(),
        })
        .collect()
}

/// What `new` asks less of than `old`, both as definitions by id.
fn loosenings(old: &BTreeMap<String, Value>, new: &BTreeMap<String, Value>) -> Vec<Loosening> {
    let gone = Value::Null;
    let mut found = Vec::new();
    for (id, before) in old {
        let after = new.get(id).unwrap_or(&gone);
        let mut add = |activity: &str, change: String| {
            found.push(Loosening {
                workflow: id.clone(),
                activity: activity.to_string(),
                change,
            })
        };
        for activity in rows(before, "activities") {
            let name = text(activity, "id");
            let Some(now) = row(after, "activities", name) else {
                if proof(activity).is_some() {
                    add(name, "removed".into());
                }
                continue;
            };
            if let Some(kind) = proof(activity) {
                if proof(now) != Some(kind) {
                    add(name, format!("proof-lost:{kind}"));
                }
            }
            if text(activity, "effects") != "writes" && text(now, "effects") == "writes" {
                add(name, "gains-writes".into());
            }
            if read_only(before, activity) && !read_only(after, now) {
                add(name, "role-writes".into());
            }
        }
        for must in rows(before, "must") {
            let name = text(must, "id");
            if row(after, "must", name).is_none() {
                add(name, "must-removed".into());
            }
        }
    }
    // Judged per persona over the whole form, whatever changed: approver, milestone, output or runner.
    let still: BTreeSet<&str> = new.values().filter_map(owner_bound_runner).collect();
    let mut seen = BTreeSet::new();
    for (id, before) in old {
        if let Some(persona) = owner_bound_runner(before) {
            if !still.contains(persona) && seen.insert(persona) {
                found.push(Loosening {
                    workflow: id.clone(),
                    activity: persona.to_string(),
                    change: APPROVER_LOST.into(),
                });
            }
        }
    }
    found
}

/// Whether the loosening `entry` records is still what the form in force does: a tightening drops the record, so
/// the same loosening asks again the next time. `form` holds the shipped definitions the project does not override,
/// and `taken` is what [`weakenings`] finds the project takes from the shipped form.
fn still_holds(
    entry: &Value,
    workflow: &str,
    form: &BTreeMap<String, Value>,
    taken: &[Loosening],
) -> bool {
    let gone = Value::Null;
    let new = form.get(workflow).unwrap_or(&gone);
    let (name, change) = (text(entry, "activity"), text(entry, "change"));
    if change == APPROVER_LOST {
        return !form.values().any(|w| owner_bound_runner(w) == Some(name))
            || taken
                .iter()
                .any(|l| l.workflow == workflow && l.activity == name);
    }
    if change == "must-removed" {
        return row(new, "must", name).is_none();
    }
    let Some(now) = row(new, "activities", name) else {
        return change == "removed" || change.starts_with("proof-lost:");
    };
    match change {
        "gains-writes" => text(now, "effects") == "writes",
        "role-writes" => !read_only(new, now),
        "removed" => false,
        change => proof(now) != Some(change.trim_start_matches("proof-lost:")),
    }
}

// ---- compile ----------------------------------------------------------------------------------------------------

/// One compile: where the sources are, what the form in force is read from, and how an approval is checked.
pub struct Compile<'a> {
    pub root: &'a Path,
    /// The main checkout of `root`'s repository (`root` itself outside a linked worktree).
    pub main_root: &'a Path,
    pub payload: Option<&'a Path>,
    /// Whether `root` is the fgOS source checkout, which the next payload is made from: the host answers it.
    pub source_checkout: bool,
    /// Judge only: write nothing and name each file that is missing or behind its source.
    pub check: bool,
    /// The owner question that allows the loosenings of this compile.
    pub loosened_by: Option<&'a str>,
    /// Whether that question is the owner's `Approve` about a plan or the named workflow.
    pub approve: &'a dyn Fn(&str, &str) -> Result<(), String>,
    /// Whether a task-spec, skill or persona a source names can be loaded; the reason when it cannot.
    pub resolves: &'a dyn Fn(&Named) -> Result<(), String>,
    /// Compile only these units (by [`Unit::rel`]); the others are still checked.
    pub only: Option<&'a BTreeSet<String>>,
}

/// What a compile did, or with `check` found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Compiled {
    /// The files written (or removed), relative to the root.
    pub written: Vec<String>,
    /// One line for each workflow or registry that changed.
    pub changed: Vec<String>,
    /// The loosenings against the form in force, described; on a first compile they are reported, never refused, save
    /// an approval taken from the shipped form.
    pub loosened: Vec<String>,
    /// With `check`: each file that is missing or behind its source.
    pub stale: Vec<String>,
}

/// The head of a compiled file: what every one holds, whatever its sources.
fn headed() -> Map<String, Value> {
    Map::from_iter([(
        "contract".into(),
        json!({ "id": CONTRACT_ID, "version": CONTRACT_VERSION }),
    )])
}

/// The bytes of a compiled file: its form and the loosenings recorded beside it. A unit with no source left keeps a
/// file of no definitions while it has a loosening to record, and none otherwise.
fn rendered(doc: Option<Map<String, Value>>, records: Map<String, Value>) -> Option<String> {
    let mut doc = match doc {
        Some(doc) => doc,
        None if records.is_empty() => return None,
        None => {
            let mut doc = headed();
            doc.insert("workflows".into(), json!({}));
            doc.insert("sources".into(), json!({}));
            doc
        }
    };
    if !records.is_empty() {
        doc.insert("loosened".into(), Value::Object(records));
    }
    let text = serde_json::to_string_pretty(&Value::Object(doc)).unwrap_or_default();
    Some(format!("{text}\n"))
}

/// The loosening records of `current` (the unit's own file) the new form still does.
fn carried(
    current: &CompiledFile,
    form: &BTreeMap<String, Value>,
    taken: &[Loosening],
) -> Map<String, Value> {
    let CompiledFile::Compiled(doc) = current else {
        return Map::new();
    };
    let mut out = Map::new();
    for (workflow, list) in doc
        .get("loosened")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let kept: Vec<Value> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| still_holds(entry, workflow, form, taken))
            .cloned()
            .collect();
        if !kept.is_empty() {
            out.insert(workflow.clone(), Value::Array(kept));
        }
    }
    out
}

fn recorded(records: &Map<String, Value>, l: &Loosening) -> bool {
    records
        .get(&l.workflow)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|e| text(e, "activity") == l.activity && text(e, "change") == l.change)
}

fn changes(old: &BTreeMap<String, Value>, new: &BTreeMap<String, Value>, out: &mut Vec<String>) {
    for (id, raw) in new {
        match old.get(id) {
            None => out.push(format!("added {id}")),
            Some(before) if before != raw => out.push(format!("changed {id}")),
            Some(_) => {}
        }
    }
    for id in old.keys().filter(|id| !new.contains_key(*id)) {
        out.push(format!("removed {id}"));
    }
}

/// Checks every source under the root and writes each unit's compiled file, only when all pass: a failure names
/// every bad file, or every loosening with no approval, and writes nothing.
pub fn compile(ask: &Compile) -> Result<Compiled, Vec<String>> {
    // The payload whose definitions stay in force where the sources have none. A root that is its own payload has
    // none, nor has the source checkout: its sources are what the next payload is made from.
    let beneath = ask
        .payload
        .filter(|p| !ask.source_checkout && resolve(p) != resolve(ask.root));
    let drafts = drafts(ask.root, beneath, ask.resolves)?;
    let mut out = Compiled::default();
    let mut refused = Vec::new();
    let mut writes: Vec<(PathBuf, String, Option<String>)> = Vec::new();
    for Draft { unit, doc } in drafts {
        if ask.only.is_some_and(|only| !only.contains(&unit.rel())) {
            continue;
        }
        let rel = format!("{}/{COMPILED_FILE}", unit.rel());
        let path = unit.compiled_path();
        let current = read_compiled(&unit.dir);
        let empty = Value::Null;
        let form = doc
            .as_ref()
            .map(|d| form_of(&Value::Object(d.clone()), unit.domain.as_deref()))
            .unwrap_or_default();
        let shipped = ask
            .payload
            .and_then(|p| fs::read(p.join(unit.rel()).join(COMPILED_FILE)).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let shipped_form = shipped
            .as_ref()
            .map(|d| form_of(d, unit.domain.as_deref()))
            .unwrap_or_default();
        let taken = taken_from(&shipped_form, &form);
        // The form in force: the definitions beneath, each replaced by the project's where it has one.
        let mut effective = beneath.map(|_| shipped_form).unwrap_or_default();
        effective.extend(form.clone());
        let mut records = carried(&current, &effective, &taken);
        let existing = fs::read_to_string(&path).ok();
        // What a change is measured from: the main checkout's file, also from a linked worktree; before the first
        // compile there, the release's, which is only reported against.
        let in_force = match read_compiled(&ask.main_root.join(unit.rel())) {
            CompiledFile::Compiled(doc) => Some((doc, true)),
            _ => shipped.map(|doc| (doc, false)),
        };
        let (before, enforced) = match &in_force {
            Some((doc, enforced)) => (form_of(doc, unit.domain.as_deref()), *enforced),
            None => (BTreeMap::new(), false),
        };
        // Each loosening with whether it needs the owner's answer: those against the form in force once it is
        // enforced, and every approval taken from the shipped form, from the first compile on.
        let mut asked: Vec<(Loosening, bool)> = loosenings(&before, &effective)
            .into_iter()
            .map(|l| (l, enforced))
            .collect();
        for lost in taken {
            match asked.iter_mut().find(|(l, _)| *l == lost) {
                Some((_, owed)) => *owed = true,
                None => asked.push((lost, true)),
            }
        }
        if ask.check {
            refused.extend(
                asked
                    .iter()
                    .filter(|(l, owed)| *owed && !recorded(&records, l))
                    .map(|(l, _)| format!("{} (no owner question is recorded)", l.describe())),
            );
            let next = rendered(doc, records);
            if next != existing {
                out.stale.push(match (&next, &current) {
                    (None, _) => format!("{rel} has no source left"),
                    (Some(_), CompiledFile::Absent) => format!("{rel} is missing"),
                    (Some(_), CompiledFile::Uncompiled(why)) => {
                        format!("{} is not compiled: {why}", unit.rel())
                    }
                    (Some(_), CompiledFile::Compiled(_)) => format!("{rel} is behind its source"),
                });
            }
            continue;
        }
        changes(&before, &form, &mut out.changed);
        let old_registry = in_force.as_ref().map_or(&empty, |(d, _)| &d["registry"]);
        let new_registry = doc
            .as_ref()
            .and_then(|d| d.get("registry"))
            .unwrap_or(&empty);
        if in_force.is_some() && old_registry != new_registry {
            out.changed
                .push(format!("changed {}/registry.yaml", unit.rel()));
        }
        for (loosening, owed) in asked {
            if recorded(&records, &loosening) {
                continue;
            }
            let described = loosening.describe();
            if owed {
                let allowed = match ask.loosened_by {
                    None => Err("no owner question is named".to_string()),
                    Some(question) => {
                        (ask.approve)(question, &loosening.workflow).map(|()| question)
                    }
                };
                match allowed {
                    Ok(question) => {
                        let list = records
                            .entry(loosening.workflow.clone())
                            .or_insert_with(|| json!([]));
                        if let Some(list) = list.as_array_mut() {
                            list.push(json!({
                                "activity": loosening.activity,
                                "change": loosening.change,
                                "question": question,
                            }));
                        }
                    }
                    Err(why) => {
                        refused.push(format!("{described} ({why})"));
                        continue;
                    }
                }
            }
            out.loosened.push(described);
        }
        let next = rendered(doc, records);
        if next != existing {
            writes.push((path, rel, next));
        }
    }
    if !refused.is_empty() {
        // A refusing check still names what is missing or behind its source.
        refused.splice(0..0, out.stale);
        refused.push(format!(
            "a change that loosens needs the owner's \"Approve\": ask with `fgos questions ask` (ref the plan) and run `{COMPILE_COMMAND} --loosened-by <question id>`; if this branch is behind main, refresh it first"
        ));
        return Err(refused);
    }
    for (path, rel, next) in writes {
        let done = match next {
            Some(text) => replace(&path, &text),
            None => fs::remove_file(&path),
        };
        done.map_err(|e| vec![format!("{rel} cannot be written: {e}")])?;
        out.written.push(rel);
    }
    Ok(out)
}

/// Whether the compiled file of `unit` under `root` is what its source gives: the check mode of [`compile`] for one
/// unit, in memory, writing nothing. A source that does not compile, or a file edited by hand or behind its source,
/// answers `false`.
pub fn verified_unit(
    root: &Path,
    payload: Option<&Path>,
    source_checkout: bool,
    unit: &Unit,
) -> bool {
    let only = BTreeSet::from([unit.rel()]);
    compile(&Compile {
        root,
        main_root: root,
        payload,
        source_checkout,
        check: true,
        loosened_by: None,
        approve: &|_, _| Err("a check approves nothing".into()),
        resolves: &|_| Ok(()),
        only: Some(&only),
    })
    .is_ok_and(|done| done.stale.is_empty())
}

/// Writes `text` over `path` in one rename, so a reader never sees half a file.
fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let staged = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&staged, text)?;
    fs::rename(&staged, path).inspect_err(|_| {
        let _ = fs::remove_file(&staged);
    })
}

/// Compiles a root that is its own form in force and has no payload: the call a fixture makes after writing its
/// sources.
pub fn compile_fixture(root: &Path) -> Result<Compiled, Vec<String>> {
    compile(&Compile {
        root,
        main_root: Path::new(""),
        payload: None,
        source_checkout: false,
        check: false,
        loosened_by: None,
        approve: &|_, _| Ok(()),
        resolves: &|_| Ok(()),
        only: None,
    })
}
