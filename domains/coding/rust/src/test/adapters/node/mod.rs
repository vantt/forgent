//! The Node adapter of test selection: the project's test files (by the globs `verify.tests.node.files` declares),
//! the import graph of the checkout's JavaScript, and the importers a changed module reaches through an import edge
//! new since the merge base, or since the commit a kept list was recorded at.
//!
//! A test's list says what it loaded when it was recorded; the import graph says who imports whom now, so a module
//! that gained an import still reaches the tests of its importers. Every run records again (`record`), and reads its
//! results from the runner's JUnit file where the runner writes one (`report`).

pub(crate) mod record;
pub(crate) mod report;
pub(crate) mod run;

pub(crate) use run::require_runner;
pub use run::{DEP_RECORD_ENV, FAILED_FILES_ENV, JUNIT_ENV};

use crate::settings::TestSettings;
use crate::test::adapter::{
    Adapter, Inputs, Reach, ReachRequest, ReadyRequest, RunIdentity, RunOutcome, RunRequest, Unit,
    UnitRecord,
};
use crate::test::changes::{text_at_revision, ReadAt};
use crate::test::depmap::Recorded;
use crate::test::outcome::TestResult;
use crate::test::run::Refusal;
use regex::Regex;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

/// Directories the import graph never walks.
const SKIP_DIRS: [&str; 4] = ["node_modules", "target", ".git", ".fgos"];
/// What a relative specifier may leave out.
const EXTENSIONS: [&str; 6] = ["", ".mjs", ".js", ".cjs", "/index.mjs", "/index.js"];

/// importee -> the files that import it by a relative specifier, each list in walk order.
pub(crate) type Importers = BTreeMap<String, Vec<String>>;

/// A relative module specifier in `import ... from`, `import(...)`, `import '...'` and `require(...)`.
fn specifier() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?:(?-u:\b)from(?-u:\s)*|(?-u:\b)import(?-u:\s)*\(?(?-u:\s)*|(?-u:\b)require(?-u:\s)*\((?-u:\s)*)['"](\.{1,2}/[^'"]+)['"]"#,
        )
        .expect("the specifier pattern compiles")
    })
}

/// Whether `path` is a JavaScript module.
pub(crate) fn is_js(path: &str) -> bool {
    path.ends_with(".mjs") || path.ends_with(".js") || path.ends_with(".cjs")
}

/// `path.posix.normalize(path.posix.join(dir, spec))`: `.` and empty segments dropped, `..` folded, a trailing `/`
/// kept.
fn joined(dir: &str, spec: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in dir.split('/').chain(spec.split('/')) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let mut out = parts.join("/");
    if out.is_empty() {
        out.push('.');
    }
    if spec.ends_with('/') && !out.ends_with('/') {
        out.push('/');
    }
    out
}

fn dirname(file: &str) -> &str {
    file.rfind('/').map_or("", |at| &file[..at])
}

/// The specifier bases `source` (the text of `file`) imports, normalised against `file`'s directory.
fn import_bases<'a>(file: &'a str, source: &'a str) -> impl Iterator<Item = String> + 'a {
    let dir = dirname(file);
    specifier()
        .captures_iter(source)
        .filter_map(move |c| c.get(1).map(|m| joined(dir, m.as_str())))
}

/// Every file under `root` a glob of `globs` matches, repo-relative with `/`, sorted and deduplicated. The walk
/// starts at each glob's literal prefix and never descends a symlinked directory; a symlinked file is a file.
pub(crate) fn discover_tests(root: &Path, globs: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for glob in globs {
        let Ok(glob) = fgos_write_scope::canonicalize(glob) else {
            continue;
        };
        if !glob.contains('*') {
            match root.join(&glob).is_file() {
                true => found.push(glob),
                false => eprintln!("coding test: verify.tests.node.files names no file: {glob}"),
            }
            continue;
        }
        let start = fgos_write_scope::prefix(&glob);
        let scope = [glob.clone()];
        walk(root, &start, &mut |rel, is_dir| {
            if !is_dir && fgos_write_scope::matches(rel.as_bytes(), &scope).unwrap_or(false) {
                found.push(rel.to_owned());
            }
            true
        });
    }
    found.sort();
    found.dedup();
    found
}

/// Walks `root/dir` depth first in directory order, calling `visit(relative path, is a real directory)`; a real
/// directory is entered when `visit` answers true. Symlinks are never followed.
fn walk(root: &Path, dir: &str, visit: &mut dyn FnMut(&str, bool) -> bool) {
    let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if dir.is_empty() {
            name
        } else {
            format!("{dir}/{name}")
        };
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if visit(&rel, true) {
                walk(root, &rel, visit);
            }
        } else {
            visit(&rel, false);
        }
    }
}

