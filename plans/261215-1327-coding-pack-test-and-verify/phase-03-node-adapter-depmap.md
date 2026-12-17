# Phase 3 — Node adapter and dependency map

> Re-plan 261217: as written. The map lock path is `<main>/.fgos/locks/test-deps-map.lock` (repo scope, `fgosDir` template like the other repo leaves). One generic rule replaces the two Node artifact tables: under run output only a native library counts.

Wave 1. Depends on Plan 2 landed. One implementer. Pure modules plus one multi-process test.

## Context links
- `scripts/lib/test-deps.mjs:17-148` (map: `normalizeDep`, `foldRecords`, `packMap`, `buildDepMap`, `mergeDepMap`,
  `writeDepMapAtomic`, `withDepMapLock`, `readRecords`, `readDepMap`), `:265-345` (`walkJs`, `importerGraph`,
  `withImporters`, `importsTarget`, `importEdgeNewSince`)
- `scripts/run-tests.mjs:56-91` (`discoverTestFiles`: suffix, no symlinked dirs, sorted)
- Rust primitives to reuse (one door): `fgos_durable_file::replace_durably` (`packages/durable-file/rust/src/lib.rs:200`),
  `fgos_holder_lock::port::acquire` (`packages/holder-lock/rust/src/port.rs:855`) for the map writer lock,
  `fgos_write_scope::{matches,prefix}` for test-file globs.

## Requirements
1. `src/test/depmap.rs` — contract items. Stored JSON equal to Node's after parsing (red team R7; field order of
   `recorded` may differ): `{version:1, sha, generatedAt, recorded,
   paths:[sorted unique], tests:{<test>:[sorted indexes]}, updatedAt?}`, newline-terminated, written with
   `replace_durably` (mode 0644). `read` spells indexes out and fills a missing `recorded[test]` with `generatedAt`;
   wrong version / non-object `tests` / non-array `paths` → `Err("<path> is not a version 1 dependency map")`;
   unreadable → `Err("no readable dependency map at <path>: <code>")`.
   `normalize_dep(dep, artifacts)`: `cmd:` → `rust:workspace`; `rust:bin:X` → `rust:X`; run-produced
   (`.fgos/runtime/`, `target/`, `.fgos/logs/` prefixes or containing `/target/`) → `rust:<artifacts[basename]>` or
   `None`. `artifacts` comes from `verify.tests.rust.artifacts` (no built-in table).
   <!-- Updated: Red Team 2026-12-15 --> `with_lock(map_path, wait=15 s, f)`: the holder-lock door, not a pid file (red team R12: a pid from a
   confined seat's pid namespace looks dead outside it, and one door exists): a new registry leaf `test-deps-map`
   (rank 80, mutex, path `<lockRoot>/test-deps-map.lock`) in `packages/holder-lock/contracts/lock-registry.v1.json`,
   taken with `fgos_holder_lock::port::acquire`; a dead holder frees it in the kernel. Error
   `"test-deps-map is held by <holder>"` after the deadline. The Node `.lock` pid file is not honoured: no caller runs a
   Rust map writer (`--record`, `refresh`) before step B, when the Node writer is deleted.
   `read_records`: JSONL, skip blank and torn lines.
2. `src/test/node.rs` — contract items. `discover_tests(root, globs)`: walk from each glob's literal prefix
   (`fgos_write_scope::prefix`), never descend a symlinked directory, include a file (symlinked file too) that the glob
   matches, repo-relative `/` paths, sorted, deduplicated. Importer graph: same specifier regex
   (`from` / `import(` / `import '` / `require(` with a `./` or `../` specifier), extensions
   `["", ".mjs", ".js", ".cjs", "/index.mjs", "/index.js"]`, skip dirs `node_modules`, `target`, `.git`, `.fgos`.
   `with_importers` and `import_edge_new_since` exactly as Node (no sha → every edge new; unreadable text → edge new).
   Use the `regex` crate only if it is already in the workspace lock; otherwise a small hand matcher (no new dep
   without a reason in the commit).

## Owned files
- Modify: `packages/holder-lock/contracts/lock-registry.v1.json` (one leaf `test-deps-map`; plus its registry test if
  one pins the entry list: `rg -l lock-registry packages/holder-lock/rust/tests`). <!-- Updated: Rebase on harden-next-round 2026-12-15 -->
  Harden changes one `note` of `session-rotation--<id>` (`:327`) and adds `packages/holder-lock/rust/src/beacon.rs`
  (no new registry entry; `full-suite` still at `:65`, `port.rs:855` `acquire` unchanged); harden phase 5m (parked)
  edits this registry too: append the leaf as its own entry, never rewrite neighbours.
- Create: `domains/coding/rust/src/test/depmap.rs`, `domains/coding/rust/src/test/node.rs` (each with unit tests),
  `domains/coding/rust/tests/test_depmap_lock.rs`, `domains/coding/rust/tests/fixtures/depmap/node-written-v1.json`
  (a map produced by today's Node `buildDepMap` on 3 records, captured once with
  `node -e` from the branch point and committed as a fixture).

## Tests (owning proofs; rows B1-B6, B14-B15)
- Unit `depmap::tests`: B1, B2, B3, B4, B6 titles from phase 1, plus
  `a_map_written_by_the_node_selector_reads_and_rewrites_to_an_equal_document` (fixture; AC7, compared parsed).
- Unit `node::tests`: B14, B15, plus `discovery_skips_symlinked_dirs_and_sorts` (from
  `test/scripts/run-tests.test.mjs` discovery cases' generic part, which stays in Node for `run-tests.mjs`'s own
  discovery; this is the pack's discovery proof).
- Process `tests/test_depmap_lock.rs`: B5 `a_second_writer_waits_and_a_dead_holders_lock_is_free` (a child holds the
  lock; a second writer waits; after the child is killed the lock is taken at once).

## Verify
```bash
cargo test -p fgos-coding depmap:: node::
cargo test -p fgos-coding --test test_depmap_lock
```

## Done when
- Rows B1-B6, B14, B15 owned and green; the Node-written fixture round-trips to an equal document.
