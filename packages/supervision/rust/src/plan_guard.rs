//! The plan-file guard: which change to a plan file a head may land. Which files are plans is not the guard's: each
//! domain pack declares its plan model (`planModel` of its `pack.yaml`: the file glob and the `contract:` id its plans
//! carry), and the caller hands the declared models in; a file no model covers is not judged at all. The envelope keys
//! the rules read (`status`, `footprint`, `host` and the claim lines) are the platform's and fixed here, so no pack can
//! rename one away. Supervision owns the plan's admission facts (its footprint and host), so the rule sits beside the
//! portfolio; the head land frame enforces it through its port before any ticket, handing in the trunk's bytes and the
//! new bytes of each changed plan file. The guard reads bytes only: no Git, no file system.
//!
//! The rules, each on when the caller's `PlanRules` asks for it, for a file a model covers:
//! - `footprint` (a lead's own paths land): the plan's `footprint` stays the same set; a deleted plan file drops it
//!   (`footprint-change-refused`).
//! - `host` (every paths land): a plan `running` at the trunk keeps its `host` (`host-change-refused`); the admission
//!   commit (trunk status `ready`) may write it.
//! - `marker` (every land): a plan whose trunk frontmatter carries its model's `contract:` id keeps it
//!   (`plan-contract-marker-removed`). A covered file with no id or another id is still held to the other rules.
//! - `lane` (every land): a plan file the trunk has keeps its `lane` line, whatever its status: not added, not
//!   dropped, not changed (`lane-change-refused`). A fast plan's lane carries its approved case frame, so a head must
//!   not lift its own ceiling; a file the trunk lacks (the fast-lane door's first land) is free.
//! - `claim` (a branch land): the plan's claim lines (`lead`, `planner`, `host`, `base`) are the work-item record's,
//!   written only through its claim path and its render, so a branch keeps them as the trunk has them, and a plan
//!   file the branch adds carries none (`claim-not-held`).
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
    /// A plan marked with its model's `contract:` id at the trunk keeps the marker.
    pub marker: bool,
    /// The plan's claim lines stay as the trunk has them.
    pub claim: bool,
    /// A plan the trunk has keeps its `lane`.
    pub lane: bool,
}

/// One declared plan model: the files that are plans (`files`, a repository-relative path glob) and the `contract:` id
/// a plan of this model carries (`contract`). The host reads it from the pack manifests the release ships.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanModel {
    pub contract: String,
    pub files: String,
}

impl PlanModel {
    /// Whether this model's glob covers the repository-relative `path`.
    pub fn covers(&self, path: &str) -> bool {
        fgos_write_scope::matches(path.as_bytes(), std::slice::from_ref(&self.files))
            .unwrap_or(false)
    }
}

/// The model whose glob covers `path`, if any. The host refuses two models whose globs can meet, so at most one does.
pub fn model_for<'a>(models: &'a [PlanModel], path: &str) -> Option<&'a PlanModel> {
    models.iter().find(|model| model.covers(path))
}

/// The frontmatter keys that state a plan's claim; only the work-item door's claim path writes them.
pub const CLAIM_KEYS: [&str; 4] = ["lead", "planner", "host", "base"];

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
/// absent), `models` the declared plan models. A path no model covers, and a file whose bytes do not change, always
/// pass.
pub fn plan_file_change(
    models: &[PlanModel],
    file: &str,
    trunk: Option<&[u8]>,
    new: Option<&[u8]>,
    rules: PlanRules,
) -> Result<(), PlanFileRefusal> {
    let Some(model) = model_for(models, file) else {
        return Ok(());
    };
    if trunk == new {
        return Ok(());
    }
    if rules.footprint {
        footprint_kept(file, trunk, new)?;
    }
    if rules.claim {
        if let Some(new) = new {
            claim_kept(file, trunk, new)?;
        }
    }
    // A deletion or an added file is the footprint rule's business: host and marker judge a file both sides hold.
    let (Some(trunk), Some(new)) = (trunk, new) else {
        return Ok(());
    };
    if rules.lane {
        let lane = |bytes: &[u8]| string_key_in(file, bytes, "lane");
        if lane(new) != lane(trunk) {
            return Err(refuse(
                "lane-change-refused",
                format!("{file} changes the lane of its plan"),
            ));
        }
    }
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
        let marked = |bytes: &[u8]| {
            string_key_in(file, bytes, "contract").as_deref() == Some(model.contract.as_str())
        };
        if marked(trunk) && !marked(new) {
            return Err(refuse(
                "plan-contract-marker-removed",
                format!(
                    "{file} drops `contract: {}` from its frontmatter",
                    model.contract
                ),
            ));
        }
    }
    Ok(())
}

/// The claim rule: each claim line of the new bytes is the trunk's (none for a file the trunk lacks).
fn claim_kept(file: &str, trunk: Option<&[u8]>, new: &[u8]) -> Result<(), PlanFileRefusal> {
    let line = |bytes: Option<&[u8]>, key: &str| {
        let entries = bytes.map(|b| frontmatter_entries(file, b)).transpose();
        entries.map(|entries| {
            entries
                .unwrap_or_default()
                .into_iter()
                .find(|(k, _)| k == key)
                .map(|(_, value)| value)
        })
    };
    for key in CLAIM_KEYS {
        let after = line(Some(new), key).map_err(|why| {
            refuse(
                "claim-not-held",
                format!("{file}: the claim lines cannot be read: {why}"),
            )
        })?;
        let before = line(trunk, key).unwrap_or(None);
        if after != before {
            return Err(refuse(
                "claim-not-held",
                format!(
                    "{file} changes its `{key}` claim line; a plan's claim is set through `fgos backlog claim`, \
                     never by a branch"
                ),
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
pub fn string_list(entries: &[(String, Value)], key: &str) -> Result<Vec<String>, String> {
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
