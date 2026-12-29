//! Renders the human ownership views from the model (`docs/platform/component-authority/spec.md` §5).
//!
//! Same generate-and-`--check` contract as `fgos decision-index`: computing a view never writes, a repeat write
//! over an unchanged model is byte-identical, and the check names every view that differs.
//!
//! Every view is one block between `<!-- generated:component-authority:<view> -->` and
//! `<!-- /generated:component-authority:<view> -->`. Text outside the markers belongs to the document's author
//! and is never touched. A view is drift when its block is missing (`required`) or when the block on disk
//! differs from the render.

use crate::authority::model::{
    component_layering_values, Component, DoorPath, Layering, Model, ModelError,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// How many live components stand as examples under each layering value.
const REPRESENTATIVES: usize = 3;

/// The note every generated block carries, naming the model directory (relative to the repository root when it
/// lies under it) so a reader edits the model, never the block.
fn note_for(repo_root: &Path, model_dir: &Path) -> String {
    let shown = model_dir.strip_prefix(repo_root).unwrap_or(model_dir);
    let shown = shown
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    format!("<!-- rendered from {shown}/ by `fgos coding authority render`; edit the model, never this block -->")
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error(transparent)]
    Model(#[from] ModelError),
    #[error("{path}: {reason}")]
    Io { path: PathBuf, reason: String },
}

fn io_error(path: &Path, error: &std::io::Error) -> RenderError {
    RenderError::Io {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

pub fn start_marker(view: &str) -> String {
    format!("<!-- generated:component-authority:{view} -->")
}

pub fn end_marker(view: &str) -> String {
    format!("<!-- /generated:component-authority:{view} -->")
}

/// One view's rendered block, markers included.
pub fn render_block(view: &str, body: &str) -> String {
    format!("{}\n{body}\n{}", start_marker(view), end_marker(view))
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|")
        .replace("\r\n", " ")
        .replace('\n', " ")
        .trim()
        .to_owned()
}

fn code(text: &str) -> String {
    format!("`{}`", cell(text))
}

fn non_empty(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

/// `—` when there is nothing to show, else the backticked text.
fn code_or_dash(text: &str) -> String {
    non_empty(text).map_or_else(|| "—".to_owned(), code)
}

fn join_or_dash(items: Vec<String>, separator: &str) -> String {
    if items.is_empty() {
        "—".to_owned()
    } else {
        items.join(separator)
    }
}

fn area_under_docs_platform(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("docs/platform/")?;
    let (area, _) = rest.split_once('/')?;
    non_empty(area)
}

/// The area directory a component belongs to, from its spec path, or `None` when its spec is elsewhere.
fn area_of(component: &Component) -> Option<&str> {
    area_under_docs_platform(&component.spec)
}

/// Number of door files whose declared `allowed` paths fall under one of the component's paths.
fn door_count(component: &Component, model: &Model) -> usize {
    model
        .doors
        .iter()
        .filter(|door| {
            door.allowed.iter().any(|entry| {
                let allowed = match entry {
                    DoorPath::Plain(path) => path,
                    DoorPath::Reasoned(reasoned) => &reasoned.path,
                };
                component
                    .paths
                    .iter()
                    .any(|prefix| allowed.starts_with(prefix.as_str()))
            })
        })
        .count()
}

fn sorted_components(model: &Model) -> Vec<&Component> {
    let mut components: Vec<&Component> = model.components.iter().collect();
    components.sort_by(|a, b| a.id.cmp(&b.id));
    components
}

/// Components whose owner doc sits in `area`, or every component when `area` is `None`.
fn components_of_area<'a>(model: &'a Model, area: Option<&str>) -> Vec<&'a Component> {
    let all = sorted_components(model);
    match area {
        Some(area) => all
            .into_iter()
            .filter(|component| area_of(component) == Some(area))
            .collect(),
        None => all,
    }
}

fn parent_cell(component: &Component) -> String {
    component
        .parent
        .as_deref()
        .map_or_else(|| "—".to_owned(), code_or_dash)
}

fn joined_cells(items: &[String]) -> String {
    items
        .iter()
        .map(|item| cell(item))
        .collect::<Vec<_>>()
        .join("; ")
}

fn layering_cell(component: &Component, layering: &str) -> String {
    component
        .layerings
        .get(layering)
        .map(|value| cell(value))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "—".to_owned())
}

fn component_table_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        format!("Ownership rows, one per component and subcomponent, sorted by id. {note}"),
        String::new(),
        "| Component | Parent | Hexagon | Stack | Orchestration ring | Status | Owns | Must not own | Doors | Owner doc | Source links |".to_owned(),
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |".to_owned(),
    ];
    for component in sorted_components(model) {
        let source: Vec<String> = component.paths.iter().map(|item| code(item)).collect();
        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            code(&component.id),
            parent_cell(component),
            layering_cell(component, "hexagon"),
            layering_cell(component, "stack"),
            layering_cell(component, "orchestration-ring"),
            cell(&component.status),
            joined_cells(&component.owns),
            joined_cells(&component.must_not_own),
            door_count(component, model),
            code_or_dash(&component.spec),
            join_or_dash(source, ", "),
        ));
    }
    lines.join("\n")
}

