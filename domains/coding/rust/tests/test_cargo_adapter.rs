//! The cargo adapter over a real `cargo metadata --offline` run: a temporary three-crate workspace reads into crates
//! with their normal and dev dependencies.

use fgos_coding::test::cargo::{rust_reach, workspace_crates};
use std::fs;
use std::path::Path;

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn member(root: &Path, dir: &str, name: &str, deps: &str) {
    write(
        root,
        &format!("{dir}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{deps}"),
    );
    write(root, &format!("{dir}/src/lib.rs"), "");
}

#[test]
fn a_fixture_workspace_reads_into_crates_with_deps_and_dev_deps() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-coding-cargo-ws-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/a\", \"crates/b\", \"tools/c\"]\n",
    );
    member(&root, "crates/a", "a", "");
    member(
        &root,
        "crates/b",
        "b",
        "[dependencies]\na = { path = \"../a\" }\n",
    );
    member(
        &root,
        "tools/c",
        "c",
        "[dev-dependencies]\na = { path = \"../../crates/a\" }\n",
    );
    write(&root, "crates/ws/Cargo.lock", "");

    let mut crates = workspace_crates(&root).expect("cargo metadata reads the fixture");
    crates.sort_by(|x, y| x.name.cmp(&y.name));
    let shape: Vec<(&str, &str, Vec<String>, Vec<String>)> = crates
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                c.dir.as_str(),
                c.deps.clone(),
                c.dev_deps.clone(),
            )
        })
        .collect();
    assert_eq!(
        shape,
        vec![
            ("a", "crates/a", vec![], vec![]),
            ("b", "crates/b", vec!["a".to_owned()], vec![]),
            ("c", "tools/c", vec![], vec!["a".to_owned()]),
        ]
    );

    let reach = rust_reach(
        &["crates/a/src/lib.rs".to_owned()],
        &root,
        &workspace_crates,
    );
    let affected = reach
        .crates
        .expect("a crate change is not the whole workspace");
    assert_eq!(affected.artifacts, ["a", "b"]);
    assert_eq!(affected.tests, ["a", "b", "c"]);
    assert_eq!(reach.why, "2 crate(s) rebuilt, 3 with tests to run");
    // A package root holding its own Cargo.lock is another workspace and reaches nothing.
    let other = rust_reach(
        &["crates/ws/src/main.rs".to_owned()],
        &root,
        &workspace_crates,
    );
    assert_eq!(other.crates.unwrap_or_default().tests, Vec::<String>::new());
    assert_eq!(other.why, "0 crate(s) rebuilt, 0 with tests to run");
    let _ = fs::remove_dir_all(&root);
}
