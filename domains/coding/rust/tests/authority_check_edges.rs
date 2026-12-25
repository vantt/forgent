//! The edge readers: what each language form of a dependency reads as, over trees held in memory and on disk.

use fgos_coding::authority::check::{
    covered_files, read_edges, CargoReader, DirTree, DomainScopeReader, Edge, EdgeReader, MemTree,
    NodeReader, RustReader,
};
use fgos_coding::authority::Coverage;
use std::fs;

fn paths(tree: &MemTree) -> Vec<String> {
    tree.paths()
}

fn has(edges: &[Edge], from: &str, to: &str) -> bool {
    edges.iter().any(|e| e.from == from && e.to == to)
}

fn node(tree: &MemTree) -> Vec<Edge> {
    NodeReader.edges(tree, &paths(tree))
}

#[test]
fn a_dynamic_import_and_a_require_are_edges_and_a_commented_one_is_not() {
    let tree = MemTree::new()
        .with(
            "src/runner/dispatch/a.mjs",
            "const m = await import('../work-dispatch.mjs');",
        )
        .with(
            "src/runner/dispatch/b.mjs",
            "const m = require('../work-dispatch.mjs');",
        )
        .with(
            "src/runner/work-dispatch.mjs",
            "export function spawnWorker() {}",
        )
        .with(
            "src/runner/dispatch/comment.mjs",
            "// await import('../work-dispatch.mjs');",
        );
    let edges = node(&tree);
    assert!(has(
        &edges,
        "src/runner/dispatch/a.mjs",
        "src/runner/work-dispatch.mjs"
    ));
    assert!(has(
        &edges,
        "src/runner/dispatch/b.mjs",
        "src/runner/work-dispatch.mjs"
    ));
    assert!(!edges
        .iter()
        .any(|e| e.from == "src/runner/dispatch/comment.mjs"));
}

#[test]
fn an_import_of_a_relay_also_reaches_what_the_relay_re_exports() {
    let tree = MemTree::new()
        .with(
            "src/runner/dispatch/c.mjs",
            "import { spawnWorker } from './relay.mjs';",
        )
        .with(
            "src/runner/dispatch/relay.mjs",
            "export { spawnWorker as x } from '../work-dispatch.mjs';",
        )
        .with(
            "src/runner/work-dispatch.mjs",
            "export function spawnWorker() {}",
        );
    let edges = node(&tree);
    assert!(has(
        &edges,
        "src/runner/dispatch/c.mjs",
        "src/runner/dispatch/relay.mjs"
    ));
    assert!(has(
        &edges,
        "src/runner/dispatch/c.mjs",
        "src/runner/work-dispatch.mjs"
    ));
}

#[test]
fn import_spellings_without_spaces_with_comments_or_a_query_string_are_still_edges() {
    let target = "src/runner/work-dispatch.mjs";
    let tree = MemTree::new()
        .with(target, "export function spawnWorker() {}")
        .with(
            "src/d/tight.mjs",
            "import{spawnWorker}from'../runner/work-dispatch.mjs';",
        )
        .with(
            "src/d/star.mjs",
            "export*from'../runner/work-dispatch.mjs';",
        )
        .with(
            "src/d/note.mjs",
            "import { x } /* ; */ from '../runner/work-dispatch.mjs';",
        )
        .with(
            "src/d/multi.mjs",
            "import { a, // ;\n b } from '../runner/work-dispatch.mjs';",
        )
        .with(
            "src/d/query.mjs",
            "import { x } from '../runner/work-dispatch.mjs?v=1';",
        )
        .with("src/d/side.mjs", "import '../runner/work-dispatch.mjs';")
        .with(
            "src/d/template.mjs",
            "const m = require(`../runner/work-dispatch.mjs`);",
        )
        .with(
            "src/d/regex.mjs",
            "const r = /\\/\\/ import('../runner/work-dispatch.mjs')/;",
        )
        .with(
            "src/d/bare.mjs",
            "import fs from 'node:fs';\nimport x from 'left-pad';",
        );
    let edges = node(&tree);
    for from in [
        "tight", "star", "note", "multi", "query", "side", "template",
    ] {
        assert!(
            has(&edges, &format!("src/d/{from}.mjs"), target),
            "{from} reads as an edge"
        );
    }
    assert!(
        !edges.iter().any(|e| e.from == "src/d/bare.mjs"),
        "a bare specifier is not a repository file"
    );
    // A comment marker inside a regular expression does not blank the import after it on the line.
    assert!(has(&edges, "src/d/regex.mjs", target));
}

