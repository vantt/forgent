//! The declaration file and the shape of the API over it: the four spaces, where their numbers come from, the
//! refusal of an undeclared id, and the rule that a call names exactly one space.

use std::fs;
use std::path::Path;

use fgos_semantic_search::{
    catalogue, index_options, CorpusKind, Granularity, ProfileKind, SearchScope, SpaceId,
    ThresholdSource, WorkerKind, AUTHORITY, DOC_LOCATE, ROWS, ROWS_CLOSED, RULES, SPACES_CONTRACT,
    SPACES_FILE,
};
use serde_json::Value;

use crate::support::space;

#[test]
fn the_declaration_file_declares_doc_locate_rules_rows_rows_closed_and_authority_with_their_corpus_worker_idle_time_and_granularity(
) {
    let ids: Vec<&str> = catalogue().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, [DOC_LOCATE, RULES, ROWS, ROWS_CLOSED, AUTHORITY]);

    let docs = space(DOC_LOCATE).space();
    assert_eq!(docs.owner, "document-identity");
    assert_eq!(docs.door, "fgos doc locate");
    assert_eq!(docs.corpus.kind, CorpusKind::Tree);
    assert_eq!(docs.corpus.profile, ProfileKind::Rendered);
    assert_eq!(docs.corpus.scope, SearchScope::Tree);
    assert_eq!(
        (docs.worker, docs.worker_idle.as_secs()),
        (WorkerKind::External, 600)
    );
    assert_eq!(
        docs.threshold, None,
        "doc locate ranks; it refuses nothing by score"
    );

    let rules = space(RULES).space();
    assert_eq!(rules.owner, "agent-context-engine");
    assert_eq!(rules.corpus.kind, CorpusKind::Tree);
    assert_eq!(rules.corpus.profile, ProfileKind::Fixed);
    assert_eq!(rules.corpus.scope, SearchScope::Profile);
    assert_eq!(
        (rules.worker, rules.worker_idle.as_secs()),
        (WorkerKind::Thread, 0)
    );

    let rows = space(ROWS).space();
    assert_eq!(rows.corpus.kind, CorpusKind::Mirror);
    assert_eq!(
        (rows.worker, rows.worker_idle.as_secs()),
        (WorkerKind::Thread, 0)
    );

    // The closed rows and plans are a corpus of their own: a score is only comparable inside the corpus that
    // measured it, so they are never mixed into the index of the open rows.
    let closed = space(ROWS_CLOSED).space();
    assert_eq!(closed.corpus.kind, CorpusKind::Mirror);
    assert_eq!(closed.corpus.profile, ProfileKind::Fixed);
    assert_eq!(
        (closed.worker, closed.worker_idle.as_secs()),
        (WorkerKind::Thread, 0)
    );

    // The model's component list is one file the host hands in, wherever the model directory lies; it is the
    // only space that answers units instead of whole notes.
    let authority = space(AUTHORITY).space();
    assert_eq!(authority.owner, "component-authority");
    assert_eq!(authority.door, "fgos coding authority locate");
    assert_eq!(authority.corpus.kind, CorpusKind::Mirror);
    assert_eq!(authority.corpus.profile, ProfileKind::Fixed);
    assert_eq!(authority.corpus.scope, SearchScope::Profile);
    assert_eq!(
        (authority.worker, authority.worker_idle.as_secs()),
        (WorkerKind::Thread, 0)
    );
    for declared in catalogue() {
        assert!(!declared.question.is_empty() && !declared.corpus.root.is_empty());
        assert_eq!(
            declared.granularity,
            if declared.id.as_str() == AUTHORITY {
                Granularity::Unit
            } else {
                Granularity::Note
            },
            "{}",
            declared.id
        );
    }
}

