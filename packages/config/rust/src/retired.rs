//! The paths no release reads any more, read from the migration contract. They are shared by the
//! migration (Unix only), validation and doctor, so they live outside the Unix-only migration module.
use std::sync::OnceLock;

use fgos_yaml_doc::path::parse_path;
use fgos_yaml_doc::{Segment, Value as Doc};

/// The paths no release reads any more (`retired` of the migration contract): migration drops them, validation
/// skips them and doctor names a file key under one `retired` instead of `unknown`.
fn retired_paths() -> &'static [Vec<Segment>] {
    static RETIRED: OnceLock<Vec<Vec<Segment>>> = OnceLock::new();
    RETIRED.get_or_init(|| {
        contract!("migration.v1.json")["retired"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| parse_path(row["path"].as_str()?).ok())
            .collect()
    })
}

/// The retired path `path` lies at or under, if any, compared key by key; a key `*` of a retired path stands for
/// any one key (`riskPaths.classes.*.ironLaw`).
pub(crate) fn retired(path: &[Segment]) -> Option<&'static [Segment]> {
    let wild = Segment::Key("*".into());
    retired_paths()
        .iter()
        .find(|gone| {
            path.len() >= gone.len()
                && gone
                    .iter()
                    .zip(path)
                    .all(|(g, p)| g == p || (*g == wild && matches!(p, Segment::Key(_))))
        })
        .map(Vec::as_slice)
}

/// `value` at `at` without the keys a retired path names, so a release that retired a field inside a closed
/// mapping still reads a file that holds it.
pub(crate) fn without_retired(value: &Doc, at: &mut Vec<Segment>) -> Doc {
    let Doc::Map(entries) = value else {
        return value.clone();
    };
    let mut kept = Vec::with_capacity(entries.len());
    for (key, child) in entries {
        at.push(Segment::Key(key.clone()));
        if retired(at).is_none() {
            kept.push((key.clone(), without_retired(child, at)));
        }
        at.pop();
    }
    Doc::Map(kept)
}
