//! Portfolio item contract, check and generated index (D-ADR0082, phase 2).
//!
//! Provides frontmatter schema validation, citation integrity checks, index generation,
//! and native item creation/editing for the portfolio data model.

use std::borrow::Cow;
use std::ffi::OsString;
use std::fs;
use std::future::Future;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::pin::Pin;

use fgos_agent_context_engine::store::{
    nearest_done, nearest_rows, EmbedderChoice, RowFile, StoreHome,
};
use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_identity::mint::{random, RandomKind};
use fgos_questions::caller::CallerSource;
use fgos_work_item::model::text::{section_text, unclosed_fence, Section};
use fgos_work_item::model::value::{Fact as ValueFact, ValueFacts};
use fgos_yaml_doc::{parse, Profile, Value};
use question_ports::IdentityCaller;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const ITEM_STATUSES: &[&str] = &[
    "proposed",
    "parked",
    "in-flight",
    "done",
    "delivered",
    "dropped",
    "wontfix",
];

/// Whether a row file may show `status`: a row status, or a layer-a status of the platform vocabulary. The store
/// renders a row with the layer-b name it was set to (`fgos backlog set --status todo` shows `status: todo`); a
/// domain with no layer b uses the layer-a names as b, and the coding domain's layer b declares them too.
pub fn is_row_status(status: &str) -> bool {
    ITEM_STATUSES.contains(&status)
        || fgos_work_item::model::vocabulary::vocabulary()
            .layer_a_statuses
            .contains_key(status)
}

/// The priorities a backlog row may hold: none or the owner's `P0`. P1-P3 are retired (VO-D10); a file written before
/// that still names one and reads as none.
pub const ITEM_PRIORITIES: &[&str] = &["", "P0"];
const RETIRED_PRIORITIES: &[&str] = &["P1", "P2", "P3"];
pub const ITEM_BODY_SECTIONS: &[&str] = &["Why", "Done when", "Notes"];

pub const DISCUSSION_STATUSES: &[&str] = &["open", "paused", "settled"];
pub const PLAN_STATUSES: &[&str] = &["draft", "ready", "running", "done", "withdrawn"];

/// Errors and refusals during portfolio operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PortfolioRefusal {
    #[error("frontmatter-missing: {0}")]
    FrontmatterMissing(String),
    #[error("frontmatter-invalid: {0}")]
    FrontmatterInvalid(String),
    #[error("key-missing: {0}")]
    KeyMissing(String),
    #[error("id-invalid: {0}")]
    InvalidId(String),
    #[error("status-unknown: {0}")]
    StatusUnknown(String),
    #[error("priority-unknown: {0}")]
    PriorityUnknown(String),
    #[error("priority-retired: {0}")]
    PriorityRetired(String),
    #[error("body-section-missing: {0}")]
    BodySectionMissing(String),
    #[error("item-not-found: {0}")]
    ItemNotFound(String),
    #[error("duplicate-id: {0}")]
    DuplicateId(String),
    #[error("io-error: {0}")]
    IoError(String),
}

impl From<io::Error> for PortfolioRefusal {
    fn from(err: io::Error) -> Self {
        PortfolioRefusal::IoError(err.to_string())
    }
}

/// The default `area` label of a row that names none. `area` is a free label; for a code row the coding pack's
/// `fgos coding authority locate "<sentence>"` suggests a component.
pub const UNPLACED_AREA: &str = "unplaced";

/// A parsed backlog item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogItem {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub area: String,
    pub created: String,
    /// Who opened the row (role and handle), when the file records it.
    pub created_by: Option<String>,
    pub filename: String,
    pub rel_path: PathBuf,
    pub why: String,
    pub done_when: String,
    pub notes: String,
}

/// A parsed discussion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discussion {
    pub id: String,
    pub title: String,
    pub status: String,
    pub source: Vec<String>,
    pub created: String,
    pub dir: String,
    pub rel_path: PathBuf,
}

/// A plan reference for portfolio checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanRef {
    pub dir: String,
    pub title: String,
    pub status: String,
    pub source: Vec<String>,
    pub rel_path: PathBuf,
}

/// Report produced by portfolio check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PortfolioReport {
    pub ok: bool,
    pub errors: Vec<String>,
    /// The backlog items among `errors` that name one, each with the rule it broke.
    pub refused_items: Vec<fgos_supervision::portfolio::RefusedItem>,
    pub warnings: Vec<String>,
    pub items: Vec<BacklogItem>,
    pub discussions: Vec<Discussion>,
    pub plans: Vec<PlanRef>,
}

/// Options for portfolio check.
#[derive(Debug, Clone)]
pub struct CheckOptions {
    pub strict: bool,
    pub check_index: bool,
    pub new_files: Vec<PathBuf>,
    /// The ids of the rows the record holds: a citation of one is known even when no file shows the row.
    pub recorded: std::collections::BTreeSet<String>,
}

impl Default for CheckOptions {
    fn default() -> Self {
        Self {
            strict: false,
            check_index: true,
            new_files: Vec::new(),
            recorded: Default::default(),
        }
    }
}

/// Request to create a new backlog item.
#[derive(Debug, Clone)]
pub struct CreateItemRequest {
    pub id: Option<String>,
    pub slug: Option<String>,
    pub title: String,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub area: Option<String>,
    /// The creation date (`YYYY-MM-DD`); the caller always names it, there is no fixed default.
    pub created: String,
    pub created_by: Option<String>,
    pub why: Option<String>,
    pub done_when: Option<String>,
    pub notes: Option<String>,
}

/// Result of creating an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemResult {
    pub id: String,
    pub filename: String,
    pub rel_path: PathBuf,
    pub full_path: PathBuf,
    pub content: String,
}

/// Validates a freshly minted backlog id: `p-<10 base32>`. New items and new files must carry this shape, which only
/// the mint door produces.
pub fn is_valid_backlog_id(id: &str) -> bool {
    id.len() == 12
        && id.starts_with("p-")
        && id[2..].chars().all(|c| matches!(c, 'a'..='z' | '2'..='7'))
}

/// A source entry that names a backlog item, well formed or not: anything starting `p-` (so a malformed `p-abc` is
/// reported as an unknown source) or a pre-minting id shape.
fn names_backlog_item(src: &str) -> bool {
    src.starts_with("p-") || is_legacy_backlog_id(src)
}

/// Validates the id of an item that already exists: the minted shape, or one of the shapes rows carried before
/// minting (`p-<8 hex>`, `STR<n>`, `wf-<words>`), which keep their ids. Accepted only when reading existing files.
pub fn is_legacy_backlog_id(id: &str) -> bool {
    let hex = id.len() == 10
        && id.starts_with("p-")
        && id[2..].chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
    let str_row =
        id.len() > 3 && id.starts_with("STR") && id[3..].chars().all(|c| c.is_ascii_alphanumeric());
    let wf_row = id.len() > 3
        && id.starts_with("wf-")
        && id[3..]
            .chars()
            .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '-'));
    is_valid_backlog_id(id) || hex || str_row || wf_row
}

/// Validates whether an id matches `ds-<10 base32>`.
pub fn is_valid_discussion_id(id: &str) -> bool {
    id.starts_with("ds-")
        && id.len() == 13
        && id[3..].chars().all(|c| matches!(c, 'a'..='z' | '2'..='7'))
}

/// Splits the leading `---` frontmatter block from body text.
pub fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    fgos_work_item::render::split(text).map(|parts| (parts.front, parts.body))
}

/// Checks whether markdown body contains the required section headings.
pub fn check_body_sections(body: &str) -> Vec<&'static str> {
    let mut missing = Vec::new();
    let lines: Vec<&str> = body.lines().collect();
    let headings: Vec<&str> = lines
        .into_iter()
        .filter(|l| {
            let trimmed = l.trim_start();
            trimmed.starts_with('#')
        })
        .collect();

    for &section in ITEM_BODY_SECTIONS {
        let found = headings.iter().any(|h| {
            let s = h.trim_start_matches('#').trim();
            s.eq_ignore_ascii_case(section)
        });
        if !found {
            missing.push(section);
        }
    }
    missing
}

/// A repository-relative path as git and the portfolio files spell it: names joined by `/` on every platform.
fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Reads a backlog item file through the work-item crate's frontmatter reader and holds it to the door's
/// contract: id shape, status and priority vocabulary, required keys and body sections.
pub fn read_backlog_item(rel_path: &Path, text: &str) -> Result<BacklogItem, PortfolioRefusal> {
    use fgos_work_item::render::{item_fields_of_text, prose_of, Field};
    let path_str = slashed(rel_path);
    let body = prose_of(text)
        .map_err(|_| PortfolioRefusal::FrontmatterMissing(format!("{path_str}: no frontmatter")))?;
    // The strict parse is the validity check: a duplicate key, a junk line or a broken value is refused here, then
    // the fields are read from the crate.
    let (front, _) = split_frontmatter(text).ok_or_else(|| {
        PortfolioRefusal::FrontmatterMissing(format!("{path_str}: no frontmatter"))
    })?;
    let strict = parse(front.as_bytes(), Profile::Tool, &path_str)
        .map_err(|e| PortfolioRefusal::FrontmatterInvalid(format!("{path_str}: {e:?}")))?;
    if !matches!(strict.value(), Value::Map(_)) {
        return Err(PortfolioRefusal::FrontmatterInvalid(format!(
            "{path_str}: frontmatter is not a mapping"
        )));
    }
    let fields = item_fields_of_text(text)
        .map_err(|e| PortfolioRefusal::FrontmatterInvalid(format!("{path_str}: {e}")))?;
    let scalar = |key: &str| {
        fields.get(key).and_then(|field| match field {
            Field::Str(s) => Some(s.clone()),
            Field::Int(i) => Some(i.to_string()),
            Field::Bool(b) => Some(b.to_string()),
            _ => None,
        })
    };

    let id = scalar("id").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'id'"))
    })?;
    if !is_legacy_backlog_id(&id) {
        return Err(PortfolioRefusal::InvalidId(format!(
            "{path_str}: invalid backlog id '{id}'"
        )));
    }

    let title = scalar("title").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'title'"))
    })?;
    if title.trim().is_empty() {
        return Err(PortfolioRefusal::KeyMissing(format!(
            "{path_str}: title is empty"
        )));
    }

    let status = scalar("status").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'status'"))
    })?;
    if !is_row_status(&status) {
        return Err(PortfolioRefusal::StatusUnknown(format!(
            "{path_str}: unknown status '{status}'"
        )));
    }

    // No priority line is none; a file written before P1-P3 were retired still names one and reads as none.
    let priority = scalar("priority").unwrap_or_default();
    if !ITEM_PRIORITIES.contains(&priority.as_str())
        && !RETIRED_PRIORITIES.contains(&priority.as_str())
    {
        return Err(PortfolioRefusal::PriorityUnknown(format!(
            "{path_str}: unknown priority '{priority}'"
        )));
    }
    let priority = fgos_work_item::model::item::held_priority(&priority);

    let area = scalar("area").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'area'"))
    })?;
    let created = scalar("created").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'created'"))
    })?;

    let missing = check_body_sections(body);
    if !missing.is_empty() {
        return Err(PortfolioRefusal::BodySectionMissing(format!(
            "{path_str}: missing required section(s): {}",
            missing.join(", ")
        )));
    }

    // Extract section texts
    let (mut why, mut done_when, mut notes) = (Vec::new(), Vec::new(), Vec::new());
    let mut current: Option<&mut Vec<String>> = None;
    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            let h = trimmed.trim_start_matches('#').trim();
            if h.eq_ignore_ascii_case("why") {
                current = Some(&mut why);
                continue;
            } else if h.eq_ignore_ascii_case("done when") {
                current = Some(&mut done_when);
                continue;
            } else if h.eq_ignore_ascii_case("notes") {
                current = Some(&mut notes);
                continue;
            } else {
                current = None;
            }
        } else if let Some(target) = current.as_mut() {
            target.push(line.to_string());
        }
    }

    let filename = rel_path
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_default();

    Ok(BacklogItem {
        id,
        title,
        status,
        priority,
        area,
        created,
        created_by: scalar("createdBy").filter(|by| !by.trim().is_empty()),
        filename,
        rel_path: rel_path.to_path_buf(),
        why: why.join("\n").trim().to_string(),
        done_when: done_when.join("\n").trim().to_string(),
        notes: notes.join("\n").trim().to_string(),
    })
}