#[test]
fn an_absolute_path_and_a_file_url_are_edges_in_a_tree_that_knows_where_it_lives() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-check-edges-{}", std::process::id()));
    fs::create_dir_all(root.join("src/runner")).unwrap();
    fs::write(
        root.join("src/runner/work-dispatch.mjs"),
        "export const x = 1;",
    )
    .unwrap();
    // A specifier spells a path with `/` on every platform; a Windows drive path is `C:/x` and its file URL
    // is `file:///C:/x`.
    let abs = root
        .join("src/runner/work-dispatch.mjs")
        .display()
        .to_string()
        .replace('\\', "/");
    let url = if abs.starts_with('/') {
        format!("file://{abs}")
    } else {
        format!("file:///{abs}")
    };
    fs::write(
        root.join("src/abs.mjs"),
        format!("import {{ x }} from '{abs}';"),
    )
    .unwrap();
    fs::write(root.join("src/url.mjs"), format!("await import('{url}');")).unwrap();
    let files: Vec<String> = ["src/abs.mjs", "src/url.mjs", "src/runner/work-dispatch.mjs"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let edges = NodeReader.edges(&DirTree::new(&root), &files);
    fs::remove_dir_all(&root).unwrap();
    assert!(has(&edges, "src/abs.mjs", "src/runner/work-dispatch.mjs"));
    assert!(has(&edges, "src/url.mjs", "src/runner/work-dispatch.mjs"));
}

#[test]
fn a_file_outside_the_covered_files_keeps_the_edges_it_relays() {
    let tree = MemTree::new()
        .with(
            "src/a.mjs",
            "import { wrapped } from '../scripts/lib/helper.mjs';",
        )
        .with(
            "scripts/lib/helper.mjs",
            "import { w } from '../../src/b.mjs';",
        )
        .with("src/b.mjs", "export const w = 1;");
    let edges = NodeReader.edges(&tree, &["src/a.mjs".to_string(), "src/b.mjs".to_string()]);
    assert!(has(&edges, "src/a.mjs", "scripts/lib/helper.mjs"));
    assert!(
        has(&edges, "scripts/lib/helper.mjs", "src/b.mjs"),
        "the relay outside the list keeps its edge"
    );
}

#[test]
fn a_path_dependency_is_an_edge_between_the_entry_files_of_the_two_crates() {
    let tree = MemTree::new()
        .with(
            "packages/low/rust/Cargo.toml",
            "[package]\nname = \"low\"\n[dependencies]\nhigh = { path = \"../../high/rust\" }\nserde = { workspace = true }\n[dev-dependencies]\nother = { path = \"../../other/rust\" }\n",
        )
        .with("packages/low/rust/src/lib.rs", "pub fn low() {}\n")
        .with("packages/high/rust/Cargo.toml", "[package]\nname = \"high\"\n[target.'cfg(unix)'.dependencies]\nlast = { path = \"../../last\" }\n")
        .with("packages/high/rust/src/main.rs", "fn main() {}\n")
        .with("packages/last/Cargo.toml", "[package]\nname = \"last\"\n")
        .with("packages/other/rust/Cargo.toml", "[package]\nname = \"other\"\n")
        .with("packages/other/rust/src/lib.rs", "");
    let edges = CargoReader.edges(&tree, &paths(&tree));
    assert!(has(
        &edges,
        "packages/low/rust/src/lib.rs",
        "packages/high/rust/src/main.rs"
    ));
    assert!(
        has(
            &edges,
            "packages/high/rust/src/main.rs",
            "packages/last/Cargo.toml"
        ),
        "a crate with no source entry is read by its manifest"
    );
    assert_eq!(edges.len(), 2, "a dev-dependency is not an edge: {edges:?}");
}

fn demo_crate() -> MemTree {
    MemTree::new()
        .with("packages/demo/rust/Cargo.toml", "[package]\nname = \"demo\"\n")
        .with("packages/demo/rust/src/lib.rs", "pub mod core;\npub mod adapter;\n// pub mod ignored;\n")
        .with(
            "packages/demo/rust/src/core.rs",
            "use crate::adapter::Adapter;\n#[cfg(test)]\nmod tests { use crate::fixture::Helper; }\n",
        )
        .with("packages/demo/rust/src/adapter.rs", "use crate::core::Rule;\n")
        .with("packages/demo/rust/src/ignored.rs", "pub fn x() {}\n")
        .with("packages/demo/rust/src/fixture.rs", "pub struct Helper;\n")
}