fn owner_table_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        format!("Component owners, one row per component and subcomponent, sorted by id. {note}"),
        String::new(),
        "| Component | Parent | Role | Owner doc | Paths |".to_owned(),
        "| --- | --- | --- | --- | --- |".to_owned(),
    ];
    for component in sorted_components(model) {
        let paths: Vec<String> = component.paths.iter().map(|item| code(item)).collect();
        lines.push(format!(
            "| {} | {} | {} | {} | {} |",
            code(&component.id),
            parent_cell(component),
            cell(&component.meaning),
            code_or_dash(&component.spec),
            join_or_dash(paths, ", "),
        ));
    }
    lines.join("\n")
}

fn unique_in_order(items: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    items.filter(|item| seen.insert(item.clone())).collect()
}

fn is_printable_ascii(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|ch| ('\x20'..='\x7e').contains(&ch))
}

/// The governance "Decision scope to holder table": one row per live or designed component. Each component is
/// its own decision scope: the scope cell is its id with its ASCII aliases, read-first is its `spec`, and the
/// narrative home is its `decisions` path when it names one, else its `spec`.
fn governance_holder_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        note.to_owned(),
        String::new(),
        "| Scope (id and ASCII aliases) | Read first | Narrative home |".to_owned(),
        "| --- | --- | --- |".to_owned(),
    ];
    for component in sorted_components(model) {
        if !matches!(component.status.as_str(), "live" | "designed") {
            continue;
        }
        let scope: Vec<&str> = std::iter::once(component.id.as_str())
            .chain(
                component
                    .aliases
                    .iter()
                    .map(String::as_str)
                    .filter(|alias| is_printable_ascii(alias) && *alias != component.id),
            )
            .collect();
        let narrative = component.decisions.as_deref().unwrap_or(&component.spec);
        lines.push(format!(
            "| {} | {} | {} |",
            cell(&scope.join("<br>")),
            code_or_dash(&component.spec),
            code_or_dash(narrative),
        ));
    }
    lines.join("\n")
}

/// One row per area. Specs not under `docs/platform/<area>/` land in `(cross-area)` instead of being dropped.
fn area_map_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        format!("Area rows from the model: one row per area listing its top-level components. Specs outside docs/platform/<area>/ are listed under (cross-area). {note}"),
        String::new(),
        "| Area | Components | What it owns | Owner doc |".to_owned(),
        "| --- | --- | --- | --- |".to_owned(),
    ];
    let mut by_area: BTreeMap<String, Vec<&Component>> = BTreeMap::new();
    for component in sorted_components(model) {
        if component
            .parent
            .as_deref()
            .is_some_and(|parent| !parent.is_empty())
        {
            continue;
        }
        let area = area_of(component).unwrap_or("(cross-area)").to_owned();
        by_area.entry(area).or_default().push(component);
    }
    for (area, components) in &by_area {
        let ids = components
            .iter()
            .map(|component| code(&component.id))
            .collect::<Vec<_>>()
            .join(", ");
        let meanings = join_or_dash(
            components
                .iter()
                .map(|component| cell(&component.meaning))
                .filter(|meaning| !meaning.is_empty())
                .collect(),
            "; ",
        );
        let specs = join_or_dash(
            unique_in_order(
                components
                    .iter()
                    .map(|component| component.spec.clone())
                    .filter(|spec| !spec.is_empty()),
            )
            .iter()
            .map(|spec| code(spec))
            .collect(),
            ", ",
        );
        lines.push(format!("| {} | {ids} | {meanings} | {specs} |", code(area)));
    }
    lines.join("\n")
}

fn shared_entities_body(model: &Model, note: &str, area: Option<&str>) -> String {
    let scope = match area {
        Some(area) => format!("owned by {}", code(area)),
        None => "across every area".to_owned(),
    };
    let mut lines = vec![
        format!("Ownership rows {scope}: each thing a component declares it owns, with that component. {note}"),
        String::new(),
        "| Entity | Owner | Owner doc |".to_owned(),
        "| --- | --- | --- |".to_owned(),
    ];
    for component in components_of_area(model, area) {
        for entity in &component.owns {
            lines.push(format!(
                "| {} | {} | {} |",
                cell(entity),
                code(&component.id),
                code_or_dash(&component.spec),
            ));
        }
    }
    lines.join("\n")
}

/// Architecture-map §6 component registry: one row per model component and subcomponent.
fn architecture_map_components_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        format!("Component registry rows from the model, one per component and subcomponent, sorted by id. {note}"),
        String::new(),
        "| Component | Parent | Hexagon | Stack | Orchestration ring | Status | Owns | Must not own | Owner doc |".to_owned(),
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |".to_owned(),
    ];
    for component in sorted_components(model) {
        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            code(&component.id),
            parent_cell(component),
            layering_cell(component, "hexagon"),
            layering_cell(component, "stack"),
            layering_cell(component, "orchestration-ring"),
            cell(&component.status),
            joined_cells(&component.owns),
            joined_cells(&component.must_not_own),
            code_or_dash(&component.spec),
        ));
    }
    lines.join("\n")
}

/// Boundary label of a contract row: the clause before the first ": ", else the full meaning.
fn contract_boundary(meaning: &str) -> &str {
    let meaning = meaning.trim();
    meaning.find(": ").map_or(meaning, |at| &meaning[..at])
}

/// Contract cell: the text after the first ": ", so the boundary is shown only once.
fn contract_meaning_cell(meaning: &str) -> &str {
    let meaning = meaning.trim();
    meaning
        .find(": ")
        .map_or(meaning, |at| meaning[at + 2..].trim())
}

/// Path cell: the model path as-is (backticked); an empty path stays an em dash.
fn contract_path_cell(path: Option<&str>) -> String {
    match path {
        Some(path) if !path.trim().is_empty() => code(path),
        _ => "—".to_owned(),
    }
}