/// Parses a discussion markdown file.
pub fn parse_discussion(rel_path: &Path, text: &str) -> Result<Discussion, PortfolioRefusal> {
    let path_str = slashed(rel_path);
    let (front, _) = split_frontmatter(text).ok_or_else(|| {
        PortfolioRefusal::FrontmatterMissing(format!("{path_str}: no frontmatter"))
    })?;

    let doc = parse(front.as_bytes(), Profile::Tool, &path_str)
        .map_err(|e| PortfolioRefusal::FrontmatterInvalid(format!("{path_str}: {e:?}")))?;

    let Value::Map(entries) = doc.value() else {
        return Err(PortfolioRefusal::FrontmatterInvalid(format!(
            "{path_str}: frontmatter is not a mapping"
        )));
    };

    let get = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let scalar = |key: &str| match get(key) {
        Some(Value::Str(s)) => Some(s.clone()),
        Some(Value::Int(i)) => Some(i.to_string()),
        Some(Value::Float(f)) => Some(f.to_string()),
        Some(Value::Bool(b)) => Some(b.to_string()),
        _ => None,
    };

    let id = scalar("id").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'id'"))
    })?;
    if !is_valid_discussion_id(&id) {
        return Err(PortfolioRefusal::InvalidId(format!(
            "{path_str}: invalid discussion id '{id}'"
        )));
    }

    let title = scalar("title").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'title'"))
    })?;
    let status = scalar("status").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'status'"))
    })?;
    if !DISCUSSION_STATUSES.contains(&status.as_str()) {
        return Err(PortfolioRefusal::StatusUnknown(format!(
            "{path_str}: unknown discussion status '{status}'"
        )));
    }

    let source = match get("source") {
        Some(Value::Seq(items)) => {
            let mut list = Vec::new();
            for item in items {
                match item {
                    Value::Str(s) => list.push(s.clone()),
                    _ => {
                        return Err(PortfolioRefusal::FrontmatterInvalid(format!(
                            "{path_str}: source entry is not a string"
                        )))
                    }
                }
            }
            list
        }
        _ => {
            return Err(PortfolioRefusal::KeyMissing(format!(
                "{path_str}: 'source' must be a sequence of backlog ids"
            )))
        }
    };

    let created = scalar("created").ok_or_else(|| {
        PortfolioRefusal::KeyMissing(format!("{path_str}: missing required key 'created'"))
    })?;

    let dir = rel_path
        .parent()
        .and_then(|p| p.file_name())
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_default();

    Ok(Discussion {
        id,
        title,
        status,
        source,
        created,
        dir,
        rel_path: rel_path.to_path_buf(),
    })
}

/// Converts a string title into a kebab-case slug.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "item".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Borrowed field values of a backlog item to render.
pub struct BacklogItemFields<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub status: &'a str,
    pub priority: &'a str,
    pub area: &'a str,
    pub created: &'a str,
    pub why: &'a str,
    pub done_when: &'a str,
    pub notes: &'a str,
}

/// Formats a backlog item with YAML frontmatter and no recorded author.
pub fn format_backlog_item(item: &BacklogItemFields) -> Result<String, PortfolioRefusal> {
    render_backlog_item(item, None)
}

/// The work-item crate's record for the fields a backlog file carries: the one shape both the item file and the
/// index render from. The file's status is shown as is, whichever layer names it.
fn crate_item(
    id: &str,
    title: &str,
    status: &str,
    priority: &str,
    area: &str,
    created: &str,
    created_by: Option<&str>,
) -> fgos_work_item::model::item::Item {
    fgos_work_item::model::item::Item {
        id: id.to_owned(),
        title: title.to_owned(),
        domain: fgos_work_item::render::DEFAULT_DOMAIN.to_owned(),
        work_type: fgos_work_item::render::DEFAULT_WORK_TYPE.to_owned(),
        priority: priority.to_owned(),
        area: area.to_owned(),
        status: status.to_owned(),
        status_b: None,
        status_c: None,
        status_category: String::new(),
        reason: None,
        stage: None,
        step: None,
        workflow: None,
        workflow_digest: None,
        goal: None,
        goal_rank: None,
        strategic_theme: None,
        reviewed: None,
        active: None,
        ceiling: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        links: fgos_work_item::model::event::Links::default(),
        origin: None,
        created: created.to_owned(),
        created_by: created_by.map(str::to_owned),
        imported_blob: None,
        value: Default::default(),
        host: None,
        prefer_host: None,
        intent: None,
    }
}

/// Formats a backlog item file through the work-item crate's render; `created_by` (role and handle of whoever
/// opened the row) is written as `createdBy` when given.
fn render_backlog_item(
    item: &BacklogItemFields,
    created_by: Option<&str>,
) -> Result<String, PortfolioRefusal> {
    let BacklogItemFields {
        id,
        title,
        status,
        priority,
        area,
        created,
        why,
        done_when,
        notes,
    } = *item;
    if !is_legacy_backlog_id(id) {
        return Err(PortfolioRefusal::InvalidId(format!(
            "invalid backlog id '{id}'"
        )));
    }
    if !ITEM_STATUSES.contains(&status) {
        return Err(PortfolioRefusal::StatusUnknown(format!(
            "unknown status '{status}'"
        )));
    }
    if !ITEM_PRIORITIES.contains(&priority) && !RETIRED_PRIORITIES.contains(&priority) {
        return Err(PortfolioRefusal::PriorityUnknown(format!(
            "unknown priority '{priority}'"
        )));
    }

    let section = |text: &str| {
        if text.trim().is_empty() {
            "..."
        } else {
            text.trim()
        }
        .to_owned()
    };
    let prose = format!(
        "\n# Why\n\n{}\n\n# Done when\n\n{}\n\n# Notes\n\n{}\n",
        section(why),
        section(done_when),
        section(notes)
    );
    let mut view = fgos_work_item::model::view::View::default();
    view.items.insert(
        id.to_owned(),
        crate_item(
            id,
            title,
            status,
            &fgos_work_item::model::item::held_priority(priority),
            area,
            created,
            created_by,
        ),
    );
    fgos_work_item::render::render_item(&view, id, &prose)
        .map(|rendered| rendered.text)
        .map_err(|e| PortfolioRefusal::FrontmatterInvalid(format!("{e:?}")))
}

/// Safely creates a new backlog item file. The verbs record a row without writing it (`render_new_item`); this writer
/// is for a caller that wants the file itself, and `tests/portfolio_check.rs` proves it.
#[allow(dead_code)]
pub fn create_item(
    repo_root: &Path,
    req: &CreateItemRequest,
) -> Result<ItemResult, PortfolioRefusal> {
    let item = render_new_item(repo_root, req)?;
    let full_dir = repo_root.join("plans").join("backlog");
    fs::create_dir_all(&full_dir)?;
    let tmp_path = full_dir.join(format!(".tmp-{}-{}.tmp", item.id, std::process::id()));
    fs::write(&tmp_path, &item.content)?;
    fs::rename(&tmp_path, &item.full_path)?;
    Ok(item)
}

/// Mints the id and renders the file of a new backlog item without writing anything; refuses a path that is taken.
pub fn render_new_item(
    repo_root: &Path,
    req: &CreateItemRequest,
) -> Result<ItemResult, PortfolioRefusal> {
    let id = match &req.id {
        Some(id) if is_valid_backlog_id(id) => id.clone(),
        Some(id) => {
            return Err(PortfolioRefusal::InvalidId(format!(
            "invalid backlog id '{id}': a new item takes a minted id (fgos identity mint backlog)"
        )))
        }
        None => random(RandomKind::Backlog)?,
    };

    let slug = match &req.slug {
        Some(s) => s.clone(),
        None => slugify(&req.title),
    };

    let filename = format!("{id}-{slug}.md");
    let rel_path = PathBuf::from("plans").join("backlog").join(&filename);
    let full_path = repo_root.join(&rel_path);

    if full_path.exists() {
        return Err(PortfolioRefusal::IoError(format!(
            "file already exists: {}",
            rel_path.display()
        )));
    }

    let status = req.status.as_deref().unwrap_or("proposed");
    let priority = req.priority.as_deref().unwrap_or_default();
    let area = req.area.as_deref().unwrap_or(UNPLACED_AREA);
    let created = req.created.as_str();
    let why = req.why.as_deref().unwrap_or("...");
    let done_when = req.done_when.as_deref().unwrap_or("...");
    let notes = req.notes.as_deref().unwrap_or("...");

    let content = render_backlog_item(
        &BacklogItemFields {
            id: &id,
            title: &req.title,
            status,
            priority,
            area,
            created,
            why,
            done_when,
            notes,
        },
        req.created_by.as_deref(),
    )?;

    Ok(ItemResult {
        id,
        filename,
        rel_path,
        full_path,
        content,
    })
}

/// Why a backlog index could not be generated for a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitIndexError {
    /// The portfolio could not be read.
    Unreadable(String),
    /// The items that count have errors or a duplicate id: the messages joined by `; `, and the items that name
    /// one with the rule each broke.
    Invalid {
        detail: String,
        items: Vec<fgos_supervision::portfolio::RefusedItem>,
    },
}

/// The `plans/backlog.md` text for a commit: the items Git tracks (`tracked`, repo-relative item paths)
/// plus the ones being committed (`committing`, any repo-relative paths), never a stray file of the
/// working tree. A report error about an item file the index leaves out is not this commit's to refuse;
/// any other error, or a duplicate id among the items that count, is `Invalid`.
pub fn generate_backlog_index_for_commit(
    root: &Path,
    tracked: &std::collections::HashSet<String>,
    committing: &[String],
    lens: &IndexLens<'_>,
) -> Result<String, CommitIndexError> {
    let report = check_portfolio(
        root,
        &CheckOptions {
            check_index: false,
            recorded: lens.store.items.keys().cloned().collect(),
            ..CheckOptions::default()
        },
    )
    .map_err(|e| CommitIndexError::Unreadable(e.to_string()))?;
    let counts = |rel: &Path| {
        let rel = slashed(rel);
        tracked.contains(rel.as_str()) || committing.iter().any(|c| c.as_str() == rel)
    };
    let items: Vec<_> = report
        .items
        .iter()
        .filter(|it| counts(&it.rel_path))
        .cloned()
        .collect();
    let mut errors: Vec<String> = report
        .errors
        .iter()
        .filter(|e| {
            let ignored = ["plans/backlog/", "plans/backlog-archive/"]
                .iter()
                .any(|dir| {
                    e.strip_prefix(dir)
                        .and_then(|rest| rest.split_once(": "))
                        .is_some_and(|(name, _)| !counts(Path::new(dir).join(name).as_path()))
                });
            !ignored
        })
        .cloned()
        .collect();
    let mut refused: Vec<_> = report.refused_items.clone();
    let mut seen = std::collections::HashSet::new();
    for it in &items {
        if !seen.insert(it.id.as_str()) {
            refused.push(fgos_supervision::portfolio::RefusedItem {
                item: it.id.clone(),
                rule: "duplicate-id".to_owned(),
            });
            errors.push(format!(
                "duplicate-id: backlog id '{}' is used twice",
                it.id
            ));
        }
    }
    if !errors.is_empty() {
        return Err(CommitIndexError::Invalid {
            detail: errors.join("; "),
            items: refused,
        });
    }
    generate_backlog_index(&items, &report.discussions, &report.plans, lens).map_err(|e| {
        CommitIndexError::Invalid {
            detail: e.to_string(),
            items: Vec::new(),
        }
    })
}

/// How a plan `source` entry reads to the land door: the one place the id shapes are decided.
pub fn classify_backlog_ref(src: &str) -> fgos_supervision::portfolio::BacklogRef {
    use fgos_supervision::portfolio::BacklogRef;
    if is_valid_backlog_id(src) {
        BacklogRef::Minted
    } else if is_legacy_backlog_id(src) {
        BacklogRef::Legacy
    } else if names_backlog_item(src) {
        BacklogRef::Invalid
    } else {
        BacklogRef::NotBacklog
    }
}

/// The file name when `path` is a backlog item path, `plans/backlog/<name>.md` or, once archived,
/// `plans/backlog-archive/<name>.md`, one level beneath the directory.
pub(super) fn backlog_item_name(path: &str) -> Option<&str> {
    ["plans/backlog/", "plans/backlog-archive/"]
        .iter()
        .find_map(|dir| path.strip_prefix(dir))
        .filter(|name| name.ends_with(".md") && !name.contains('/'))
}

/// The row id the file name of the item path `path` starts with, as `holds` knows it: the longest prefix up to a `-`.
pub(super) fn row_id_of_name(path: &str, holds: impl Fn(&str) -> bool) -> Option<&str> {
    let name = backlog_item_name(path)?.strip_suffix(".md")?;
    std::iter::once(name.len())
        .chain(name.rmatch_indices('-').map(|(at, _)| at))
        .map(|end| &name[..end])
        .find(|id| holds(id))
}

/// The backlog item paths the index of the checkout `repo` tracks, read through the Git door; the
/// `tracked` argument of `generate_backlog_index_for_commit`. The error is the Git door's cause.
pub(super) fn tracked_item_paths(
    driver: &fgos_git::GitDriver,
    repo: &fgos_git::RepoHandle,
) -> Result<std::collections::HashSet<String>, String> {
    let tracked = driver.all_tracked_paths(repo).map_err(|e| e.cause)?;
    Ok(tracked
        .iter()
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| backlog_item_name(p).is_some())
        .map(str::to_owned)
        .collect())
}

