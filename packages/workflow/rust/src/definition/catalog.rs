//! The one answer to "which definition does a Workflow id name": every definition of the project, then every
//! definition the running payload ships, a project definition winning an id the payload also ships.
//!
//! The engine reads the compiled form of each root (`compile`): `core/`, then each domain by name. The sources it
//! is compiled from are the `workflows/` directories: a directory holds flat `<file>.{yaml,yml,json}` files and packaged workflows, a directory `<name>/` holding `wf.<name>.yaml`
//! (Convention owns that file name) beside its own personas.

use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution::js::locale_compare;
use serde_json::{json, Map, Value};

use super::checked::validate_workflow_checked;
use super::compile::{
    id_of, key_of_file, parse_workflow_text, read_compiled, source_units, with_id, CompiledFile,
    Unit, COMPILE_COMMAND,
};
use super::guide::normalize_route_row;
use super::units::resolve;
use super::validate::Source;
use super::{DefinitionError, Result};

/// Which root a definition came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootLabel {
    Project,
    Payload,
}

impl RootLabel {
    pub fn name(self) -> &'static str {
        match self {
            RootLabel::Project => "project",
            RootLabel::Payload => "payload",
        }
    }
}

/// Where a catalog entry's definition was found: the file, its packaged directory (`None` for a flat file) and the
/// domain whose directory it is (`None` for core).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSource {
    pub root: RootLabel,
    pub source_path: PathBuf,
    pub workflow_dir: Option<PathBuf>,
    pub owning_domain: Option<String>,
}

/// One definition of the catalog: its validated form, the raw document it was read from (a domain file without an
/// id carries the id it was given), its source, and whether a project definition wins over a shipped one.
///
/// A definition this binary cannot use stays in the catalog under its id with the reason in `refusal`: `workflow`
/// then holds the id alone and `raw` nothing, so it is refused by name instead of hiding its items.
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub id: String,
    pub workflow: Value,
    pub raw: Value,
    pub source: CatalogSource,
    pub overrides_shipped: bool,
    pub refusal: Option<String>,
}

/// The names in `dir` sorted as `localeCompare` sorts them, each with whether it is a directory (a link is not); an
/// absent directory has none.
fn sorted_entries(dir: &Path) -> Vec<(String, bool)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<(String, bool)> = entries
        .flatten()
        .map(|entry| {
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            (entry.file_name().to_string_lossy().into_owned(), is_dir)
        })
        .collect();
    names.sort_by(|a, b| locale_compare(&a.0, &b.0));
    names
}

/// The domain directories under `domains`, by name.
pub(crate) fn domain_names(domains: &Path) -> Vec<String> {
    sorted_entries(domains)
        .into_iter()
        .filter(|(_, is_dir)| *is_dir)
        .map(|(name, _)| name)
        .collect()
}

/// A workflow file of a directory: its path, its packaged directory, and its file name.
pub(crate) struct WorkflowFile {
    pub(crate) path: PathBuf,
    pub(crate) workflow_dir: Option<PathBuf>,
    pub(crate) file_name: String,
}

fn has_definition_extension(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".yaml", ".yml", ".json"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// The packaged workflow name inside `wf.<name>.yaml`, under Convention's workflow-file rule.
fn packaged_name(file_name: &str) -> Option<&str> {
    let rules = fgos_convention::packaged_rules();
    rules
        .definition_file("workflow-file")?
        .name_of(file_name, &rules.identifiers)
}

/// The workflow files of one `workflows/` directory, in a stable order.
pub(crate) fn workflow_files_in(dir: &Path) -> Vec<WorkflowFile> {
    let mut found = Vec::new();
    for (name, is_dir) in sorted_entries(dir) {
        if is_dir {
            let file_name = format!("wf.{name}.yaml");
            let path = dir.join(&name).join(&file_name);
            if packaged_name(&file_name) == Some(name.as_str()) && path.exists() {
                found.push(WorkflowFile {
                    path,
                    workflow_dir: Some(dir.join(&name)),
                    file_name,
                });
            }
        } else if has_definition_extension(&name) {
            found.push(WorkflowFile {
                path: dir.join(&name),
                workflow_dir: None,
                file_name: name,
            });
        }
    }
    found
}

struct Walk<'a> {
    root: &'a Path,
    label: RootLabel,
    many_roots: bool,
    unreadable: Option<&'a mut Vec<String>>,
}

