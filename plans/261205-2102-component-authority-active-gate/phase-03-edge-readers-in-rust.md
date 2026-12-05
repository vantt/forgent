# Phase 3: Edge readers in Rust

Capability: `code:implement`. Decisions: D2; CAS-D24 (1), (3), (4).

## Inputs

- Node readers to port, in `test/architecture.test.mjs`: `extractNodeEdges` (:2763), `extractNodeEdgesThroughUncovered`
  (:2800), `expandRustUsePaths` (:2817), `extractRustEdges` (:2859), `extractCargoEdges` (:2936),
  `extractDomainScopeEdges` (:2964), `collectCoveredFiles` (:2984). They catch static and dynamic `import()`,
  `require()`, `export ... from` and one-hop re-exports.
- Lexers they rely on: `scripts/lib/js-source-lexer.mjs` (`lexSource`), `scripts/lib/rust-source.mjs` (`lexRust`).
- Reader tests to port: `layering edge readers catch dynamic import(), require(), one-hop re-export, upward Cargo
  crate dependency, and wrong-rank Rust use` (:3123).
- Model coverage roots and ignore list: `packages/component-authority/model/layers.yaml`, spec §2.3.

## Files it may write

As in the phase table row 3. New code lives under `packages/component-authority/rust/src/check/` (one module
`check`, file names snake_case), registered once in `lib.rs`.

## Steps

1. A reader port (trait) in `check/edges.rs`: given a tree (a directory, or a git tree at a commit read through the
   git door the crate already may use) and a file list, return edges `(from, to)` of repo-relative paths. Readers: JS
   (`.mjs`/`.js`/`.cjs`), Rust `use`/`mod`/crate paths, `Cargo.toml` path dependencies, domain-scope literal
   coupling. A file under `coverage.roots` whose language has no reader is returned as `unchecked`.
2. Port the two lexers as private helpers of the readers (comments and strings never count as code).
3. Reading a git tree at a commit: needed by phase 4 for `--diff <base>`; expose it here so both trees go through the
   same reader. Use the crate's existing git dependency or `fgos-git`'s read door; never shell out to `git` by hand.
4. Port the reader test cases into `packages/component-authority/rust/tests/check_edges.rs`, one case per form.
5. Parity probe (not a test): on this tree, edges per reader from Rust equal the Node readers' edges; write the
   comparison to `plans/261205-2102-component-authority-active-gate/reports/` and explain every difference.

## Verify

`cargo test -p fgos-component-authority --test check_edges` passes; the parity report shows equal edge sets or
explains each difference.

## Rollback

Revert the phase commit; nothing calls the module yet.
