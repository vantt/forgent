//! Cargo path-dependency edges between crates.

use super::edges::{Edge, EdgeKind, EdgeReader};
use super::paths::{basename, dirname, join_normalize};
use super::scan::{boundary_before, is_space, is_word, starts_with};
use super::tree::Tree;
use std::collections::{BTreeMap, HashSet};

/// The directories of the direct `path` dependencies under `[dependencies]` or `[target.*.dependencies]`,
/// joined onto `crate_dir`.
pub(super) fn path_dependencies(toml: &str, crate_dir: &str) -> Vec<String> {
    let mut deps = Vec::new();
    let mut section = String::new();
    for line in toml.split('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[')
            && trimmed.ends_with(']')
            && trimmed.len() > 2
            && !trimmed[1..trimmed.len() - 1].contains(']')
        {
            section = trimmed[1..trimmed.len() - 1].trim().to_string();
            continue;
        }
        let in_deps = section == "dependencies"
            || (section.starts_with("target.") && section.ends_with(".dependencies"));
        if !in_deps {
            continue;
        }
        if let Some(path) = inline_table_path(line) {
            deps.push(join_normalize(crate_dir, &path));
        }
    }
    deps
}

/// `^\s*[\w-]+\s*=\s*\{[^}]*\bpath\s*=\s*"<value>"`: the value of the last `path` key of a one-line inline table.
fn inline_table_path(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() && is_space(chars[i]) {
        i += 1;
    }
    let key = i;
    while i < chars.len() && (is_word(chars[i]) || chars[i] == '-') {
        i += 1;
    }
    if i == key {
        return None;
    }
    while i < chars.len() && is_space(chars[i]) {
        i += 1;
    }
    if chars.get(i) != Some(&'=') {
        return None;
    }
    i += 1;
    while i < chars.len() && is_space(chars[i]) {
        i += 1;
    }
    if chars.get(i) != Some(&'{') {
        return None;
    }
    let body_start = i + 1;
    let body_end = chars[body_start..]
        .iter()
        .position(|&c| c == '}')
        .map_or(chars.len(), |p| body_start + p);
    let mut found = None;
    let mut k = body_start;
    while k < body_end {
        if starts_with(&chars, k, "path") && boundary_before(&chars, k) {
            let mut j = k + 4;
            while j < chars.len() && is_space(chars[j]) {
                j += 1;
            }
            if chars.get(j) == Some(&'=') {
                j += 1;
                while j < chars.len() && is_space(chars[j]) {
                    j += 1;
                }
                if chars.get(j) == Some(&'"') {
                    let start = j + 1;
                    if let Some(len) = chars[start..].iter().position(|&c| c == '"') {
                        if len > 0 && !chars[start..start + len].contains(&'"') {
                            found = Some(chars[start..start + len].iter().collect::<String>());
                        }
                    }
                }
            }
        }
        k += 1;
    }
    found
}

/// The Cargo reader: an edge from the entry file of a crate (`src/lib.rs`, else `src/main.rs`, else its
/// `Cargo.toml`) to the entry file of each crate it depends on by `path`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CargoReader;

impl EdgeReader for CargoReader {
    fn kind(&self) -> EdgeKind {
        EdgeKind::Cargo
    }

    fn reads(&self, file: &str) -> bool {
        basename(file) == "Cargo.toml"
    }

    fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge> {
        let mut by_dir: BTreeMap<String, (String, String)> = BTreeMap::new();
        for cf in files.iter().filter(|f| self.reads(f)) {
            let dir = dirname(cf);
            if dir == "." {
                continue;
            }
            let lib = format!("{dir}/src/lib.rs");
            let main = format!("{dir}/src/main.rs");
            let entry = if tree.exists(&lib) {
                lib
            } else if tree.exists(&main) {
                main
            } else {
                cf.clone()
            };
            by_dir.insert(dir.to_string(), (cf.clone(), entry));
        }
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut edges = Vec::new();
        for (dir, (cf, entry)) in &by_dir {
            let Some(toml) = tree.read(cf) else { continue };
            for target_dir in path_dependencies(&toml, dir) {
                let Some((_, target)) = by_dir.get(&target_dir) else {
                    continue;
                };
                if target == entry {
                    continue;
                }
                if seen.insert((entry.clone(), target.clone())) {
                    edges.push(Edge::new(entry.clone(), target.clone()));
                }
            }
        }
        edges
    }
}
