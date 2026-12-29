//! The item file: the rendered frontmatter of an item from the view, and the same fields read back from a file.

use std::collections::BTreeMap;

use fgos_yaml_doc::{write_frontmatter, Value as YamlValue};

use super::blob::blob_sha;
use super::frontmatter::{emit_entry, entries, patch_front, split, Field, ParseError};
use crate::model::checks::{check_classification, check_link};
use crate::model::item::{held_priority, Item};
use crate::model::refusal::{code, Refusal};
use crate::model::stage::{derive_stage, StageInput};
use crate::model::view::View;
use crate::model::vocabulary::vocabulary;
use crate::Registry;

/// What an item with no `domain` or `workType` line belongs to; a line naming either value is not written.
pub const DEFAULT_DOMAIN: &str = "coding";
pub const DEFAULT_WORK_TYPE: &str = "feature";

/// Fields an item file carries, in file order. The first seven in their legacy order keep today's layout; the
/// store-owned facts a legacy file never had follow, `created` and `createdBy` stay last.
pub const ITEM_KEYS: [&str; 27] = [
    "id",
    "title",
    "status",
    "statusC",
    "priority",
    "area",
    "domain",
    "workType",
    "workflow",
    "workflowDigest",
    "source",
    "dependsOn",
    "discoveredFrom",
    "parent",
    "mergedInto",
    "goal",
    "goalRank",
    "strategicTheme",
    "reviewed",
    "active",
    "ceiling",
    "intent",
    "parkReason",
    "notBefore",
    "waitingOn",
    "created",
    "createdBy",
];

/// Derived facts: never rendered, and a file that carries one is refused on import.
pub const DERIVED_KEYS: [&str; 3] = ["stage", "step", "statusCategory"];

pub type Fields = BTreeMap<String, Field>;

/// The priority names, in rank order, from the vocabulary contract the model embeds (the model's
/// `Vocabulary` does not carry the list yet, so this reads the same document).
pub fn priorities() -> &'static [String] {
    static CELL: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        let doc: serde_json::Value = serde_json::from_str(include_str!(
            "../../../contracts/work-item-vocabulary.v2.json"
        ))
        .expect("work-item-vocabulary.v2.json parses");
        doc["priorities"]
            .as_array()
            .expect("vocabulary lists priorities")
            .iter()
            .filter_map(|p| p.as_str().map(str::to_string))
            .collect()
    })
}

/// The reason code of a field a file wrote in a shape the item cannot hold (a required fact dropped, a
/// priority outside the vocabulary, a value of the wrong type). The refusal contract has no code for it yet.
pub const INVALID_FIELD: &str = "invalid-field";

pub(crate) fn invalid(field: &str, reason: &str) -> Refusal {
    Refusal::new(INVALID_FIELD)
        .with("field", field)
        .with("reason", reason)
}

/// A file's value must be a value the item's field can hold.
pub(crate) fn check_shape(field: &str, now: Option<&Field>) -> Result<(), Refusal> {
    match field {
        "title" | "area" => {
            let text = now.and_then(Field::text).map(str::trim);
            if matches!(text, None | Some("")) {
                return Err(invalid(field, "required"));
            }
        }
        // `P0` is the only priority a file may name; no line is none.
        "priority" => {
            let text = now.and_then(Field::text).map(str::trim);
            if !matches!(text, None | Some("") | Some("P0")) {
                return Err(invalid(field, "not-in-vocabulary"));
            }
        }
        "goalRank" if now.is_some_and(|f| !matches!(f, Field::Int(i) if *i >= 0)) => {
            return Err(invalid(field, "not-an-integer"))
        }
        "active" if now.is_some_and(|f| !matches!(f, Field::Bool(_))) => {
            return Err(invalid(field, "not-a-boolean"))
        }
        "source" | "dependsOn" if now.is_some_and(|f| !matches!(f, Field::List(_))) => {
            return Err(invalid(field, "not-a-list"))
        }
        _ => {}
    }
    Ok(())
}

/// A file that writes a fact the door owns (the stage it derives, the workflow it runs, the owner's intent) is
/// refused.
pub(crate) fn refuse_by_hand(field: &str) -> Refusal {
    Refusal::new(code::HAND_WRITTEN_STAGE)
        .with("stage", field)
        .with("field", field)
}

