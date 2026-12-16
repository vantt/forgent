//! The one answer to "which definition does a Workflow id name": every definition of the project, then every
//! definition the running payload ships, a project definition winning an id the payload also ships.
//!
//! Each root is walked in discovery order: `core/workflows/`, then each domain's `workflows/` by name. A directory
//! holds flat `<file>.{yaml,yml,json}` files and packaged workflows, a directory `<name>/` holding `wf.<name>.yaml`
//! (Convention owns that file name) beside its own personas.

use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution::js::locale_compare;
use serde_json::{Map, Value};

use super::checked::validate_workflow_checked;
use super::guide::normalize_route_row;
use super::units::{describe_yaml_refusal, parse_yaml, resolve};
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
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub id: String,
    pub workflow: Value,
    pub raw: Value,
    pub source: CatalogSource,
    pub overrides_shipped: bool,
}

#[derive(Clone, Copy)]
enum Problem {
    Read,
    Parse,
    Validate,
}

impl Problem {
    fn words(self) -> &'static str {
        match self {
            Problem::Read => "cannot be read",
            Problem::Parse => "cannot be parsed",
            Problem::Validate => "cannot be validated",
        }
    }
}

/// The `workflows/` directories of one root in discovery order, with the domain each belongs to (`None` for core).
pub fn workflow_dirs(root: &Path) -> Vec<(PathBuf, Option<String>)> {
    let mut dirs = Vec::new();
    let core = root.join("core").join("workflows");
    if core.exists() {
        dirs.push((core, None));
    }
    for domain in sorted_entries(&root.join("domains"))
        .into_iter()
        .filter(|(_, is_dir)| *is_dir)
        .map(|(name, _)| name)
    {
        let dir = root.join("domains").join(&domain).join("workflows");
        if dir.exists() {
            dirs.push((dir, Some(domain)));
        }
    }
    dirs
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

/// A workflow file of a directory: its path, its packaged directory, and its file name.
struct WorkflowFile {
    path: PathBuf,
    workflow_dir: Option<PathBuf>,
    file_name: String,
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
fn workflow_files_in(dir: &Path) -> Vec<WorkflowFile> {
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

/// The raw definition a workflow file's text holds: JSON for `.json`, the YAML door otherwise; the refusal is the
/// one-line reason a doctor names.
fn parse_workflow_text(text: &str, path: &Path) -> std::result::Result<Value, String> {
    let shown = path.display().to_string();
    if shown.ends_with(".json") {
        serde_json::from_str(text).map_err(|error| error.to_string())
    } else {
        parse_yaml(text, &shown).map_err(|refusal| describe_yaml_refusal(&refusal))
    }
}

fn file_stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    }
}

struct Walk<'a> {
    root: &'a Path,
    label: RootLabel,
    many_roots: bool,
    unreadable: Option<&'a mut Vec<String>>,
}

impl Walk<'_> {
    /// Name a file that cannot be read, parsed or validated (or an id defined twice): a refusal when the caller
    /// collects nothing, a line in its list otherwise.
    fn problem(
        &mut self,
        kind: Option<Problem>,
        path: &Path,
        message: String,
        tier: &str,
    ) -> Result<()> {
        let Some(unreadable) = self.unreadable.as_deref_mut() else {
            return Err(DefinitionError::config(match kind {
                None => message,
                Some(_) => format!(
                    "Failed to load {tier} workflow from \"{}\": {message}",
                    path.display()
                ),
            }));
        };
        match kind {
            None => unreadable.push(message),
            Some(kind) => {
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
                unreadable.push(format!("{prefix}{named}: {}: {message}", kind.words()));
            }
        }
        Ok(())
    }

    /// The definitions of one root by id, in the order they were first found. A core file replaces an earlier file
    /// of its id; a domain file yields to one already found; one id both packaged and flat is a mistake to name.
    fn scan(&mut self) -> Result<Vec<CatalogEntry>> {
        let mut found: Vec<CatalogEntry> = Vec::new();
        for (dir, owning_domain) in workflow_dirs(self.root) {
            let tier = if owning_domain.is_none() {
                "core"
            } else {
                "domain"
            };
            for file in workflow_files_in(&dir) {
                let text = match fs::read_to_string(&file.path) {
                    Ok(text) => text,
                    Err(error) => {
                        self.problem(Some(Problem::Read), &file.path, error.to_string(), tier)?;
                        continue;
                    }
                };
                let mut raw = match parse_workflow_text(&text, &file.path) {
                    Ok(raw) => raw,
                    Err(message) => {
                        self.problem(Some(Problem::Parse), &file.path, message, tier)?;
                        continue;
                    }
                };
                // A domain file without an id takes the domain's prefix.
                if let (Some(domain), Some(map)) = (&owning_domain, raw.as_object_mut()) {
                    if !fgos_execution::js::truthy(map.get("id")) {
                        let name = match &file.workflow_dir {
                            None => file_stem(&file.file_name).to_string(),
                            Some(dir) => dir
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                        };
                        map.insert("id".into(), Value::String(format!("{domain}/{name}")));
                    }
                }
                let workflow = match validate_workflow_checked(&raw, Source::Registered) {
                    Ok(workflow) => workflow,
                    Err(error) => {
                        self.problem(Some(Problem::Validate), &file.path, error.message, tier)?;
                        continue;
                    }
                };
                let id = workflow["id"].as_str().unwrap_or_default().to_string();
                let entry = CatalogEntry {
                    id: id.clone(),
                    workflow,
                    raw,
                    source: CatalogSource {
                        root: self.label,
                        source_path: file.path,
                        workflow_dir: file.workflow_dir,
                        owning_domain: owning_domain.clone(),
                    },
                    overrides_shipped: false,
                };
                let replace = owning_domain.is_none();
                match found.iter_mut().find(|known| known.id == id) {
                    Some(existing)
                        if existing.source.workflow_dir.is_none()
                            != entry.source.workflow_dir.is_none() =>
                    {
                        let message = format!(
                            "workflow \"{id}\" is defined twice, packaged and flat: \"{}\" and \"{}\"; keep one",
                            existing.source.source_path.display(),
                            entry.source.source_path.display()
                        );
                        let path = entry.source.source_path.clone();
                        self.problem(None, &path, message, tier)?;
                    }
                    Some(existing) => {
                        if replace {
                            *existing = entry;
                        }
                    }
                    None => found.push(entry),
                }
            }
        }
        Ok(found)
    }
}