/// Prefix of the index builder's detail when a committed row itself is invalid (a duplicate id, a bad field).
const INDEX_ITEM_INVALID: &str = "item-invalid: ";
/// Prefix of the index builder's detail when the items could not be read.
const INDEX_UNREADABLE: &str = "index-unreadable: ";

/// The backlog index a land commits: the one generator every index write uses, over the items Git
/// tracks plus the paths being committed, refusing on errors.
pub(super) fn backlog_index(
    driver: &fgos_git::GitDriver,
    repo: &fgos_git::RepoHandle,
    root: &Path,
    committing: &[String],
    lens: &IndexLens<'_>,
) -> Result<String, fgos_supervision::portfolio::IndexError> {
    use fgos_supervision::portfolio::IndexError;
    let tracked = tracked_item_paths(driver, repo)
        .map_err(|cause| IndexError::from(format!("write-status-unreadable: {cause}")))?;
    generate_backlog_index_for_commit(root, &tracked, committing, lens).map_err(|why| match why {
        CommitIndexError::Unreadable(why) => IndexError::from(format!("{INDEX_UNREADABLE}{why}")),
        CommitIndexError::Invalid { detail, items } => IndexError {
            detail: format!("{INDEX_ITEM_INVALID}{detail}"),
            row_invalid: true,
            items,
        },
    })
}

/// What the index reads besides the item files: the row order (the owner lens, from `backlog_host::value_order`) and
/// the record whose value facts the Priority column shows. The files carry neither.
#[derive(Clone, Copy)]
pub struct IndexLens<'a> {
    pub order: &'a [String],
    pub store: &'a fgos_work_item::model::view::View,
}

impl IndexLens<'static> {
    /// No order and no record: rows by created then id, and no tier shown.
    pub fn none() -> Self {
        static EMPTY: std::sync::OnceLock<fgos_work_item::model::view::View> =
            std::sync::OnceLock::new();
        IndexLens {
            order: &[],
            store: EMPTY.get_or_init(Default::default),
        }
    }
}

/// Generates the markdown index for `plans/backlog.md`.
pub fn generate_backlog_index(
    items: &[BacklogItem],
    discussions: &[Discussion],
    plans: &[PlanRef],
    lens: &IndexLens<'_>,
) -> Result<String, PortfolioRefusal> {
    use fgos_work_item::render::{render_index, CitingDiscussion, CitingPlan};
    let mut view = fgos_work_item::model::view::View::default();
    let mut paths = std::collections::BTreeMap::new();
    for item in items {
        let index_path = item
            .rel_path
            .strip_prefix("plans/")
            .ok()
            .map(slashed)
            .unwrap_or_else(|| format!("backlog/{}", item.filename));
        // Two files with one id would leave the index to whichever the directory listed last.
        if view.items.contains_key(&item.id) {
            return Err(PortfolioRefusal::DuplicateId(format!(
                "backlog id '{}' is in more than one file ({index_path} and {})",
                item.id,
                paths.get(&item.id).map_or("another file", String::as_str)
            )));
        }
        view.items.insert(
            item.id.clone(),
            crate_item(
                &item.id,
                &item.title,
                &item.status,
                &item.priority,
                &item.area,
                &item.created,
                None,
            ),
        );
        paths.insert(item.id.clone(), index_path);
    }
    let discussions: Vec<CitingDiscussion> = discussions
        .iter()
        .map(|d| CitingDiscussion {
            id: d.id.clone(),
            dir: d.dir.clone(),
            status: d.status.clone(),
            source: d.source.clone(),
        })
        .collect();
    let plans: Vec<CitingPlan> = plans
        .iter()
        .map(|p| CitingPlan {
            dir: p.dir.clone(),
            status: p.status.clone(),
            source: p.source.clone(),
            // The index render never reads it; `citing_of` is the reader that fills it from the plan file.
            keep_open: Vec::new(),
        })
        .collect();
    for (id, item) in &mut view.items {
        if let Some(held) = lens.store.items.get(id) {
            item.value = held.value.clone();
        }
    }
    Ok(
        render_index(&view, &paths, &discussions, &plans, lens.order)
            .expect("every item of the view has a path in the map"),
    )
}

/// `ds-<id>` of a discussion directory name `ds-<id>-<slug>`.
pub fn discussion_id(dir: &str) -> Option<String> {
    fgos_supervision::portfolio::discussion_id(dir)
}

/// The frontmatter of a plan file's text as YAML entries; `None` when it has none or is not a mapping.
fn yaml_front(text: &str) -> Option<Vec<(String, fgos_yaml_doc::Value)>> {
    let front = fgos_work_item::render::split(text)?.front;
    let doc =
        fgos_yaml_doc::parse(front.as_bytes(), fgos_yaml_doc::Profile::Tool, "plan.md").ok()?;
    match doc.value() {
        fgos_yaml_doc::Value::Map(entries) => Some(entries.clone()),
        _ => None,
    }
}

/// A YAML list of strings (block or flow form); an absent or null key is empty, anything else unreadable is an error.
fn yaml_list(entries: &[(String, fgos_yaml_doc::Value)], key: &str) -> Result<Vec<String>, ()> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(fgos_yaml_doc::Value::Seq(items)) => items
            .iter()
            .map(|v| match v {
                fgos_yaml_doc::Value::Str(s) => Ok(s.clone()),
                _ => Err(()),
            })
            .collect(),
        None | Some(fgos_yaml_doc::Value::Null) => Ok(Vec::new()),
        Some(_) => Err(()),
    }
}

/// One plan as its `plan.md` text says: status, `source` and `keepOpen`; `None` when the text has no frontmatter. The
/// one reader of a plan's citing fields, for a working file and for the text a commit holds alike.
pub fn citing_plan_of_text(dir: &str, text: &str) -> Option<fgos_work_item::render::CitingPlan> {
    use fgos_work_item::render::{entries, split, CitingPlan, Entry, Field};
    let front = entries(split(text)?.front);
    let list_of = |entries: &[Entry], key: &str| match entries
        .iter()
        .find(|e| e.key == key)
        .map(|e| &e.field)
    {
        Some(Field::List(items)) => items.clone(),
        _ => Vec::new(),
    };
    let yaml = yaml_front(text);
    let source = match yaml.as_ref().map(|y| yaml_list(y, "source")) {
        Some(Ok(ids)) => ids,
        _ => list_of(&front, "source"),
    };
    let keep_open = match yaml.as_ref().map(|y| yaml_list(y, "keepOpen")) {
        Some(Ok(ids)) => ids,
        // A keepOpen that is present but cannot be read keeps every source row open.
        _ if front.iter().any(|e| e.key == "keepOpen") => source.clone(),
        _ => Vec::new(),
    };
    Some(CitingPlan {
        dir: dir.to_owned(),
        status: front
            .iter()
            .find(|e| e.key == "status")
            .and_then(|e| e.field.text().map(str::to_owned))
            .unwrap_or_default(),
        source,
        keep_open,
    })
}

/// The discussions and plans of the checkout that may cite items: what their files say, with the status the record
/// holds laid over it, so a file's status counts only for an artifact `recorded` does not know. The one reader of
/// those files for the index render and `fgos backlog set`.
pub fn citing_of(
    root: &Path,
    recorded: &fgos_work_item::model::view::View,
) -> (
    Vec<fgos_work_item::render::CitingDiscussion>,
    Vec<fgos_work_item::render::CitingPlan>,
) {
    use fgos_work_item::render::{entries, split, CitingDiscussion, Entry, Field};
    let front_of = |path: &Path| -> Option<Vec<Entry>> {
        let text = fs::read_to_string(path).ok()?;
        let parts = split(&text)?;
        Some(entries(parts.front))
    };
    let text_of = |entries: &[Entry], key: &str| {
        entries
            .iter()
            .find(|e| e.key == key)
            .and_then(|e| e.field.text().map(str::to_owned))
            .unwrap_or_default()
    };
    let list_of = |entries: &[Entry], key: &str| match entries
        .iter()
        .find(|e| e.key == key)
        .map(|e| &e.field)
    {
        Some(Field::List(items)) => items.clone(),
        _ => Vec::new(),
    };
    let (mut discussions, mut plans) = (Vec::new(), Vec::new());
    if let Ok(listing) = fs::read_dir(root.join("plans")) {
        for entry in listing.filter_map(|e| e.ok()) {
            let dir = entry.file_name().to_string_lossy().into_owned();
            if dir == "discussions" {
                if let Ok(inner) = fs::read_dir(entry.path()) {
                    for d in inner.filter_map(|e| e.ok()) {
                        let name = d.file_name().to_string_lossy().into_owned();
                        let Some(id) = discussion_id(&name) else {
                            continue;
                        };
                        if let Some(front) = front_of(&d.path().join("DISCUSSION.md")) {
                            discussions.push(CitingDiscussion {
                                id,
                                dir: name,
                                status: text_of(&front, "status"),
                                source: list_of(&front, "source"),
                            });
                        }
                    }
                }
            } else if let Some(plan) = fs::read_to_string(entry.path().join("plan.md"))
                .ok()
                .and_then(|text| citing_plan_of_text(&dir, &text))
            {
                plans.push(plan);
            }
        }
    }
    for plan in &mut plans {
        let address = format!("plan:{}", plan.dir);
        if let Some(status) = recorded.artifact(&address).and_then(|a| a.status.as_ref()) {
            plan.status.clone_from(status);
        }
    }
    for discussion in &mut discussions {
        let address = format!("discussion:{}", discussion.id);
        if let Some(status) = recorded.artifact(&address).and_then(|a| a.status.as_ref()) {
            discussion.status.clone_from(status);
        }
    }
    (discussions, plans)
}

