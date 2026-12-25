//! The doctor rows of semantic search. The model row checks the embedding model every search space of this machine
//! reads, and its fix fetches it; the index row is one read-only pointer to `fgos search-space status` for every
//! declared space. A space answers from text alone without the model, so neither row ever fails: what they find is a
//! `warning:`.

use super::{judged, Rows};
use crate::wiring::search_space::model_dir;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome, RowResult};
use fgos_semantic_search::model::{self, ModelCheck, ModelSource};
use fgos_semantic_search::{catalogue, status, EmbedderChoice, IndexHome, IndexState};
use std::path::Path;

pub const ROWS: &[&str] = &["semantic-search-model", "semantic-search-index"];
pub const FIXES: &[&str] = &["semantic-search-model-fetch"];

/// The config key that names where the fix fetches the model from.
const MODEL_SOURCE_KEY: &str = "semanticSearch.modelSource";
/// The key that named the source before the model moved to semantic search. It is not read: a config that still
/// sets it is told which key to set.
const OLD_MODEL_SOURCE_KEY: &str = "docLocate.modelSource";

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    ids.iter()
        .map(|id| {
            timed(|| match *id {
                "semantic-search-model" => model_row(&model::check(&model_dir())),
                "semantic-search-index" => index_row(root),
                other => unreachable!("semantic-search group asked for row {other}"),
            })
        })
        .collect()
}

fn fix(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    ids.iter()
        .map(|id| match *id {
            "semantic-search-model-fetch" => fetch(root, id),
            other => unreachable!("semantic-search group asked for fix {other}"),
        })
        .collect()
}

/// The model row: ok when every file matches, a warning naming the files otherwise.
fn model_row(check: &ModelCheck) -> RowOutcome {
    let detail = serde_json::json!({
        "model": check.version,
        "dir": check.dir.display().to_string(),
        "missing": check.missing,
        "corrupt": check.corrupt,
    });
    let message = if check.usable() {
        format!("the embedding model {} is complete", check.version)
    } else {
        format!(
            "warning: the embedding model {} has {} missing and {} corrupt files, so every search space (fgos doc \
             locate among them) answers from text alone; run `fgos doctor --fix`",
            check.version,
            check.missing.len(),
            check.corrupt.len()
        )
    };
    RowOutcome::Judged(RowResult {
        passed: true,
        status: None,
        message: Some(message),
        fix_command: None,
        detail: Some(detail),
        elapsed_ms: None,
    })
}

/// The index pointer row, for every declared space at once. A space never opened in this project has no index and
/// is no warning (it is built on first use); one whose index exists and is not ready is counted. Reads only.
fn index_row(root: &Path) -> RowOutcome {
    let model_dir = model_dir();
    let home = IndexHome {
        project_root: root,
        model_dir: &model_dir,
        embedder: EmbedderChoice::Model,
    };
    let states: Vec<(&str, IndexState)> = catalogue()
        .iter()
        .map(|space| (space.id.as_str(), status(&space.id, &home, None).state))
        .collect();
    judged(true, index_message(&states))
}

/// The pointer row's sentence for the state of every space.
fn index_message(states: &[(&str, IndexState)]) -> String {
    let named = |wanted: fn(IndexState) -> bool| -> Vec<String> {
        states
            .iter()
            .filter(|(_, state)| wanted(*state))
            .map(|(id, state)| format!("{id} {state}"))
            .collect()
    };
    let not_built = named(|state| !matches!(state, IndexState::Ready | IndexState::Absent));
    if !not_built.is_empty() {
        return format!(
            "warning: {} search space{} not built ({}); run `fgos search-space status`",
            not_built.len(),
            if not_built.len() == 1 { "" } else { "s" },
            not_built.join(", ")
        );
    }
    let ready = named(|state| state == IndexState::Ready);
    if ready.is_empty() {
        "no search index here yet; each search space builds its own on first use".to_owned()
    } else {
        format!(
            "every search index in use here is ready ({})",
            ready.join(", ")
        )
    }
}

/// The value a config file (project or global) sets at `key`. The standard's own value does not count: it is what
/// applies when nobody chose.
///
/// A config that cannot be read is an error, not "nobody chose": the caller would otherwise fall back to the default
/// source on a machine whose config names another one.
fn set_by_a_file(root: &Path, key: &str) -> Result<Option<String>, String> {
    let shown = fgos_config::provider::answer(&fgos_config::provider::ConfigRequest {
        root: root.to_owned(),
        verb: fgos_config::provider::Verb::Show {
            path: Some(key.to_owned()),
        },
    })
    .map_err(|refused| format!("{key} could not be read from the config: {refused:?}"))?
    .data;
    let chosen = shown["provenance"]
        .as_array()
        .is_some_and(|origins| origins.iter().any(|origin| origin["layer"] != "standard"));
    Ok(chosen
        .then(|| shown["value"].as_str().map(str::to_owned))
        .flatten())
}

/// Where the fix fetches the model from, given what the config files set at the key and at the key it replaced. A
/// config that sets only the old key is refused by name: falling back to the default source would turn a machine
/// that was told to use a mirror or a local folder into one that downloads from the public host.
fn model_source(new: Option<&str>, old: Option<&str>) -> Result<ModelSource, String> {
    match (new, old) {
        (Some(text), _) => ModelSource::parse(text).map_err(|why| format!("{MODEL_SOURCE_KEY}: {why}")),
        (None, Some(old)) => Err(format!(
            "{OLD_MODEL_SOURCE_KEY} is set (\"{old}\") and is no longer read; set {MODEL_SOURCE_KEY} to that value \
             (`fgos config set {MODEL_SOURCE_KEY} <value>`) and remove the old key; nothing was fetched \
             [model-source-key-renamed]"
        )),
        (None, None) => Ok(ModelSource::default()),
    }
}