impl Walk<'_> {
    /// Name a definition that cannot be used, for the reader that collects them.
    fn problem(&mut self, path: &Path, why: &str) {
        let Some(unreadable) = self.unreadable.as_deref_mut() else {
            return;
        };
        let named = path
            .strip_prefix(self.root)
            .map(|rel| {
                rel.components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_else(|_| path.display().to_string());
        let prefix = if self.many_roots {
            format!("{}: ", self.label.name())
        } else {
            String::new()
        };
        unreadable.push(format!("{prefix}{named}: {why}"));
    }

    fn refused(&mut self, id: String, path: PathBuf, unit: &Unit, why: String) -> CatalogEntry {
        self.problem(&path, &why);
        CatalogEntry {
            workflow: json!({ "id": id }),
            raw: Value::Null,
            source: CatalogSource {
                root: self.label,
                source_path: path,
                workflow_dir: None,
                owning_domain: unit.domain.clone(),
            },
            overrides_shipped: false,
            refusal: Some(why),
            id,
        }
    }

    /// The definitions a unit's compiled file holds; its source files, refused by name, when it is not compiled.
    fn unit_entries(&mut self, unit: &Unit) -> Vec<CatalogEntry> {
        let domain = unit.domain.as_deref();
        let doc = match read_compiled(&unit.dir) {
            CompiledFile::Compiled(doc) => doc,
            other => {
                let why = match other {
                    CompiledFile::Uncompiled(why) => why,
                    _ => "no compiled.json".to_string(),
                };
                let why = format!("not compiled ({why}); run `{COMPILE_COMMAND}`");
                let files = unit.files();
                if files.is_empty() && unit.compiled_path().is_file() {
                    self.problem(&unit.compiled_path(), &why);
                }
                return files
                    .into_iter()
                    .map(|file| {
                        let key = key_of_file(&file);
                        // A file that does not parse says so first: compiling is not yet what fixes it.
                        let (raw, why) = match fs::read_to_string(&file.path)
                            .map_err(|e| format!("cannot be read: {e}"))
                            .and_then(|text| {
                                parse_workflow_text(&text, &file.path)
                                    .map_err(|e| format!("cannot be parsed: {e}"))
                            }) {
                            Ok(raw) => (raw, why.clone()),
                            Err(broken) => (Value::Null, format!("{broken}; {why}")),
                        };
                        self.refused(id_of(&raw, domain, &key), file.path, unit, why)
                    })
                    .collect();
            }
        };
        let mut found = Vec::new();
        for (key, raw) in doc["workflows"].as_object().into_iter().flatten() {
            let source = &doc["sources"][key.as_str()];
            // The compiled file writes `/`; rebuild from components so the path has the host's separators.
            let at = |field: &str| {
                let rel = Path::new(source[field].as_str()?);
                Some(self.root.join(rel.components().collect::<PathBuf>()))
            };
            let path = at("path").unwrap_or_else(|| unit.compiled_path());
            let workflow_dir = at("dir");
            let raw = with_id(raw.clone(), domain, key);
            match validate_workflow_checked(&raw, Source::Registered) {
                Ok(workflow) => found.push(CatalogEntry {
                    id: workflow["id"].as_str().unwrap_or_default().to_string(),
                    workflow,
                    raw,
                    source: CatalogSource {
                        root: self.label,
                        source_path: path,
                        workflow_dir,
                        owning_domain: unit.domain.clone(),
                    },
                    overrides_shipped: false,
                    refusal: None,
                }),
                Err(error) => {
                    let why = format!("cannot be validated: {}", error.message);
                    let entry = self.refused(id_of(&raw, domain, key), path, unit, why);
                    found.push(entry);
                }
            }
        }
        found
    }

    /// The definitions of one root by id, in the order they were first found. A core file replaces an earlier file
    /// of its id; a domain file yields to one already found (the compiler refuses an id defined twice).
    fn scan(&mut self) -> Vec<CatalogEntry> {
        let mut found: Vec<CatalogEntry> = Vec::new();
        for unit in source_units(self.root) {
            for entry in self.unit_entries(&unit) {
                match found.iter_mut().find(|known| known.id == entry.id) {
                    Some(existing) if unit.domain.is_none() => *existing = entry,
                    Some(_) => {}
                    None => found.push(entry),
                }
            }
        }
        found
    }
}

/// The catalog, read from the compiled files: the definitions of `project_root` (when given), then those `payload_root` ships, in the order found,
/// a project definition winning an id the payload also ships (and marked `overrides_shipped`). When both roots are
/// one folder it is the project.
///
/// One definition that cannot be used never stops the walk: it stays by id with its reason ([`CatalogEntry`]), and
/// `unreadable` (the doctor's reader) is given a line naming it.
pub fn workflow_catalog(
    project_root: Option<&Path>,
    payload_root: &Path,
    mut unreadable: Option<&mut Vec<String>>,
) -> Result<Vec<CatalogEntry>> {
    let mut roots: Vec<(&Path, RootLabel)> = Vec::new();
    if let Some(project) = project_root {
        roots.push((project, RootLabel::Project));
    }
    if project_root.is_none_or(|project| resolve(project) != resolve(payload_root)) {
        roots.push((payload_root, RootLabel::Payload));
    }
    let many_roots = roots.len() > 1;
    let mut catalog: Vec<CatalogEntry> = Vec::new();
    let mut shipped: Vec<String> = Vec::new();
    for (root, label) in roots {
        let mut walk = Walk {
            root,
            label,
            many_roots,
            unreadable: unreadable.as_deref_mut(),
        };
        for entry in walk.scan() {
            if label == RootLabel::Payload {
                shipped.push(entry.id.clone());
            }
            if !catalog.iter().any(|known| known.id == entry.id) {
                catalog.push(entry);
            }
        }
    }
    for entry in &mut catalog {
        if entry.source.root == RootLabel::Project && shipped.contains(&entry.id) {
            entry.overrides_shipped = true;
        }
    }
    Ok(catalog)
}

/// The definition a Workflow id names, with its source; a project definition wins over a shipped one.
pub fn load_workflow(
    id: &str,
    project_root: Option<&Path>,
    payload_root: &Path,
) -> Result<CatalogEntry> {
    if id.is_empty() {
        return Err(DefinitionError::config(
            "loadWorkflow requires a non-empty string id",
        ));
    }
    let catalog = workflow_catalog(project_root, payload_root, None)?;
    let known: Vec<&str> = catalog.iter().map(|entry| entry.id.as_str()).collect();
    let shown = if known.is_empty() {
        "none".to_string()
    } else {
        known.join(", ")
    };
    match catalog.iter().position(|entry| entry.id == id) {
        Some(index) => {
            let entry = catalog.into_iter().nth(index).expect("the index was found");
            match &entry.refusal {
                Some(why) => Err(DefinitionError::config(format!(
                    "Workflow \"{id}\" cannot be used: {}: {why}",
                    entry.source.source_path.display()
                ))),
                None => Ok(entry),
            }
        }
        None => Err(DefinitionError::config(
            match uncompiled_source(id, project_root, payload_root) {
                Some(path) => format!(
                    "Workflow \"{id}\" is not compiled: {}; run `{COMPILE_COMMAND}`",
                    path.display()
                ),
                None => format!("Workflow \"{id}\" not found. Known workflows: [{shown}]"),
            },
        )),
    }
}

/// The source file that defines `id` and is in no compiled file yet.
fn uncompiled_source(
    id: &str,
    project_root: Option<&Path>,
    payload_root: &Path,
) -> Option<PathBuf> {
    project_root
        .into_iter()
        .chain([payload_root])
        .flat_map(source_units)
        .find_map(|unit| {
            unit.files().into_iter().find_map(|file| {
                let text = fs::read_to_string(&file.path).ok()?;
                let raw = parse_workflow_text(&text, &file.path).ok()?;
                (id_of(&raw, unit.domain.as_deref(), &key_of_file(&file)) == id)
                    .then_some(file.path)
            })
        })
}

/// Where the persona lookup starts for a registered workflow (`workflowDir`, `owningDomain`), or `None` when the id
/// names no registered workflow (a units file, an inline definition).
pub fn persona_scope(
    id: &str,
    project_root: Option<&Path>,
    payload_root: &Path,
) -> Option<(Option<PathBuf>, Option<String>)> {
    load_workflow(id, project_root, payload_root)
        .ok()
        .map(|entry| (entry.source.workflow_dir, entry.source.owning_domain))
}

/// The route that never names a workflow: the chain stops here on purpose.
pub const NO_ROUTE: &str = "none";
/// The work-type key of the route table's rows for every work type.
pub const ANY_WORK_TYPE: &str = "*";
/// The top-level `registry` key of the owner's intent routes, and the key of the table that holds them; no work type
/// may have this name.
pub const ON_INTENT: &str = "onIntent";

/// A domain's route table (DB3), from the `registry` of its compiled file: `workflowFor`,
/// `{ <workType | "*">: { "<artifact>:<status>": row } }`, each row a decision in the guide vocabulary (`should`
/// with its `reason`, `mayInstead`, `listedRoutesOnly`) whose routes name a workflow of that domain in `catalog`, or
/// `none`. A bad row is refused by name here, when the table loads, never when a route is taken. A registry without
/// `workflowFor` has no work-type rows. A registry's `onIntent`, `{ <workType | "*">: { "<artifact>:<status>":
/// { <word>: <workflow> } } }`, stands in the table under [`ON_INTENT`].
pub fn route_table(domain_dir: &Path, catalog: &[CatalogEntry]) -> Result<Value> {
    let path = domain_dir.join("registry.yaml");
    let shown = path.display().to_string();
    let registry = match read_compiled(domain_dir) {
        CompiledFile::Compiled(mut doc) => doc["registry"].take(),
        other => {
            let why = match other {
                CompiledFile::Uncompiled(why) => why,
                _ => "no compiled.json".to_string(),
            };
            return Err(DefinitionError::config(format!(
                "{shown} is not compiled ({why}); run `{COMPILE_COMMAND}`"
            )));
        }
    };
    let domain = domain_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let declared = |route: &str| {
        route == NO_ROUTE
            || catalog.iter().any(|entry| {
                entry.id == route && entry.source.owning_domain.as_deref() == Some(domain.as_str())
            })
    };
    routes_of(&registry, &shown, &domain, &declared)
}

/// The route table of a domain's parsed registry, each route judged by `declared`.
pub(crate) fn routes_of(
    registry: &Value,
    shown: &str,
    domain: &str,
    declared: &dyn Fn(&str) -> bool,
) -> Result<Value> {
    let mut table = Map::new();
    for (work_type, rows) in keyed_rows(registry, shown, "workflowFor")? {
        if work_type == ON_INTENT {
            return Err(DefinitionError::config(format!(
                "{shown} workflowFor.{ON_INTENT} is not a work type name"
            )));
        }
        let mut out = Map::new();
        for (key, row) in rows {
            let label = format!("{shown} workflowFor.{work_type}[\"{key}\"]");
            let row = normalize_route_row(row, &label, key, true)
                .map_err(|e| DefinitionError::config(e.message))?;
            for name in ["should", "mayInstead"] {
                for route in row[name]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    if !declared(route) {
                        return Err(DefinitionError::config(format!(
                            "{label}.{name} routes to \"{route}\", which is not a workflow of domain \"{domain}\" (or \"{NO_ROUTE}\")"
                        )));
                    }
                }
            }
            out.insert(key.clone(), row);
        }
        table.insert(work_type.clone(), Value::Object(out));
    }
    let mut intents = Map::new();
    for (work_type, rows) in keyed_rows(registry, shown, ON_INTENT)? {
        let mut out = Map::new();
        for (key, words) in rows {
            let label = format!("{shown} {ON_INTENT}.{work_type}[\"{key}\"]");
            let Some(words) = words.as_object().filter(|words| !words.is_empty()) else {
                return Err(DefinitionError::config(format!(
                    "{label} must be an object of intent word -> workflow"
                )));
            };
            for (word, route) in words {
                let known = route
                    .as_str()
                    .is_some_and(|route| route != NO_ROUTE && declared(route));
                if word.trim().is_empty() || !known {
                    return Err(DefinitionError::config(format!(
                        "{label}.{word} routes to {route}, which is not a workflow of domain \"{domain}\""
                    )));
                }
            }
            out.insert(key.clone(), Value::Object(words.clone()));
        }
        intents.insert(work_type.clone(), Value::Object(out));
    }
    if !intents.is_empty() {
        table.insert(ON_INTENT.into(), Value::Object(intents));
    }
    Ok(Value::Object(table))
}