/// Runs the portfolio contract check against a repo root directory.
pub fn check_portfolio(
    repo_root: &Path,
    options: &CheckOptions,
) -> Result<PortfolioReport, PortfolioRefusal> {
    let mut errors = Vec::new();
    let mut refused_items = Vec::new();
    let mut warnings = Vec::new();

    let backlog_dirs = [
        repo_root.join("plans").join("backlog"),
        repo_root.join("plans").join("backlog-archive"),
    ];
    let discussions_dir = repo_root.join("plans").join("discussions");
    let plans_root = repo_root.join("plans");

    let mut items = Vec::new();
    let mut discussions = Vec::new();
    let mut plans = Vec::new();

    // 1. Read backlog items (open and archived)
    for backlog_dir in &backlog_dirs {
        if backlog_dir.exists() {
            for entry in fs::read_dir(backlog_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("md") {
                    continue;
                }
                let rel = path.strip_prefix(repo_root).unwrap_or(&path);
                let text = fs::read_to_string(&path)?;
                match read_backlog_item(rel, &text) {
                    Ok(item) => items.push(item),
                    Err(e) => errors.push(format!("{}: {}", rel.display(), e)),
                }
            }
        }
    }

    // 2. Read discussions
    if discussions_dir.exists() {
        for entry in fs::read_dir(&discussions_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let disc_file = path.join("DISCUSSION.md");
            if !disc_file.exists() {
                continue;
            }
            let rel = disc_file.strip_prefix(repo_root).unwrap_or(&disc_file);
            let text = fs::read_to_string(&disc_file)?;
            match parse_discussion(rel, &text) {
                Ok(disc) => discussions.push(disc),
                Err(e) => errors.push(format!("{}: {}", rel.display(), e)),
            }
        }
    }

    // 3. Read plans
    if plans_root.exists() {
        for entry in fs::read_dir(&plans_root)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let dir_name = entry.file_name().to_string_lossy().to_string();
            if dir_name == "backlog" || dir_name == "backlog-archive" || dir_name == "discussions" {
                continue;
            }
            let plan_file = path.join("plan.md");
            if !plan_file.exists() {
                continue;
            }
            let rel = plan_file.strip_prefix(repo_root).unwrap_or(&plan_file);
            let text = fs::read_to_string(&plan_file)?;
            if let Some((front, _)) = split_frontmatter(&text) {
                let doc = parse(front.as_bytes(), Profile::Tool, &dir_name);
                if let Ok(doc) = doc {
                    if let Value::Map(entries) = doc.value() {
                        let get =
                            |k: &str| entries.iter().find(|(key, _)| key == k).map(|(_, v)| v);
                        let title = match get("title") {
                            Some(Value::Str(s)) => s.clone(),
                            _ => dir_name.clone(),
                        };
                        let status = match get("status") {
                            Some(Value::Str(s)) => s.clone(),
                            _ => "draft".to_string(),
                        };
                        if !PLAN_STATUSES.contains(&status.as_str()) {
                            errors.push(format!(
                                "{}: unknown plan status '{}'",
                                rel.display(),
                                status
                            ));
                        }
                        let mut source = Vec::new();
                        if let Some(Value::Seq(items)) = get("source") {
                            for item in items {
                                if let Value::Str(s) = item {
                                    source.push(s.clone());
                                }
                            }
                        }
                        plans.push(PlanRef {
                            dir: dir_name,
                            title,
                            status,
                            source,
                            rel_path: rel.to_path_buf(),
                        });
                    }
                }
            }
        }
    }

    // 4. Citation integrity: referenced ids must exist
    let item_ids: std::collections::HashSet<&str> = items
        .iter()
        .map(|it| it.id.as_str())
        .chain(options.recorded.iter().map(String::as_str))
        .collect();
    let disc_ids: std::collections::HashSet<&str> =
        discussions.iter().map(|d| d.id.as_str()).collect();

    for d in &discussions {
        for src in &d.source {
            if names_backlog_item(src) {
                if !item_ids.contains(src.as_str()) {
                    refused_items.push(fgos_supervision::portfolio::RefusedItem {
                        item: src.clone(),
                        rule: "unknown-source".to_owned(),
                    });
                    errors.push(format!(
                        "unknown-source: discussion {} cites non-existent backlog item '{}'",
                        d.id, src
                    ));
                }
            } else {
                errors.push(format!(
                    "invalid-source: discussion {} source '{}' must start with p-",
                    d.id, src
                ));
            }
        }
    }

    for p in &plans {
        for src in &p.source {
            if names_backlog_item(src) {
                if !item_ids.contains(src.as_str()) {
                    refused_items.push(fgos_supervision::portfolio::RefusedItem {
                        item: src.clone(),
                        rule: "unknown-source".to_owned(),
                    });
                    errors.push(format!(
                        "unknown-source: plan {} cites non-existent backlog item '{}'",
                        p.dir, src
                    ));
                }
            } else if src.starts_with("ds-") && !disc_ids.contains(src.as_str()) {
                errors.push(format!(
                    "unknown-source: plan {} cites non-existent discussion '{}'",
                    p.dir, src
                ));
            }
        }
    }

    // 5. In-flight items must have citing discussion or plan
    for it in &items {
        if it.status == "in-flight" {
            let citing_d = discussions.iter().any(|d| d.source.contains(&it.id));
            let citing_p = plans.iter().any(|p| p.source.contains(&it.id));
            if !citing_d && !citing_p {
                refused_items.push(fgos_supervision::portfolio::RefusedItem {
                    item: it.id.clone(),
                    rule: "in-flight-uncited".to_owned(),
                });
                errors.push(format!(
                    "in-flight-uncited: backlog item '{}' is 'in-flight' but has no citing discussion or plan",
                    it.id
                ));
            }
        }
    }

    // 6. New discussion or plan must cite at least one backlog item
    for d in &discussions {
        let has_backlog = d.source.iter().any(|s| names_backlog_item(s));
        if !has_backlog {
            let is_new = options.strict || options.new_files.contains(&d.rel_path);
            let msg = format!(
                "missing-backlog-source: discussion '{}' does not cite any backlog item",
                d.id
            );
            if is_new {
                errors.push(msg);
            } else {
                warnings.push(msg);
            }
        }
    }

    for p in &plans {
        let has_backlog = p.source.iter().any(|s| names_backlog_item(s));
        if !has_backlog {
            let is_new = options.strict || options.new_files.contains(&p.rel_path);
            let msg = format!(
                "missing-backlog-source: plan '{}' does not cite any backlog item",
                p.dir
            );
            if is_new {
                errors.push(msg);
            } else {
                warnings.push(msg);
            }
        }
    }

    // 7. Drift detection
    for it in &items {
        let citing_plans: Vec<&PlanRef> =
            plans.iter().filter(|p| p.source.contains(&it.id)).collect();
        let citing_discs: Vec<&Discussion> = discussions
            .iter()
            .filter(|d| d.source.contains(&it.id))
            .collect();

        if it.status == "done" {
            for p in &citing_plans {
                if p.status == "running" {
                    refused_items.push(fgos_supervision::portfolio::RefusedItem {
                        item: it.id.clone(),
                        rule: "drift-done-item-plan-running".to_owned(),
                    });
                    errors.push(format!(
                        "drift-done-item-plan-running: backlog item '{}' is 'done' but citing plan '{}' is 'running'",
                        it.id, p.dir
                    ));
                }
            }
        }

        if it.status == "in-flight"
            && !citing_plans.is_empty()
            && citing_plans
                .iter()
                .all(|p| p.status == "done" || p.status == "withdrawn")
        {
            let has_active_disc = citing_discs
                .iter()
                .any(|d| d.status == "open" || d.status == "paused");
            if !has_active_disc {
                refused_items.push(fgos_supervision::portfolio::RefusedItem {
                    item: it.id.clone(),
                    rule: "drift-in-flight-plans-ended".to_owned(),
                });
                errors.push(format!(
                    "drift-in-flight-plans-ended: backlog item '{}' is 'in-flight' but all citing plans are ended and no open discussion cites it",
                    it.id
                ));
            }
        }
    }

    // 8. Index drift check
    if options.check_index {
        let index_path = plans_root.join("backlog.md");
        if !items.is_empty() || index_path.exists() {
            let expected =
                match generate_backlog_index(&items, &discussions, &plans, &IndexLens::none()) {
                    Ok(index) => index,
                    Err(e) => {
                        errors.push(e.to_string());
                        String::new()
                    }
                };
            if !index_path.exists() {
                errors.push("index-missing: plans/backlog.md does not exist".to_string());
            } else {
                let actual = fs::read_to_string(&index_path)?;
                // The row order and the Priority column come from the record (the owner lens, the tier), which the
                // files do not carry: the drift is a row that differs in any other column, or a missing or extra row.
                if !fgos_work_item::render::same_index(&actual, &expected) {
                    errors.push(
                        "index-drift: plans/backlog.md does not match freshly generated index"
                            .to_string(),
                    );
                }
            }
        }
    }

    let ok = errors.is_empty();
    Ok(PortfolioReport {
        ok,
        errors,
        refused_items,
        warnings,
        items,
        discussions,
        plans,
    })
}

// ---------------------------------------------------------------------------------------------
// `fgos backlog add`: the one door a head opens its own backlog row through.

pub const WRITE_OPERATION_ID: &str = "backlog.write";
pub const READ_OPERATION_ID: &str = "backlog.read";

/// The sub-commands `backlog` serves.
pub const BACKLOG_SUBCOMMANDS: &[&str] = &[
    "add",
    "set",
    "link",
    "show",
    "query",
    "import",
    "claim",
    "checkpoint",
    "print",
];

/// The sub-commands that only read; the others write, and only a write needs write authority.
const READ_SUBCOMMANDS: &[&str] = &["show", "query"];

/// The operation a call of `sub` runs.
pub fn operation_for(sub: &str) -> &'static str {
    if READ_SUBCOMMANDS.contains(&sub) {
        READ_OPERATION_ID
    } else {
        WRITE_OPERATION_ID
    }
}

const fn backlog_descriptor(
    operation_id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(operation_id),
        operation_id: OperationId::from_static(operation_id),
        component_class: Cow::Borrowed("supervision"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const READ_DESCRIPTOR: ProviderDescriptor = backlog_descriptor(
    READ_OPERATION_ID,
    "backlog.read.request",
    "backlog.read.outcome",
);
pub const WRITE_DESCRIPTOR: ProviderDescriptor = backlog_descriptor(
    WRITE_OPERATION_ID,
    "backlog.write.request",
    "backlog.write.outcome",
);

/// Longest title, in characters.
pub const TITLE_MAX_CHARS: usize = 200;
/// Longest section, in bytes after trimming.
pub const SECTION_MAX_BYTES: usize = 8 * 1024;
/// Longest rendered row file, in bytes.
const FILE_MAX_BYTES: usize = 24 * 1024;
/// Longest input read: the title and the three sections at their caps, with room for the JSON around them.
const INPUT_MAX_BYTES: u64 = 64 * 1024;
/// The persona of the owner's own front session, relaying the owner.
const OWNER_PERSONA: &str = "secretary";
/// Keys of the input that are never read: the door writes them.
const DOOR_KEYS: &[&str] = &["id", "created", "createdBy"];

/// One refusal of the door, by its own code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddRefusal {
    pub code: String,
    pub detail: String,
}

impl AddRefusal {
    fn new(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            detail: detail.into(),
        }
    }

    /// The caller's own input is wrong (exit validation); anything else is a state the caller cannot fix by editing
    /// the input (exit precondition).
    fn is_input(&self) -> bool {
        matches!(
            self.code.as_str(),
            "section-missing"
                | "text-over-cap"
                | "status-not-proposed"
                | "priority-owner-only"
                | "input-invalid"
                | "value-fact-unknown"
                | "value-fact-evidence-required"
                | "key-missing"
                | "priority-unknown"
                | "priority-retired"
                | "status-unknown"
                | "frontmatter-invalid"
        )
    }
}

impl From<PortfolioRefusal> for AddRefusal {
    fn from(refusal: PortfolioRefusal) -> Self {
        let text = refusal.to_string();
        match text.split_once(": ") {
            Some((code, detail)) => AddRefusal::new(code, detail),
            None => AddRefusal::new("io-error", text),
        }
    }
}

impl From<AddRefusal> for CategorisedRefusal {
    fn from(refusal: AddRefusal) -> Self {
        let category = if refusal.is_input() {
            "validation"
        } else {
            "precondition"
        };
        CategorisedRefusal::new(category, format!("{}: {}", refusal.code, refusal.detail))
    }
}

/// Who is calling: the persona of the head (its role) and its handle, from Identity for this process, never from the
/// input. `writer` is the key the land records the commit under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddCaller {
    pub persona: String,
    pub handle: String,
    pub writer: String,
    /// The machine id Identity gives this process.
    pub machine: String,
    /// An agent CLI is among the caller's process ancestors.
    pub is_agent: bool,
}

impl AddCaller {
    /// What `createdBy` records: role and handle.
    pub fn created_by(&self) -> String {
        format!("{}:{}", self.persona, self.handle)
    }
}

/// The persona recorded for a caller that holds no head role: any agent may open a row it meets, so a session that is
/// not a head still goes through the door, as `agent`. It is not a head persona, so it never reaches a P0 row.
const AGENT_PERSONA: &str = "agent";

/// The caller as Identity knows this process; `caller-unresolved` when Identity cannot tell it from any other process.
/// A head acts under its role; any other agent acts as `agent`.
pub fn resolve_caller() -> Result<AddCaller, AddRefusal> {
    let unresolved = |why: String| AddRefusal::new("caller-unresolved", why);
    let (state_root, _) = fgos_holder_lock::state_root();
    let caller = IdentityCaller {
        state_root,
        pid: std::process::id(),
        pane: None,
    }
    .caller()
    .map_err(|r| unresolved(format!("{}: {}", r.code, r.detail)))?;
    let roles: Vec<&String> = caller.head_roles().collect();
    let persona = held_persona(caller.persona.as_deref(), &roles).map_err(unresolved)?;
    Ok(AddCaller {
        persona,
        handle: caller.handle,
        writer: caller.session_id,
        machine: caller.machine,
        is_agent: caller.is_agent,
    })
}

/// Whether this caller relays the owner's word: what only the owner says (a `P0` row, an intent) is its to write.
pub fn relays_owner(caller: &AddCaller) -> bool {
    caller.persona == OWNER_PERSONA
}

/// The caller of a read verb: it writes nothing, so no head and no Identity answer is needed.
fn reader_caller() -> AddCaller {
    AddCaller {
        persona: "reader".to_owned(),
        handle: "reader".to_owned(),
        writer: "backlog-reader".to_owned(),
        machine: String::new(),
        is_agent: false,
    }
}

/// The persona the caller acts as, taken from the head roles it holds. `FGOS_HEAD_PERSONA` (`named`) counts only when
/// it is the persona of one of those roles, so a process cannot claim a persona its session does not hold; with none
/// named, the first held role that spells a persona decides.
pub fn held_persona(named: Option<&str>, head_roles: &[&String]) -> Result<String, String> {
    let held: Vec<&'static str> = head_roles
        .iter()
        .filter_map(|role| fgos_session_host::permissions::persona_of_role(role))
        .collect();
    match named {
        Some(named) if held.contains(&named) => Ok(named.to_owned()),
        Some(named) => Err(format!(
            "the persona named in the environment ({named}) is not one the caller's head roles hold"
        )),
        None => Ok(held
            .first()
            .map_or(AGENT_PERSONA, |persona| *persona)
            .to_owned()),
    }
}

/// What the near-duplicate search needs beyond the repository: the embedding model folder and the embedder.
#[derive(Clone)]
pub struct RowSearch {
    pub model_dir: PathBuf,
    pub embedder: EmbedderChoice,
}

/// One closed row or done plan the closed-row search reads: its text (id, `done/` path, bytes) and the title the
/// answer shows for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedRow {
    pub file: RowFile,
    pub title: String,
    /// The area the closed row carried; a done plan has none.
    pub area: Option<String>,
}

