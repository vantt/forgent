//! Rust `mod` and `use crate::` edges inside a crate.

use super::edges::{Edge, EdgeKind, EdgeReader};
use super::paths::{basename, dirname};
use super::rust_lex::code_text;
use super::scan::{boundary_before, is_space, is_word, starts_with};
use super::tree::Tree;
use std::collections::{BTreeSet, HashSet};

/// The crate directories of `files`: the directory of every `Cargo.toml` that is not the root one, longest first.
pub fn crate_dirs(files: &[String]) -> Vec<String> {
    let mut dirs: Vec<String> = files
        .iter()
        .filter(|f| basename(f) == "Cargo.toml")
        .map(|f| dirname(f).to_string())
        .filter(|d| d != ".")
        .collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.len()));
    dirs.dedup();
    dirs
}

/// Expand `a::{b, c::{d, e}}` into the full paths `a::b`, `a::c::d`, `a::c::e`. `as` renames, `*` and `self`
/// stand for their prefix.
pub(super) fn expand_use_paths(body: &str) -> Vec<String> {
    fn split_top_level(text: &str) -> Vec<&str> {
        let mut parts = Vec::new();
        let mut depth = 0i32;
        let mut start = 0;
        for (i, c) in text.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(&text[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&text[start..]);
        parts
    }
    fn walk(prefix: &str, expr: &str, out: &mut Vec<String>) {
        let trimmed = expr.trim();
        if trimmed.is_empty() {
            return;
        }
        if let (Some(brace), true) = (trimmed.find('{'), trimmed.ends_with('}')) {
            let head = trimmed[..brace].trim_end();
            let head = head.strip_suffix("::").unwrap_or(head).trim();
            let next = match (head.is_empty(), prefix.is_empty()) {
                (true, _) => prefix.to_string(),
                (false, true) => head.to_string(),
                (false, false) => format!("{prefix}::{head}"),
            };
            for item in split_top_level(&trimmed[brace + 1..trimmed.len() - 1]) {
                walk(&next, item, out);
            }
            return;
        }
        let clean = split_as(trimmed).trim();
        if clean.is_empty() || clean == "*" || clean == "self" {
            if !prefix.is_empty() {
                out.push(prefix.to_string());
            }
        } else if prefix.is_empty() {
            out.push(clean.to_string());
        } else {
            out.push(format!("{prefix}::{clean}"));
        }
    }
    let mut out = Vec::new();
    walk("", body, &mut out);
    out
}

/// The text before the first `\s+as\s+`.
fn split_as(text: &str) -> &str {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        if is_space(chars[i].1) {
            let mut j = i;
            while j < chars.len() && is_space(chars[j].1) {
                j += 1;
            }
            if j + 1 < chars.len()
                && chars[j].1 == 'a'
                && chars[j + 1].1 == 's'
                && chars.get(j + 2).is_some_and(|c| is_space(c.1))
            {
                return &text[..chars[i].0];
            }
            i = j;
        } else {
            i += 1;
        }
    }
    text
}

