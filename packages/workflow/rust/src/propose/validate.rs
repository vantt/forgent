//! A proposed set of slices, checked against the repository before anyone is asked.
//!
//! A proposal is judgment on paper; this module compares it with what is really there and refuses by name, never
//! repairs it quietly. The checks are pure over the [`RepoReads`] port, so a test needs no repository; [`FsRepo`] is
//! the real set over a checkout. A slice writes what it declared and nothing is added to it: which tests exercise the
//! code it changes is the domain's knowledge, and its verify runs them.
//!
//! A slice that names a directory or a glob must have been classified with the files below it (a scope still left in
//! `unresolvedScopes` is refused): the rigor of a slice is only as honest as the paths it was judged on.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use fgos_write_scope::globs_meet;
use serde_json::{json, Map, Value};

use super::classify::normalize_write;
use super::{rank, Refused};
use crate::definition::guide::RIGOR_ORDER;

/// Trees no slice may write: the repository's own bookkeeping and installed dependencies, and, for a slice that
/// dispatches, the run-state store (no declared scope ever covers it, so nothing there could be committed).
const FORBIDDEN_WRITE_ROOTS: [&str; 2] = [".git", "node_modules"];
const STORE_ROOT: &str = ".fgos";

const SKIPPED_DIRECTORIES: [&str; 4] = [".git", "node_modules", "target", ".fgos"];
/// Whole checkouts of agent sessions live here; their copies of the repository are not the repository.
const SKIPPED_PATHS: [&str; 1] = [".claude/worktrees"];

/// What a repository path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    File,
    Dir,
    Link,
}

impl Stat {
    pub fn name(self) -> &'static str {
        match self {
            Stat::File => "file",
            Stat::Dir => "dir",
            Stat::Link => "link",
        }
    }
}

/// The reads a proposal needs from a checkout.
pub trait RepoReads {
    /// What `rel` is, without following a symbolic link anywhere on the way.
    fn stat(&self, rel: &str) -> Option<Stat>;
    /// The repository files under a directory or glob, sorted.
    fn list_files(&self, scope: &str) -> Vec<String>;
}

fn segments_of(file: &str) -> Vec<String> {
    file.split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .map(str::to_string)
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteKind {
    Glob,
    Dir,
    File,
    NewFile,
}

/// A write path as the repository reads it (its kind, path, scope and cover), or the refusal code and detail.
type Judged = Result<(WriteKind, String, Option<String>, Vec<String>), (&'static str, String)>;

struct Described {
    raw: String,
    found: Judged,
}

/// How one write path reads against the repository; `cover` is the path as a glob (a directory covers everything
/// below it), which is what the overlap check compares.
fn describe_write(raw: &str, repo: &dyn RepoReads, dispatches: bool) -> Described {
    let found = (|| {
        let normalized = normalize_write(raw).map_err(|e| ("write-path-invalid", e.message))?;
        let (path, segments, glob) = (normalized.path, normalized.segments, normalized.glob);
        let mut forbidden: Vec<&str> = FORBIDDEN_WRITE_ROOTS.to_vec();
        if dispatches {
            forbidden.push(STORE_ROOT);
        }
        if let Some(inside) = segments.iter().find(|s| forbidden.contains(&s.as_str())) {
            return Err((
                "write-path-forbidden",
                format!("\"{path}\" is under {inside}, which no slice may write"),
            ));
        }
        if glob {
            if let Some(reached) = forbidden
                .iter()
                .find(|root| globs_meet(&segments, &[root.to_string(), "**".into()]))
            {
                return Err((
                    "write-path-forbidden",
                    format!("\"{path}\" reaches {reached}, which no slice may write; name the directories it is meant for"),
                ));
            }
            let scope = if path == "**" {
                ".".to_string()
            } else {
                path.clone()
            };
            return Ok((WriteKind::Glob, path, Some(scope), segments));
        }
        match repo.stat(&path) {
            Some(Stat::Link) => {
                return Err((
                    "write-path-forbidden",
                    format!("\"{path}\" goes through a symbolic link, so it may lead outside the repository or to a path another slice names"),
                ))
            }
            Some(Stat::Dir) => {
                let mut cover = segments.clone();
                cover.push("**".into());
                return Ok((WriteKind::Dir, path.clone(), Some(path), cover));
            }
            Some(Stat::File) => return Ok((WriteKind::File, path, None, segments)),
            None => {}
        }
        let parent = if segments.len() == 1 {
            ".".to_string()
        } else {
            segments[..segments.len() - 1].join("/")
        };
        let parent_found = repo.stat(&parent);
        if parent_found == Some(Stat::Link) {
            return Err((
                "write-path-forbidden",
                format!("\"{path}\" is in a directory reached through a symbolic link"),
            ));
        }
        if !raw.trim_end().ends_with('/') && parent_found == Some(Stat::Dir) {
            return Ok((WriteKind::NewFile, path, None, segments));
        }
        Err((
            "write-path-missing",
            format!(
                "\"{path}\" does not exist and neither does the directory a new file would go in"
            ),
        ))
    })();
    Described {
        raw: raw.to_string(),
        found,
    }
}

fn str_of<'a>(slice: &'a Value, key: &str) -> Option<&'a str> {
    slice.get(key).and_then(Value::as_str)
}

