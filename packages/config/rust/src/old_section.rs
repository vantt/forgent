//! The section `store` was named `eventStore`. Releases that read only the old key are still in use, and one global
//! file is shared by projects on different releases, so a file may hold either key or both. This module is the one
//! place that knows the old name: a read folds it into `store` file by file before the layers merge, the write door
//! keeps the two equal, and the doctor copies the old values and reports a difference.
use serde_json::Value;

use fgos_yaml_doc::path::format_path;
use fgos_yaml_doc::Segment;

use crate::schema::json_at;
use crate::write::Edit;

pub(crate) const OLD: &str = "eventStore";
const NEW: &str = "store";

fn key(name: &str) -> Segment {
    Segment::Key(name.into())
}

fn renamed(path: &[Segment], from: &str, to: &str) -> Option<Vec<Segment>> {
    match path.split_first() {
        Some((Segment::Key(first), rest)) if first == from => {
            Some([vec![key(to)], rest.to_vec()].concat())
        }
        _ => None,
    }
}

/// The old spelling of a path under `store`.
pub(crate) fn old_path(path: &[Segment]) -> Option<Vec<Segment>> {
    renamed(path, NEW, OLD)
}

/// Whether `path` names a key of either section.
pub(crate) fn in_section(path: &[Segment]) -> bool {
    matches!(path.first(), Some(Segment::Key(first)) if first == OLD || first == NEW)
}

/// Whether the file holds the old section.
pub(crate) fn held(file: &Value) -> bool {
    file.get(OLD).is_some_and(|section| !section.is_null())
}

fn take_unset(new: &mut Value, old: Value) {
    if let (Value::Object(new), Value::Object(old)) = (new, old) {
        for (name, value) in old {
            match new.get_mut(&name) {
                Some(set) => take_unset(set, value),
                None => {
                    new.insert(name, value);
                }
            }
        }
    }
}

/// One file's value as everything after this sees it: each key under the old section that the same file does not set
/// under `store` counts as set under `store`, and the old section is gone.
pub(crate) fn fold(file: &mut Value) {
    if !held(file) {
        return;
    }
    let Some(map) = file.as_object_mut() else {
        return;
    };
    let Some(old) = map.remove(OLD) else {
        return;
    };
    match map.get_mut(NEW) {
        Some(new) => take_unset(new, old),
        None => {
            map.insert(NEW.into(), old);
        }
    }
}

/// A dotted key as it is read now.
pub(crate) fn dotted(path: &str) -> String {
    match path.strip_prefix(OLD) {
        Some(rest) if rest.is_empty() || rest.starts_with('.') => format!("{NEW}{rest}"),
        _ => path.to_string(),
    }
}

/// The edits of a file that holds the old section: every change to either section is made to both.
pub(crate) fn mirrored(edits: &[Edit]) -> Vec<Edit> {
    let mut out = Vec::new();
    for edit in edits {
        match edit {
            Edit::Set { path, value } => {
                let other = old_path(path).or_else(|| renamed(path, OLD, NEW));
                out.extend(
                    std::iter::once(path.clone())
                        .chain(other)
                        .map(|path| Edit::Set {
                            path,
                            value: value.clone(),
                        }),
                );
            }
            Edit::Unset { path } => {
                let other = old_path(path).or_else(|| renamed(path, OLD, NEW));
                out.extend(
                    std::iter::once(path.clone())
                        .chain(other)
                        .map(|path| Edit::Unset { path }),
                );
            }
            Edit::Docs => out.push(Edit::Docs),
        }
    }
    out
}

/// A value of the old section beside what the same file says under `store`.
pub(crate) struct Leaf<'a> {
    pub path: Vec<Segment>,
    pub old: &'a Value,
    pub new: Option<&'a Value>,
}

/// Every value under the old section of `file`, by its `store` path. A value `store` cannot take, because a scalar
/// sits above it, is not listed: `store` wins there.
pub(crate) fn leaves(file: &Value) -> Vec<Leaf<'_>> {
    fn walk<'a>(file: &'a Value, old: &'a Value, path: &mut Vec<Segment>, out: &mut Vec<Leaf<'a>>) {
        match old.as_object().filter(|map| !map.is_empty()) {
            Some(map) => {
                if json_at(file, path).is_some_and(|new| !new.is_object()) {
                    return;
                }
                for (name, value) in map {
                    path.push(key(name));
                    walk(file, value, path, out);
                    path.pop();
                }
            }
            None => out.push(Leaf {
                path: path.clone(),
                old,
                new: json_at(file, path),
            }),
        }
    }
    let mut out = Vec::new();
    if let Some(old) = file.get(OLD).filter(|_| held(file)) {
        walk(file, old, &mut vec![key(NEW)], &mut out);
    }
    out
}

/// Keys under the old section that the schema of `store` does not describe, spelled as the file spells them.
pub(crate) fn undescribed(
    file: &Value,
    undescribed: impl Fn(&Value) -> Vec<Vec<Segment>>,
) -> Vec<Vec<Segment>> {
    let mut own = file.clone();
    let old = own.as_object_mut().and_then(|map| map.remove(OLD));
    let mut out = undescribed(&own);
    if let Some(old) = old {
        let as_new = Value::Object([(NEW.to_string(), old)].into_iter().collect());
        out.extend(
            undescribed(&as_new)
                .iter()
                .filter_map(|path| old_path(path)),
        );
    }
    out
}

/// The finding of a key the two sections give different values, with the command that makes them equal. Nothing in
/// the section is secret.
pub(crate) fn difference(leaf: &Leaf<'_>, new: &Value, global: bool) -> String {
    let (at, was) = (
        format_path(&leaf.path),
        old_path(&leaf.path).map(|path| format_path(&path)),
    );
    let flag = if global { " --global" } else { "" };
    format!(
        "differs: {at}={new} is used, {}={} is what older releases read; make them equal with fgos config set {at} <value>{flag} --reason <text>",
        was.unwrap_or_default(),
        leaf.old,
    )
}