/// Architecture-map §7 contract registry: one row per model contract, sorted by id.
fn architecture_map_contracts_body(model: &Model, note: &str) -> String {
    let mut lines = vec![
        format!("Contract registry rows from the model, one per contract, sorted by id. {note}"),
        String::new(),
        "| ID | Boundary | Contract | Provider | Consumers | Status | Path |".to_owned(),
        "| --- | --- | --- | --- | --- | --- | --- |".to_owned(),
    ];
    let mut contracts: Vec<_> = model.contracts.iter().collect();
    contracts.sort_by(|a, b| a.id.cmp(&b.id));
    for contract in contracts {
        let consumers: Vec<String> = contract
            .consumers
            .iter()
            .map(|consumer| cell(consumer))
            .filter(|consumer| !consumer.is_empty())
            .map(|consumer| code(&consumer))
            .collect();
        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            code(&contract.id),
            cell(contract_boundary(&contract.meaning)),
            cell(contract_meaning_cell(&contract.meaning)),
            code_or_dash(&contract.provider),
            join_or_dash(consumers, ", "),
            cell(&contract.status),
            contract_path_cell(contract.path.as_deref()),
        ));
    }
    lines.join("\n")
}

/// One sentence per rule kind, fixed in code: the model picks kinds, nothing interprets free-form rules.
fn rule_sentence(kind: &str) -> &'static str {
    match kind {
        "order-downward" => "A file depends only on a file of its own value or a later one in the order above; a call that runs upward is allowed only as a callback through a port, unless another rule of the same layering forbids the dependency.",
        "isolation" => "Code of the first value is shared and never depends on code of another value; code of two different other values never touches; code of any other value may depend on the shared first value.",
        "port-wiring" => "Code that is not infra does not import infra and calls it through a port declared on its own side; infra imports only the port it implements; entry is the only place that wires a port to an adapter.",
        _ => "",
    }
}

/// The first live components carrying `value` of `layering`, in model order.
fn representative_components<'a>(
    model: &'a Model,
    layering: &Layering,
    value: &str,
) -> Vec<&'a Component> {
    model
        .components
        .iter()
        .filter(|component| component.status == "live")
        .filter(|component| {
            component_layering_values(&model.layers, component)
                .get(&layering.id)
                .is_some_and(|actual| actual == value)
        })
        .take(REPRESENTATIVES)
        .collect()
}

fn layering_value_lines(model: &Model, layering: &Layering) -> Vec<String> {
    let mut lines = Vec::new();
    for value in &layering.values {
        let name = code(&value.name);
        let meaning = cell(&value.meaning);
        lines.push(format!("- {name}: {meaning}"));
        if !value.same_as.is_empty() {
            let targets: Vec<String> = value.same_as.iter().map(|item| code(item)).collect();
            lines.push(format!("  - Same meaning as {}.", targets.join(", ")));
        }
        if !value.distinct_from.is_empty() {
            let targets: Vec<String> = value.distinct_from.iter().map(|item| code(item)).collect();
            lines.push(format!("  - Distinct from {}.", targets.join(", ")));
        }
        for component in representative_components(model, layering, &value.name) {
            let id = code(&component.id);
            let summary = cell(&component.summary);
            lines.push(format!("  - {id}: {summary}"));
        }
    }
    lines
}

/// A Mermaid flowchart of the value order, top to bottom, with an edge per step only when the
/// layering ranks by `order-downward`.
fn layering_diagram_lines(layering: &Layering) -> Vec<String> {
    let mut lines = vec!["```mermaid".to_owned(), "flowchart TD".to_owned()];
    for (index, value) in layering.values.iter().enumerate() {
        lines.push(format!("  n{index}[\"{}\"]", cell(&value.name)));
    }
    if layering.rules.iter().any(|rule| rule == "order-downward") {
        for index in 1..layering.values.len() {
            lines.push(format!("  n{} --> n{index}", index - 1));
        }
    }
    lines.push("```".to_owned());
    lines
}

/// Architecture-map layerings: one section per layering of `layers.yaml`, written only from fixed
/// templates over the model's own sentences.
fn architecture_map_layerings_body(model: &Model, note: &str) -> String {
    let intro = format!("Layerings rendered from `layers.yaml`, one per layering. {note}");
    let mut lines = vec![intro];
    for layering in &model.layers.layerings {
        let heading = layering
            .questions
            .first()
            .map_or(layering.id.as_str(), String::as_str);
        lines.push(String::new());
        lines.push(format!("### {}", cell(heading)));
        lines.push(String::new());
        let id = code(&layering.id);
        let meaning = cell(&layering.meaning);
        lines.push(format!("Layering {id}. {meaning}"));
        lines.push(String::new());
        lines.extend(layering_diagram_lines(layering));
        lines.push(String::new());
        lines.extend(layering_value_lines(model, layering));
        lines.push(String::new());
        lines.push(format!("Distinct from: {}", cell(&layering.distinct_from)));
        for rule in &layering.rules {
            lines.push(String::new());
            lines.push(format!("Rule {}: {}", code(rule), rule_sentence(rule)));
        }
    }
    lines.join("\n")
}

struct ViewDefinition {
    view: &'static str,
    file: &'static str,
    required: bool,
    body: String,
}