/// The catalog: the definitions of `project_root` (when given), then those `payload_root` ships, in the order found,
/// a project definition winning an id the payload also ships (and marked `overrides_shipped`). When both roots are
/// one folder it is the project.
///
/// Without `unreadable` a file that cannot be read, parsed or validated stops the walk with a config refusal. With
/// it (the doctor's reader) the file is skipped and named there, so one bad file does not hide the rest.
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
        for entry in walk.scan()? {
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
        Some(index) => Ok(catalog.into_iter().nth(index).expect("the index was found")),
        None => Err(DefinitionError::config(format!(
            "Workflow \"{id}\" not found. Known workflows: [{shown}]"
        ))),
    }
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

/// A domain's route table (DB3): `registry.yaml`'s `workflowFor`, `{ <workType | "*">: { "<artifact>:<status>": row } }`,
/// each row a decision in the guide vocabulary (`should` with its `reason`, `mayInstead`, `listedRoutesOnly`) whose
/// routes name a workflow of that domain in `catalog`, or `none`. A bad row is refused by name here, when the table
/// loads, never when a route is taken. A registry without `workflowFor` has an empty table.
pub fn route_table(domain_dir: &Path, catalog: &[CatalogEntry]) -> Result<Value> {
    let path = domain_dir.join("registry.yaml");
    let shown = path.display().to_string();
    let text = fs::read_to_string(&path)
        .map_err(|e| DefinitionError::config(format!("{shown} cannot be read: {e}")))?;
    let registry = parse_yaml(&text, &shown).map_err(|refusal| {
        DefinitionError::config(format!(
            "{shown} cannot be parsed: {}",
            describe_yaml_refusal(&refusal)
        ))
    })?;
    let domain = domain_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let refuse = |message: String| DefinitionError::config(format!("{shown} workflowFor{message}"));
    let raw = match registry.get("workflowFor") {
        None | Some(Value::Null) => return Ok(Value::Object(Map::new())),
        Some(Value::Object(map)) => map,
        Some(_) => return Err(refuse(" must be an object keyed by work type".into())),
    };
    let declared = |route: &str| {
        route == NO_ROUTE
            || catalog.iter().any(|entry| {
                entry.id == route && entry.source.owning_domain.as_deref() == Some(domain.as_str())
            })
    };
    let mut table = Map::new();
    for (work_type, rows) in raw {
        let Some(rows) = rows.as_object() else {
            return Err(refuse(format!(
                ".{work_type} must be an object keyed by \"<artifact>:<status>\""
            )));
        };
        let mut out = Map::new();
        for (key, row) in rows {
            let shaped = key
                .split_once(':')
                .is_some_and(|(artifact, status)| !artifact.is_empty() && !status.is_empty());
            if !shaped {
                return Err(refuse(format!(
                    ".{work_type} row \"{key}\" must be keyed \"<artifact>:<status>\""
                )));
            }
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
    Ok(Value::Object(table))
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