#[test]
fn mod_and_use_crate_declare_edges_and_comments_and_test_code_do_not() {
    let tree = demo_crate();
    let edges = RustReader.edges(&tree, &paths(&tree));
    let lib = "packages/demo/rust/src/lib.rs";
    let src = |f: &str| format!("packages/demo/rust/src/{f}");
    assert!(has(&edges, lib, &src("core.rs")));
    assert!(has(&edges, lib, &src("adapter.rs")));
    assert!(has(&edges, &src("core.rs"), &src("adapter.rs")));
    assert!(has(&edges, &src("adapter.rs"), &src("core.rs")));
    assert!(
        !edges.iter().any(|e| e.to.ends_with("ignored.rs")),
        "a commented mod is not an edge"
    );
    assert!(
        !edges.iter().any(|e| e.to.ends_with("fixture.rs")),
        "a use made only by test code is not an edge"
    );
}

#[test]
fn a_grouped_use_lists_one_edge_per_module_it_names_and_follows_nested_directories() {
    let tree = MemTree::new()
        .with("c/Cargo.toml", "[package]\nname = \"c\"\n")
        .with("c/src/lib.rs", "pub mod a;\n")
        .with(
            "c/src/a.rs",
            "pub use crate::{b::{x, y as z}, deep::inner::Thing, e::*};\n",
        )
        .with("c/src/b.rs", "")
        .with("c/src/deep/mod.rs", "")
        .with("c/src/deep/inner.rs", "")
        .with("c/src/e.rs", "");
    let edges = RustReader.edges(&tree, &paths(&tree));
    assert!(has(&edges, "c/src/a.rs", "c/src/b.rs"));
    assert!(has(&edges, "c/src/a.rs", "c/src/deep/inner.rs"));
    assert!(
        has(&edges, "c/src/a.rs", "c/src/e.rs"),
        "a glob stands for its module"
    );
    assert!(has(&edges, "c/src/lib.rs", "c/src/a.rs"));
}

#[test]
fn a_domain_is_coupled_by_import_path_literal_path_join_or_quoted_name() {
    let domains = vec!["coding".to_string(), "design".to_string()];
    let tree = MemTree::new()
        .with(
            "src/imp.mjs",
            "import { x } from '../domains/coding/registry.mjs';",
        )
        .with("src/lit.mjs", "const p = '../domains/design/workflows';")
        .with(
            "src/join.mjs",
            "const p = path.join(root, 'domains', 'coding', 'x');",
        )
        .with("src/quoted.mjs", "if (domain === 'design') run();")
        .with(
            "src/commented.mjs",
            "// 'coding' /* 'design' */\nconst a = 1;",
        )
        .with("src/default.mjs", "export const DEFAULT_DOMAIN = 'coding';")
        .with("domains/coding/own.mjs", "const me = 'coding';");
    let edges = DomainScopeReader::new(domains).edges(&tree, &paths(&tree));
    assert!(has(&edges, "src/imp.mjs", "domains/coding/registry.mjs"));
    assert!(has(&edges, "src/lit.mjs", "domains/design/workflows"));
    assert!(has(&edges, "src/join.mjs", "domains/coding"));
    assert!(has(&edges, "src/quoted.mjs", "domains/design"));
    assert!(
        !edges.iter().any(|e| e.from == "src/commented.mjs"),
        "comments name nothing"
    );
    assert!(
        !edges.iter().any(|e| e.from == "src/default.mjs"),
        "the DEFAULT_DOMAIN declaration is exempt"
    );
    assert!(
        !edges.iter().any(|e| e.from == "domains/coding/own.mjs"),
        "a domain may name itself"
    );
}

#[test]
fn covered_files_keep_files_under_a_root_minus_the_ignored_ones() {
    let coverage = Coverage {
        roots: vec!["packages/".to_string(), "bin".to_string()],
        ignore: vec![
            "packages/pkg/fixtures/".to_string(),
            "packages/pkg/skip.rs".to_string(),
        ],
    };
    let listed: Vec<String> = [
        "packages/pkg/src/lib.rs",
        "packages/pkg/fixtures/sample.json",
        "packages/pkg/skip.rs",
        "packages/pkg/skip.rs.bak",
        "bin/fgos.mjs",
        "docs/readme.md",
        "packages/pkg/src/lib.rs",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(
        covered_files(&listed, &coverage),
        [
            "bin/fgos.mjs",
            "packages/pkg/skip.rs.bak",
            "packages/pkg/src/lib.rs"
        ]
    );
}

#[test]
fn a_covered_source_file_of_a_language_without_a_reader_is_returned_as_unchecked() {
    let tree = MemTree::new()
        .with("src/a.mjs", "export const a = 1;")
        .with("src/b.ts", "import { a } from './a';")
        .with("src/run.sh", "echo hi")
        .with("src/data.json", "{}");
    let set = read_edges(&tree, &paths(&tree), &[]);
    assert_eq!(set.unchecked, ["src/b.ts", "src/run.sh"]);
    assert!(set.all().next().is_none());
}