/// Every view this renderer owns. `required` means the block must already be in the file, so a view cannot
/// silently stop being generated. A missing block on a view that is not required is simply not rendered yet.
fn view_definitions(model: &Model, note: &str) -> Vec<ViewDefinition> {
    let def = |view, file, body| ViewDefinition {
        view,
        file,
        required: true,
        body,
    };
    let boundary = "docs/platform/component-boundary.md";
    let readme = "docs/platform/README.md";
    let governance = "docs/platform/governance.md";
    let overview = "docs/platform/system-overview/spec.md";
    let observe = "docs/platform/observe/spec.md";
    let workflow = "docs/platform/workflow/spec.md";
    let map = "docs/platform/architecture-map.md";
    vec![
        def(
            "component-boundary",
            boundary,
            component_table_body(model, note),
        ),
        def("readme-owner-table", readme, owner_table_body(model, note)),
        def(
            "governance-holder-table",
            governance,
            governance_holder_body(model, note),
        ),
        def(
            "system-overview-area-map",
            overview,
            area_map_body(model, note),
        ),
        def(
            "system-overview-shared-entities",
            overview,
            shared_entities_body(model, note, None),
        ),
        def(
            "observe-shared-entities",
            observe,
            shared_entities_body(model, note, Some("observe")),
        ),
        def(
            "workflow-shared-entities",
            workflow,
            shared_entities_body(model, note, Some("workflow")),
        ),
        def(
            "architecture-map-components",
            map,
            architecture_map_components_body(model, note),
        ),
        def(
            "architecture-map-contracts",
            map,
            architecture_map_contracts_body(model, note),
        ),
        def(
            "architecture-map-layerings",
            map,
            architecture_map_layerings_body(model, note),
        ),
    ]
}

/// Byte span of a view's block, markers included, or `None` when either marker is missing.
fn span_of(text: &str, view: &str) -> Option<(usize, usize)> {
    let start = start_marker(view);
    let end = end_marker(view);
    let from = text.find(&start)?;
    let to = from + text[from..].find(&end)?;
    Some((from, to + end.len()))
}

fn replace_span(text: &str, span: (usize, usize), block: &str) -> String {
    format!("{}{block}{}", &text[..span.0], &text[span.1..])
}

/// One view computed against the model, without writing.
#[derive(Debug, Clone)]
pub struct ComputedView {
    pub view: String,
    pub file: String,
    pub file_path: PathBuf,
    pub required: bool,
    pub block: String,
    /// `false` means the file has no block for the view.
    pub present: bool,
    pub previous: String,
    /// The file with every present block of that file applied.
    pub next: String,
    /// This view's own block differs from disk.
    pub changed: bool,
    /// The file as a whole differs from disk.
    pub file_changed: bool,
}

/// Every view computed against the model, without writing. File content is read once per file: every view that
/// shares a file carries the same fully-applied `previous`/`next` pair.
pub fn compute_views(repo_root: &Path, model_dir: &Path) -> Result<Vec<ComputedView>, RenderError> {
    let model = Model::load_dir(model_dir)?;
    let defs = view_definitions(&model, &note_for(repo_root, model_dir));

    let mut previous_by_file: BTreeMap<&str, String> = BTreeMap::new();
    for def in &defs {
        if previous_by_file.contains_key(def.file) {
            continue;
        }
        let path = repo_root.join(def.file);
        let previous = if path.exists() {
            fs::read_to_string(&path).map_err(|error| io_error(&path, &error))?
        } else {
            String::new()
        };
        previous_by_file.insert(def.file, previous);
    }

    let mut next_by_file = previous_by_file.clone();
    for def in &defs {
        let previous = &previous_by_file[def.file];
        if span_of(previous, def.view).is_none() {
            continue;
        }
        let block = render_block(def.view, &def.body);
        let next = next_by_file.get_mut(def.file).expect("file state exists");
        if let Some(span) = span_of(next, def.view) {
            *next = replace_span(next, span, &block);
        }
    }

    Ok(defs
        .iter()
        .map(|def| {
            let previous = previous_by_file[def.file].clone();
            let block = render_block(def.view, &def.body);
            let span = span_of(&previous, def.view);
            let single_next = span.map_or_else(
                || previous.clone(),
                |span| replace_span(&previous, span, &block),
            );
            let next = next_by_file[def.file].clone();
            ComputedView {
                view: def.view.to_owned(),
                file: def.file.to_owned(),
                file_path: repo_root.join(def.file),
                required: def.required,
                block,
                present: span.is_some(),
                changed: span.is_some() && single_next != previous,
                file_changed: next != previous,
                previous,
                next,
            }
        })
        .collect())
}

/// A view whose block differs from the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub view: String,
    pub file: String,
    pub reason: String,
}

/// Views whose block differs from the tree. Writes nothing.
pub fn check_views(repo_root: &Path, model_dir: &Path) -> Result<Vec<Drift>, RenderError> {
    let mut drift = Vec::new();
    for view in compute_views(repo_root, model_dir)? {
        if !view.present {
            if view.required {
                drift.push(Drift {
                    reason: format!("no {} block", start_marker(&view.view)),
                    view: view.view,
                    file: view.file,
                });
            }
            continue;
        }
        if view.changed {
            drift.push(Drift {
                view: view.view,
                file: view.file,
                reason: "block differs from the model".to_owned(),
            });
        }
    }
    Ok(drift)
}

/// A view name with the file it lives in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewRef {
    pub view: String,
    pub file: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteReport {
    pub written: Vec<ViewRef>,
    pub skipped: Vec<ViewRef>,
}

