# Phase 3 parity: Rust edge readers against the Node readers

Probe, not a test, on this worktree (base 57ec4ec2eb plus the phase commit). Both sides read the same file list: the
files `git ls-files` tracks, filtered by `coverage.roots` minus `coverage.ignore` of `layers.yaml` (2113 files; the
Rust `covered_files` and the Node `collectCoveredFiles` filter returned the same list byte for byte).

- Node side: the exported readers of `test/architecture.test.mjs` (`extractNodeEdgesThroughUncovered`,
  `extractRustEdges`, `extractCargoEdges`, `extractDomainScopeEdges`) with the same inputs `realTreeInputs()` builds,
  run from a throwaway script under `/tmp/fgos-work/cag-p03/` that copies the function bodies out of the test file
  (importing the test file itself needs the Rust host to load the model, so the functions were sliced out verbatim).
- Rust side: a throwaway `examples/parity_probe.rs` (deleted, not committed) over `DirTree`, `covered_files`,
  `read_edges` and `DomainScopeReader`; edges written sorted, one `from<TAB>to` per line, then `diff`.

| Reader | Node edges | Rust edges | Only in Node | Only in Rust |
|---|---:|---:|---:|---:|
| JavaScript (`.mjs`/`.js`/`.cjs`, through uncovered relays) | 935 | 935 | 0 | 0 |
| Rust `mod` / `use crate::` | 1815 | 1815 | 0 | 0 |
| Cargo path dependency | 194 | 194 | 0 | 0 |
| Domain scope (covered JS plus tracked `core/` JS) | 1176 | 1176 | 0 | 0 |

The four edge sets are identical, so there is no difference to explain.

## Deliberate differences of shape, none visible on this tree

- Crate directories: Node's real run passes the directories of every covered `Cargo.toml`; the Rust reader always
  derives them that way (the Node fallback that infers crates from `src/lib.rs` or `src/main.rs` was only a test
  convenience and is not ported; the reader tests give their fixtures a `Cargo.toml`).
- Domain scope reads every JavaScript file of the list it is given; the `core/` extra files the Node measurement adds
  are the caller's to add to that list (the probe did).
- `DirTree` answers an absolute import only inside its own root, and refuses a path with a `..` segment; the Node
  `readSource` could read a file outside the repository root.
- A source file the tree cannot decode as UTF-8 reads as absent, as a throwing `readFileSync` does in Node.

## Faithfully kept quirks (they match Node, so parity holds; phase 4 may want to know)

- `use crate::a::*;` and `use crate::a::Item;` where `a` is a `mod.rs` directory resolve to no edge (the walk enters
  `a/` and finds no `Item.rs`), exactly as the Node reader does; an item defined in a `mod.rs` is not attributed to it.
- `domain_scope` strips `//` to end of line from literals too (`'http://x'` hides the rest of the line).

## Unchecked files on this tree

18 covered files are of a source language with no reader: 17 TypeScript files of `apps/fgos-gateway/web/` and
`packages/distribution/rust/src/launcher.sh`. Node never reported these. The unchecked list is by file extension
(`UNCHECKED_EXTENSIONS`: ts, tsx, jsx, mts, cts, py, go, java, kt, rb, php, c, h, cc, cpp, hpp, cs, swift, sh, bash,
ps1, lua); data and documents (json, md, yaml, toml other than `Cargo.toml`) are owned by coverage but are not code, so
they are not listed.