/// Every regular JavaScript file of the checkout, in walk order, outside [`SKIP_DIRS`].
fn js_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk(root, "", &mut |rel, is_dir| {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        if is_dir {
            return !SKIP_DIRS.contains(&name);
        }
        if is_js(name) && root.join(rel).symlink_metadata().is_ok_and(|m| m.is_file()) {
            out.push(rel.to_owned());
        }
        true
    });
    out
}

/// The current import graph of the checkout's JavaScript.
pub(crate) fn importer_graph(root: &Path) -> Importers {
    let files = js_files(root);
    importer_graph_of(&files, &|rel| std::fs::read_to_string(root.join(rel)).ok())
}

/// The import graph of `files`, `read` giving each one's text (an unreadable file imports nothing).
pub(crate) fn importer_graph_of(
    files: &[String],
    read: &dyn Fn(&str) -> Option<String>,
) -> Importers {
    let known: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut importers = Importers::new();
    for file in files {
        let Some(source) = read(file) else { continue };
        for base in import_bases(file, &source) {
            let target = EXTENSIONS
                .iter()
                .map(|ext| format!("{base}{ext}"))
                .find(|candidate| known.contains(candidate.as_str()));
            if let Some(target) = target {
                let list = importers.entry(target).or_default();
                if !list.contains(file) {
                    list.push(file.clone());
                }
            }
        }
    }
    importers
}

/// `paths` plus the files whose import of them, direct or through other files, the recorded lists may not hold. The
/// walk goes up the whole importer graph; an importer joins when `is_new(importer, imported)` says that edge is new
/// since the commit compared with. `paths` come first, then the importers in the order they joined.
pub(crate) fn with_importers(
    paths: &[String],
    importers: &Importers,
    is_new: &dyn Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_out: HashSet<String> = HashSet::new();
    for path in paths {
        if in_out.insert(path.clone()) {
            out.push(path.clone());
        }
    }
    let mut seen: HashSet<String> = in_out.clone();
    let mut queue: Vec<String> = paths.to_vec();
    while let Some(imported) = queue.pop() {
        for importer in importers.get(&imported).into_iter().flatten() {
            if !in_out.contains(importer) && is_new(importer, &imported) {
                in_out.insert(importer.clone());
                out.push(importer.clone());
            }
            if seen.insert(importer.clone()) {
                queue.push(importer.clone());
            }
        }
    }
    out
}

/// Whether `source`, the text of `file`, imports `target` by a relative specifier.
fn imports_target(file: &str, source: &str, target: &str) -> bool {
    import_bases(file, source).any(|base| {
        EXTENSIONS
            .iter()
            .any(|ext| format!("{base}{ext}") == target)
    })
}

/// Answers whether the edge "`importer` imports `imported`" is new.
pub(crate) type EdgeIsNew = Box<dyn Fn(&str, &str) -> bool>;

/// Whether the edge "`importer` imports `imported`" is new since the commit `read_at` reads: true when the importer is absent
/// there, did not import that file there, or cannot be read there. No reader (no commit): every edge is new.
pub(crate) fn import_edge_new_since(read_at: Option<ReadAt>) -> EdgeIsNew {
    let Some(read_at) = read_at else {
        return Box::new(|_, _| true);
    };
    let before: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::new());
    Box::new(move |importer, imported| {
        let cached = before.borrow().get(importer).cloned();
        let text = match cached {
            Some(text) => text,
            None => {
                let text = read_at(importer).ok().flatten();
                before
                    .borrow_mut()
                    .insert(importer.to_owned(), text.clone());
                text
            }
        };
        match text {
            Some(text) => !imports_target(importer, &text, imported),
            None => true,
        }
    })
}

