//! A proposed set of slices, checked against the repository before anyone is asked.
//!
//! A proposal is judgment on paper; this module compares it with what is really there and refuses by name, never
//! repairs it quietly. The checks are pure over the [`RepoReads`] port, so a test needs no repository; [`FsRepo`] is
//! the real set over a checkout. The one thing it adds to a proposal is the tests that exercise the code a slice
//! changes: they are listed in `expansions`, visibly, and take part in the overlap check like any other path.
//!
//! A slice that names a directory or a glob must have been classified with the files below it (a scope still left in
//! `unresolvedScopes` is refused): the rigor of a slice is only as honest as the paths it was judged on.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use fgos_write_scope::globs_meet;
use serde_json::{json, Map, Value};

use super::classify::normalize_write;
use super::{rank, Refused};
use crate::definition::guide::RIGOR_ORDER;

/// Trees no slice may write: the repository's own bookkeeping and installed dependencies, and, for a slice that
/// dispatches, the run-state store (no declared scope ever covers it, so nothing there could be committed).
const FORBIDDEN_WRITE_ROOTS: [&str; 2] = [".git", "node_modules"];
const STORE_ROOT: &str = ".fgos";

/// How far the search for tests may grow before the slice is called too wide to size honestly.
pub const TEST_SCAN_TERMS: usize = 40;
/// The most tests a slice's write scope takes from the scan. Past it the scan is wide: its expansion is a count and
/// its trees, and those tests are run, not written.
pub const TEST_ADD_MAX: usize = 30;

const CODE_EXTENSIONS: [&str; 6] = ["mjs", "cjs", "js", "ts", "tsx", "rs"];
const TEXT_EXTENSIONS: [&str; 12] = [
    "mjs", "cjs", "js", "ts", "tsx", "json", "yaml", "yml", "md", "rs", "toml", "txt",
];
const MAX_TEXT_BYTES: u64 = 512 * 1024;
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

/// The crate a Rust file belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRef {
    pub dir: String,
    pub name: String,
}

/// The reads a proposal needs from a checkout.
pub trait RepoReads {
    /// What `rel` is, without following a symbolic link anywhere on the way.
    fn stat(&self, rel: &str) -> Option<Stat>;
    /// The repository files under a directory or glob, sorted.
    fn list_files(&self, scope: &str) -> Vec<String>;
    /// The test files that mention, or import, any of `terms`, sorted.
    fn find_tests(&self, terms: &[String]) -> Vec<String>;
    /// The crate a Rust file belongs to.
    fn crate_of(&self, file: &str) -> Option<CrateRef>;
}

fn extension(file: &str) -> Option<&str> {
    let name = file.rsplit('/').next().unwrap_or(file);
    name.rfind('.').map(|dot| &name[dot + 1..])
}

fn is_code(file: &str) -> bool {
    extension(file).is_some_and(|e| CODE_EXTENSIONS.contains(&e))
}

fn is_test_path(file: &str) -> bool {
    let test_suffix = ["mjs", "cjs", "js", "ts", "tsx"]
        .iter()
        .any(|e| file.ends_with(&format!(".test.{e}")));
    file.starts_with("test/")
        || test_suffix
        || file.starts_with("tests/")
        || file.contains("/tests/")
}

fn segments_of(file: &str) -> Vec<String> {
    file.split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .map(str::to_string)
        .collect()
}