fn id_of(slice: &Value) -> &str {
    str_of(slice, "id").unwrap_or_default()
}

fn wanted_of(slice: &Value) -> Vec<Option<&str>> {
    let own = if slice.get("askOwnerFirst") == Some(&Value::Bool(true)) {
        None
    } else {
        str_of(slice, "capability")
    };
    vec![
        own,
        slice
            .get("followUp")
            .and_then(|f| f.get("capability"))
            .and_then(Value::as_str),
    ]
}

/// Check a proposal against the repository and say what is wrong with it, all at once: `{ ok, refusals,
/// ownerFirst }`.
///
/// Each slice is `{ id, writes, rigor, capability, followUp, askOwnerFirst, unresolvedScopes }`. A refusal is
/// `{ code, slice, detail, ... }`. Codes: `unresolved-scope`, `write-path-invalid`, `write-path-forbidden`,
/// `write-path-missing`, `write-scope-empty`, `capability-tool-unserved`, `rigor-below-floor`,
/// `write-overlap`. `unserved` answers whether a capability is a tool ability whose tool is
/// not present.
pub fn validate_proposal(
    slices: &[Value],
    rigor_floor: Option<&str>,
    repo: &dyn RepoReads,
    unserved: &dyn Fn(&str) -> bool,
) -> Result<Value, Refused> {
    if slices.is_empty() {
        return Err(Refused::new(
            "no-slices",
            "a proposal needs at least one slice",
        ));
    }
    if let Some(floor) = rigor_floor {
        if !RIGOR_ORDER.contains(&floor) {
            return Err(Refused::new(
                "floor-invalid",
                format!("rigorFloor must be one of {}", RIGOR_ORDER.join(", ")),
            ));
        }
    }
    let mut refusals: Vec<Value> = Vec::new();
    let refuse =
        |refusals: &mut Vec<Value>, code: &str, slice: &Value, detail: String, extra: Value| {
            let mut out = Map::new();
            out.insert("code".into(), json!(code));
            out.insert("slice".into(), json!(id_of(slice)));
            out.insert("detail".into(), json!(detail));
            if let Value::Object(extra) = extra {
                out.extend(extra);
            }
            refusals.push(Value::Object(out));
        };
    let mut described: HashMap<String, Vec<Described>> = HashMap::new();

    for slice in slices {
        let scopes: Vec<&str> = slice
            .get("unresolvedScopes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !scopes.is_empty() {
            let shown: Vec<String> = scopes.iter().map(|s| format!("\"{s}\"")).collect();
            refuse(
                &mut refusals,
                "unresolved-scope",
                slice,
                format!("the scopes {} were judged without the files below them; classify the slice again with the files listed", shown.join(", ")),
                json!({ "scopes": scopes }),
            );
        }
        let dispatches = slice.get("askOwnerFirst") != Some(&Value::Bool(true));
        let writes: Vec<Described> = slice
            .get("writes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|raw| describe_write(raw.as_str().unwrap_or_default(), repo, dispatches))
            .collect();
        for write in &writes {
            match &write.found {
                Err((code, detail)) => {
                    refuse(
                        &mut refusals,
                        code,
                        slice,
                        detail.clone(),
                        json!({ "path": write.raw }),
                    );
                }
                Ok((WriteKind::Dir | WriteKind::Glob, path, Some(scope), _))
                    if repo.list_files(scope).is_empty() =>
                {
                    refuse(
                        &mut refusals,
                        "write-scope-empty",
                        slice,
                        format!("\"{path}\" names no file"),
                        json!({ "path": path }),
                    );
                }
                Ok(_) => {}
            }
        }
        described.insert(id_of(slice).to_string(), writes);

        for capability in wanted_of(slice).into_iter().flatten() {
            if !capability.is_empty() && unserved(capability) {
                refuse(
                    &mut refusals,
                    "capability-tool-unserved",
                    slice,
                    format!("\"{capability}\" is a tool ability whose tool is not present (install the tool its kind: tool executor names)"),
                    json!({ "capability": capability }),
                );
            }
        }

        let rigor = str_of(slice, "rigor");
        if let Some(floor) = rigor_floor {
            if rank(rigor) < rank(Some(floor)) {
                refuse(
                    &mut refusals,
                    "rigor-below-floor",
                    slice,
                    format!(
                        "the slice is {}, below the frame's floor of {floor}",
                        rigor.unwrap_or("undefined")
                    ),
                    json!({ "rigor": rigor, "rigorFloor": floor }),
                );
            }
        }
    }

    // Each write path of a slice with its cover.
    let reach = |slice: &Value| -> Vec<(String, Vec<String>)> {
        described[id_of(slice)]
            .iter()
            .filter_map(|w| w.found.as_ref().ok().map(|f| (f.1.clone(), f.3.clone())))
            .collect()
    };
    for i in 0..slices.len() {
        for j in i + 1..slices.len() {
            let (mine, theirs) = (reach(&slices[i]), reach(&slices[j]));
            for a in &mine {
                if let Some(clash) = theirs.iter().find(|b| globs_meet(&a.1, &b.1)) {
                    refuse(
                        &mut refusals,
                        "write-overlap",
                        &slices[i],
                        format!(
                            "slices \"{}\" and \"{}\" both write \"{}\" and \"{}\"; one path, one slice",
                            id_of(&slices[i]),
                            id_of(&slices[j]),
                            a.0,
                            clash.0
                        ),
                        json!({ "other": id_of(&slices[j]), "paths": [a.0, clash.0] }),
                    );
                    break;
                }
            }
        }
    }

    let owner_first: Vec<&str> = slices
        .iter()
        .filter(|s| s.get("askOwnerFirst") == Some(&Value::Bool(true)))
        .map(id_of)
        .collect();
    Ok(
        json!({ "ok": refusals.is_empty(), "refusals": refusals, "ownerFirst": owner_first }),
    )
}

/// The real reads over a checkout at `root`.
pub struct FsRepo {
    root: PathBuf,
}

impl FsRepo {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The checkout this reads.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn walk(&self, rel_dir: &str, include_hidden: bool, visit: &mut dyn FnMut(String)) {
        let Ok(entries) = std::fs::read_dir(self.root.join(rel_dir)) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if SKIPPED_DIRECTORIES.contains(&name.as_str()) && !include_hidden {
                continue;
            }
            let rel = if rel_dir == "." {
                name
            } else {
                format!("{rel_dir}/{name}")
            };
            if SKIPPED_PATHS.contains(&rel.as_str()) && !include_hidden {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                self.walk(&rel, include_hidden, visit);
            } else if kind.is_file() {
                visit(rel);
            }
        }
    }

}