/// One row of a route table: its `<artifact>:<status>` key and its value.
type Row<'a> = (&'a String, &'a Value);

/// The `<workType>` -> `<artifact>:<status>` rows of the registry table `name`; none when it is absent.
fn keyed_rows<'a>(
    registry: &'a Value,
    shown: &str,
    name: &str,
) -> Result<Vec<(&'a String, Vec<Row<'a>>)>> {
    let refuse = |message: String| DefinitionError::config(format!("{shown} {name}{message}"));
    let raw = match registry.get(name) {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Object(map)) => map,
        Some(_) => return Err(refuse(" must be an object keyed by work type".into())),
    };
    raw.iter()
        .map(|(work_type, rows)| {
            let Some(rows) = rows.as_object() else {
                return Err(refuse(format!(
                    ".{work_type} must be an object keyed by \"<artifact>:<status>\""
                )));
            };
            let shaped = |key: &str| {
                key.split_once(':')
                    .is_some_and(|(artifact, status)| !artifact.is_empty() && !status.is_empty())
            };
            if let Some(key) = rows.keys().find(|key| !shaped(key)) {
                return Err(refuse(format!(
                    ".{work_type} row \"{key}\" must be keyed \"<artifact>:<status>\""
                )));
            }
            Ok((work_type, rows.iter().collect()))
        })
        .collect()
}

/// The intent words of `table` for an item of `work_type` at this artifact and status, looked up as [`route_for`]
/// looks up its row.
pub fn intent_for<'a>(
    table: &'a Value,
    work_type: &str,
    artifact: &str,
    status: &str,
) -> Option<&'a Value> {
    table
        .get(ON_INTENT)
        .and_then(|intents| route_for(intents, work_type, artifact, status))
}

/// The row of `table` an item of `work_type` whose latest artifact is `artifact` in `status` takes: its own work
/// type's row, else the `*` row, else none.
pub fn route_for<'a>(
    table: &'a Value,
    work_type: &str,
    artifact: &str,
    status: &str,
) -> Option<&'a Value> {
    let key = format!("{artifact}:{status}");
    table
        .get(work_type)
        .and_then(|rows| rows.get(&key))
        .or_else(|| table.get(ANY_WORK_TYPE).and_then(|rows| rows.get(&key)))
}