/// One closed row or done plan offered as advice ("already done, or the same cause"): its id (a row id or a plan
/// directory), title and cosine score.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvisedClosed {
    pub id: String,
    pub title: String,
    pub area: Option<String>,
    pub score: f32,
}

/// One open row offered as advice by the near-duplicate search: its id, repo-relative path, and cosine score.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvisedRow {
    pub id: String,
    pub path: String,
    pub score: f32,
}

/// What the near-duplicate search over open rows answers: the row that refuses the candidate (if any) and the
/// non-refusing rows close enough to advise, best first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RowNear {
    pub duplicate: Option<(String, String)>,
    pub advice: Vec<AdvisedRow>,
    /// Closed rows and done plans close in meaning, best first: advice only, never a refusal.
    pub closed: Vec<AdvisedClosed>,
    /// Why the closed-row search did not run, when it did not; the open-row answer stands without it.
    pub closed_skipped: Option<String>,
}

/// A row of the record as the row search reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRow {
    pub id: String,
    pub title: String,
    pub area: String,
    pub closed: bool,
    /// The row as a file renders it; none for a row whose text the record does not hold yet.
    pub text: Option<Vec<u8>>,
}

/// What the row search reads of the record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recorded {
    pub rows: Vec<RecordedRow>,
    /// The status the record holds of each plan, by its address `plan:<dir>`.
    pub plans: std::collections::BTreeMap<String, String>,
}

/// The record of the project at the path, as the row search reads it.
pub type RecordedRows = dyn Fn(&Path) -> Result<Recorded, String> + Send + Sync;

/// The near-duplicate search over open rows, as the door asks it: `(repository root, new row id, new row path, new row
/// file text, the record)` to [`RowNear`], or why the search cannot run. The new row's file is not written anywhere.
pub type NearRows =
    dyn Fn(&Path, &str, &str, &[u8], &Recorded) -> Result<RowNear, String> + Send + Sync;

/// The real search: the row index over the project's rows and the embedding model.
pub fn model_search(search: RowSearch) -> std::sync::Arc<NearRows> {
    std::sync::Arc::new(move |root, id, rel_path, text, recorded| {
        search_near_rows(root, &search, (id, rel_path), text, recorded)
    })
}

/// A new row as the backlog door records it: its facts and the text of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBacklogRow {
    pub id: String,
    pub title: String,
    pub priority: String,
    pub area: String,
    /// Repo-relative path of the row file.
    pub path: String,
    /// The text of the row file.
    pub prose: String,
    /// The item whose run reported this row (RUL45), recorded as its `discoveredFrom` link.
    pub discovered_from: Option<String>,
    /// The value facts of the input's `value` block, recorded with the row.
    pub value: Option<ValueFacts>,
    /// The work type the input named; none leaves the recorder's own.
    pub work_type: Option<String>,
}

/// Records one new row through the backlog door (one `created` event carrying its text); answers what the verb
/// prints.
pub type RowRecorder = dyn Fn(&Path, &NewBacklogRow, &AddCaller) -> Result<serde_json::Value, AddRefusal>
    + Send
    + Sync;

/// Takes the write lock of the work-item record for the clone at the path; the lock is held until the guard drops.
pub type WriteHold = dyn Fn(&Path) -> Result<Box<dyn std::any::Any>, AddRefusal> + Send + Sync;

/// Everything the verb reaches outside the row text: the write lock, the door that records the row and the row search.
#[derive(Clone)]
pub struct BacklogAddEnv {
    /// Held once around the near-duplicate search and the record step, which never takes it themselves.
    pub hold: std::sync::Arc<WriteHold>,
    pub record: std::sync::Arc<RowRecorder>,
    pub near: std::sync::Arc<NearRows>,
    /// The rows of the record, whose text the search and the related rows read.
    pub recorded: std::sync::Arc<RecordedRows>,
}

/// The text fields of an input, caps held.
struct RowText {
    title: String,
    why: String,
    done_when: String,
    notes: String,
    area: String,
    priority: String,
    work_type: Option<String>,
    value: Option<ValueFacts>,
}

/// The optional `value` block: `{mission?, tier?, effort?, risk?}`, each `{value, evidence}`, every fact of source
/// `set`. Only the shape is checked here; the door checks the values and the evidence as `backlog set` does, so an
/// absent one is read as empty.
fn read_value_block(block: Option<&serde_json::Value>) -> Result<Option<ValueFacts>, AddRefusal> {
    let invalid = |what: String| AddRefusal::new("input-invalid", what);
    let block = match block {
        None | Some(serde_json::Value::Null) => return Ok(None),
        Some(serde_json::Value::Object(block)) => block,
        Some(_) => return Err(invalid("`value` is not an object".to_owned())),
    };
    let mut facts = ValueFacts::default();
    for (name, fact) in block {
        let slot = match name.as_str() {
            "mission" => &mut facts.mission,
            "tier" => &mut facts.tier,
            "effort" => &mut facts.effort,
            "risk" => &mut facts.risk,
            _ => return Err(invalid(format!("`value` has no fact `{name}`"))),
        };
        let serde_json::Value::Object(fact) = fact else {
            return Err(invalid(format!("`value.{name}` is not an object")));
        };
        if let Some(key) = fact.keys().find(|k| *k != "value" && *k != "evidence") {
            return Err(invalid(format!("`value.{name}` has no field `{key}`")));
        }
        let text = |key: &str| match fact.get(key) {
            None | Some(serde_json::Value::Null) => Ok(String::new()),
            Some(serde_json::Value::String(s)) => Ok(s.trim().to_owned()),
            Some(_) => Err(invalid(format!("`value.{name}.{key}` is not a string"))),
        };
        *slot = Some(ValueFact {
            value: text("value")?,
            evidence: text("evidence")?,
            source: "set".to_owned(),
        });
    }
    Ok(Some(facts).filter(|f| !f.is_empty()))
}

/// Reads and checks the input: one JSON object whose `title` (one line, 1-200 characters), `why`, `doneWhen` and
/// `notes` (1 byte to 8 KiB after trimming) are strings, whose `status` is absent or `proposed`, and whose rendered
/// row is at most 24 KiB; `workType` is absent or a string the door checks; `value` is absent or a value block. `id`, `created` and `createdBy` are dropped unread.
fn read_row_text(input: &[u8]) -> Result<RowText, AddRefusal> {
    let value: serde_json::Value = serde_json::from_slice(input)
        .map_err(|e| AddRefusal::new("input-invalid", format!("the input is not JSON ({e})")))?;
    let serde_json::Value::Object(mut object) = value else {
        return Err(AddRefusal::new(
            "input-invalid",
            "the input is not a JSON object",
        ));
    };
    for key in DOOR_KEYS {
        object.remove(*key);
    }
    let text = |key: &str| -> Result<Option<String>, AddRefusal> {
        match object.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::String(s)) => Ok(Some(s.trim().to_owned())),
            Some(_) => Err(AddRefusal::new(
                "input-invalid",
                format!("`{key}` is not a string"),
            )),
        }
    };
    let title = text("title")?.unwrap_or_default();
    if title.is_empty() {
        return Err(AddRefusal::new(
            "section-missing",
            "title is missing or empty",
        ));
    }
    if title.chars().count() > TITLE_MAX_CHARS || title.contains(['\n', '\r']) {
        return Err(AddRefusal::new(
            "text-over-cap",
            format!("title is one line of at most {TITLE_MAX_CHARS} characters"),
        ));
    }
    let section = |key: &str| -> Result<String, AddRefusal> {
        let body = text(key)?.unwrap_or_default();
        if body.is_empty() {
            return Err(AddRefusal::new(
                "section-missing",
                format!("{key} is missing or empty"),
            ));
        }
        if body.len() > SECTION_MAX_BYTES {
            return Err(AddRefusal::new(
                "text-over-cap",
                format!("{key} is over {SECTION_MAX_BYTES} bytes"),
            ));
        }
        // The section is stored as it reads back: no `# ` heading of its own, and no fence left open.
        let body = section_text(&body);
        if unclosed_fence(&body) {
            return Err(AddRefusal::new(
                "text-unclosed-fence",
                format!("{key} opens a fenced block it never closes"),
            ));
        }
        Ok(body)
    };
    let why = section("why")?;
    let done_when = section("doneWhen")?;
    let notes = section("notes")?;
    if let Some(status) = text("status")? {
        if status != "proposed" {
            return Err(AddRefusal::new(
                "status-not-proposed",
                format!("a new row is proposed, not '{status}'"),
            ));
        }
    }
    let row = RowText {
        title,
        why,
        done_when,
        notes,
        area: text("area")?.unwrap_or_default(),
        priority: text("priority")?.unwrap_or_default(),
        work_type: text("workType")?,
        value: read_value_block(object.get("value"))?,
    };
    if row.area.is_empty() {
        return Err(PortfolioRefusal::KeyMissing("area".to_owned()).into());
    }
    // P1-P3 are retired (VO-D10): a new row names none, or the owner's P0.
    if RETIRED_PRIORITIES.contains(&row.priority.as_str()) {
        return Err(PortfolioRefusal::PriorityRetired(format!(
            "'{}' is retired: a row holds no priority, or the owner's P0 (its tier is `backlog set --tier`)",
            row.priority
        ))
        .into());
    }
    // The schema's own refusal for an unknown priority, before anything is written. The size of the file is checked
    // on the real row, once it is written with its caller and id.
    format_backlog_item(&BacklogItemFields {
        id: "p-aaaaaaaaaa",
        title: &row.title,
        status: "proposed",
        priority: &row.priority,
        area: &row.area,
        created: "2000-01-01",
        why: &row.why,
        done_when: &row.done_when,
        notes: &row.notes,
    })?;
    Ok(row)
}

/// Today's date in UTC, `YYYY-MM-DD`.
pub fn today_utc() -> String {
    fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now())
        .chars()
        .take(10)
        .collect()
}

/// Every tracked backlog row, parsed.
///
/// Only tracked rows count: an untracked file (one a killed or concurrent call left behind) is not a row. The
/// names come from the Git door; nothing of the input reaches it. `Err` is the door's cause.
fn tracked_rows(root: &Path) -> Result<Vec<BacklogItem>, String> {
    let (state_root, _) = fgos_holder_lock::state_root();
    let driver = fgos_git::GitDriver::new(&state_root).map_err(|e| e.cause)?;
    let repo = match driver.resolve_repo(root, root).map_err(|e| e.cause)? {
        fgos_git::ResolveRepo::Repository(repo) => repo,
        _ => return Err(format!("{} is not a repository", root.display())),
    };
    let names: Vec<String> = tracked_item_paths(&driver, &repo)?.into_iter().collect();
    Ok(names
        .into_iter()
        .filter_map(|name| {
            let rel = PathBuf::from(&name);
            let file = rel.file_name()?.to_string_lossy().into_owned();
            let in_dir = rel.parent() == Some(Path::new("plans/backlog"));
            if !in_dir || !file.ends_with(".md") || file.starts_with('.') {
                return None;
            }
            read_backlog_item(&rel, &fs::read_to_string(root.join(&rel)).ok()?).ok()
        })
        .collect())
}

/// Every backlog row that is open, but the row `except`, each with its text: the record's rows in `recorded`, and the
/// files (tracked, and pending under `plans/backlog/`) for a row whose text the record does not hold. A pending file
/// stands in for a tracked row at the same path. Whether a row is open is the record's word where it holds the row,
/// its file's only where it does not. Sorted by id.
pub fn open_rows(
    root: &Path,
    except: &str,
    recorded: &[RecordedRow],
) -> Result<Vec<RowFile>, String> {
    let is_open = |item: &BacklogItem| {
        let closed = recorded.iter().find(|row| row.id == item.id).map_or_else(
            || matches!(item.status.as_str(), "done" | "dropped"),
            |row| row.closed,
        );
        !closed && item.id != except
    };
    let mut by_path: std::collections::BTreeMap<String, RowFile> =
        std::collections::BTreeMap::new();
    for item in tracked_rows(root)?.into_iter().filter(is_open) {
        let path = slashed(&item.rel_path);
        let text =
            fs::read(root.join(&item.rel_path)).map_err(|e| format!("cannot read {path}: {e}"))?;
        by_path.insert(
            path.clone(),
            RowFile {
                id: item.id,
                path,
                text,
            },
        );
    }
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let pending = fgos_supervision::pending::PendingFileStore::under(&main)
        .list()
        .map_err(|e| format!("cannot list the pending rows: {e}"))?;
    for file in pending {
        let rel = PathBuf::from(&file.path);
        let in_dir = rel.parent() == Some(Path::new("plans/backlog"));
        if !in_dir || !file.path.ends_with(".md") {
            continue;
        }
        let Ok(text) = String::from_utf8(file.bytes.clone()) else {
            continue;
        };
        let Ok(item) = read_backlog_item(&rel, &text) else {
            continue;
        };
        if is_open(&item) {
            by_path.insert(
                file.path.clone(),
                RowFile {
                    id: item.id,
                    path: file.path,
                    text: file.bytes,
                },
            );
        } else {
            by_path.remove(&file.path);
        }
    }
    let mut rows: std::collections::BTreeMap<String, RowFile> = by_path
        .into_values()
        .map(|row| (row.id.clone(), row))
        .collect();
    for row in recorded.iter().filter(|row| row.id != except) {
        if row.closed {
            rows.remove(&row.id);
        } else if let Some(text) = &row.text {
            let path = rows
                .get(&row.id)
                .map(|file| file.path.clone())
                .unwrap_or_else(|| format!("plans/backlog/{}.md", row.id));
            rows.insert(
                row.id.clone(),
                RowFile {
                    id: row.id.clone(),
                    path,
                    text: text.clone(),
                },
            );
        }
    }
    Ok(rows.into_values().collect())
}

