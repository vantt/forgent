//! JavaScript import edges.

use super::edges::{Edge, EdgeKind, EdgeReader};
use super::js_lex::{extract_imports, extract_reexport_specifiers};
use super::paths::{dirname, file_url_to_path, is_drive_path, join_normalize};
use super::tree::Tree;
use std::collections::{HashMap, HashSet};

/// Whether `file` is a JavaScript module this reader reads.
pub(super) fn is_js(file: &str) -> bool {
    file.ends_with(".mjs") || file.ends_with(".js") || file.ends_with(".cjs")
}

/// The specifiers of `file` that name a file of the repository, as repository paths: relative specifiers,
/// absolute paths and `file:` URLs, with any `?query` or `#hash` dropped. Bare and `node:` specifiers drop out.
pub(super) fn resolve_relative_imports(
    tree: &dyn Tree,
    file: &str,
    specifiers: &[String],
) -> Vec<String> {
    specifiers
        .iter()
        .filter_map(|raw| {
            let spec = raw.split(['?', '#']).next().unwrap_or("");
            if spec.starts_with('.') {
                Some(join_normalize(dirname(file), spec))
            } else if spec.starts_with("file:") {
                file_url_to_path(spec).and_then(|abs| tree.repo_path(&abs))
            } else if spec.starts_with('/') || is_drive_path(spec) {
                tree.repo_path(spec)
            } else {
                None
            }
        })
        .collect()
}

/// Edges `(from, to)` over `files`: static and dynamic `import()`, `require()`, `export ... from`, plus the
/// re-exports of each imported file one hop away.
fn edges_over(tree: &dyn Tree, files: &[String]) -> Vec<Edge> {
    let file_set: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut reexports: HashMap<String, Vec<String>> = HashMap::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut edges = Vec::new();
    for file in files {
        let Some(source) = tree.read(file) else {
            continue;
        };
        let targets = resolve_relative_imports(tree, file, &extract_imports(&source));
        for target in targets {
            for to in std::iter::once(target.clone()).chain(
                reexports
                    .entry(target.clone())
                    .or_insert_with(|| match tree.read(&target) {
                        Some(src) => resolve_relative_imports(
                            tree,
                            &target,
                            &extract_reexport_specifiers(&src),
                        ),
                        None => Vec::new(),
                    })
                    .clone(),
            ) {
                if *file == to || !(file_set.contains(to.as_str()) || tree.exists(&to)) {
                    continue;
                }
                if seen.insert((file.clone(), to.clone())) {
                    edges.push(Edge::new(file.clone(), to));
                }
            }
        }
    }
    edges
}

/// The JavaScript reader. Besides the files it is given, it follows imports into JavaScript files outside
/// that list, transitively, so a relay outside the covered files keeps its edges.
#[derive(Debug, Default, Clone, Copy)]
pub struct NodeReader;

impl EdgeReader for NodeReader {
    fn kind(&self) -> EdgeKind {
        EdgeKind::Node
    }

    fn reads(&self, file: &str) -> bool {
        is_js(file)
    }

    fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge> {
        let mut known: HashSet<String> = files.iter().filter(|f| self.reads(f)).cloned().collect();
        let mut frontier: Vec<String> = files.iter().filter(|f| self.reads(f)).cloned().collect();
        let mut edges = Vec::new();
        while !frontier.is_empty() {
            let found = edges_over(tree, &frontier);
            frontier = Vec::new();
            for edge in &found {
                if !known.contains(&edge.to) && is_js(&edge.to) {
                    known.insert(edge.to.clone());
                    frontier.push(edge.to.clone());
                }
            }
            edges.extend(found);
        }
        edges
    }
}