/// The search terms that find the tests of a changed code file: its repository path, or, for Rust, the crate's
/// directory and package name in both spellings. A file that is not code, or a Rust file outside a crate, gives none.
fn terms_of_file(file: &str, repo: &dyn RepoReads) -> Vec<String> {
    if !is_code(file) || is_test_path(file) {
        return Vec::new();
    }
    if !file.ends_with(".rs") {
        return vec![file.to_string()];
    }
    let Some(found) = repo.crate_of(file) else {
        return Vec::new();
    };
    let mut terms = vec![found.dir, found.name.clone(), found.name.replace('-', "_")];
    let mut seen = BTreeSet::new();
    terms.retain(|t| seen.insert(t.clone()));
    terms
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

/// Existing code files a slice changes: the files it names plus every file below its directories and globs.
fn changed_code_files(described: &[Described], repo: &dyn RepoReads) -> Vec<String> {
    let mut files = BTreeSet::new();
    for write in described {
        match &write.found {
            Ok((WriteKind::File, path, _, _)) => {
                files.insert(path.clone());
            }
            Ok((WriteKind::Dir | WriteKind::Glob, _, Some(scope), _)) => {
                files.extend(repo.list_files(scope))
            }
            _ => {}
        }
    }
    files
        .into_iter()
        .filter(|f| is_code(f) && !is_test_path(f))
        .collect()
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
/// expansions, ownerFirst }`.
///
/// Each slice is `{ id, writes, rigor, capability, followUp, askOwnerFirst, unresolvedScopes }`. A refusal is
/// `{ code, slice, detail, ... }`. Codes: `unresolved-scope`, `write-path-invalid`, `write-path-forbidden`,
/// `write-path-missing`, `write-scope-empty`, `capability-tool-unserved`, `rigor-below-floor`,
/// `test-scan-too-wide`, `write-overlap`. `unserved` answers whether a capability is a tool ability whose tool is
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
    let mut described: HashMap<String, (Vec<Described>, bool)> = HashMap::new();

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
        let mut sound = true;
        for write in &writes {
            match &write.found {
                Err((code, detail)) => {
                    sound = false;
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
                    sound = false;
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
        described.insert(id_of(slice).to_string(), (writes, sound));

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

    let covers: HashMap<String, Vec<Vec<String>>> = slices
        .iter()
        .map(|slice| {
            let list = described[id_of(slice)]
                .0
                .iter()
                .filter_map(|w| w.found.as_ref().ok().map(|f| f.3.clone()))
                .collect();
            (id_of(slice).to_string(), list)
        })
        .collect();
    let meets_any =
        |file: &[String], list: &[Vec<String>]| list.iter().any(|cover| globs_meet(cover, file));

    let mut expansions = Vec::new();
    let mut added: HashMap<String, Vec<String>> = HashMap::new();
    for slice in slices {
        let id = id_of(slice);
        let (writes, sound) = &described[id];
        if !sound {
            continue;
        }
        let terms: Vec<String> = changed_code_files(writes, repo)
            .iter()
            .flat_map(|file| terms_of_file(file, repo))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if terms.is_empty() {
            continue;
        }
        if terms.len() > TEST_SCAN_TERMS {
            refuse(
                &mut refusals,
                "test-scan-too-wide",
                slice,
                format!("the slice changes code worth {} search terms (limit {TEST_SCAN_TERMS}); cut it into smaller slices", terms.len()),
                json!({ "terms": terms.len() }),
            );
            continue;
        }
        let found: Vec<String> = repo
            .find_tests(&terms)
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let own = &covers[id];
        let mut add = Vec::new();
        let mut elsewhere = Vec::new();
        for test in &found {
            let segments = segments_of(test);
            if meets_any(&segments, own) {
                continue;
            }
            match slices
                .iter()
                .find(|c| id_of(c) != id && meets_any(&segments, &covers[id_of(c)]))
            {
                Some(other) => elsewhere.push(json!({ "path": test, "slice": id_of(other) })),
                None => add.push(test.clone()),
            }
        }
        if add.len() > TEST_ADD_MAX {
            expansions.push(json!({ "slice": id, "wide": true, "count": add.len(), "trees": trees_of(repo, &add), "terms": terms }));
        } else if !add.is_empty() || !elsewhere.is_empty() {
            expansions.push(
                json!({ "slice": id, "add": add, "coveredElsewhere": elsewhere, "terms": terms }),
            );
            added.insert(id.to_string(), add);
        }
    }

    let reach = |slice: &Value| -> Vec<(String, Vec<String>, bool)> {
        let id = id_of(slice);
        let mut out: Vec<(String, Vec<String>, bool)> = described[id]
            .0
            .iter()
            .filter_map(|w| {
                w.found
                    .as_ref()
                    .ok()
                    .map(|f| (f.1.clone(), f.3.clone(), false))
            })
            .collect();
        for test in added.get(id).into_iter().flatten() {
            out.push((test.clone(), segments_of(test), true));
        }
        out
    };
    for i in 0..slices.len() {
        for j in i + 1..slices.len() {
            let mine = reach(&slices[i]);
            let theirs = reach(&slices[j]);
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
                        json!({ "other": id_of(&slices[j]), "paths": [a.0, clash.0], "viaExpansion": a.2 || clash.2 }),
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
        json!({ "ok": refusals.is_empty(), "refusals": refusals, "expansions": expansions, "ownerFirst": owner_first }),
    )
}

/// How many of `tests` each tree holds, sorted by path. A test's tree is the nearest directory above it that holds a
/// crate or package manifest, the repository root apart; else its first two path segments, directories only.
fn trees_of(repo: &dyn RepoReads, tests: &[String]) -> Vec<Value> {
    let mut trees: BTreeMap<String, usize> = BTreeMap::new();
    for test in tests {
        let mut dirs = segments_of(test);
        dirs.pop();
        let owner = (1..=dirs.len())
            .rev()
            .map(|n| dirs[..n].join("/"))
            .find(|d| {
                ["Cargo.toml", "package.json"]
                    .iter()
                    .any(|manifest| repo.stat(&format!("{d}/{manifest}")).is_some())
            });
        let tree = owner.unwrap_or_else(|| match dirs.len() {
            0 => ".".to_string(),
            n => dirs[..n.min(2)].join("/"),
        });
        *trees.entry(tree).or_default() += 1;
    }
    trees
        .into_iter()
        .map(|(path, count)| json!({ "path": path, "count": count }))
        .collect()
}

/// The real reads over a checkout at `root`. Tests live under `test/`, under each crate's `tests/` and next to the
/// code.
pub struct FsRepo {
    root: PathBuf,
    tests: OnceLock<Vec<(String, String, BTreeSet<String>)>>,
}

impl FsRepo {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            tests: OnceLock::new(),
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

    fn load_tests(&self) -> &Vec<(String, String, BTreeSet<String>)> {
        self.tests.get_or_init(|| {
            let mut tests = Vec::new();
            self.walk(".", false, &mut |file| {
                if !is_test_path(&file)
                    || !extension(&file).is_some_and(|e| TEXT_EXTENSIONS.contains(&e))
                {
                    return;
                }
                let absolute = self.root.join(&file);
                if std::fs::metadata(&absolute).map_or(true, |m| m.len() > MAX_TEXT_BYTES) {
                    return;
                }
                let Ok(text) = std::fs::read_to_string(&absolute) else {
                    return;
                };
                let imported = relative_imports(&file, &text);
                tests.push((file, text, imported));
            });
            tests
        })
    }
}

/// The repository paths the relative imports of `text` (a file at `file`) resolve to.
fn relative_imports(file: &str, text: &str) -> BTreeSet<String> {
    let dir: Vec<&str> = {
        let mut parts: Vec<&str> = file.split('/').collect();
        parts.pop();
        parts
    };
    let mut out = BTreeSet::new();
    let bytes = text.as_bytes();
    for keyword in ["from", "import", "require"] {
        let mut start = 0;
        while let Some(at) = text[start..].find(keyword) {
            let mut i = start + at + keyword.len();
            start = i;
            while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'(' {
                i += 1;
                while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                    i += 1;
                }
            }
            if !bytes.get(i).is_some_and(|b| *b == b'\'' || *b == b'"') {
                continue;
            }
            let rest = &text[i + 1..];
            if !(rest.starts_with("./") || rest.starts_with("../")) {
                continue;
            }
            let Some(end) = rest.find(['\'', '"']) else {
                continue;
            };
            out.insert(normalize_join(&dir, &rest[..end]));
        }
    }
    out
}

/// `path.posix.normalize(path.posix.join(dir, rel))`.
fn normalize_join(dir: &[&str], rel: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut leading_up = 0usize;
    for segment in dir.iter().copied().chain(rel.split('/')) {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    leading_up += 1;
                }
            }
            other => parts.push(other.to_string()),
        }
    }
    let mut all: Vec<String> = std::iter::repeat_n("..".to_string(), leading_up).collect();
    all.extend(parts);
    if all.is_empty() {
        ".".into()
    } else {
        let joined = all.join("/");
        if rel.ends_with('/') {
            format!("{joined}/")
        } else {
            joined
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

    fn find_tests(&self, terms: &[String]) -> Vec<String> {
        let mut found: Vec<String> = self
            .load_tests()
            .iter()
            .filter(|(_, text, imported)| {
                terms
                    .iter()
                    .any(|t| imported.contains(t) || text.contains(t.as_str()))
            })
            .map(|(file, _, _)| file.clone())
            .collect();
        found.sort();
        found
    }

    fn crate_of(&self, file: &str) -> Option<CrateRef> {
        let parts = segments_of(file);
        let dirs = &parts[..parts.len().saturating_sub(1)];
        for depth in (1..=dirs.len()).rev() {
            let dir = dirs[..depth].join("/");
            let Ok(manifest) = std::fs::read_to_string(self.root.join(&dir).join("Cargo.toml"))
            else {
                continue;
            };
            let from = manifest.find("[package]").unwrap_or(0);
            let name = manifest[from..].lines().find_map(|line| {
                let line = line.trim_start();
                let rest = line
                    .strip_prefix("name")?
                    .trim_start()
                    .strip_prefix('=')?
                    .trim_start();
                let rest = rest.strip_prefix('"')?;
                rest.find('"')
                    .map(|end| rest[..end].to_string())
                    .filter(|n| !n.is_empty())
            });
            if let Some(name) = name {
                return Some(CrateRef { dir, name });
            }
        }
        None
    }
}