/// Write mode: rewrite every present block in place, one write per file that changed.
pub fn write_views(repo_root: &Path, model_dir: &Path) -> Result<WriteReport, RenderError> {
    let views = compute_views(repo_root, model_dir)?;
    let mut report = WriteReport::default();
    let mut seen_files = BTreeSet::new();
    for view in &views {
        let view_ref = || ViewRef {
            view: view.view.clone(),
            file: view.file.clone(),
        };
        if !view.present {
            report.skipped.push(view_ref());
            continue;
        }
        if !seen_files.insert(view.file_path.clone()) || !view.file_changed {
            continue;
        }
        fs::write(&view.file_path, &view.next)
            .map_err(|error| io_error(&view.file_path, &error))?;
        for entry in &views {
            if entry.file_path == view.file_path && entry.present && entry.changed {
                report.written.push(ViewRef {
                    view: entry.view.clone(),
                    file: entry.file.clone(),
                });
            }
        }
    }
    Ok(report)
}

/// Parse a markdown table (header and rows) into cell rows. A separator row is dropped.
fn parse_table(markdown: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in markdown.split('\n') {
        if !line.starts_with('|') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        let cells: Vec<String> = parts[1..parts.len().saturating_sub(1).max(1)]
            .iter()
            .map(|part| part.trim().to_owned())
            .collect();
        if cells.is_empty() {
            continue;
        }
        let separator = cells.iter().all(|part| {
            let squeezed: String = part.chars().filter(|ch| !ch.is_whitespace()).collect();
            !squeezed.is_empty() && squeezed.chars().all(|ch| ch == '-')
        });
        if separator {
            continue;
        }
        rows.push(cells);
    }
    rows
}

/// The lines of `governance.md` under its holder-table heading, up to the next `## ` heading.
fn holder_section(governance: &str) -> String {
    let mut in_section = false;
    let mut lines: Vec<&str> = Vec::new();
    for line in governance.split('\n') {
        if in_section {
            if line.starts_with("## ") {
                break;
            }
            lines.push(line);
        } else if line.trim_end_matches('\r') == "## Decision scope to holder table" {
            in_section = true;
        }
    }
    lines.join("\n")
}

