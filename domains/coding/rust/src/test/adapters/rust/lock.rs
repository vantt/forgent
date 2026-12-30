//! What a change of the root `Cargo.lock` reaches: with the same set of packages only the workspace crates whose
//! links changed, or that reach a package whose links changed.

use std::collections::{BTreeMap, BTreeSet};

/// Name, version and source; a workspace package has no source.
type Id = (String, String, String);

#[derive(Default)]
struct Package {
    checksum: String,
    deps: Vec<String>,
}

fn value(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?.strip_prefix(" = \"")?;
    Some(rest.strip_suffix('"')?.to_owned())
}

fn packages(text: &str) -> BTreeMap<Id, Package> {
    let mut out = BTreeMap::new();
    for block in text.split("[[package]]").skip(1) {
        let (mut id, mut package, mut in_deps) = (Id::default(), Package::default(), false);
        for line in block.lines().map(str::trim) {
            // A later table (`[[patch.unused]]`, `[metadata]`) is no part of the package.
            if line.starts_with('[') {
                break;
            } else if in_deps {
                match line.strip_prefix('"') {
                    Some(dep) => package
                        .deps
                        .push(dep.trim_end_matches([',', '"']).to_owned()),
                    None => in_deps = false,
                }
            } else if let Some(name) = value(line, "name") {
                id.0 = name;
            } else if let Some(version) = value(line, "version") {
                id.1 = version;
            } else if let Some(source) = value(line, "source") {
                id.2 = source;
            } else if let Some(checksum) = value(line, "checksum") {
                package.checksum = checksum;
            } else if line == "dependencies = [" {
                in_deps = true;
            }
        }
        out.insert(id, package);
    }
    out
}

/// Whether the dependency `dep` (`name`, `name version` or `name version (source)`) is the package `id`.
fn names(dep: &str, id: &Id) -> bool {
    let mut words = dep.split(' ');
    words.next() == Some(id.0.as_str()) && words.next().is_none_or(|version| version == id.1)
}

/// The workspace packages a change from `old` to `new` reaches, `None` when the sets of packages differ.
pub(super) fn relinked(old: &str, new: &str) -> Option<BTreeSet<String>> {
    let (old, new) = (packages(old), packages(new));
    let same = old.len() == new.len()
        && old
            .iter()
            .zip(&new)
            .all(|((a, x), (b, y))| a == b && x.checksum == y.checksum);
    if !same {
        return None;
    }
    let sorted = |deps: &[String]| deps.iter().cloned().collect::<BTreeSet<_>>();
    let mut reached: BTreeSet<&Id> = new
        .iter()
        .filter(|(id, package)| sorted(&package.deps) != sorted(&old[*id].deps))
        .map(|(id, _)| id)
        .collect();
    loop {
        let more: Vec<&Id> = new
            .iter()
            .filter(|(id, package)| {
                !reached.contains(id)
                    && package
                        .deps
                        .iter()
                        .any(|dep| reached.iter().any(|r| names(dep, r)))
            })
            .map(|(id, _)| id)
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    Some(
        reached
            .into_iter()
            .filter(|id| id.2.is_empty())
            .map(|id| id.0.clone())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unused_patch_after_the_last_package_is_no_part_of_it() {
        let lock = "[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n";
        let patched = format!("{lock}\n[[patch.unused]]\nname = \"b\"\nversion = \"2.0.0\"\n");
        assert_eq!(relinked(lock, &patched), Some(BTreeSet::new()));
    }
}
