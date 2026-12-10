//! The item file: the rendered frontmatter of an item from the view, and the same fields read back from a file.

use std::collections::BTreeMap;

use fgos_yaml_doc::{write_frontmatter, Value as YamlValue};

use super::blob::blob_sha;
use super::frontmatter::{emit_entry, entries, patch_front, split, Field, ParseError};
use crate::model::item::Item;
use crate::model::refusal::{code, Refusal};
use crate::model::view::View;

/// What an item with no `domain` or `workType` line belongs to; a line naming either value is not written.
pub const DEFAULT_DOMAIN: &str = "coding";
pub const DEFAULT_WORK_TYPE: &str = "feature";

/// Fields an item file carries, in file order. The first seven in their legacy order keep today's layout; the
/// store-owned facts a legacy file never had follow, `created` and `createdBy` stay last.
pub const ITEM_KEYS: [&str; 25] = [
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
    "reviewed",
    "active",
    "ceiling",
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
    text(&mut f, "priority", &item.priority);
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
    opt(&mut f, "reviewed", &item.reviewed);
    if let Some(active) = item.active {
        f.insert("active".into(), Field::Bool(active));
    }
    opt(&mut f, "ceiling", &item.ceiling);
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
    let wanted = item_fields(item);
    let present = entries(front);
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
            _ => false,
        };
        if known && !default {
            fields.entry(entry.key).or_insert(entry.field);
        }
    }
    Ok(fields)
}