/// The corpus of the space `rows-closed`: every row the record closed and holds the text of, and every archived row
/// (`plans/backlog-archive/`) that the record does not hold, or holds closed with no text, each under `done/<id>.md`;
/// and every done plan (`plans/<dir>/plan.md`, whole) under `done/<dir>.md`, done by the status the record holds, or
/// by its front matter for a plan the record does not know. `Err` is the directory that could not be read.
pub fn closed_rows(root: &Path, recorded: &Recorded) -> Result<Vec<ClosedRow>, String> {
    let list = |dir: &Path| -> Result<Vec<PathBuf>, String> {
        let mut paths: Vec<PathBuf> = match fs::read_dir(dir) {
            Ok(entries) => entries.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("cannot list {}: {e}", dir.display())),
        };
        paths.sort();
        Ok(paths)
    };
    let mut closed = Vec::new();
    for path in list(&root.join("plans/backlog-archive"))? {
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let Ok(text) = fs::read(&path) else { continue };
        let Ok(item) = read_backlog_item(rel, &String::from_utf8_lossy(&text)) else {
            continue;
        };
        let held = recorded.rows.iter().find(|row| row.id == item.id);
        if held.is_some_and(|row| !row.closed || row.text.is_some()) {
            continue;
        }
        closed.push(ClosedRow {
            file: RowFile {
                path: format!("done/{}.md", item.id),
                id: item.id,
                text,
            },
            title: item.title,
            area: Some(item.area),
        });
    }
    for dir in list(&root.join("plans"))? {
        let Some(name) = dir.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let Ok(text) = fs::read(dir.join("plan.md")) else {
            continue;
        };
        let printed = || {
            fgos_work_item::render::artifact_fields_of_text(
                fgos_work_item::render::Scope::Plan,
                &String::from_utf8_lossy(&text),
            )
            .ok()
            .and_then(|fields| {
                fields
                    .get("status")
                    .and_then(|f| f.text().map(str::to_owned))
            })
        };
        let done = recorded
            .plans
            .get(&format!("plan:{name}"))
            .cloned()
            .or_else(printed)
            .is_some_and(|status| status == "done");
        if done {
            closed.push(ClosedRow {
                file: RowFile {
                    id: name.clone(),
                    path: format!("done/{name}.md"),
                    text,
                },
                title: name,
                area: None,
            });
        }
    }
    for row in &recorded.rows {
        let Some(text) = row.text.as_ref().filter(|_| row.closed) else {
            continue;
        };
        closed.push(ClosedRow {
            file: RowFile {
                path: format!("done/{}.md", row.id),
                id: row.id.clone(),
                text: text.clone(),
            },
            title: row.title.clone(),
            area: Some(row.area.clone()),
        });
    }
    Ok(closed)
}

/// The open rows nearest in meaning to the row `rel_path` whose file text is `text` (not written anywhere): the row
/// at or above the refusal threshold of the search space `rows` (if any), plus up to three non-refusing rows from
/// the advice floor up, best first; `Err` with the reason when the search cannot run. Rows recorded but not yet
/// landed are searched too.
fn search_near_rows(
    root: &Path,
    search: &RowSearch,
    (id, rel_path): (&str, &str),
    text: &[u8],
    recorded: &Recorded,
) -> Result<RowNear, String> {
    let open = open_rows(root, id, &recorded.rows)
        .map_err(|why| format!("cannot list the open rows: {why}"))?;
    let home = StoreHome {
        project_root: root.to_path_buf(),
        outside_root: None,
        model_dir: search.model_dir.clone(),
        embedder: search.embedder,
    };
    let near = nearest_rows(&home, rel_path, text, &open).map_err(|e| e.0)?;
    let path_of = |row_id: &str| {
        open.iter()
            .find(|row| row.id == row_id)
            .map(|row| row.path.clone())
    };
    let duplicate = near
        .duplicate()
        .and_then(|hit| path_of(&hit.id).map(|path| (hit.id.clone(), path)));
    let advice = near
        .advice()
        .into_iter()
        .filter_map(|hit| {
            path_of(&hit.id).map(|path| AdvisedRow {
                id: hit.id.clone(),
                path,
                score: hit.score,
            })
        })
        .collect();
    let (closed, closed_skipped) = match near_closed(root, &home, rel_path, text, recorded) {
        Ok(closed) => (closed, None),
        Err(why) => (Vec::new(), Some(why)),
    };
    Ok(RowNear {
        duplicate,
        advice,
        closed,
        closed_skipped,
    })
}

/// The closed rows and done plans nearest in meaning to the row at `rel_path` with `text`, from the advice floor of
/// the space `rows-closed` up, best first, at most three.
fn near_closed(
    root: &Path,
    home: &StoreHome,
    rel_path: &str,
    text: &[u8],
    recorded: &Recorded,
) -> Result<Vec<AdvisedClosed>, String> {
    let closed = closed_rows(root, recorded)?;
    let files: Vec<RowFile> = closed.iter().map(|row| row.file.clone()).collect();
    let near = nearest_done(home, rel_path, text, &files).map_err(|e| e.0)?;
    Ok(near
        .advice()
        .into_iter()
        .filter_map(|hit| {
            closed
                .iter()
                .find(|row| row.file.id == hit.id)
                .map(|row| AdvisedClosed {
                    id: hit.id.clone(),
                    title: row.title.clone(),
                    area: row.area.clone(),
                    score: hit.score,
                })
        })
        .collect())
}

/// Opens one backlog row end to end: check the text, resolve the caller, mint the id, render the file text, refuse a near
/// duplicate of an open row, and record the row through the backlog door: one `created` event carrying its text. No
/// file is written, no commit, no merge-slot wait. Answers `{id, version, warnings, related}`. The near-duplicate
/// search reads the new row's text and sees the record's rows and the files of rows not copied yet. Nothing of the
/// input reaches a shell or an argv.
pub fn add_backlog_row(
    root: &Path,
    input: &[u8],
    caller: impl FnOnce() -> Result<AddCaller, AddRefusal>,
    env: &BacklogAddEnv,
    today: &str,
) -> Result<serde_json::Value, AddRefusal> {
    add_row(root, input, None, caller, env, today)
}

/// [`add_backlog_row`] for a row a worker's run reported (RUL45): the same checks and door, and the row records
/// `discovered_from` as its `discoveredFrom` link. The door refuses `discovered-already-captured` when a row of the
/// same source already carries the same title (case and whitespace aside).
pub fn add_discovered_row(
    root: &Path,
    input: &[u8],
    discovered_from: &str,
    caller: impl FnOnce() -> Result<AddCaller, AddRefusal>,
    env: &BacklogAddEnv,
    today: &str,
) -> Result<serde_json::Value, AddRefusal> {
    add_row(root, input, Some(discovered_from), caller, env, today)
}

fn add_row(
    root: &Path,
    input: &[u8],
    discovered_from: Option<&str>,
    caller: impl FnOnce() -> Result<AddCaller, AddRefusal>,
    env: &BacklogAddEnv,
    today: &str,
) -> Result<serde_json::Value, AddRefusal> {
    let row = read_row_text(input)?;
    let caller = caller()?;
    if row.priority == "P0" && !relays_owner(&caller) {
        return Err(AddRefusal::new(
            "priority-owner-only",
            "P0 is the owner's: only the secretary, relaying the owner, opens a P0 row",
        ));
    }
    let (title, priority, area) = (row.title.clone(), row.priority.clone(), row.area.clone());
    let row_area = area.clone();
    let created = render_new_item(
        root,
        &CreateItemRequest {
            id: None,
            slug: None,
            title: row.title,
            status: Some("proposed".to_owned()),
            priority: Some(row.priority),
            area: Some(row.area),
            created: today.to_owned(),
            created_by: Some(caller.created_by()),
            why: Some(row.why),
            done_when: Some(row.done_when),
            notes: Some(row.notes),
        },
    )?;
    let path = slashed(&created.rel_path);
    if created.content.len() > FILE_MAX_BYTES {
        return Err(AddRefusal::new(
            "text-over-cap",
            format!("the row file is over {FILE_MAX_BYTES} bytes"),
        ));
    }
    // One hold covers the search and the record: two adds of one idea cannot both pass the search, and no other
    // write rebuilds the search index while this one reads it.
    let _held = (env.hold)(root)?;
    let mut warnings = Vec::new();
    let mut advised: Vec<AdvisedRow> = Vec::new();
    let mut closed: Vec<AdvisedClosed> = Vec::new();
    let mut search_unavailable = None;
    let recorded = (env.recorded)(root).unwrap_or_else(|why| {
        warnings.push(format!("record-text-unread: {why}"));
        Recorded::default()
    });
    match (env.near)(
        root,
        &created.id,
        &path,
        created.content.as_bytes(),
        &recorded,
    ) {
        Ok(RowNear {
            duplicate: Some((row_id, row_path)),
            ..
        }) => {
            return Err(AddRefusal::new(
                "near-duplicate",
                format!(
                    "{row_id} ({row_path}) already says this: extend it with `fgos backlog set {row_id} --append-note`, or mail its owner"
                ),
            ));
        }
        Ok(RowNear {
            duplicate: None,
            advice,
            closed: closed_advice,
            closed_skipped,
        }) => {
            for row in &advice {
                warnings.push(format!(
                    "near-row: {} ({}) scores {:.3}: if it is the same work, extend that row and close this one",
                    row.id, row.path, row.score
                ));
            }
            advised = advice;
            closed = closed_advice;
            if let Some(why) = closed_skipped {
                warnings.push(format!("closed-check-skipped: {why}"));
            }
        }
        Err(why) => {
            warnings.push(format!("dup-check-skipped: {why}"));
            search_unavailable = Some(why);
        }
    }
    let related = related_rows(
        root,
        (&created.id, &created.content),
        &advised,
        &closed,
        &recorded.rows,
    );
    // The row's file is never written: its text is recorded with it.
    let mut answer = (env.record)(
        root,
        &NewBacklogRow {
            id: created.id.clone(),
            title,
            priority,
            area,
            path,
            prose: created.content.clone(),
            discovered_from: discovered_from.map(str::to_owned),
            value: row.value,
            work_type: row.work_type,
        },
        &caller,
    )?;
    answer["warnings"] = json!(warnings);
    answer["related"] = json!(related);
    answer["relatedNote"] = json!(RELATED_NOTE);
    if let Some(area) = suggested_area(&closed, &row_area) {
        answer["suggestedArea"] = json!(area);
    }
    if let Some(why) = search_unavailable {
        answer["searchUnavailable"] = json!(why);
    }
    Ok(answer)
}

/// What `related` in the `add` answer means for the adding agent.
const RELATED_NOTE: &str = "backlog add writes no edge: link the rows that matter with `fgos backlog link` (a blocking edge you are unsure of goes `--proposed --evidence <line>`)";

/// The area the nearest closed rows agree on, when it is not the area the new row named: the most common area among
/// the advised closed rows (a done plan has none), the best scored first on a tie. Advice only: the add records the
/// area it was given.
fn suggested_area(closed: &[AdvisedClosed], given: &str) -> Option<String> {
    let mut votes: Vec<(&str, usize)> = Vec::new();
    for area in closed.iter().filter_map(|row| row.area.as_deref()) {
        match votes.iter_mut().find(|(seen, _)| *seen == area) {
            Some((_, count)) => *count += 1,
            None => votes.push((area, 1)),
        }
    }
    let most = votes.iter().map(|(_, count)| *count).max()?;
    let area = votes.iter().find(|(_, count)| *count == most)?.0;
    (area != given).then(|| area.to_owned())
}

/// At most this many related rows are answered.
const RELATED_MAX: usize = 3;

