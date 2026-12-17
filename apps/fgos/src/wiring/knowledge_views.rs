//! What is read off the knowledge registry and the docs tree: `knowledge status` (the registry's counts and lints),
//! `docs-index` (the end-user docs index) and `decision-index` (the decisions index). The rules are the
//! documentation crate's (`fgos_documentation::knowledge::{lints, enduser_index, decision_index}`); this module
//! gathers what they read: the registry and the captures of the project stream, the docs tree and its frontmatter
//! through the YAML door, what is committed at `HEAD`, the config, and the narrative holders of the component model,
//! which the coding pack answers (`fgos coding authority model`).

use fgos_distribution::skill_stamp::cut_frontmatter;
use fgos_documentation::knowledge::decision_index;
use fgos_documentation::knowledge::enduser_index::{self, EnumerateError};
use fgos_documentation::knowledge::lints::{self, Claim, Facts};
use fgos_documentation::knowledge::view::{Lifecycle, TopicStatus};
use fgos_host_runtime::{CategorisedRefusal, VerbAnswer};
use fgos_yaml_doc::Value as Yaml;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;

use super::knowledge::{answer, exists_at_head, validation, KnowledgeRequest, Registry};

const ENDUSER_INDEX: &str = "docs/enduser-docs-index.json";
const DECISION_INDEX: &str = "docs/decisions/index.md";
/// The migration inventory whose sources the conservation lint follows, where a project keeps one.
const INVENTORY: &str = "docs/history/compound-learn-artifact-registry/reports/inventory-data.json";
const TOPIC_MAX_DOCS: &str = "docRegistry.topicMaxDocs";

fn unexpected(detail: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::unexpected(detail)
}

/// The mapping a doc's frontmatter block holds (`None` without a block, or with an empty one), or why the YAML door
/// refuses it, worded as the door's rule and position.
fn frontmatter(content: &str, file: &str) -> Result<Option<Vec<(String, Yaml)>>, String> {
    let Some((source, _)) = cut_frontmatter(content) else {
        return Ok(None);
    };
    let at = |line: Option<u32>, column: Option<u32>| match (line, column) {
        (Some(line), Some(column)) => format!(" (line {line}, column {column})"),
        _ => String::new(),
    };
    let document = fgos_yaml_doc::parse(source.as_bytes(), fgos_yaml_doc::Profile::Tool, file)
        .map_err(|refusal| {
            format!(
                "{}{}",
                refusal.rule.replace('-', " "),
                at(refusal.line, refusal.column)
            )
        })?;
    match document.value() {
        Yaml::Null => Ok(None),
        Yaml::Map(entries) => Ok(Some(entries.clone())),
        _ => Err(format!("frontmatter not a mapping{}", at(Some(2), Some(1)))),
    }
}

fn field<'a>(meta: &'a [(String, Yaml)], key: &str) -> Option<&'a Yaml> {
    meta.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Every Markdown file under `dir`, as project-relative paths in path order. A linked directory is not entered.
fn markdown_under(root: &Path, dir: &str, out: &mut Vec<String>) -> std::io::Result<()> {
    let mut entries = match std::fs::read_dir(root.join(dir)) {
        Ok(entries) => entries.collect::<std::io::Result<Vec<_>>>()?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = format!("{dir}/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            markdown_under(root, &path, out)?;
        } else if path.ends_with(".md") && root.join(&path).is_file() {
            out.push(path);
        }
    }
    Ok(())
}

/// The `authoritative_for` claims of the docs tree, and the docs whose frontmatter the YAML door refuses.
fn docs_claims(root: &Path) -> Result<(Vec<Claim>, Vec<String>), CategorisedRefusal> {
    let mut files = Vec::new();
    markdown_under(root, "docs", &mut files)
        .map_err(|e| unexpected(format!("cannot read the docs tree: {e}")))?;
    let (mut claims, mut refused) = (Vec::new(), Vec::new());
    for path in files {
        let bytes = std::fs::read(root.join(&path))
            .map_err(|e| unexpected(format!("cannot read {path}: {e}")))?;
        let meta = match frontmatter(&String::from_utf8_lossy(&bytes), &path) {
            Ok(meta) => meta.unwrap_or_default(),
            Err(reason) => {
                refused.push(format!("{path}: {reason}"));
                continue;
            }
        };
        let subject = match field(&meta, "authoritative_for") {
            Some(Yaml::Seq(items)) => items.first(),
            other => other,
        };
        if let Some(Yaml::Str(subject)) = subject {
            if !subject.trim().is_empty() {
                claims.push(Claim {
                    path,
                    authoritative_for: subject.clone(),
                });
            }
        }
    }
    Ok((claims, refused))
}