/// The rendered fields of an item. The status is the layer-b name when the item has one, the layer-a name
/// otherwise; an unset optional fact has no line.
pub fn item_fields(item: &Item) -> Fields {
    let mut f = Fields::new();
    let text = |f: &mut Fields, key: &str, v: &str| {
        f.insert(key.to_string(), Field::Str(v.to_string()));
    };
    let opt = |f: &mut Fields, key: &str, v: &Option<String>| {
        if let Some(v) = v {
            f.insert(key.to_string(), Field::Str(v.clone()));
        }
    };
    text(&mut f, "id", &item.id);
    text(&mut f, "title", &item.title);
    text(
        &mut f,
        "status",
        item.status_b.as_deref().unwrap_or(&item.status),
    );
    opt(&mut f, "statusC", &item.status_c);
    // Only `P0` is rendered: the retired P1-P3 and the empty priority have no line (VO-D10).
    if item.priority == "P0" {
        text(&mut f, "priority", &item.priority);
    }
    text(&mut f, "area", &item.area);
    if item.domain != DEFAULT_DOMAIN {
        text(&mut f, "domain", &item.domain);
    }
    if item.work_type != DEFAULT_WORK_TYPE {
        text(&mut f, "workType", &item.work_type);
    }
    opt(&mut f, "workflow", &item.workflow);
    opt(&mut f, "workflowDigest", &item.workflow_digest);
    for (key, list) in [
        ("source", &item.links.source),
        ("dependsOn", &item.links.depends_on),
    ] {
        if !list.is_empty() {
            f.insert(key.to_string(), Field::List(list.clone()));
        }
    }
    opt(&mut f, "discoveredFrom", &item.links.discovered_from);
    opt(&mut f, "parent", &item.links.parent);
    opt(&mut f, "mergedInto", &item.links.merged_into);
    opt(&mut f, "goal", &item.goal);
    if let Some(rank) = item.goal_rank {
        f.insert("goalRank".into(), Field::Int(rank as i64));
    }
    opt(&mut f, "strategicTheme", &item.strategic_theme);
    opt(&mut f, "reviewed", &item.reviewed);
    if let Some(active) = item.active {
        f.insert("active".into(), Field::Bool(active));
    }
    if let Some(ceiling) = &item.ceiling {
        let ceiling = vocabulary().stage_name(ceiling);
        f.insert("ceiling".into(), Field::Str(ceiling.to_string()));
    }
    if let Some(intent) = &item.intent {
        f.insert("intent".into(), Field::Str(intent.word.clone()));
    }
    opt(&mut f, "parkReason", &item.park_reason);
    opt(&mut f, "notBefore", &item.not_before);
    opt(&mut f, "waitingOn", &item.waiting_on);
    text(&mut f, "created", &item.created);
    opt(&mut f, "createdBy", &item.created_by);
    f
}

/// The frontmatter text of an item: its rendered fields in file order.
pub fn render_frontmatter(item: &Item) -> String {
    let fields = item_fields(item);
    let mut out = String::new();
    for key in ITEM_KEYS {
        if let Some(field) = fields.get(key) {
            out.push_str(&emit_entry(key, field));
        }
    }
    out
}

/// A rendered item file and the blob sha it would be stored under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedItem {
    pub text: String,
    pub blob_sha: String,
}

/// The item file: rendered frontmatter, then `prose` byte for byte (what follows the closing fence of the
/// file today, see [`prose_of`]). `unknown-item` for an id the view does not hold.
pub fn render_item(view: &View, id: &str, prose: &str) -> Result<RenderedItem, Refusal> {
    let item = view
        .items
        .get(id)
        .ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", id))?;
    render_new(item, prose)
}

/// A new item file: the frontmatter block written by `fgos-yaml-doc`, so its quoting is the crate's, then
/// `prose` byte for byte.
fn render_new(item: &Item, prose: &str) -> Result<RenderedItem, Refusal> {
    let fields = item_fields(item);
    let meta: Vec<(String, YamlValue)> = ITEM_KEYS
        .iter()
        .filter_map(|key| {
            let value = match fields.get(*key)? {
                Field::Str(s) | Field::Raw(s) => YamlValue::Str(s.clone()),
                Field::Int(i) => YamlValue::Int(*i),
                Field::Bool(b) => YamlValue::Bool(*b),
                Field::List(items) => {
                    YamlValue::Seq(items.iter().cloned().map(YamlValue::Str).collect())
                }
            };
            Some((key.to_string(), value))
        })
        .collect();
    let text = write_frontmatter(meta, prose, "item.md").map_err(|e| {
        Refusal::new("frontmatter-invalid")
            .with("id", item.id.clone())
            .with("detail", format!("{e:?}"))
    })?;
    let blob_sha = blob_sha(&text);
    Ok(RenderedItem { text, blob_sha })
}