impl RepoReads for FsRepo {
    fn stat(&self, rel: &str) -> Option<Stat> {
        let parts = segments_of(rel);
        let mut current = self.root.clone();
        for (i, part) in parts.iter().enumerate() {
            current.push(part);
            let info = std::fs::symlink_metadata(&current).ok()?;
            if info.file_type().is_symlink() {
                return Some(Stat::Link);
            }
            if i == parts.len() - 1 {
                return if info.is_dir() {
                    Some(Stat::Dir)
                } else if info.is_file() {
                    Some(Stat::File)
                } else {
                    None
                };
            }
            if !info.is_dir() {
                return None;
            }
        }
        Some(Stat::Dir)
    }

    fn list_files(&self, scope: &str) -> Vec<String> {
        let segments = segments_of(scope);
        let literal: Vec<&String> = segments.iter().take_while(|s| !s.contains('*')).collect();
        let base = if literal.is_empty() {
            ".".to_string()
        } else {
            literal
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("/")
        };
        let has_star = literal.len() < segments.len();
        let found = self.stat(&base);
        if !has_star && found == Some(Stat::File) {
            return vec![base];
        }
        if found != Some(Stat::Dir) {
            return Vec::new();
        }
        let mut files = Vec::new();
        let hidden = base == STORE_ROOT || base.starts_with(&format!("{STORE_ROOT}/"));
        self.walk(&base, hidden, &mut |file| {
            if !has_star || globs_meet(&segments_of(&file), &segments) {
                files.push(file);
            }
        });
        files.sort();
        files
    }
}