/// The old path of each row of the migration inventory; a file that is absent, or no JSON array, holds none.
fn inventory_sources(root: &Path) -> Vec<String> {
    std::fs::read(root.join(INVENTORY))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<Value>>(&bytes).ok())
        .unwrap_or_default()
        .iter()
        .filter_map(|row| row.get("oldPath")?.as_str().map(str::to_owned))
        .collect()
}

fn topic_max_docs(root: &Path) -> Result<usize, CategorisedRefusal> {
    let value = fgos_config::provider::effective_value(root, TOPIC_MAX_DOCS)
        .map_err(|e| unexpected(format!("{TOPIC_MAX_DOCS}: {}: {}", e.reason, e.detail)))?;
    value
        .as_ref()
        .and_then(Value::as_u64)
        .filter(|max| *max >= 1)
        .and_then(|max| usize::try_from(max).ok())
        .ok_or_else(|| {
            unexpected(format!(
                "knowledge status needs {TOPIC_MAX_DOCS}, a positive integer; got {}",
                value.unwrap_or(Value::Null)
            ))
        })
}

/// `knowledge status`: how many topics and docs the registry holds in each state, and the lints' findings.
pub(super) fn status(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = &request.root;
    let registry = Registry::open(root)?;
    let (view, captures) = registry.read()?;
    let topics = |status: TopicStatus| view.topics.values().filter(|t| t.status == status).count();
    let mut docs = serde_json::Map::new();
    for lifecycle in Lifecycle::ALL {
        let count = view
            .docs
            .values()
            .filter(|d| d.doc_lifecycle == lifecycle)
            .count();
        docs.insert(lifecycle.as_str().to_owned(), json!(count));
    }
    let (claims, refused) = docs_claims(root)?;
    let capture_paths: Vec<String> = captures.into_iter().map(|(_, path)| path).collect();
    let inventory = inventory_sources(root);
    let committed = |path: &str| exists_at_head(registry.store(), path);
    let findings = lints::findings(
        &view,
        &Facts {
            now_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX)),
            topic_max_docs: topic_max_docs(root)?,
            parse_time: &fgos_host_runtime::civil_time::parse_rfc3339_millis,
            committed: root.join(".git").exists().then_some(&committed),
            on_disk: &|path| root.join(path).exists(),
            claims: &claims,
            refused: &refused,
            capture_paths: &capture_paths,
            inventory: &inventory,
        },
    );
    Ok(answer(json!({
        "topics": {
            "active": topics(TopicStatus::Active),
            "retired": topics(TopicStatus::Retired),
            "total": view.topics.len(),
        },
        "docs": docs,
        "totalDocs": view.docs.len(),
        "findings": findings,
    })))
}

/// The text of `relative` under `root`, or `None` when there is no such file.
fn read_existing(root: &Path, relative: &str) -> Result<Option<String>, CategorisedRefusal> {
    match std::fs::read(root.join(relative)) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(unexpected(format!("cannot read {relative}: {e}"))),
    }
}

fn write_generated(root: &Path, relative: &str, text: &str) -> Result<(), CategorisedRefusal> {
    let file = root.join(relative);
    let written = file
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&file, text));
    written.map_err(|e| unexpected(format!("cannot write {relative}: {e}")))
}