/// The item file patched from the file `text` already is: each rendered key is set to the view's value (a
/// value the file already reads as is left as written) or dropped when the view does not hold it, a key the
/// file lacks is inserted in file order, and every other byte stays: frontmatter entries this module does not
/// render (a `planner:` or `host:` line, say), comments, the prose. A `domain` or `workType` line naming the
/// default is kept. A text without frontmatter is taken as prose. `unknown-item` for an id the view does not
/// hold.
pub fn render_item_over(view: &View, id: &str, text: &str) -> Result<RenderedItem, Refusal> {
    let item = view
        .items
        .get(id)
        .ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", id))?;
    let Some(parts) = split(text) else {
        return render_new(item, text);
    };
    let (head, front, close, body) = (parts.head, parts.front, parts.close, parts.body);
    let present = entries(front);
    let mut wanted = item_fields(item);
    // A file written before P1-P3 were retired keeps its line as written: it reads as no priority, so the render
    // neither drops it (a rewrite of every old row) nor adds one to a row that has none (VO-D10).
    if !wanted.contains_key("priority") {
        if let Some(legacy) = present.iter().find(|e| {
            e.key == "priority"
                && matches!(&e.field, Field::Str(v) if matches!(v.trim(), "P1" | "P2" | "P3"))
        }) {
            wanted.insert("priority".to_owned(), legacy.field.clone());
        }
    }
    let edits: Vec<(&str, Option<&Field>)> = ITEM_KEYS
        .iter()
        .filter_map(|key| {
            let want = wanted.get(*key);
            let default_line = want.is_none()
                && present
                    .iter()
                    .find(|e| e.key == *key)
                    .is_some_and(|e| match (*key, &e.field) {
                        ("domain", Field::Str(v)) => v == DEFAULT_DOMAIN,
                        ("workType", Field::Str(v)) => v == DEFAULT_WORK_TYPE,
                        _ => false,
                    });
            (!default_line).then_some((*key, want))
        })
        .collect();
    let text = format!(
        "{head}{}{close}{body}",
        patch_front(front, &ITEM_KEYS, &edits)
    );
    let blob_sha = blob_sha(&text);
    Ok(RenderedItem { text, blob_sha })
}

/// The prose of an item file: everything after its closing fence.
pub fn prose_of(text: &str) -> Result<&str, ParseError> {
    split(text)
        .map(|s| s.body)
        .ok_or_else(|| ParseError("no frontmatter".into()))
}

/// The item fields a file carries: the rendered keys and the derived ones, with `domain` and `workType` left
/// out when they name the default (an item file need not say them).
pub fn item_fields_of_text(text: &str) -> Result<Fields, ParseError> {
    let parts = split(text).ok_or_else(|| ParseError("no frontmatter".into()))?;
    let mut fields = Fields::new();
    for entry in entries(parts.front) {
        let known =
            ITEM_KEYS.contains(&entry.key.as_str()) || DERIVED_KEYS.contains(&entry.key.as_str());
        let default = match (entry.key.as_str(), &entry.field) {
            ("domain", Field::Str(v)) => v == DEFAULT_DOMAIN,
            ("workType", Field::Str(v)) => v == DEFAULT_WORK_TYPE,
            // A file written before P1-P3 were retired still names one; it reads as no priority.
            ("priority", Field::Str(v)) => matches!(v.trim(), "" | "P1" | "P2" | "P3"),
            _ => false,
        };
        if known && !default {
            fields.entry(entry.key).or_insert(entry.field);
        }
    }
    if let Some(Field::Str(ceiling)) = fields.get_mut("ceiling") {
        *ceiling = vocabulary().stage_name(ceiling).to_string();
    }
    Ok(fields)
}

/// The event value of a rendered field: a list stays a list, a rank a number, a flag a flag, so a fold reads
/// back exactly what the file said.
pub fn event_value(field: &Field) -> serde_json::Value {
    match field {
        Field::Str(s) => serde_json::Value::String(s.clone()),
        Field::Int(i) => serde_json::json!(i),
        Field::Bool(b) => serde_json::json!(b),
        Field::List(items) => serde_json::json!(items),
        Field::Raw(s) => serde_json::Value::String(s.trim().to_string()),
    }
}

