//! The two calls that need no index: reading a profile the way the index reads it (the placement an owner's
//! profile gives each document), and checking and fetching the embedding model.

use fgos_semantic_search::model::{self, ModelSource};
use fgos_semantic_search::profile::ProfileView;
use fgos_semantic_search::SearchError;

use crate::support::DOCS_PROFILE;

#[test]
fn a_profile_reads_as_the_index_reads_it_and_places_each_kind_of_document() {
    let profile = ProfileView::read(DOCS_PROFILE).unwrap();
    assert!(
        profile.read_only(),
        "`writes: none` makes the corpus read-only to the index"
    );
    assert_eq!(profile.facets(), ["area", "question"]);
    assert_eq!(
        profile.facet_values("area").unwrap(),
        ["platform", "git", "runner"]
    );
    assert_eq!(profile.facet_values("no-such-facet"), None);
    assert!(profile.is_target("question", "current-truth"));
    assert!(
        !profile.is_target("question", "past-state"),
        "declared as no place for new content"
    );
    assert!(!profile.is_target("question", "no-such-value"));
    assert!(!profile.is_target("no-such-facet", "x"));

    let place = |facet: &str, path: &str| profile.place(facet, path);
    assert_eq!(
        place("area", "platform/runner/spec.md").as_deref(),
        Some("runner")
    );
    assert_eq!(
        place("area", "platform/notes/readme-only.md").as_deref(),
        Some("platform"),
        "the default"
    );
    assert_eq!(place("area", "reading-map.md").as_deref(), Some("platform"));
    assert_eq!(
        place("question", "platform/runner/spec.md").as_deref(),
        Some("current-truth")
    );
    assert_eq!(
        place("question", "platform/git/decisions/land-door.md").as_deref(),
        Some("choice")
    );
    assert_eq!(
        place("question", "platform/runner/history/spec.md").as_deref(),
        Some("past-state")
    );
    assert_eq!(
        place("question", "reading-map.md").as_deref(),
        Some("navigation")
    );
    assert_eq!(place("question", "platform/notes/readme-only.md"), None);
    assert_eq!(place("no-such-facet", "reading-map.md"), None);
}

#[test]
fn a_profile_text_the_index_would_refuse_does_not_read() {
    let broken = ProfileView::read("profile: x\nformat: 1\nfacets: 7\n").unwrap_err();
    assert!(matches!(broken, SearchError::Invalid(_)), "{broken:?}");
    assert!(
        !ProfileView::read("profile: x\nformat: 1\nvault:\n  writes: proposals\n")
            .unwrap()
            .read_only()
    );
}

#[test]
fn the_model_check_lists_what_is_missing_and_a_fetch_from_a_folder_without_the_files_writes_nothing(
) {
    let machine = tempfile::tempdir().unwrap();
    let model_dir = machine.path().join("models");
    let checked = model::check(&model_dir);
    assert!(!checked.usable());
    assert!(checked.version.contains('@'), "{}", checked.version);
    assert!(checked.dir.starts_with(&model_dir));
    assert!(
        !checked.missing.is_empty() && checked.corrupt.is_empty(),
        "{checked:?}"
    );
    assert!(!model_dir.exists(), "a check reads only");

    let empty = machine.path().join("mirror");
    std::fs::create_dir_all(&empty).unwrap();
    let mut lines = Vec::new();
    let failed = model::fetch(&model_dir, &ModelSource::Dir(empty), &mut |line| {
        lines.push(line)
    });
    assert!(failed.is_err(), "{failed:?}");
    assert!(
        !model::check(&model_dir).usable(),
        "nothing half-fetched counts as a model"
    );
}

#[test]
fn a_model_source_is_hugging_face_an_https_root_or_a_local_folder() {
    assert_eq!(ModelSource::default(), ModelSource::HuggingFace);
    assert_eq!(
        ModelSource::parse("huggingface"),
        Ok(ModelSource::HuggingFace)
    );
    assert_eq!(
        ModelSource::parse("https://mirror.example/models"),
        Ok(ModelSource::Url("https://mirror.example/models".to_owned()))
    );
    assert_eq!(
        ModelSource::parse("/srv/models"),
        Ok(ModelSource::Dir("/srv/models".into()))
    );
    assert!(
        ModelSource::parse("http://mirror.example/models").is_err(),
        "plain http is refused"
    );
}
