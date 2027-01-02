//! The fold as rows that can be kept: the same [`View::apply_converging`], run on the few rows one event touches.
//! A row's key says what it holds; [`view_from_rows`] puts them together into the view a fold from zero gives.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::event::Event;
use super::refusal::Refusal;
use super::text::{item_of, TextRow};
use super::view::{same_artifact, short_address, View};
use crate::query::is_resolved;

/// One kept row. `kind`, `status`, `area` and `open` are what rows are asked for by.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptRow {
    pub key: String,
    pub value: Value,
    pub kind: &'static str,
    pub status: Option<String>,
    pub area: Option<String>,
    pub open: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Counts {
    applied: u64,
    deviations: u64,
    stale: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Target {
    version: String,
    keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    appended: Vec<String>,
}

/// Puts a kept target row into the view as a fold from zero holds it: no entry for what it has none of.
fn hold_target(view: &mut View, target: &str, kept: Target) {
    if !kept.version.is_empty() {
        view.versions.insert(target.to_owned(), kept.version);
    }
    if !kept.keys.is_empty() {
        view.keys
            .insert(target.to_owned(), kept.keys.into_iter().collect());
    }
    if !kept.appended.is_empty() {
        view.appended_keys
            .insert(target.to_owned(), kept.appended.into_iter().collect());
    }
}

const COUNTS: &str = "n";
/// The row naming the address forms of one discussion that have an artifact row, keyed by its short address.
const FORMS: &str = "f:";
const UNREADABLE: &str = "u:";

fn unreadable(detail: impl std::fmt::Display) -> Refusal {
    Refusal::new("work-item-event-unreadable").with("detail", detail.to_string())
}

fn read<T: for<'de> Deserialize<'de>>(value: Value) -> Result<T, Refusal> {
    serde_json::from_value(value).map_err(unreadable)
}

fn plain(key: String, kind: &'static str, value: &impl Serialize) -> Result<KeptRow, Refusal> {
    Ok(KeptRow {
        key,
        value: serde_json::to_value(value).map_err(unreadable)?,
        kind,
        status: None,
        area: None,
        open: false,
    })
}

/// The row that keeps an event no program of this release can read, so every read of the view refuses it, as a
/// read of the events does.
pub fn unreadable_row(id: &str, detail: &str) -> KeptRow {
    KeptRow {
        key: format!("{UNREADABLE}{id}"),
        value: Value::String(detail.to_owned()),
        kind: "unreadable",
        status: None,
        area: None,
        open: false,
    }
}

/// The row of the text fold `event` changes, given the rows kept so far through `load`: one row per item, under
/// its id. `None` for an event of a plan or a discussion, or one that leaves the row as it was.
pub fn apply_text_kept(
    load: &mut dyn FnMut(&str) -> Result<Option<Value>, Refusal>,
    event: &Event,
) -> Result<Option<KeptRow>, Refusal> {
    let Some(id) = item_of(event) else {
        return Ok(None);
    };
    let before: Option<TextRow> = load(id)?.map(read).transpose()?;
    let mut row = before.clone().unwrap_or_default();
    row.apply(event);
    if before.as_ref() == Some(&row) {
        return Ok(None);
    }
    plain(id.to_owned(), "text", &row).map(Some)
}

/// The rows `event` changes, given the rows kept so far through `load`.
pub fn apply_kept(
    load: &mut dyn FnMut(&str) -> Result<Option<Value>, Refusal>,
    event: &Event,
) -> Result<Vec<KeptRow>, Refusal> {
    let target = event.target();
    let mut counts: Counts = load(COUNTS)?.map(read).transpose()?.unwrap_or_default();
    let mut view = View::default();
    if let Some(value) = load(&format!("i:{target}"))? {
        view.items.insert(target.to_owned(), read(value)?);
    }
    // An event on `<plan>#<phase>` also reads the claim of `<plan>`.
    let base = target.split('#').next().unwrap_or(target);
    // What is recorded on one form of a discussion stands on all of them, so every form is read with it.
    let short = short_address(base);
    let forms: BTreeSet<String> = match &short {
        Some(short) => load(&format!("{FORMS}{short}"))?
            .map(read)
            .transpose()?
            .unwrap_or_default(),
        None => BTreeSet::new(),
    };
    for address in [target, base]
        .into_iter()
        .chain(short.as_deref())
        .chain(forms.iter().map(String::as_str))
    {
        if let Some(value) = load(&format!("a:{address}"))? {
            view.artifacts.insert(address.to_owned(), read(value)?);
        }
    }
    if let Some(value) = load(&format!("t:{target}"))? {
        hold_target(&mut view, target, read(value)?);
    }
    let before = view.clone();
    view.apply_converging(1, event);

    counts.applied += 1;
    let mut rows = Vec::new();
    if let Some(item) = view.items.get(target) {
        if before.items.get(target) != Some(item) {
            let mut row = plain(format!("i:{target}"), "item", item)?;
            row.status = Some(item.status.clone());
            row.area = Some(item.area.clone());
            row.open = !is_resolved(&item.status);
            rows.push(row);
        }
    }
    for (address, artifact) in &view.artifacts {
        if before.artifacts.get(address) != Some(artifact) {
            let mut row = plain(format!("a:{address}"), "artifact", artifact)?;
            row.status = artifact.status.clone();
            row.open = artifact.status.as_deref().is_none_or(|s| !is_resolved(s));
            rows.push(row);
        }
    }
    if let Some(short) = &short {
        let known: BTreeSet<String> = view
            .artifacts
            .keys()
            .filter(|address| same_artifact(address, base))
            .cloned()
            .collect();
        if known != forms {
            rows.push(plain(format!("{FORMS}{short}"), "forms", &known)?);
        }
    }
    if view.version(target) != before.version(target)
        || view.appended_keys.get(target) != before.appended_keys.get(target)
    {
        let held = |keys: &BTreeMap<String, BTreeSet<String>>| {
            keys.get(target).into_iter().flatten().cloned().collect()
        };
        let kept = Target {
            version: view.version(target).to_owned(),
            keys: held(&view.keys),
            appended: held(&view.appended_keys),
        };
        rows.push(plain(format!("t:{target}"), "target", &kept)?);
    }
    for deviation in &view.deviations {
        counts.deviations += 1;
        let key = format!("d:{:012}", counts.deviations);
        rows.push(plain(key, "deviation", deviation)?);
    }
    for stale in &view.stale_epoch_events {
        counts.stale += 1;
        let key = format!("s:{:012}", counts.stale);
        rows.push(plain(key, "stale", stale)?);
    }
    rows.push(plain(COUNTS.to_owned(), "count", &counts)?);
    Ok(rows)
}

/// The view the kept rows stand for. Rows may come in any order.
pub fn view_from_rows(rows: impl IntoIterator<Item = (String, Value)>) -> Result<View, Refusal> {
    let rows: BTreeMap<String, Value> = rows.into_iter().collect();
    let mut view = View::default();
    for (key, value) in rows {
        if let Some(id) = key.strip_prefix("i:") {
            view.items.insert(id.to_owned(), read(value)?);
        } else if let Some(address) = key.strip_prefix("a:") {
            view.artifacts.insert(address.to_owned(), read(value)?);
        } else if let Some(target) = key.strip_prefix("t:") {
            hold_target(&mut view, target, read(value)?);
        } else if key.starts_with("d:") {
            view.deviations.push(read(value)?);
        } else if key.starts_with("s:") {
            view.stale_epoch_events.push(read(value)?);
        } else if key == COUNTS {
            view.sequence = read::<Counts>(value)?.applied;
        } else if key.starts_with(UNREADABLE) {
            return Err(unreadable(value));
        }
    }
    Ok(view)
}