/// `mod <name>;` declarations in `code`.
fn mod_names(code: &[char]) -> Vec<String> {
    let mut names = Vec::new();
    let mut i = 0;
    while i < code.len() {
        if starts_with(code, i, "mod") && boundary_before(code, i) {
            let mut j = i + 3;
            let ws = j;
            while j < code.len() && is_space(code[j]) {
                j += 1;
            }
            if j > ws
                && code
                    .get(j)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '_')
            {
                let start = j;
                while j < code.len() && is_word(code[j]) {
                    j += 1;
                }
                let name_end = j;
                while j < code.len() && is_space(code[j]) {
                    j += 1;
                }
                if code.get(j) == Some(&';') {
                    names.push(code[start..name_end].iter().collect());
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    names
}

/// The bodies of `use crate::<body>;` in `code`.
fn crate_use_bodies(code: &[char]) -> Vec<String> {
    let mut bodies = Vec::new();
    let mut i = 0;
    while i < code.len() {
        if starts_with(code, i, "use") && boundary_before(code, i) {
            let mut j = i + 3;
            let ws = j;
            while j < code.len() && is_space(code[j]) {
                j += 1;
            }
            if j > ws && starts_with(code, j, "crate::") {
                let start = j + 7;
                if let Some(len) = code[start..].iter().position(|&c| c == ';') {
                    if len > 0 {
                        bodies.push(code[start..start + len].iter().collect::<String>());
                        i = start + len + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    bodies
}

struct Crates<'a> {
    tree: &'a dyn Tree,
    files: BTreeSet<&'a str>,
}

impl Crates<'_> {
    fn exists(&self, path: &str) -> bool {
        self.files.contains(path) || self.tree.exists(path)
    }

    fn dir_has_files(&self, dir: &str) -> bool {
        let prefix = format!("{dir}/");
        self.files
            .range(prefix.as_str()..)
            .next()
            .is_some_and(|f| f.starts_with(&prefix))
            || self.exists(&format!("{dir}/mod.rs"))
    }

    fn resolve_mod(&self, from: &str, name: &str) -> Option<String> {
        let dir = dirname(from);
        let stem = basename(from).trim_end_matches(".rs");
        let candidates = if matches!(stem, "lib" | "main" | "mod") {
            [format!("{dir}/{name}.rs"), format!("{dir}/{name}/mod.rs")]
        } else {
            [
                format!("{dir}/{stem}/{name}.rs"),
                format!("{dir}/{stem}/{name}/mod.rs"),
            ]
        };
        candidates.into_iter().find(|c| self.exists(c))
    }

    fn resolve_crate_path(&self, crate_dir: &str, segments: &[&str]) -> Option<String> {
        let mut cur = format!("{crate_dir}/src");
        for (i, seg) in segments.iter().enumerate() {
            if seg.is_empty() || *seg == "self" || *seg == "*" {
                break;
            }
            let as_file = format!("{cur}/{seg}.rs");
            let as_dir = format!("{cur}/{seg}");
            let as_mod = format!("{cur}/{seg}/mod.rs");
            let has_more = i + 1 < segments.len();
            if self.exists(&as_file) {
                if has_more && self.dir_has_files(&as_dir) {
                    cur = as_dir;
                    continue;
                }
                return Some(as_file);
            }
            if self.exists(&as_mod) {
                if has_more && self.dir_has_files(&as_dir) {
                    cur = as_dir;
                    continue;
                }
                return Some(as_mod);
            }
            if self.dir_has_files(&as_dir) {
                cur = as_dir;
                continue;
            }
            break;
        }
        None
    }
}

/// The Rust reader: `mod name;` and `use crate::path;` between the files of one crate, with comments and
/// `#[cfg(test)]` code ignored. A crate is a directory holding a `Cargo.toml` among the files read.
#[derive(Debug, Default, Clone, Copy)]
pub struct RustReader;

impl EdgeReader for RustReader {
    fn kind(&self) -> EdgeKind {
        EdgeKind::Rust
    }

    fn reads(&self, file: &str) -> bool {
        file.ends_with(".rs")
    }

    fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge> {
        let rs: Vec<&String> = files.iter().filter(|f| self.reads(f)).collect();
        let crates = Crates {
            tree,
            files: rs.iter().map(|f| f.as_str()).collect(),
        };
        let dirs = crate_dirs(files);
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut edges = Vec::new();
        let mut add = |from: &str, to: Option<String>| {
            if let Some(to) = to {
                if to != from && seen.insert((from.to_string(), to.clone())) {
                    edges.push(Edge::new(from.to_string(), to));
                }
            }
        };
        for file in rs {
            let Some(crate_dir) = dirs.iter().find(|d| file.starts_with(&format!("{d}/"))) else {
                continue;
            };
            if !file.starts_with(&format!("{crate_dir}/src/")) {
                continue;
            }
            let Some(source) = tree.read(file) else {
                continue;
            };
            let code = code_text(&source);
            for name in mod_names(&code) {
                add(file, crates.resolve_mod(file, &name));
            }
            for body in crate_use_bodies(&code) {
                for path in expand_use_paths(body.trim()) {
                    let segments: Vec<&str> = path.split("::").filter(|s| !s.is_empty()).collect();
                    add(file, crates.resolve_crate_path(crate_dir, &segments));
                }
            }
        }
        edges
    }
}
