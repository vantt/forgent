//! A space that declares `granularity: unit` (`authority`, over the component list of an authority model): a
//! query answers one hit per list entry with the entry's id, and a match outside every entry comes back marked as
//! a hit on the whole note. Over the real index with the deterministic embedder.

use fgos_semantic_search::packs::{
    AUTHORITY_CORPUS_FILE, AUTHORITY_PACK, AUTHORITY_PACK_FILE, AUTHORITY_PROFILE,
};
use fgos_semantic_search::{open, Ask, Corpus, Granularity, MirrorFile, Pack, AUTHORITY};

use crate::support::{inputs, space, Project, READY_WAIT};

/// A component list in the shape of the model's `components.yaml`: a comment above the list (text outside every
/// entry), then three entries, each long enough to be indexed by itself.
const COMPONENTS: &str = "# The harbour master keeps the tide tables and the berth ledger for every visiting vessel in port.
- id: durable-file
  canonical: durable-file
  meaning: \"Writes a file atomically to disk: a temporary name beside the target, a sync, then a rename over it.\"
- id: event-store
  canonical: event-store
  meaning: \"Appends every event of a project to an append-only log and replays the log to rebuild each view.\"
- id: holder-lock
  canonical: holder-lock
  meaning: \"Grants a named lock to one holder at a time and recovers the lock when its holder process has died.\"
";

#[test]
fn a_query_on_a_unit_space_answers_one_hit_per_list_entry_with_its_id_and_marks_a_whole_note_hit() {
    assert_eq!(space(AUTHORITY).space().granularity, Granularity::Unit);
    let project = Project::new();
    let (root, models) = (project.root(), project.model_dir());
    let files = [MirrorFile {
        path: AUTHORITY_CORPUS_FILE,
        bytes: COMPONENTS.as_bytes(),
    }];
    let packs = [Pack {
        file_name: AUTHORITY_PACK_FILE,
        text: AUTHORITY_PACK,
    }];
    let session = open(
        &space(AUTHORITY),
        &inputs(
            &root,
            &models,
            Corpus::Mirror(&files),
            AUTHORITY_PROFILE,
            &packs,
        ),
    )
    .unwrap();
    session.ensure_ready(READY_WAIT).unwrap();

    let hits = session
        .query(Ask::Text("append every event to the log and replay it"), 50)
        .unwrap();
    assert!(
        hits.iter().all(|hit| hit.path == AUTHORITY_CORPUS_FILE),
        "every hit lies in the one file of the corpus: {hits:?}"
    );
    let mut units: Vec<&str> = hits.iter().filter_map(|hit| hit.unit.as_deref()).collect();
    assert_eq!(
        units.first(),
        Some(&"event-store"),
        "the entry that says it is the best unit: {hits:?}"
    );
    units.sort_unstable();
    assert_eq!(
        units,
        ["durable-file", "event-store", "holder-lock"],
        "one hit per entry, each with the entry's id: {hits:?}"
    );

    // Text above the list belongs to no entry: asked for, it comes back as a hit on the whole note, which a caller
    // that wants units recognises by the missing unit id and drops.
    let outside = session
        .query(
            Ask::Text("harbour master tide tables berth ledger visiting vessel"),
            50,
        )
        .unwrap();
    assert_eq!(outside[0].path, AUTHORITY_CORPUS_FILE, "{outside:?}");
    assert_eq!(
        outside[0].unit, None,
        "the best hit is the whole note, not an entry: {outside:?}"
    );
    assert_eq!(
        outside.iter().filter(|hit| hit.unit.is_none()).count(),
        1,
        "{outside:?}"
    );
}