#[test]
fn every_threshold_and_its_source_come_from_the_declaration_file() {
    let file: Value = serde_json::from_str(SPACES_FILE).unwrap();
    assert_eq!(file["contract"], SPACES_CONTRACT);
    let on_disk = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spaces.v1.json");
    assert_eq!(
        fs::read_to_string(on_disk).unwrap(),
        SPACES_FILE,
        "the crate embeds the file of the package"
    );
    for declared in file["spaces"].as_array().unwrap() {
        let id = space(declared["id"].as_str().unwrap());
        let read = id.space().threshold.as_ref();
        let written = &declared["threshold"];
        assert_eq!(
            read.map(|t| f64::from(t.value)),
            written["value"].as_f64().map(|v| f64::from(v as f32)),
            "{id}"
        );
        assert_eq!(index_options(&id).threshold, read.map(|t| t.value), "{id}");
        match read.map(|t| &t.source) {
            None => assert!(written.is_null(), "{id}"),
            Some(ThresholdSource::Provisional) => assert_eq!(written["source"], "provisional"),
            Some(ThresholdSource::Measured(path)) => assert_eq!(written["source"], path.as_str()),
        }
    }
    let source = |id: &str| space(id).space().threshold.clone().unwrap();
    assert_eq!(source(RULES).value, 0.93);
    assert_eq!(
        source(RULES).source,
        ThresholdSource::Measured(
            "plans/261130-0940-any-agent-row-and-planner-claim/plan.md".to_owned()
        )
    );
    assert_eq!(source(ROWS).value, 0.956);
    assert_eq!(
        source(ROWS).source,
        ThresholdSource::Measured(
            "plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md"
                .to_owned()
        )
    );
    assert_eq!(source(ROWS_CLOSED).value, 0.93);
    assert_eq!(
        source(ROWS_CLOSED).source,
        ThresholdSource::Measured(
            "plans/261220-1731-backlog-meaning-graph/reports/measure-wide-space.md".to_owned()
        )
    );
    assert_eq!(source(AUTHORITY).value, 0.93);
    assert_eq!(source(AUTHORITY).source, ThresholdSource::Provisional);
}

#[test]
fn the_index_of_a_space_runs_with_the_worker_scope_and_freshness_its_declaration_gives() {
    let docs = index_options(&space(DOC_LOCATE));
    assert_eq!(docs.worker, WorkerKind::External);
    assert_eq!(docs.worker_idle_s, 600);
    assert_eq!(docs.scope, SearchScope::Tree);
    assert!(!docs.check_before_each_question);
    for id in [RULES, ROWS, ROWS_CLOSED, AUTHORITY] {
        let options = index_options(&space(id));
        assert_eq!(options.worker, WorkerKind::Thread, "{id}");
        assert_eq!(options.worker_idle_s, 0, "{id}");
        assert_eq!(options.scope, SearchScope::Profile, "{id}");
        assert!(options.check_before_each_question, "{id}");
    }
}

#[test]
fn an_unknown_space_id_is_refused_by_name_and_lists_the_declared_ones() {
    for asked in ["backlog", "", "Rules", "../rules", "rules/..", "rules "] {
        let refused = SpaceId::parse(asked).unwrap_err();
        assert_eq!(refused.asked, asked);
        let words = refused.to_string();
        assert!(words.contains("[unknown-space]"), "{words}");
        assert!(
            words.contains("doc-locate, rules, rows, rows-closed, authority"),
            "{words}"
        );
    }
    assert_eq!(space(RULES).to_string(), "rules");
}

/// The text of every source file of the crate, for the two shape proofs below.
fn sources() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out: Vec<(String, String)> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read_to_string(&path).unwrap(),
            )
        })
        .collect();
    out.sort();
    assert!(out.len() > 10, "the source files were found");
    out
}

#[test]
fn no_function_of_the_crate_takes_more_than_one_space_id() {
    for (file, text) in sources() {
        for many in ["[SpaceId]", "Vec<SpaceId>", "[&SpaceId]", "Vec<&SpaceId>"] {
            assert!(
                !text.contains(many),
                "{file} holds a list of space ids ({many})"
            );
        }
        // Each signature, from `fn` to its opening brace or semicolon, names the id type at most once among its
        // parameters.
        for signature in text.split("fn ").skip(1) {
            let end = signature.find(['{', ';']).unwrap_or(signature.len());
            let parameters = signature[..end].split("->").next().unwrap_or_default();
            assert!(
                parameters.matches("SpaceId").count() <= 1,
                "{file}: a function takes several space ids: fn {}",
                &signature[..end]
            );
        }
    }
}

#[test]
fn only_the_layout_module_names_the_directory_the_indexes_live_in() {
    for (file, text) in sources() {
        let names_it = text.contains("\"search-spaces\"") || text.contains("\"search.db\"");
        assert_eq!(names_it, file == "layout.rs", "{file}");
    }
}
