#![cfg(feature = "store")]
//! The repository's own rule units, read from the three real roots.

use std::path::Path;

use fgos_agent_context_engine::check::OwnerList;
use fgos_agent_context_engine::store::{
    check_repository, read_corpus, EmbedderChoice, Nearest, StoreHome,
};
use fgos_agent_context_engine::when_keys::NoLiveValues;
use tempfile::TempDir;

/// Copies `from` into `to`, directories and files, when `from` exists.
fn copy_tree(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    std::fs::create_dir_all(to).unwrap();
    for entry in entries.filter_map(Result::ok) {
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source.is_dir() {
            copy_tree(&source, &target);
        } else {
            std::fs::copy(&source, &target).unwrap();
        }
    }
}

fn unit_files(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .map(|e| {
            let path = e.path();
            if path.is_dir() {
                unit_files(&path)
            } else {
                usize::from(path.extension().is_some_and(|x| x == "md"))
            }
        })
        .sum()
}

#[test]
fn the_repositorys_own_rule_units_pass_every_check_of_the_crate_and_compose_without_refusal() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut expected = unit_files(&root.join("core/instructions"));
    for group in ["components", "domains"] {
        for dir in std::fs::read_dir(root.join(group))
            .unwrap()
            .filter_map(Result::ok)
        {
            expected += unit_files(&dir.path().join("instructions"));
        }
    }
    assert!(expected > 0, "the repository has rule units");

    let owners = OwnerList(
        ["coding", "council", "marketing", "packaging-distribution"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
    );
    let corpus = read_corpus(&root, &owners).unwrap();
    assert_eq!(corpus.len(), expected);

    // The store keeps its index under the `.fgos` of the project it is handed, so the check runs on a copy of
    // what it reads (the three rule roots and the held outside units) and leaves this checkout's index alone.
    let copy = TempDir::new().unwrap();
    for part in [
        "core/instructions",
        "components",
        "domains",
        ".fgos/instructions/outside",
    ] {
        copy_tree(&root.join(part), &copy.path().join(part));
    }
    assert_eq!(read_corpus(copy.path(), &owners).unwrap(), corpus);
    let models = TempDir::new().unwrap();
    let paths = StoreHome {
        project_root: copy.path().to_path_buf(),
        outside_root: None,
        model_dir: models.path().to_path_buf(),
        embedder: EmbedderChoice::Model,
    };
    // Check as of the newest start date, so every unit has started; only a replaced unit whose last day is before
    // that date is out of force.
    let as_of = corpus
        .iter()
        .map(|f| f.unit.valid_from.clone())
        .max()
        .unwrap();
    let checked = check_repository(&paths, &as_of, &owners, &NoLiveValues, Nearest::Skip).unwrap();
    assert_eq!(checked.refusals, []);
    let ended = corpus
        .iter()
        .filter(|f| f.unit.valid_to.as_ref().is_some_and(|last| *last < as_of))
        .count();
    assert_eq!(checked.in_force.len(), expected - ended);
}