/// The holder-view preview report: the generated table and a row-by-row diff against `governance.md`.
pub fn build_holder_view_preview(
    repo_root: &Path,
    model_dir: &Path,
) -> Result<String, RenderError> {
    let model = Model::load_dir(model_dir)?;
    let generated_body = governance_holder_body(&model, &note_for(repo_root, model_dir));
    let governance_path = repo_root
        .join("docs")
        .join("platform")
        .join("governance.md");
    let governance =
        fs::read_to_string(&governance_path).map_err(|error| io_error(&governance_path, &error))?;
    let current_rows: Vec<Vec<String>> = parse_table(&holder_section(&governance))
        .into_iter()
        .skip(1)
        .collect();
    let generated_rows: Vec<Vec<String>> =
        parse_table(&generated_body).into_iter().skip(1).collect();
    let by_scope = |rows: Vec<Vec<String>>| -> BTreeMap<String, Vec<String>> {
        rows.into_iter().map(|row| (row[0].clone(), row)).collect()
    };
    let current_by_scope = by_scope(current_rows);
    let generated_by_scope = by_scope(generated_rows);
    let all_scopes: BTreeSet<&String> = current_by_scope
        .keys()
        .chain(generated_by_scope.keys())
        .collect();
    let narrative = |row: &Vec<String>| row.get(2).cloned().unwrap_or_default();
    let mut diff_lines = vec![
        "| Scope | Status | Current narrative home | Generated narrative home | Notes |".to_owned(),
        "| --- | --- | --- | --- | --- |".to_owned(),
    ];
    for scope in all_scopes {
        match (current_by_scope.get(scope), generated_by_scope.get(scope)) {
            (None, Some(generated)) => diff_lines.push(format!(
                "| {} | added | — | {} | present only in the generated view |",
                cell(scope),
                cell(&narrative(generated)),
            )),
            (Some(current), None) => diff_lines.push(format!(
                "| {} | missing | {} | — | present only in the hand-written table |",
                cell(scope),
                cell(&narrative(current)),
            )),
            (Some(current), Some(generated)) => {
                let notes: Vec<String> = (0..3)
                    .filter(|&i| {
                        current.get(i).map(String::as_str).unwrap_or("")
                            != generated.get(i).map(String::as_str).unwrap_or("")
                    })
                    .map(|i| format!("col{} differs", i + 1))
                    .collect();
                diff_lines.push(format!(
                    "| {} | {} | {} | {} | {} |",
                    cell(scope),
                    if notes.is_empty() { "same" } else { "changed" },
                    cell(&narrative(current)),
                    cell(&narrative(generated)),
                    if notes.is_empty() {
                        "—".to_owned()
                    } else {
                        notes.join("; ")
                    },
                ));
            }
            (None, None) => {}
        }
    }
    let mut out = vec![
        "# Holder view preview (component-authority)".to_owned(),
        String::new(),
        "DOCOS keeps the holder table shape (scope → holder file or directory) and wants this"
            .to_owned(),
        "generated view before the hand-written table in `docs/platform/governance.md` is replaced"
            .to_owned(),
        "(see `plans/261121-2109-component-authority/reports/docos-boundary-answer.md`)."
            .to_owned(),
        String::new(),
        "The render verb owns the `governance-holder-table` view with `required: true`, so"
            .to_owned(),
        "`fgos coding authority render --check` demands its markers once they are".to_owned(),
        "inserted and the block must match the model.".to_owned(),
        String::new(),
        "## Generated table".to_owned(),
        String::new(),
        generated_body,
        String::new(),
        "## Row-by-row diff against the hand-written table".to_owned(),
        String::new(),
    ];
    out.extend(diff_lines);
    out.push(String::new());
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Where the fixture repositories keep their model.
    const MODEL_DIR: &str = "packages/component-authority/model";

    const VIEW_FILES: [&str; 7] = [
        "docs/platform/component-boundary.md",
        "docs/platform/README.md",
        "docs/platform/governance.md",
        "docs/platform/system-overview/spec.md",
        "docs/platform/observe/spec.md",
        "docs/platform/workflow/spec.md",
        "docs/platform/architecture-map.md",
    ];

    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(root: &Path, rel: &str) -> String {
        fs::read_to_string(root.join(rel)).unwrap()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ca-render-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A temporary repository holding a small model and every document with placeholder blocks.
    fn seed(name: &str) -> PathBuf {
        let root = scratch(name);
        let model = format!("{MODEL_DIR}/");
        put(
            &root,
            &format!("{model}layers.yaml"),
            r#"layerings:
  - id: hexagon
    aliases: []
    questions:
      - Where does code sit?
    meaning: Ports and adapters.
    granularity: component with path exceptions
    distinctFrom: stack
    values:
      - name: kernel
        meaning: pure core
      - name: infra
        meaning: external adapters
    rules:
      - order-downward
      - port-wiring
    source: declared
  - id: stack
    aliases: []
    questions:
      - Which tier?
    meaning: Capability stack.
    granularity: component
    distinctFrom: hexagon
    values:
      - name: T0-native
        meaning: leaf
      - name: T9-surface
        meaning: surface
    rules:
      - order-downward
    source: declared
  - id: orchestration-ring
    aliases: []
    questions:
      - Which ring?
    meaning: Orchestration role.
    granularity: component
    distinctFrom: stack
    values:
      - name: none
        meaning: no ring role
    rules:
      - order-downward
    source: declared
  - id: domain-scope
    aliases: []
    questions:
      - Is the code shared or domain-private?
    meaning: Shared core versus one business domain.
    granularity: file path
    distinctFrom: stack
    values:
      - name: core
        meaning: shared platform code
      - name: domain
        meaning: code private to one domain
    rules:
      - isolation
    source: fromPaths
domains: []
coverage:
  roots:
    - packages/
  ignore: []
"#,
        );
        put(
            &root,
            &format!("{model}components.yaml"),
            r#"- id: demo
  canonical: demo
  aliases: []
  meaning: demo component
  summary: Provides a demo component for render tests.
  hexagon: kernel
  stack: T0-native
  orchestration-ring: none
  paths:
    - packages/demo/
  owns:
    - demo thing
  mustNotOwn:
    - other thing
  spec: docs/platform/demo/spec.md
  status: designed
- id: cross
  canonical: cross
  aliases: []
  meaning: cross-area component
  summary: Provides a cross-area component for render tests.
  hexagon: kernel
  stack: T0-native
  orchestration-ring: none
  paths:
    - packages/cross/
  owns:
    - cross thing
  mustNotOwn: []
  spec: docs/platform/component-boundary.md
  status: live
"#,
        );
        put(
            &root,
            &format!("{model}contracts.yaml"),
            r#"- id: CTR-DEMO
  canonical: CTR-DEMO
  aliases: []
  meaning: "demo boundary ↔ other: detail that must not appear as boundary"
  provider: demo
  consumers:
    - cross
  path: packages/demo/contracts/demo.v1.json
  evidence: []
  status: live
- id: CTR-PLANNED
  canonical: CTR-PLANNED
  aliases: []
  meaning: "planned side ↔ other side: no file yet"
  provider: cross
  consumers: []
  evidence: []
  status: planned
- id: CTR-NAMED-MISSING
  canonical: CTR-NAMED-MISSING
  aliases: []
  meaning: "named missing ↔ side: path printed even if absent"
  provider: cross
  consumers: []
  path: packages/missing/contracts/x.v1.json
  evidence: []
  status: planned
"#,
        );
        put(
            &root,
            &format!("{model}doors/one.yaml"),
            "job: j\nkind: door\nseverity: low\npatterns: []\nallowed:\n  - packages/demo/x\n",
        );
        put(&root, "packages/demo/contracts/demo.v1.json", "{}\n");
        let docs: [(&str, &[&str]); 7] = [
            (
                "docs/platform/component-boundary.md",
                &["component-boundary"],
            ),
            ("docs/platform/README.md", &["readme-owner-table"]),
            ("docs/platform/governance.md", &["governance-holder-table"]),
            (
                "docs/platform/system-overview/spec.md",
                &[
                    "system-overview-area-map",
                    "system-overview-shared-entities",
                ],
            ),
            (
                "docs/platform/observe/spec.md",
                &["observe-shared-entities"],
            ),
            (
                "docs/platform/workflow/spec.md",
                &["workflow-shared-entities"],
            ),
            (
                "docs/platform/architecture-map.md",
                &[
                    "architecture-map-components",
                    "architecture-map-contracts",
                    "architecture-map-layerings",
                ],
            ),
        ];
        for (rel, views) in docs {
            let body: Vec<String> = views
                .iter()
                .map(|view| format!("{}\nplaceholder\n{}", start_marker(view), end_marker(view)))
                .collect();
            put(&root, rel, &format!("# seed\n\n{}\n", body.join("\n\n")));
        }
        root
    }

    fn block_of(text: &str, view: &str) -> String {
        let (from, to) = span_of(text, view).expect("block present");
        text[from..to].to_owned()
    }

    #[test]
    fn a_hand_edited_generated_block_is_named_by_check() {
        let root = seed("hand-edit");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(check_views(&root, &root.join(MODEL_DIR))
            .unwrap()
            .is_empty());

        let path = "docs/platform/component-boundary.md";
        let before = read(&root, path);
        let start = format!("{}\n", start_marker("component-boundary"));
        let tampered = before.replace(&start, &format!("{start}HAND EDITED\n"));
        assert_ne!(tampered, before);
        put(&root, path, &tampered);

        let drift = check_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(
            drift.iter().any(|entry| entry.view == "component-boundary"),
            "{drift:?}"
        );
        // Check wrote nothing.
        assert_eq!(read(&root, path), tampered);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_required_view_whose_markers_are_removed_is_named_by_check() {
        let root = seed("markers-removed");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        put(
            &root,
            "docs/platform/README.md",
            "# seed\n\nno markers left\n",
        );
        let drift = check_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(
            drift.iter().any(|entry| entry.view == "readme-owner-table"
                && entry.reason.contains("readme-owner-table")
                && entry.reason.starts_with("no ")),
            "{drift:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn writing_twice_is_byte_identical() {
        let root = seed("twice");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let first: Vec<Vec<u8>> = VIEW_FILES
            .iter()
            .map(|rel| fs::read(root.join(rel)).unwrap())
            .collect();
        let again = write_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(again.written.is_empty(), "{again:?}");
        for (rel, before) in VIEW_FILES.iter().zip(first) {
            assert_eq!(
                fs::read(root.join(rel)).unwrap(),
                before,
                "{rel} changed on second write"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_area_map_lists_cross_area_components_under_cross_area() {
        let root = seed("area-map");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let text = read(&root, "docs/platform/system-overview/spec.md");
        assert!(text.contains("(cross-area)"), "{text}");
        assert!(text.contains("`cross`"), "{text}");
        assert!(text.contains("| Area | Components |"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_governance_holder_table_is_a_required_view_and_missing_markers_fail_check() {
        let root = seed("holder-required");
        let views = compute_views(&root, &root.join(MODEL_DIR)).unwrap();
        let holder = views
            .iter()
            .find(|view| view.view == "governance-holder-table")
            .expect("governance-holder-table view must be defined");
        assert!(holder.required);

        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(check_views(&root, &root.join(MODEL_DIR))
            .unwrap()
            .is_empty());
        put(
            &root,
            "docs/platform/governance.md",
            "# seed\n\nno markers\n",
        );
        let drift = check_views(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(
            drift
                .iter()
                .any(|entry| entry.view == "governance-holder-table"
                    && entry.reason.contains("governance-holder-table")
                    && entry.reason.starts_with("no ")),
            "{drift:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_holder_row_names_the_component_with_its_ascii_aliases_its_spec_and_its_decisions_home() {
        let root = seed("holder-decisions");
        put(
            &root,
            &format!("{MODEL_DIR}/components.yaml"),
            r#"- id: demo
  canonical: demo
  aliases:
    - demo-scope
    - phạm vi demo
  meaning: demo component
  summary: Provides a demo component for render tests.
  hexagon: kernel
  stack: T0-native
  orchestration-ring: none
  paths:
    - packages/demo/
  owns:
    - demo thing
  mustNotOwn: []
  spec: docs/platform/demo/spec.md
  decisions: docs/platform/demo/decisions/
  status: live
- id: plain
  canonical: plain
  aliases: []
  meaning: plain component
  summary: Provides a plain component for render tests.
  hexagon: kernel
  stack: T0-native
  orchestration-ring: none
  paths:
    - packages/plain/
  owns:
    - plain thing
  mustNotOwn: []
  spec: docs/platform/plain/spec.md
  status: live
- id: gone
  canonical: gone
  aliases: []
  meaning: retired component
  summary: Provides a retired component for render tests.
  hexagon: kernel
  stack: T0-native
  orchestration-ring: none
  paths:
    - packages/gone/
  owns:
    - gone thing
  mustNotOwn: []
  spec: docs/platform/gone/spec.md
  status: retired
"#,
        );
        put(&root, &format!("{MODEL_DIR}/contracts.yaml"), "[]\n");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let block = block_of(
            &read(&root, "docs/platform/governance.md"),
            "governance-holder-table",
        );
        assert!(
            block.contains("| demo<br>demo-scope | `docs/platform/demo/spec.md` | `docs/platform/demo/decisions/` |"),
            "{block}"
        );
        assert!(
            block.contains(
                "| plain | `docs/platform/plain/spec.md` | `docs/platform/plain/spec.md` |"
            ),
            "{block}"
        );
        assert!(
            !block.contains("gone"),
            "a retired component has no row: {block}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_model_loads_components_contracts_and_door_files_for_rendering() {
        let root = seed("model-load");
        let model = Model::load_dir(&root.join(MODEL_DIR)).unwrap();
        assert!(!model.components.is_empty());
        assert!(!model.contracts.is_empty());
        assert!(!model.doors.is_empty());
        // The component table counts the door whose allowed path sits under the component.
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let table = block_of(
            &read(&root, "docs/platform/component-boundary.md"),
            "component-boundary",
        );
        assert!(
            table.contains("| `demo` | — | kernel | T0-native | none | designed | demo thing | other thing | 1 |"),
            "{table}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_architecture_map_components_view_lists_component_rows_with_owns_columns() {
        let root = seed("map-components");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let text = read(&root, "docs/platform/architecture-map.md");
        assert!(text.contains(&start_marker("architecture-map-components")));
        assert!(text.contains(&end_marker("architecture-map-components")));
        assert!(text.contains(
            "| Component | Parent | Hexagon | Stack | Orchestration ring | Status | Owns | Must not own | Owner doc |"
        ));
        assert!(text.contains("| `demo` |"));
        assert!(text.contains("demo thing"));
        assert!(text.contains("other thing"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_architecture_map_contracts_view_prints_id_boundary_contract_provider_consumers_status_and_path(
    ) {
        let root = seed("map-contracts");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let body = block_of(
            &read(&root, "docs/platform/architecture-map.md"),
            "architecture-map-contracts",
        );
        assert!(
            body.contains("| ID | Boundary | Contract | Provider | Consumers | Status | Path |")
        );
        // Boundary before ": "; the Contract cell is only the text after it.
        assert!(
            body.contains("| `CTR-DEMO` | demo boundary ↔ other | detail that must not appear as boundary | `demo` | `cross` | live | `packages/demo/contracts/demo.v1.json` |"),
            "{body}"
        );
        // A planned row with no path prints an em dash.
        assert!(
            body.contains("| `CTR-PLANNED` | planned side ↔ other side | no file yet | `cross` | — | planned | — |"),
            "{body}"
        );
        // A named path prints as-is even when the file is absent.
        assert!(
            body.contains("| `CTR-NAMED-MISSING` | named missing ↔ side | path printed even if absent | `cross` | — | planned | `packages/missing/contracts/x.v1.json` |"),
            "{body}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_architecture_map_layerings_view_renders_each_layering_from_the_model() {
        let root = seed("map-layerings");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let body = block_of(
            &read(&root, "docs/platform/architecture-map.md"),
            "architecture-map-layerings",
        );
        // The heading is the question the layering answers.
        assert!(body.contains("### Where does code sit?"), "{body}");
        assert!(
            body.contains("Layering `hexagon`. Ports and adapters."),
            "{body}"
        );
        assert!(body.contains("flowchart TD"), "{body}");
        assert!(body.contains("- `kernel`: pure core"), "{body}");
        // Only live components stand as examples, each with its summary.
        assert!(
            body.contains("  - `cross`: Provides a cross-area component for render tests."),
            "{body}"
        );
        assert!(!body.contains("`demo`"), "{body}");
        assert!(body.contains("Distinct from: stack"), "{body}");
        assert!(
            body.contains("Rule `order-downward`: A file depends only"),
            "{body}"
        );
        // Each rule kind the model selects renders as its whole sentence, never a summary.
        assert!(
            body.contains(
                "Rule `port-wiring`: Code that is not infra does not import infra and calls it \
                 through a port declared on its own side; infra imports only the port it \
                 implements; entry is the only place that wires a port to an adapter."
            ),
            "{body}"
        );
        assert!(
            body.contains(
                "Rule `isolation`: Code of the first value is shared and never depends on code \
                 of another value; code of two different other values never touches; code of any \
                 other value may depend on the shared first value."
            ),
            "{body}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn every_view_carries_the_render_verb_note() {
        let root = seed("note");
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let text = read(&root, "docs/platform/component-boundary.md");
        assert!(
            text.contains("by `fgos coding authority render`; edit the model, never this block"),
            "{text}"
        );
        assert!(!text.contains("component-authority-render.mjs"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn text_outside_the_markers_is_never_touched() {
        let root = seed("outside");
        let path = "docs/platform/component-boundary.md";
        let seeded = read(&root, path);
        put(
            &root,
            path,
            &format!("author prose\n\n{seeded}\ntrailing prose\n"),
        );
        write_views(&root, &root.join(MODEL_DIR)).unwrap();
        let text = read(&root, path);
        assert!(text.starts_with("author prose\n\n# seed"), "{text}");
        assert!(text.ends_with("trailing prose\n"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_holder_preview_reports_each_scope_against_the_hand_written_table() {
        let root = seed("preview");
        put(
            &root,
            "docs/platform/governance.md",
            "# gov\n\n## Decision scope to holder table\n\n| Scope | Read first | Narrative |\n| --- | --- | --- |\n| old-scope | `a` | `docs/old/` |\n\n## Next\n",
        );
        let preview = build_holder_view_preview(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(
            preview.starts_with("# Holder view preview (component-authority)\n"),
            "{preview}"
        );
        assert!(preview.contains("| demo | added | — |"), "{preview}");
        assert!(
            preview.contains("| old-scope | missing | `docs/old/` | — |"),
            "{preview}"
        );
        assert!(preview.ends_with("\n"), "{preview}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_holder_preview_compares_a_short_hand_written_row_without_failing() {
        let root = seed("preview-short-row");
        put(
            &root,
            "docs/platform/governance.md",
            "# gov\n\n## Decision scope to holder table\n\n| Scope | Read first | Narrative |\n| --- | --- | --- |\n| demo |\n\n## Next\n",
        );
        let preview = build_holder_view_preview(&root, &root.join(MODEL_DIR)).unwrap();
        assert!(preview.contains("| demo | changed | "), "{preview}");
        assert!(preview.contains("col2 differs; col3 differs"), "{preview}");
        let _ = fs::remove_dir_all(&root);
    }
}