/// Fetches whatever the model is missing from the configured source.
fn fetch(root: &Path, id: &str) -> FixResult {
    // The old key is described by no standard, so a config without it may answer with an error: that is "unset".
    let source = match set_by_a_file(root, MODEL_SOURCE_KEY).and_then(|new| {
        let old = set_by_a_file(root, OLD_MODEL_SOURCE_KEY).unwrap_or(None);
        model_source(new.as_deref(), old.as_deref())
    }) {
        Ok(source) => source,
        Err(why) => return FixResult::done(id, false, why),
    };
    let model_dir = model_dir();
    if model::check(&model_dir).usable() {
        return FixResult::done(id, false, "the embedding model is already complete");
    }
    let mut fetched = Vec::new();
    match model::fetch(&model_dir, &source, &mut |line| fetched.push(line)) {
        Ok(dir) => FixResult::done(
            id,
            true,
            format!("fetched the embedding model into {}", dir.display()),
        ),
        // A missing `curl` or a refused download is said here; the row keeps warning.
        Err(why) => FixResult::done(
            id,
            !fetched.is_empty(),
            format!("the embedding model could not be fetched: {why}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A scratch folder under the temp dir, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = fgos_process::test_support::temp_dir().join(format!(
                "fgos-doctor-semantic-search-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn message(outcome: &RowOutcome) -> (&str, serde_json::Value) {
        match outcome {
            RowOutcome::Judged(r) => {
                assert!(r.passed, "a semantic-search row never fails");
                (
                    r.message.as_deref().unwrap(),
                    r.detail.clone().unwrap_or_default(),
                )
            }
            RowOutcome::Unavailable { message, .. } => panic!("unavailable: {message}"),
        }
    }

    #[test]
    fn an_empty_model_folder_warns_and_lists_every_missing_file() {
        let root = Scratch::new("empty");
        let check = model::check(root.path());
        let outcome = model_row(&check);
        let (text, detail) = message(&outcome);
        assert!(text.starts_with("warning:"), "{text}");
        assert!(text.contains("fgos doctor --fix"), "{text}");
        assert!(
            !detail["missing"].as_array().unwrap().is_empty(),
            "{detail}"
        );
        assert!(detail["corrupt"].as_array().unwrap().is_empty(), "{detail}");
    }

    #[test]
    fn a_model_file_with_wrong_bytes_warns_and_is_listed_as_corrupt() {
        let root = Scratch::new("corrupt");
        let empty = model::check(root.path());
        let first = &empty.missing[0];
        let path = empty.dir.join(first);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not the model").unwrap();
        let outcome = model_row(&model::check(root.path()));
        let (text, detail) = message(&outcome);
        assert!(text.starts_with("warning:"), "{text}");
        assert_eq!(detail["corrupt"], serde_json::json!([first]), "{detail}");
        assert!(
            !detail["missing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m == first.as_str()),
            "{detail}"
        );
    }

    #[test]
    fn a_project_with_no_index_passes_the_index_row_without_a_warning_and_nothing_is_written() {
        let root = Scratch::new("index");
        let bare = index_row(root.path());
        let (text, _) = message(&bare);
        assert!(text.starts_with("no search index here yet"), "{text}");
        assert!(
            !root.path().join(".fgos").exists(),
            "the pointer row writes nothing"
        );
    }

    #[test]
    fn the_index_row_counts_every_space_whose_index_exists_and_is_not_ready_and_points_at_the_one_verb(
    ) {
        let warned = index_message(&[
            ("doc-locate", IndexState::Indexing),
            ("rules", IndexState::Ready),
            ("rows", IndexState::ModelMissing),
            ("later", IndexState::Absent),
        ]);
        assert_eq!(
            warned,
            "warning: 2 search spaces not built (doc-locate indexing, rows model-missing); run `fgos search-space \
             status`"
        );
        let one = index_message(&[("doc-locate", IndexState::Broken)]);
        assert!(
            one.starts_with("warning: 1 search space not built (doc-locate broken)"),
            "{one}"
        );
        let ready = index_message(&[
            ("doc-locate", IndexState::Ready),
            ("rules", IndexState::Absent),
        ]);
        assert_eq!(
            ready,
            "every search index in use here is ready (doc-locate ready)"
        );
    }

    #[test]
    fn a_config_that_sets_only_the_old_model_source_key_is_refused_by_name_and_never_gets_the_default_source(
    ) {
        let refused = model_source(None, Some("/srv/models")).unwrap_err();
        for part in [
            "docLocate.modelSource",
            "semanticSearch.modelSource",
            "/srv/models",
            "nothing was fetched",
        ] {
            assert!(refused.contains(part), "{part}: {refused}");
        }
        // The new key wins whenever it is set, and only an untouched config gets the default.
        assert_eq!(
            model_source(Some("/new"), Some("/old")),
            Ok(ModelSource::Dir(PathBuf::from("/new")))
        );
        assert_eq!(model_source(None, None), Ok(ModelSource::HuggingFace));
        let bad = model_source(Some("http://plain.example"), None).unwrap_err();
        assert!(bad.starts_with("semanticSearch.modelSource: "), "{bad}");
    }
}