/// The item a row file creates when the record does not hold its id yet: the initial load. Every fact the file
/// carries becomes the item's, the layer-b status it shows becomes its layer-a status, and the stage is derived
/// from what it says. A fact the door owns (the stage, the workflow), a value the item cannot hold, a
/// classification the registry does not have, and a link target the record does not hold are refused the way the
/// same edit is refused on an item the record has; `today` is the `created` date a file without one gets.
pub fn item_of_text(
    view: &View,
    registry: &dyn Registry,
    id: &str,
    text: &str,
    today: &str,
) -> Result<Item, Refusal> {
    let fields = item_fields_of_text(text).map_err(|e| invalid("frontmatter", &e.0))?;
    for field in ["workflow", "workflowDigest", "intent"] {
        if fields.contains_key(field) {
            return Err(refuse_by_hand(field));
        }
    }
    for field in DERIVED_KEYS {
        if fields.contains_key(field) {
            return Err(refuse_by_hand(field));
        }
    }
    for (key, field) in &fields {
        check_shape(key, Some(field))?;
    }
    if let Some(named) = fields.get("id").and_then(Field::text).map(str::trim) {
        if named != id {
            return Err(invalid("id", "does-not-name-the-file"));
        }
    }
    let value = |key: &str| {
        fields
            .get(key)
            .and_then(Field::text)
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    };
    let required = |key: &str| value(key).ok_or_else(|| invalid(key, "required"));
    let domain = value("domain").unwrap_or_else(|| DEFAULT_DOMAIN.to_string());
    let work_type = value("workType").unwrap_or_else(|| DEFAULT_WORK_TYPE.to_string());
    let ceiling = value("ceiling");
    check_classification(registry, &domain, &work_type, ceiling.as_deref())?;
    let spec = registry.domain(&domain).unwrap_or_default();
    // The file shows the layer-b name when the item has one; a file writing a layer-a name directly is read as
    // the transition path reads it, and a name the vocabulary does not declare is refused.
    let shown = required("status")?;
    let status = spec.a_of_b(&shown).unwrap_or_else(|| shown.clone());
    if !vocabulary().layer_a_statuses.contains_key(&status) {
        return Err(invalid("status", "not-in-vocabulary"));
    }
    if let Some(c) = value("statusC") {
        spec.check_layer_c(&work_type, &c, &status)?;
    }
    let stage = derive_stage(
        spec.workflows
            .get(&work_type)
            .unwrap_or(&spec.default_workflow),
        &StageInput {
            domain: &domain,
            work_type: &work_type,
            status: &status,
            ceiling: ceiling.as_deref(),
            ..StageInput::default()
        },
    )?;
    let mut item = Item::blank(id);
    item.title = required("title")?;
    item.priority = held_priority(&value("priority").unwrap_or_default());
    item.area = required("area")?;
    item.domain = domain;
    item.work_type = work_type;
    item.status_category = vocabulary().category(&status);
    if status != shown {
        item.status_b = Some(shown);
    }
    item.status = status;
    item.status_c = value("statusC");
    item.stage = Some(stage.stage);
    item.step = stage.step;
    item.ceiling = ceiling;
    item.goal = value("goal");
    item.goal_rank = fields.get("goalRank").and_then(|f| match f {
        Field::Int(rank) => u64::try_from(*rank).ok(),
        _ => None,
    });
    item.strategic_theme = value("strategicTheme");
    item.reviewed = value("reviewed");
    item.active = fields.get("active").and_then(|f| match f {
        Field::Bool(active) => Some(*active),
        _ => None,
    });
    item.park_reason = value("parkReason");
    item.not_before = value("notBefore");
    item.waiting_on = value("waitingOn");
    item.created = value("created").unwrap_or_else(|| today.get(..10).unwrap_or(today).to_string());
    item.created_by = value("createdBy");
    let list = |key: &str| match fields.get(key) {
        Some(Field::List(targets)) => targets.clone(),
        Some(field) => field
            .text()
            .map(|t| vec![t.to_string()])
            .unwrap_or_default(),
        None => Vec::new(),
    };
    item.links.source = list("source");
    item.links.depends_on = list("dependsOn");
    item.links.discovered_from = value("discoveredFrom");
    item.links.parent = value("parent");
    item.links.merged_into = value("mergedInto");
    // The links are checked against the record as this row would leave it: the row is its own first item.
    let mut after = view.clone();
    after.items.insert(id.to_string(), item.clone());
    let mut links: Vec<(&str, &str)> = item
        .links
        .source
        .iter()
        .map(|t| ("source", t.as_str()))
        .collect();
    links.extend(
        item.links
            .depends_on
            .iter()
            .map(|t| ("dependsOn", t.as_str())),
    );
    for (relation, slot) in [
        ("discoveredFrom", &item.links.discovered_from),
        ("parent", &item.links.parent),
        ("mergedInto", &item.links.merged_into),
    ] {
        if let Some(target) = slot {
            links.push((relation, target.as_str()));
        }
    }
    for (relation, target) in links {
        check_link(&after, id, relation, target)?;
    }
    Ok(item)
}