/// The rows a new row is related to, each with a one-line reason: the open rows its text names (a directed phrase
/// gives its words), then the near search's advice by rank (at most [`RELATED_MAX`]), then the closed rows and done
/// plans the closed search advises. Deterministic reasons come first; a row listed once.
fn related_rows(
    root: &Path,
    (id, text): (&str, &str),
    advised: &[AdvisedRow],
    closed: &[AdvisedClosed],
    recorded: &[RecordedRow],
) -> Vec<serde_json::Value> {
    let open = open_rows(root, id, recorded).unwrap_or_default();
    let title_of = |row: &RowFile| {
        if let Some(held) = recorded.iter().find(|held| held.id == row.id) {
            return held.title.clone();
        }
        let text = String::from_utf8_lossy(&row.text);
        read_backlog_item(Path::new(&row.path), &text)
            .map(|item| item.title)
            .unwrap_or_default()
    };
    let known = |candidate: &str| open.iter().any(|row| row.id == candidate);
    let mut picked: Vec<(String, String)> = Vec::new();
    let named = fgos_work_item::query::mentions(text, id, &known)
        .into_iter()
        .map(|m| (m.to, m.evidence));
    let by_meaning = advised
        .iter()
        .enumerate()
        .map(|(rank, row)| (row.id.clone(), format!("meaning rank {}", rank + 1)));
    for (row_id, reason) in named.chain(by_meaning) {
        if picked.len() < RELATED_MAX && !picked.iter().any(|(seen, _)| *seen == row_id) {
            picked.push((row_id, reason));
        }
    }
    let closed = closed.iter().map(|row| {
        json!({
            "id": row.id,
            "title": row.title,
            "reason": format!("closed, meaning score {:.3}: already done, or the same cause", row.score),
        })
    });
    picked
        .into_iter()
        .map(|(row_id, reason)| {
            let title = open
                .iter()
                .find(|row| row.id == row_id)
                .map(title_of)
                .unwrap_or_default();
            json!({ "id": row_id, "title": title, "reason": reason })
        })
        .chain(closed)
        .collect()
}

/// One `fgos backlog add` call, as the projector read it. `input` is the `--input` file; `None` reads `stdin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacklogRequest {
    pub root: PathBuf,
    pub input: Option<String>,
    pub stdin: Option<Vec<u8>>,
    /// Set for the other verbs of the door (`set`, `link`, `show`, `query`, `import`).
    pub door: Option<DoorCall>,
}

/// One call of a verb of the grown door, read from its flags. The positionals follow the verb word: the item id or
/// artifact address (`set`, `link`, `show`), the query word and its argument (`query`), the file (`import`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DoorCall {
    pub sub: String,
    pub positional: Vec<String>,
    /// `--base`: the version the write is made on, the key of the last accepted event on the target.
    pub base: Option<String>,
    pub key: Option<String>,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub lifts: Option<String>,
    pub layer_c: Option<String>,
    pub work_type: Option<String>,
    pub ceiling: Option<String>,
    pub goal_rank: Option<u64>,
    /// `set --goal`: the goal a row serves; an empty value clears it.
    pub goal: Option<String>,
    /// `set --strategic-theme`: the strategic theme of a goal; an empty value clears it.
    pub strategic_theme: Option<String>,
    pub reviewed: Option<String>,
    pub active: Option<bool>,
    pub not_before: Option<String>,
    pub waiting_on: Option<String>,
    /// `set --host|--no-host`: the machine pin; `--prefer-host|--no-prefer-host`: the preference. `Some(None)` clears.
    pub hosts: fgos_work_item::HostFacts,
    /// `set --intent`: the owner's intent word; an empty value clears it.
    pub intent: Option<String>,
    /// `set --mission|--tier|--effort|--risk <v> --evidence <text> [--fact-source decide]` and `--done-when-facet`.
    pub value: Option<ValueFacts>,
    /// `query order --lens <codes>`: the criteria of the agent lens, comma-separated; the filters of `query ready|order`.
    pub lens: Option<String>,
    /// `claim --why`: the reason for a take other than the order's advice. `query deviations --since`: the lower bound.
    pub why: Option<String>,
    pub since: Option<String>,
    /// `set --title`; `area` and `domain` are `set`'s facts too, besides `query`'s filters.
    pub title: Option<String>,
    pub area: Option<String>,
    pub domain: Option<String>,
    pub stage: Option<String>,
    /// `set --append-note|--rewrite|--replace`: the one text command of the call; its text is `stdin`, never a flag.
    pub text_op: Option<TextOp>,
    pub stdin: Option<Vec<u8>>,
    /// `show --section <why|done-when|notes>` and `--history`.
    pub section: Option<Section>,
    pub history: bool,
    /// `import --text [--check]`: the copy of the row files' text into the record.
    pub text_copy: bool,
    pub check: bool,
    /// `link`: the relation (`source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`, `waitsFor`, `related`, `supersedes`) and its target.
    pub relations: Vec<(String, String)>,
    pub remove: bool,
    /// `link --proposed`: record the relations as proposed edges; `--accept` keeps a proposed one; `--evidence` is
    /// the one-line reason of an edge.
    pub proposed: bool,
    pub accept: bool,
    pub evidence: Option<String>,
    pub holder: Option<String>,
    pub claim_base: Option<String>,
    pub release: bool,
    pub advance: bool,
    /// `claim --handoff --to <machine>`: give the held claim to another machine. `claim --take-over`: take the claim
    /// of a holder whose presence is stale or retired.
    pub handoff: bool,
    pub to: Option<String>,
    pub take_over: bool,
}

/// What a text command of `set` does with the text on its stdin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextOp {
    AppendNote,
    Rewrite(Section),
    Replace(Section),
}

fn section_named(word: &str) -> Option<Section> {
    match word {
        "why" => Some(Section::Why),
        "done-when" => Some(Section::DoneWhen),
        "notes" => Some(Section::Notes),
        _ => None,
    }
}

/// The relation flags of `link` and the relation each names.
const LINK_FLAGS: [(&str, &str); 8] = [
    ("source", "source"),
    ("depends-on", "dependsOn"),
    ("discovered-from", "discoveredFrom"),
    ("parent", "parent"),
    ("merged-into", "mergedInto"),
    ("waits-for", "waitsFor"),
    ("related", "related"),
    ("supersedes", "supersedes"),
];

/// Reads a call of `backlog add --input <file|->` (`args[0]` is the verb) through the shared parser.
pub fn project_backlog_request(
    args: &[OsString],
    root: PathBuf,
    stdin: Option<Vec<u8>>,
) -> Result<BacklogRequest, CategorisedRefusal> {
    let refuse = |message: String| CategorisedRefusal::new("validation", message);
    let parsed = parse_args(&args[1.min(args.len())..])
        .map_err(|e| refuse(format!("bad-args: backlog: {e:?}")))?;
    let sub = match parsed.positional.first() {
        Some(sub) if BACKLOG_SUBCOMMANDS.contains(&sub.as_str()) => sub.clone(),
        Some(sub) => {
            return Err(refuse(format!(
                "bad-args: unknown backlog subcommand \"{sub}\". Available: {}",
                BACKLOG_SUBCOMMANDS.join(", ")
            )))
        }
        None => {
            return Err(refuse(format!(
                "bad-args: backlog takes a subcommand: {}",
                BACKLOG_SUBCOMMANDS.join(", ")
            )))
        }
    };
    if sub == "add" {
        if parsed.positional.len() != 1 {
            return Err(refuse(
                "bad-args: backlog takes `add --input <file|->`".to_owned(),
            ));
        }
        let input = match parsed.flag("input") {
            Some(FlagValue::One(FlagScalar::Str(path))) => path.clone(),
            _ => {
                return Err(refuse(
                    "bad-args: backlog add needs --input <file|->".to_owned(),
                ))
            }
        };
        return Ok(BacklogRequest {
            root,
            input: Some(input).filter(|path| path != "-"),
            stdin,
            door: None,
        });
    }
    let value = |name: &str| -> Result<Option<String>, CategorisedRefusal> {
        match parsed.flag(name) {
            None => Ok(None),
            Some(FlagValue::One(FlagScalar::Str(text))) => Ok(Some(text.clone())),
            Some(_) => Err(refuse(format!(
                "bad-args: backlog {sub} --{name} needs a value"
            ))),
        }
    };
    let number = |name: &str| -> Result<Option<u64>, CategorisedRefusal> {
        value(name)?
            .map(|text| {
                text.parse::<u64>().map_err(|_| {
                    refuse(format!(
                        "bad-args: backlog {sub} --{name} needs a whole number"
                    ))
                })
            })
            .transpose()
    };
    let switch = |name: &str| -> Result<bool, CategorisedRefusal> {
        match parsed.flag(name) {
            None => Ok(false),
            Some(FlagValue::One(FlagScalar::Bool)) => Ok(true),
            Some(_) => Err(refuse(format!(
                "bad-args: backlog {sub} --{name} takes no value"
            ))),
        }
    };
    let positional: Vec<String> = parsed.positional[1..].to_vec();
    // `checkpoint` and `print` take nothing: each renders and lands the portfolio of the clone.
    if sub == "checkpoint" || sub == "print" {
        if !positional.is_empty() {
            return Err(refuse(format!("bad-args: backlog {sub} takes no argument")));
        }
        return Ok(BacklogRequest {
            root,
            input: None,
            stdin,
            door: Some(DoorCall {
                sub,
                ..DoorCall::default()
            }),
        });
    }
    let most = if sub == "query" { 2 } else { 1 };
    // `import --text` copies every row file, so it names none.
    let text_copy = sub == "import" && switch("text")?;
    if text_copy && !positional.is_empty() {
        return Err(refuse(
            "bad-args: backlog import --text takes no file".to_owned(),
        ));
    }
    if !text_copy && (positional.is_empty() || positional.len() > most) {
        let what = match sub.as_str() {
            "query" => "a query word (ready, order, what-if, stale-blocked, top-unblock, goal, goals) and at most one id",
            "import" => "one file path",
            _ => "one item id or artifact address",
        };
        return Err(refuse(format!("bad-args: backlog {sub} takes {what}")));
    }
    let mut call = DoorCall {
        sub: sub.clone(),
        positional,
        base: value("base")?,
        key: value("key")?,
        ..DoorCall::default()
    };
    match sub.as_str() {
        "claim" => {
            call.holder =
                Some(value("holder")?.filter(|h| !h.is_empty()).ok_or_else(|| {
                    refuse("bad-args: backlog claim needs --holder <role>".into())
                })?);
            call.claim_base = value("claim-base")?;
            call.release = switch("release")?;
            call.advance = switch("advance")?;
            call.handoff = switch("handoff")?;
            call.to = value("to")?;
            call.take_over = switch("take-over")?;
            call.reason = value("reason")?;
            call.why = value("why")?;
            if [call.release, call.advance, call.handoff, call.take_over]
                .into_iter()
                .filter(|on| *on)
                .count()
                > 1
            {
                return Err(refuse(
                    "bad-args: backlog claim: --release, --advance, --handoff and --take-over exclude each other"
                        .into(),
                ));
            }
            if call.handoff != call.to.is_some() {
                return Err(refuse(
                    "bad-args: backlog claim: --handoff needs --to <machine-id>, and --to is only for --handoff"
                        .into(),
                ));
            }
        }
        "query" => {
            call.lens = value("lens")?;
            call.area = match (value("area")?, value("component")?) {
                (Some(a), Some(c)) if a != c => {
                    return Err(refuse(
                        "bad-args: backlog query --area and --component name the same field and must agree"
                            .to_owned(),
                    ))
                }
                (a, c) => a.or(c),
            };
            call.domain = value("domain")?;
            call.stage = value("stage")?;
            call.since = value("since")?;
            if call.lens.is_some() && call.positional.first().map(String::as_str) != Some("order") {
                return Err(refuse(
                    "bad-args: backlog query --lens is for `query order`".to_owned(),
                ));
            }
        }
        "set" => {
            call.status = value("status")?;
            call.reason = value("reason")?;
            call.lifts = value("lifts")?;
            call.layer_c = value("layer-c")?;
            call.work_type = value("work-type")?;
            call.ceiling = value("ceiling")?;
            call.intent = value("intent")?;
            call.goal_rank = number("goal-rank")?;
            call.goal = value("goal")?;
            call.strategic_theme = value("strategic-theme")?;
            call.reviewed = match parsed.flag("reviewed") {
                None => None,
                Some(FlagValue::One(FlagScalar::Str(date))) => Some(date.clone()),
                Some(_) => {
                    return Err(refuse(
                        "bad-args: backlog set --reviewed takes one date".to_owned(),
                    ))
                }
            };
            call.active = match (switch("active")?, switch("inactive")?) {
                (true, true) => {
                    return Err(refuse(
                        "bad-args: backlog set: --active and --inactive exclude each other"
                            .to_owned(),
                    ))
                }
                (true, false) => Some(true),
                (false, true) => Some(false),
                (false, false) => None,
            };
            call.not_before = value("not-before")?;
            call.waiting_on = value("waiting-on")?;
            let named =
                |flag: &str, clear: &str| -> Result<Option<Option<String>>, CategorisedRefusal> {
                    match (value(flag)?, switch(clear)?) {
                        (Some(_), true) => Err(refuse(format!(
                            "bad-args: backlog set: --{flag} and --{clear} exclude each other"
                        ))),
                        (Some(id), false) => Ok(Some(Some(id))),
                        (None, true) => Ok(Some(None)),
                        (None, false) => Ok(None),
                    }
                };
            call.hosts = fgos_work_item::HostFacts {
                host: named("host", "no-host")?,
                prefer_host: named("prefer-host", "no-prefer-host")?,
            };
            call.evidence = value("evidence")?;
            let source = value("fact-source")?.unwrap_or_else(|| "set".to_owned());
            let fact = |name: &str| -> Result<Option<ValueFact>, CategorisedRefusal> {
                Ok(value(name)?.map(|v| ValueFact {
                    value: v,
                    evidence: call.evidence.clone().unwrap_or_default(),
                    source: source.clone(),
                }))
            };
            let facts = ValueFacts {
                mission: fact("mission")?,
                tier: fact("tier")?,
                effort: fact("effort")?,
                risk: fact("risk")?,
                done_when_facet: value("done-when-facet")?
                    .map(|l| Some(l).filter(|l| !l.is_empty())),
            };
            call.value = Some(facts).filter(|f| !f.is_empty());
            call.title = value("title")?;
            call.area = value("area")?;
            call.domain = value("domain")?;
            let section = |flag: &str| -> Result<Option<Section>, CategorisedRefusal> {
                value(flag)?
                    .map(|word| {
                        section_named(&word).ok_or_else(|| {
                            refuse(format!(
                                "bad-args: backlog set --{flag} names why, done-when or notes"
                            ))
                        })
                    })
                    .transpose()
            };
            let ops: Vec<TextOp> = [
                switch("append-note")?.then_some(TextOp::AppendNote),
                section("rewrite")?.map(TextOp::Rewrite),
                section("replace")?.map(TextOp::Replace),
            ]
            .into_iter()
            .flatten()
            .collect();
            if let Some(op) = ops.first().copied() {
                let alone = DoorCall {
                    sub: call.sub.clone(),
                    positional: call.positional.clone(),
                    base: call.base.clone(),
                    key: call.key.clone(),
                    ..DoorCall::default()
                };
                if ops.len() > 1 || call != alone {
                    return Err(refuse(
                        "bad-args: backlog set takes one text command and no other change in a call".to_owned(),
                    ));
                }
                if op == TextOp::AppendNote && call.base.is_some() {
                    return Err(refuse(
                        "bad-args: backlog set --append-note takes no --base".to_owned(),
                    ));
                }
                if call.positional.first().is_some_and(|id| id.contains(':')) {
                    return Err(refuse(
                        "bad-args: backlog set: a text command names a backlog row".to_owned(),
                    ));
                }
                call.text_op = Some(op);
                call.stdin = stdin.clone();
            }
        }
        "show" => {
            call.section = value("section")?
                .map(|word| {
                    section_named(&word).ok_or_else(|| {
                        refuse(
                            "bad-args: backlog show --section names why, done-when or notes"
                                .to_owned(),
                        )
                    })
                })
                .transpose()?;
            call.history = switch("history")?;
        }
        "import" => {
            call.text_copy = text_copy;
            call.check = switch("check")?;
            if call.check && !text_copy {
                return Err(refuse(
                    "bad-args: backlog import --check is for --text".to_owned(),
                ));
            }
        }
        "link" => {
            call.remove = switch("remove")?;
            call.proposed = switch("proposed")?;
            call.accept = switch("accept")?;
            call.evidence = value("evidence")?;
            if [call.remove, call.proposed, call.accept]
                .iter()
                .filter(|on| **on)
                .count()
                > 1
            {
                return Err(refuse(
                    "bad-args: backlog link: --remove, --proposed and --accept exclude each other"
                        .to_owned(),
                ));
            }
            match call.evidence.as_deref() {
                None if call.proposed => {
                    return Err(refuse(
                        "bad-args: backlog link --proposed needs --evidence <one line>".to_owned(),
                    ))
                }
                Some(text)
                    if call.remove
                        || call.accept
                        || text.trim().is_empty()
                        || text.chars().count() > TITLE_MAX_CHARS
                        || text.contains(['\n', '\r']) =>
                {
                    return Err(refuse(format!(
                        "bad-args: backlog link --evidence is one line of at most {TITLE_MAX_CHARS} characters, and not with --remove or --accept"
                    )))
                }
                _ => {}
            }
            for (flag, relation) in LINK_FLAGS {
                if let Some(target) = value(flag)? {
                    call.relations.push((relation.to_owned(), target));
                }
            }
            if call.relations.is_empty() {
                return Err(refuse(
                    "bad-args: backlog link needs one of --source, --depends-on, --discovered-from, --parent, --merged-into, --waits-for, --related, --supersedes"
                        .to_owned(),
                ));
            }
        }
        _ => {}
    }
    Ok(BacklogRequest {
        root,
        input: None,
        stdin,
        door: Some(call),
    })
}

