//! Environment facts (spec section 8): values the machine decides, such as the executor found on
//! `PATH`. The crate reads no environment itself; the caller's detectors answer, and only for the
//! paths whose schema says `x-fgos-absent: detected`.
use std::ffi::OsString;
use std::path::Path;

use fgos_yaml_doc::{Segment, Value};

use crate::schema::{At, Inherited, Schemas};

pub trait Detectors {
    /// `project_root` is the project the snapshot is read for: empty for the machine view, which has no project.
    fn detect(&self, path: &[Segment], project_root: &Path) -> Option<Value>;

    /// What detection reads, as text: equal text means equal answers, so a snapshot holding a detected
    /// value is reused while it is unchanged (the snapshot cache keys on it). Detectors that read
    /// nothing keep the empty default.
    fn fingerprint(&self, _project_root: &Path) -> String {
        String::new()
    }
}

/// Detects nothing.
pub struct NoDetectors;

impl Detectors for NoDetectors {
    fn detect(&self, _path: &[Segment], _project_root: &Path) -> Option<Value> {
        None
    }
}

/// Collects the detectable paths at and below `at` (the section root itself is never one).
fn walk<'a>(
    s: &'a Schemas,
    at: At<'a>,
    mut inh: Inherited<'a>,
    path: &mut Vec<Segment>,
    out: &mut Vec<Vec<Segment>>,
) {
    let Some(at) = s.enter(at, &mut inh) else {
        return;
    };
    if path.len() > 1 && inh.get("x-fgos-absent") == Some("detected") {
        out.push(path.clone());
    }
    if path.len() >= 12 {
        return;
    }
    for (name, kid) in s.children(&at) {
        let Some(name) = name else { continue };
        path.push(Segment::Key(name.to_string()));
        walk(s, kid, inh.clone(), path, out);
        path.pop();
    }
}

/// The paths that may be detected: named properties only, since a wildcard entry cannot be listed.
pub(crate) fn paths(s: &Schemas) -> Vec<Vec<Segment>> {
    let mut out = Vec::new();
    for (i, section) in s.sections.iter().enumerate() {
        let path = &mut section.path();
        walk(s, s.root(i), Inherited::default(), path, &mut out);
    }
    out
}

/// Finds the default executor on the `PATH` the caller passes (the crate reads no environment), and the
/// languages of a project from the marker files at its root. The executor candidates in order and the template of each come from `contracts/detected.v1.json`: the first
/// candidate found decides, and one with no template (no verified argv) yields no executor.
pub struct PathDetectors {
    pub path: Option<OsString>,
}

impl PathDetectors {
    /// The first candidate of the contract that is an executable file in an absolute `PATH` entry (a
    /// relative entry would make the answer depend on the working directory).
    fn first_found(&self) -> Option<&'static str> {
        // Windows has no execute bit, so nothing is detected there: gate G4.
        if !cfg!(unix) {
            return None;
        }
        let path = self.path.as_deref()?.to_string_lossy();
        let names = contract!("detected.v1.json")["candidates"].as_array()?;
        let found = names.iter().filter_map(|n| n.as_str());
        found.into_iter().find(|name| {
            fgos_process::spawn::resolve_program_in(name, &path, "", false, true).is_some()
        })
    }
}

/// The language ids of `languageMarkers`, sorted: the values a `language` fact may take.
pub fn language_ids() -> Vec<String> {
    let mut ids: Vec<String> = contract!("detected.v1.json")["languageMarkers"]
        .as_object()
        .map(|table| table.keys().cloned().collect())
        .unwrap_or_default();
    ids.sort();
    ids
}

/// The ids of `languageMarkers` (`contracts/detected.v1.json`) with a marker file at `root`, sorted.
/// A relative root would make the answer depend on the working directory, so it finds nothing.
fn languages_at(root: &Path) -> Option<Vec<String>> {
    if !root.is_absolute() {
        return None;
    }
    let table = contract!("detected.v1.json")["languageMarkers"].as_object()?;
    let mut found: Vec<String> = table
        .iter()
        .filter(|(_, markers)| {
            let markers = markers.as_array().into_iter().flatten();
            markers
                .filter_map(|m| m.as_str())
                .any(|m| root.join(m).is_file())
        })
        .map(|(id, _)| id.clone())
        .collect();
    found.sort();
    Some(found)
}

impl Detectors for PathDetectors {
    fn detect(&self, path: &[Segment], project_root: &Path) -> Option<Value> {
        let is = |s: &Segment, name: &str| matches!(s, Segment::Key(k) if k == name);
        let [section, key] = path else {
            return None;
        };
        if is(section, "startContext") && is(key, "languages") {
            return languages_at(project_root).map(|ids| Value::from_json(&serde_json::json!(ids)));
        }
        if !is(section, "runner") || !is(key, "executor") {
            return None;
        }
        let template = contract!("detected.v1.json")["templates"].get(self.first_found()?)?;
        Some(Value::from_json(template))
    }

    /// The `PATH`, the candidate found on it and the languages found at the root: the only things `detect` reads.
    fn fingerprint(&self, project_root: &Path) -> String {
        let path = self.path.as_deref().map(|p| p.to_string_lossy());
        format!(
            "{}\n{}\n{}",
            path.unwrap_or_default(),
            self.first_found().unwrap_or(""),
            languages_at(project_root).unwrap_or_default().join(",")
        )
    }
}
