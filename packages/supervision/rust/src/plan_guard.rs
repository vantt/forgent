//! The plan-file guard: which change to a `plans/<name>/plan.md` a head may land. Supervision owns the plan's
//! admission facts (its footprint and host), so the rule sits beside the portfolio; the head land frame enforces it
//! through its port before any ticket, handing in the trunk's bytes and the new bytes of each changed plan file. The
//! guard reads bytes only: no Git, no file system.
//!
//! The rules, each on when the caller's `PlanRules` asks for it:
//! - `footprint` (a lead's own paths land): the plan's `footprint` stays the same set; a deleted plan file drops it
//!   (`footprint-change-refused`).
//! - `host` (every paths land): a plan `running` at the trunk keeps its `host` (`host-change-refused`); the admission
//!   commit (trunk status `ready`) may write it.
//! - `marker` (every land): a plan whose trunk frontmatter carries `contract: plan-v1` keeps it
//!   (`plan-contract-marker-removed`).
//!
//! A file whose bytes cannot be read as a plan refuses with the code of the rule that needed to read it.

use fgos_yaml_doc::Value;

/// Which rules a land of a plan file is held to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlanRules {
    /// The plan's `footprint` may not change, and the file may not be deleted.
    pub footprint: bool,
    /// A plan `running` at the trunk keeps its `host`.
    pub host: bool,
    /// A plan marked `contract: plan-v1` at the trunk keeps the marker.
    pub marker: bool,
}

/// Why a plan-file change is refused: the rule's stable code and what the caller reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct PlanFileRefusal {
    pub code: String,
    pub detail: String,
}

fn refuse(code: &str, detail: String) -> PlanFileRefusal {
    PlanFileRefusal {
        code: code.into(),
        detail,
    }
}

/// Judge one change to `file`: `trunk` is its bytes at the trunk tip, `new` the bytes the land would commit (`None`:
/// absent). A path that is not a plan file, and a file whose bytes do not change, always pass.
pub fn plan_file_change(
    file: &str,
    trunk: Option<&[u8]>,
    new: Option<&[u8]>,
    rules: PlanRules,
) -> Result<(), PlanFileRefusal> {
    if !is_plan_file(file) || trunk == new {
        return Ok(());
    }
    if rules.footprint {
        footprint_kept(file, trunk, new)?;
    }
    // A deletion or an added file is the footprint rule's business: host and marker judge a file both sides hold.
    let (Some(trunk), Some(new)) = (trunk, new) else {
        return Ok(());
    };
    if rules.host && status_in(file, trunk).as_deref() == Some("running") {
        let host = |bytes: &[u8]| string_key_in(file, bytes, "host");
        if host(new) != host(trunk) {
            return Err(refuse(
                "host-change-refused",
                format!("{file} changes the host of a running plan"),
            ));
        }
    }
    if rules.marker {
        let marked =
            |bytes: &[u8]| string_key_in(file, bytes, "contract").as_deref() == Some("plan-v1");
        if marked(trunk) && !marked(new) {
            return Err(refuse(
                "plan-contract-marker-removed",
                format!("{file} drops `contract: plan-v1` from its frontmatter"),
            ));
        }
    }
    Ok(())
}

/// The footprint rule: the new bytes keep the trunk's footprint as a set.
fn footprint_kept(
    file: &str,
    trunk: Option<&[u8]>,
    new: Option<&[u8]>,
) -> Result<(), PlanFileRefusal> {
    let refused = |why: String| refuse("footprint-change-refused", why);
    let Some(new) = new else {
        return Err(refused(format!(
            "{file} is deleted, dropping its footprint"
        )));
    };
    let after = footprint_in(file, Some(new)).map_err(|why| {
        refused(format!(
            "{file}: the committed footprint cannot be read: {why}"
        ))
    })?;
    match footprint_in(file, trunk) {
        Ok(before) if before == after => Ok(()),
        _ => Err(refused(format!(
            "{file} changes the footprint of its own plan"
        ))),
    }
}

/// Whether `line` is a frontmatter fence (`---`, trailing whitespace or CR allowed).
fn is_fence(line: &str) -> bool {
    line.trim_end() == "---"
}

/// The top-level entries of the frontmatter block of the markdown file `file` with these bytes.
pub fn frontmatter_entries(file: &str, bytes: &[u8]) -> Result<Vec<(String, Value)>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut lines = text.lines();
    if !lines.next().is_some_and(is_fence) {
        return Err("no frontmatter block".into());
    }
    let mut front = Vec::new();
    let mut closed = false;
    for line in lines {
        if is_fence(line) {
            closed = true;
            break;
        }
        front.push(line);
    }
    if !closed {
        return Err("the frontmatter block is not closed".into());
    }
    let doc = fgos_yaml_doc::parse(
        front.join("\n").as_bytes(),
        fgos_yaml_doc::Profile::Tool,
        file,
    )
    .map_err(|e| format!("{e:?}"))?;
    let Value::Map(entries) = doc.value() else {
        return Err("the frontmatter is not a mapping".into());
    };
    Ok(entries.clone())
}

/// A frontmatter list of strings; an absent or null key is empty.
fn string_list(entries: &[(String, Value)], key: &str) -> Result<Vec<String>, String> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(Value::Seq(items)) => items
            .iter()
            .map(|v| match v {
                Value::Str(s) => Ok(s.clone()),
                _ => Err(format!("{key} holds an entry that is not a string")),
            })
            .collect(),
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(_) => Err(format!("{key} is not a list")),
    }
}

/// The frontmatter `status` of a markdown file; `None` when it has none or cannot be read.
fn status_in(file: &str, bytes: &[u8]) -> Option<String> {
    string_key_in(file, bytes, "status")
}

/// Whether `path` is `plans/<name>/plan.md`.
pub fn is_plan_file(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("plans"), Some(name), Some("plan.md"), None) if !name.is_empty()
    )
}

/// The string value of the top-level frontmatter `key` of `file` with these bytes.
pub fn string_key_in(file: &str, bytes: &[u8], key: &str) -> Option<String> {
    let entries = frontmatter_entries(file, bytes).ok()?;
    match entries.into_iter().find(|(k, _)| k == key)?.1 {
        Value::Str(s) => Some(s),
        _ => None,
    }
}

/// The sorted `footprint` in the frontmatter of the plan file `file` with these bytes; an absent file has none.
/// Only the frontmatter list is read: the rest of the plan contract is not this check's business.
fn footprint_in(file: &str, bytes: Option<&[u8]>) -> Result<Vec<String>, String> {
    let Some(bytes) = bytes else {
        return Ok(Vec::new());
    };
    let mut footprint = string_list(&frontmatter_entries(file, bytes)?, "footprint")?;
    footprint.sort();
    Ok(footprint)
}