/// The bytes of the row: the file `--input` names, or the stdin the call carried. A confined head's path never gets
/// here: its client reads the file in its own cage and the forwarder lets only `--input -` through.
fn read_request_input(request: &BacklogRequest) -> Result<Vec<u8>, AddRefusal> {
    let bytes = match &request.input {
        Some(path) => {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .and_then(|file| file.take(INPUT_MAX_BYTES + 1).read_to_end(&mut bytes))
                .map_err(|e| {
                    AddRefusal::new("input-invalid", format!("cannot read --input {path}: {e}"))
                })?;
            bytes
        }
        None => request.stdin.clone().ok_or_else(|| {
            AddRefusal::new("input-invalid", "--input - was given and stdin was empty")
        })?,
    };
    if bytes.len() as u64 > INPUT_MAX_BYTES {
        return Err(AddRefusal::new(
            "text-over-cap",
            format!("the input is over {INPUT_MAX_BYTES} bytes"),
        ));
    }
    Ok(bytes)
}

/// The provider of `backlog add`: the composition root hands it the row recorder and the row search.
pub struct BacklogProvider {
    descriptor: ProviderDescriptor,
    env: BacklogAddEnv,
    door: Option<std::sync::Arc<DoorRunner>>,
}

/// Runs one call of the grown door (`set`, `link`, `show`, `query`, `import`) as the caller.
pub type DoorRunner =
    dyn Fn(&Path, &DoorCall, &AddCaller) -> Result<serde_json::Value, AddRefusal> + Send + Sync;

impl BacklogProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor, env: BacklogAddEnv) -> Self {
        Self {
            descriptor,
            env,
            door: None,
        }
    }

    /// Serves the other verbs of the door through `runner`.
    pub fn with_door(mut self, runner: std::sync::Arc<DoorRunner>) -> Self {
        self.door = Some(runner);
        self
    }
}

impl OperationProvider for BacklogProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request
                .input
                .downcast_ref::<BacklogRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not BacklogRequest".into())
                })?
                .clone();
            // The descriptor this provider answers to must be the one the verb's operation names: a read provider
            // never serves a write verb, and the other way round.
            let sub = request
                .door
                .as_ref()
                .map_or("add", |call| call.sub.as_str());
            if operation_for(sub) != self.descriptor.operation_id.0.as_ref() {
                return Err(ProviderError::SemanticValidation(format!(
                    "backlog {sub} is operation {}, not {}",
                    operation_for(sub),
                    self.descriptor.operation_id.0
                )));
            }
            let env = self.env.clone();
            let door = self.door.clone();
            let served = tokio::task::spawn_blocking(move || {
                if let Some(call) = &request.door {
                    let runner = door.ok_or_else(|| {
                        AddRefusal::new(
                            "door-unavailable",
                            "this host does not serve the backlog door",
                        )
                    })?;
                    // Only a write names a head: a read declared Read and Safe runs from any shell, and the print
                    // takes no name from its caller.
                    let caller =
                        if call.sub == "print" || READ_SUBCOMMANDS.contains(&call.sub.as_str()) {
                            reader_caller()
                        } else {
                            resolve_caller()?
                        };
                    return runner(&request.root, call, &caller);
                }
                let input = read_request_input(&request)?;
                add_backlog_row(&request.root, &input, resolve_caller, &env, &today_utc())
            })
            .await
            .map_err(|error| ProviderError::ProviderFailed(error.to_string()))?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match served {
                Ok(data) => ProviderOutcome::completed(
                    contract,
                    Box::new(VerbAnswer {
                        exit: 0,
                        text: None,
                        data,
                    }),
                ),
                Err(refusal) => ProviderOutcome::completed(
                    contract,
                    Box::new(CategorisedRefusal::from(refusal)),
                ),
            })
        })
    }
}

/// The host's adapters of the questions crate's ports onto Identity, Git and the process tree. They sit in this
/// file because several test binaries compile it standalone and need the caller door without the rest of the
/// wiring.
pub mod question_ports {
    use fgos_identity::{current_session, directory, machine_info, CurrentSession};
    #[cfg(unix)]
    use fgos_identity::{session_for, WriterKey};
    use fgos_questions::caller::{Caller, CallerSource};
    use fgos_questions::Refusal;
    use std::path::{Path, PathBuf};

    /// The caller as Identity knows the process `pid`: session and handle from the writer-id rule, roles from
    /// the directory entry, persona from `FGOS_HEAD_PERSONA`, the machine id, and whether an agent CLI is
    /// among the process ancestors.
    pub struct IdentityCaller {
        pub state_root: PathBuf,
        pub pid: u32,
        /// Display only; the host fills it from Session Host placement when it can be read.
        pub pane: Option<String>,
    }

    fn unresolved(detail: impl Into<String>) -> Refusal {
        Refusal::new("asker-unresolved", detail)
    }

    impl IdentityCaller {
        /// Resolves this caller using `tree` for process-ancestry checks.
        pub fn caller_with_tree(
            &self,
            tree: &dyn fgos_identity::ProcessTree,
        ) -> Result<Caller, Refusal> {
            let session = current_session(&self.state_root, self.pid)
                .map_err(|r| unresolved(format!("{}: {}", r.reason, r.detail)))?;
            build(&self.state_root, session, self.pid, self.pane.clone(), tree)
        }
    }

    impl CallerSource for IdentityCaller {
        fn caller(&self) -> Result<Caller, Refusal> {
            self.caller_with_tree(fgos_identity::os_process_tree().as_ref())
        }
    }

    #[cfg(unix)]
    /// The caller a hook payload names: the session key the agent CLI put in the payload (`source` is one of the
    /// writer-id rule's env variables, such as `CODEX_THREAD_ID`), for a hook process whose own environment does
    /// not carry it. Same id, handle and roles as [`IdentityCaller`] gives a process whose environment holds the
    /// same key.
    pub struct PayloadKeyCaller {
        pub state_root: PathBuf,
        pub pid: u32,
        pub source: &'static str,
        pub value: String,
    }

    #[cfg(unix)]
    impl CallerSource for PayloadKeyCaller {
        fn caller(&self) -> Result<Caller, Refusal> {
            let key = WriterKey {
                source: self.source,
                value: &self.value,
            };
            let session = session_for(&self.state_root, &key, None)
                .map_err(|r| unresolved(format!("{}: {}", r.reason, r.detail)))?;
            let tree = fgos_identity::os_process_tree();
            build(&self.state_root, session, self.pid, None, tree.as_ref())
        }
    }

    /// Whether `pid` runs as an agent according to `tree`: fails closed as an agent when the process table
    /// cannot be read for `pid`, otherwise true when an agent CLI is among its ancestors.
    pub fn caller_is_agent(tree: &dyn fgos_identity::ProcessTree, pid: u32) -> bool {
        tree.stat(pid).is_none()
            || tree.comm(pid).is_none()
            || fgos_identity::resolve::agent_in_ancestry(tree, Some(pid)).is_some()
    }

    /// The caller of a resolved session: roles from the directory entry, persona from `FGOS_HEAD_PERSONA`, the
    /// machine id, and whether the caller acts as an agent (an agent CLI among `pid`'s ancestors, a role with a
    /// head/lead/worker prefix, or `FGOS_HEAD_PERSONA` set; fails closed when `pid` is unreadable).
    fn build(
        state_root: &Path,
        session: CurrentSession,
        pid: u32,
        pane: Option<String>,
        tree: &dyn fgos_identity::ProcessTree,
    ) -> Result<Caller, Refusal> {
        let machine = machine_info(state_root)
            .map_err(|r| unresolved(format!("{}: {}", r.reason, r.detail)))?;
        // A session that never registered holds no role; a refusal here is "no roles", not "no caller".
        let roles = directory::resolve(
            state_root,
            &session.info.id,
            &fgos_process::facts::judge_here,
            None,
            &directory::NoTerminal,
        )
        .map(|listed| listed.roles)
        .unwrap_or_default();
        let persona = std::env::var("FGOS_HEAD_PERSONA")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let is_agent = caller_is_agent(tree, pid)
            || roles.iter().any(|role| directory::is_role_alias(role))
            || persona.is_some();
        Ok(Caller {
            session_id: session.info.id,
            handle: session.info.handle,
            roles,
            persona,
            pane,
            machine: machine.id,
            is_agent,
        })
    }
}
