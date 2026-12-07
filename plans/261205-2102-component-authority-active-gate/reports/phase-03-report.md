# Phase 3 report: edge readers in Rust

## What changed

New module `check` in `packages/component-authority/rust/src/check/` (registered by one line in `lib.rs`), proven by
`packages/component-authority/rust/tests/check_edges.rs` (11 cases, one per reader form, ported from the Node reader
test plus the forms of the Node report-mode fixtures). No dependency added; no edit to `model.rs`, `render.rs`,
`declare.rs` or `apps/fgos`. The Node readers and lexers stay untouched for phase 7 to delete.

| File | Role |
|---|---|
| `check/tree.rs` | port `Tree` (`read`, `exists`, `repo_path`); `DirTree` (a directory), `MemTree` (files in memory) |
| `check/edges.rs` | port `EdgeReader`, `Edge`, `EdgeKind`, `EdgeSet`, `readers`, `read_edges`, `covered_files`, `UNCHECKED_EXTENSIONS` |
| `check/node.rs`, `rust.rs`, `cargo.rs`, `domain_scope.rs` | the four readers |
| `check/js_lex.rs`, `rust_lex.rs`, `scan.rs`, `paths.rs` | private helpers: the two lexers (comments blanked, regex-versus-division tracking, `#[cfg(test)]` ranges), import and `use` scanners, posix path arithmetic |

The scanners are hand-written, not regex based, so no `regex` dependency was needed.

## API shape for phase 4

```rust
pub trait Tree { fn read(&self, path: &str) -> Option<String>;
                 fn exists(&self, path: &str) -> bool;                 // default: read().is_some()
                 fn repo_path(&self, absolute: &str) -> Option<String> /* default None */ }
pub trait EdgeReader { fn kind(&self) -> EdgeKind; fn reads(&self, file: &str) -> bool;
                       fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge>; }
pub struct Edge { pub from: String, pub to: String }                    // repo-relative, '/' separators
pub fn covered_files(listed: &[String], coverage: &Coverage) -> Vec<String>;
pub fn read_edges(tree: &dyn Tree, files: &[String], domains: &[String]) -> EdgeSet;
// EdgeSet { node, rust, cargo, domain_scope: Vec<Edge>, unchecked: Vec<String> }, .of(kind), .all()
```

`--diff <base>`: call `read_edges` twice, with the working tree (`DirTree`) and with a tree of the files at `<base>`,
over the file list each side lists, and compare `Edge`s (present at head, absent at base).

## Deviation: the git tree adapter is not in this crate

The phase asked to expose reading a git tree at a commit here. `component-authority` is `T1-identity` and `fgos-git`
is `T2-workspace`; a dependency of the lower crate on the higher one is exactly the upward Cargo edge the gate being
built forbids. So the port (`Tree`) lives here and the adapter belongs with the caller in `apps/fgos` wiring (phase
4), which already sits above both. The read door exists: `GitDriver` (`fgos-git`, `Inspect::list_tree` for the file
list at a revision and `read_paths_at`/`read_paths_at_many` for blob text, bounded by `max_blob_bytes`); the working
tree list is `GitDriver::tracked_paths`. The adapter fills a `MemTree` (kept public for that purpose) or implements
`Tree` directly. Nothing here shells out to `git`. No adapter test exists in this phase for that reason; phase 4's
wiring proof owns it.

## Verify

Run with `CARGO_TARGET_DIR=/home/vantt/projects/forgent-worktrees/targets/cag-p03 -j 4`:

- `cargo test -p fgos-component-authority`: green (57 lib, 11 `check_edges`, 28 `model_checks`).
- `cargo fmt --all --check`: clean.
- `cargo clippy -p fgos-component-authority --all-targets`: no warning in this crate's own code.
- Parity probe: see `phase-03-parity.md` (four reader edge sets identical on this tree).

## Deferrals

- Git adapter of `Tree` and its test: phase 4 wiring (see above).
- Tests that look at real-tree counts belong to phase 4's `--all` parity.
- Removal of the Node readers/lexers: phase 7.