/// `docs-index`: regenerates the end-user docs index, written only when its content changed. The registry is read
/// before anything is written, so a store that cannot be read leaves the file as it was.
pub(super) fn docs_index(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = &request.root;
    let mode_of = |content: &str, path: &str| {
        Ok(frontmatter(content, path)?
            .as_deref()
            .and_then(|meta| field(meta, "mode"))
            .and_then(|mode| match mode {
                Yaml::Str(mode) => Some(mode.clone()),
                _ => None,
            }))
    };
    let docs = enduser_index::enumerate(root, &mode_of).map_err(|e| match e {
        EnumerateError::Refused(_) => validation(e.to_string()),
        EnumerateError::Io(detail) => unexpected(detail),
    })?;
    let previous = read_existing(root, ENDUSER_INDEX)?;
    let (view, captures) = Registry::open(root)?.read()?;
    let entries = enduser_index::build(&docs, &captures, &view);
    let next = enduser_index::render(&entries);
    if previous.as_deref() != Some(next.as_str()) {
        write_generated(root, ENDUSER_INDEX, &next)?;
    }
    Ok(answer(json!({
        "path": ENDUSER_INDEX,
        "count": entries.len(),
        "entries": entries,
    })))
}

/// The document that holds a decision scope's narrative today: the `decisions` home of the component the scope
/// names (by id, canonical name or alias), else its spec; for a scope the model does not list, the platform file
/// that carries its name. The model is the coding pack's answer; a release that ships no coding pack, or a project
/// with no model, lists no component.
fn narrative_holders(root: &Path) -> Result<impl Fn(&str) -> Option<String>, CategorisedRefusal> {
    let model = match crate::pack_exec::capture("coding", &["authority", "model"], None, root)
        .map_err(unexpected)?
    {
        Some(output) if output.status.success() => {
            let envelope: Value = serde_json::from_slice(&output.stdout)
                .map_err(|e| unexpected(format!("fgos coding authority model: {e}")))?;
            envelope["data"].clone()
        }
        Some(output) => {
            return Err(unexpected(format!(
                "fgos coding authority model: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
        None => Value::Null,
    };
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut homes: HashMap<String, String> = HashMap::new();
    for component in model["components"].as_array().into_iter().flatten() {
        let home = component
            .get("decisions")
            .and_then(Value::as_str)
            .map_or_else(|| text(&component["spec"]), str::to_owned);
        if home.is_empty() {
            continue;
        }
        let names = [text(&component["id"]), text(&component["canonical"])]
            .into_iter()
            .chain(
                component["aliases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(text),
            );
        for name in names.filter(|name| !name.is_empty()) {
            homes.insert(name, home.clone());
        }
    }
    let root = root.to_owned();
    Ok(move |scope: &str| {
        homes.get(scope).cloned().or_else(|| {
            [
                format!("docs/platform/{scope}.md"),
                format!("docs/platform/{scope}/spec.md"),
            ]
            .into_iter()
            .find(|candidate| root.join(candidate).exists())
        })
    })
}

/// `decision-index [--check]`: regenerates the decisions index from the rows the file holds, written only when
/// its content changed. `--check` writes nothing and refuses when a regenerate would change the file.
pub(super) fn decision_index(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = &request.root;
    let previous = read_existing(root, DECISION_INDEX)?;
    let holder_for = narrative_holders(root)?;
    let body = decision_index::render(previous.as_deref().unwrap_or_default(), &holder_for);
    // The index is an explanation doc, and generated.
    let meta = vec![
        ("type".to_owned(), Yaml::Str("explanation".to_owned())),
        ("title".to_owned(), Yaml::Str("Decisions index".to_owned())),
        ("generated".to_owned(), Yaml::Bool(true)),
    ];
    let next = fgos_yaml_doc::write_frontmatter(meta, &body, DECISION_INDEX)
        .map_err(|refusal| validation(format!("{DECISION_INDEX} cannot be written: {refusal}")))?;
    let changed = previous.as_deref() != Some(next.as_str());
    if request.flag("check").is_some_and(|check| check.truthy()) {
        if changed {
            return Err(validation(format!(
                "{DECISION_INDEX} is stale (regenerating would change the content) -- run \"fgos decision-index\" (no --check) to refresh."
            )));
        }
    } else if changed {
        write_generated(root, DECISION_INDEX, &next)?;
    }
    Ok(answer(json!({
        "path": DECISION_INDEX,
        "changed": changed,
    })))
}
