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

/// The packages of a lock, `None` for any line, table or link this reader does not know: what it cannot read in full
/// shows nothing about what stayed the same.
fn packages(text: &str) -> Option<BTreeMap<Id, Package>> {
    let mut read: Vec<(Id, Package)> = Vec::new();
    // Inside `[[patch.unused]]`, which no build uses, and inside a list of dependencies.
    let (mut unused, mut in_deps) = (false, false);
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if in_deps {
            match line.strip_prefix('"').and_then(|l| l.strip_suffix("\",")) {
                Some(dep) => read.last_mut()?.1.deps.push(dep.to_owned()),
                None if line == "]" => in_deps = false,
                None => return None,
            }
        } else if line == "[[package]]" {
            unused = false;
            read.push(Default::default());
        } else if line == "[[patch.unused]]" {
            unused = true;
        } else if line.starts_with('[') {
            return None;
        } else if unused {
            continue;
        } else if let Some((id, package)) = read.last_mut() {
            if let Some(name) = value(line, "name") {
                id.0 = name;
            } else if let Some(version) = value(line, "version") {
                id.1 = version;
            } else if let Some(source) = value(line, "source") {
                id.2 = source;
            } else if let Some(checksum) = value(line, "checksum") {
                package.checksum = checksum;
            } else if line == "dependencies = [" {
                in_deps = true;
            } else {
                return None;
            }
        } else if !matches!(line, "version = 3" | "version = 4") {
            return None;
        }
    }
    let count = read.len();
    let out: BTreeMap<Id, Package> = read.into_iter().collect();
    let whole = !in_deps
        && count > 0
        && out.len() == count
        && out.iter().all(|(id, package)| {
            let linked = |dep: &String| out.keys().any(|other| names(dep, other));
            !id.0.is_empty() && !id.1.is_empty() && package.deps.iter().all(linked)
        });
    whole.then_some(out)
}

/// Whether the dependency `dep` (`name`, `name version` or `name version (source)`) is the package `id`.
fn names(dep: &str, id: &Id) -> bool {
    let mut words = dep.split(' ');
    words.next() == Some(id.0.as_str()) && words.next().is_none_or(|version| version == id.1)
}

/// The workspace packages a change from `old` to `new` reaches, `None` when the sets of packages differ or either
/// cannot be read.
pub(super) fn relinked(old: &str, new: &str) -> Option<BTreeSet<String>> {
    let (old, new) = (packages(old)?, packages(new)?);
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