/// The Node side of the toolchain port: test files by glob, importers of changed JavaScript, the declared runner.
/// A test name as the TAP reporter prints it, with its `\#` and `\\` escapes undone.
fn tap_name(printed: &str) -> String {
    let mut out = String::new();
    let mut chars = printed.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next @ ('#' | '\\')) if c == '\\' => {
                out.push(next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// The `--test-name-pattern` arguments that keep the runner to `names`; none (run everything) when there are no
/// names or one of them is a test file, which the runner reports when a file fails as a whole.
pub(crate) fn name_filters(names: &[String]) -> Vec<String> {
    if names.iter().any(|name| is_js(name)) {
        return Vec::new();
    }
    names
        .iter()
        .map(|name| {
            let mut pattern = String::from("--test-name-pattern=^");
            for c in tap_name(name).chars() {
                if "\\^$.*+?()[]{}|".contains(c) {
                    pattern.push('\\');
                }
                pattern.push(c);
            }
            pattern.push('$');
            pattern
        })
        .collect()
}

/// The test files of `all` whose source quotes one of `names`. Empty (give the runner no files, so it loads every
/// one) when some name is quoted by none: it is built at run time, or the test is not here.
fn files_declaring(root: &Path, all: &[String], names: &[String]) -> Vec<String> {
    let quoted: Vec<[String; 3]> = names
        .iter()
        .map(|name| {
            let name = tap_name(name);
            ['\'', '"', '`'].map(|q| format!("{q}{name}{q}"))
        })
        .collect();
    let mut found = vec![false; names.len()];
    let mut files = Vec::new();
    for file in all {
        let Ok(source) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        let mut holds = false;
        for (i, forms) in quoted.iter().enumerate() {
            if forms.iter().any(|form| source.contains(form)) {
                found[i] = true;
                holds = true;
            }
        }
        if holds {
            files.push(file.clone());
        }
    }
    if found.iter().all(|&f| f) {
        files
    } else {
        Vec::new()
    }
}

/// The adapter of the project's Node tests: test files by glob, importers of changed JavaScript, the declared runner.
#[derive(Default)]
pub(crate) struct NodeAdapter {
    /// The input lists of the files of the last run.
    recorded: RefCell<record::Lists>,
}

/// The name of the Node adapter, its language id.
pub(crate) const ID: &str = "node";

/// The runner arguments of a run: the name filters, the chosen files (a whole run gives the runner none: it runs its
/// whole suite), then the caller's own.
fn runner_args(request: &RunRequest<'_>) -> Vec<String> {
    let filters = name_filters(request.only_tests);
    let files = match request.units {
        Some(units) => units.to_vec(),
        None if filters.is_empty() => Vec::new(),
        None => files_declaring(request.root, request.listed, request.only_tests),
    };
    filters
        .into_iter()
        .chain(files)
        .chain(request.rest.iter().cloned())
        .collect()
}

impl Adapter for NodeAdapter {
    fn name(&self) -> &str {
        ID
    }

    /// A unit is a test file; the names in it are not known before it runs.
    fn list(&self, root: &Path, settings: &TestSettings) -> Result<Option<Vec<Unit>>, String> {
        Ok(Some(
            discover_tests(root, &settings.tools.node_files)
                .into_iter()
                .map(|name| Unit { name, tests: None })
                .collect(),
        ))
    }

    fn surroundings(&self, root: &Path, settings: &TestSettings) -> Option<RunIdentity> {
        Some(run::surroundings(root, settings))
    }

    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal> {
        let (outcome, recorded) = run::run_node(request, runner_args(request));
        *self.recorded.borrow_mut() = recorded;
        Ok(outcome)
    }

    fn build_output(&self) -> &'static [&'static str] {
        &["**/node_modules"]
    }

    fn reports_every_unit(&self) -> bool {
        true
    }

    fn narrows(&self) -> bool {
        true
    }

    fn inputs(&self, _root: &Path, unit: &str, _settings: &TestSettings) -> Inputs {
        self.recorded
            .borrow()
            .complete
            .get(unit)
            .map_or(Inputs::Unknown, |list| Inputs::Known(list.clone()))
    }

    fn records(
        &self,
        _root: &Path,
        _settings: &TestSettings,
        _results: &[TestResult],
    ) -> Vec<UnitRecord> {
        let lists = self.recorded.borrow();
        let of = |lists: &BTreeMap<String, Vec<String>>, complete| {
            lists
                .iter()
                .map(|(unit, entries)| UnitRecord {
                    unit: unit.clone(),
                    entries: entries.clone(),
                    complete,
                    compile: false,
                })
                .collect::<Vec<_>>()
        };
        [of(&lists.complete, true), of(&lists.partial, false)].concat()
    }

    fn ready(&self, request: &ReadyRequest<'_>) -> Result<(), Refusal> {
        require_runner(request.settings, request.listed)
    }

    fn lists_on_request(&self) -> bool {
        true
    }

    fn has_map(&self) -> bool {
        true
    }

    fn map_entries(&self) -> Recorded {
        self.recorded.borrow().map.clone()
    }

    fn reach(&self, request: &ReachRequest<'_>) -> Reach {
        let base = request.base.map(str::to_owned);
        let mut joined = self.joined_since(request, &BTreeSet::from([base.clone()]));
        Reach::Files(joined.remove(&base).unwrap_or_default())
    }

    // A list recorded at a commit holds every import edge of then, so only the importer of an edge new since joins
    // the change; with no commit known, every importer does.
    fn joined_since(
        &self,
        request: &ReachRequest<'_>,
        since: &BTreeSet<Option<String>>,
    ) -> BTreeMap<Option<String>, Vec<String>> {
        let js: Vec<String> = request.paths.iter().filter(|p| is_js(p)).cloned().collect();
        if js.is_empty() {
            return BTreeMap::new();
        }
        let graph = importer_graph(request.root);
        since
            .iter()
            .map(|commit| {
                let read_at = commit
                    .as_deref()
                    .map(|sha| text_at_revision(request.root, sha));
                let mut joined = with_importers(&js, &graph, &*import_edge_new_since(read_at));
                joined.retain(|path| !request.paths.contains(path));
                (commit.clone(), joined)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn graph(sources: &[(&str, &str)]) -> Importers {
        let map: HashMap<&str, &str> = sources.iter().copied().collect();
        let names: Vec<String> = sources.iter().map(|(n, _)| n.to_string()).collect();
        importer_graph_of(&names, &|f| map.get(f).map(|s| s.to_string()))
    }

    #[test]
    fn a_changed_module_reaches_its_importers_by_the_current_graph() {
        let importers = graph(&[
            ("scripts/lib/a.mjs", "export const a = 1;"),
            (
                "scripts/lib/b.mjs",
                "import { a } from './a.mjs';\nconst x = require( '../lib/a' );",
            ),
            ("scripts/c.mjs", "const m = await import ('./lib/b.mjs');"),
            ("scripts/d.mjs", "import './lib/index.js';"),
            ("scripts/lib/index.js", ""),
            ("test/e.test.mjs", "import x from \"../scripts/c.mjs\";"),
        ]);
        assert_eq!(importers["scripts/lib/a.mjs"], ["scripts/lib/b.mjs"]);
        assert_eq!(importers["scripts/lib/index.js"], ["scripts/d.mjs"]);
        let reached = with_importers(&files(&["scripts/lib/a.mjs"]), &importers, &|_, _| true);
        assert_eq!(
            reached,
            [
                "scripts/lib/a.mjs",
                "scripts/lib/b.mjs",
                "scripts/c.mjs",
                "test/e.test.mjs"
            ]
        );
        // An import through the directory index resolves too.
        let dir = graph(&[("a.mjs", "import './lib';"), ("lib/index.mjs", "")]);
        assert_eq!(dir["lib/index.mjs"], ["a.mjs"]);
    }

    #[test]
    fn an_importer_joins_only_through_an_edge_new_since_the_merge_base() {
        let importers = graph(&[
            ("a.mjs", ""),
            ("b.mjs", "import './a.mjs';"),
            ("c.mjs", "import './b.mjs';"),
        ]);
        // At the map's commit b already imported a; c is new there, so only c joins (through b).
        let read_at: ReadAt = Box::new(|f| {
            Ok(match f {
                "b.mjs" => Some("import './a.mjs';".to_owned()),
                "c.mjs" => None,
                _ => Some(String::new()),
            })
        });
        let is_new = import_edge_new_since(Some(read_at));
        let reached = with_importers(&files(&["a.mjs"]), &importers, &*is_new);
        assert_eq!(reached, ["a.mjs", "c.mjs"]);
        // An unreadable importer counts as new; no commit: every edge is new.
        let failing: ReadAt = Box::new(|_| Err("unreadable".to_owned()));
        assert!(import_edge_new_since(Some(failing))("b.mjs", "a.mjs"));
        assert!(import_edge_new_since(None)("b.mjs", "a.mjs"));
    }

    #[test]
    fn discovery_skips_symlinked_dirs_and_sorts() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-discover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for file in [
            "test/b.test.mjs",
            "test/a/c.test.mjs",
            "test/a/helper.mjs",
            "other/x.test.mjs",
        ] {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("other"), root.join("test/linked")).unwrap();
            std::os::unix::fs::symlink(root.join("other/x.test.mjs"), root.join("test/l.test.mjs"))
                .unwrap();
        }
        let found = discover_tests(&root, &["test/**/*.test.mjs".to_owned()]);
        let mut expected = vec!["test/a/c.test.mjs", "test/b.test.mjs"];
        if cfg!(unix) {
            expected.push("test/l.test.mjs");
            expected.sort();
        }
        assert_eq!(found, expected);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_test_file_named_by_itself_is_found() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-literal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("test")).unwrap();
        std::fs::write(root.join("test/one.test.mjs"), "").unwrap();
        let found = discover_tests(&root, &files(&["test/one.test.mjs", "test/gone.test.mjs"]));
        assert_eq!(found, ["test/one.test.mjs"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_specifier_path_normalises_like_node() {
        assert_eq!(joined("scripts/lib", "../a.mjs"), "scripts/a.mjs");
        assert_eq!(joined("", "./a.mjs"), "a.mjs");
        assert_eq!(joined("a", "../../b.mjs"), "../b.mjs");
        assert_eq!(joined("a", "./lib/"), "a/lib/");
    }
}
