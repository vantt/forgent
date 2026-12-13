# Baseline: selector precision and recall, Rust test layout, CI (2026-12-13, main `46698287b9`)

Measured by the planner, read-only, with `reports/measure-selector.mjs` against the live map
`.fgos/runtime/test-deps.json` (recorded at `e9340eeb96`, 2026-12-11, 507 test files). Raw output:
`baseline-precision-46698287b9.txt`, `baseline-recall-46698287b9.txt`.

## Precision, last 40 code commits of main

`node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs precision --commits 40`

| Class | Commits | Median selected (of 505) | Median run | Median crates tested |
|---|---|---|---|---|
| rust-src | 30 | 381 | 312 | 21 |
| js-only | 9 | 10 | 9 | 0 |
| other | 1 | 397 | 328 | 40 (all) |
| all | 40 | 381 | | |

No commit in the window is test-only Rust (lands mix paths). Three "js-only" commits select 385 to 391 files and 19
to 20 crates: they touch a JSON contract under `packages/<pkg>/contracts/`, which `isRustSource` counts as a Rust
change of every crate of that package.

## Probes (one changed path each)

`node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs probe --paths <path>`

| Path | Node selected | Node run | `cargo test -p` |
|---|---|---|---|
| `apps/fgos/tests/backlog_door_schema.rs` (test only) | 377 | 308 | fgos |
| `packages/supervision/rust/tests/land.rs` (test only) | 376 | 307 | fgos, fgos-supervision |
| `src/cli/command-registry.mjs` | 203 | 150 | none |
| `packages/work-item/contracts/backlog-door.v1.json` | 376 | 307 | fgos, fgos-work-item |
| `test/cli/fgos-return.test.mjs` (a test file) | 7 | 6 | none |

## Recall, last 60 commits that changed tests together with other code

`node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs recall --commits 60`

282 of 290 co-changed tests are still selected when the selection sees only the non-test paths (97.2%). The 8 misses
(the baseline list; a later run must not add to it without a written judgment):

```
ac528a8df1 crate fgos-holder-lock
b1dd5b9833 test/event-store/staging-returns.test.mjs
3fbeb87234 crate fgos-agent-context-engine
3fbeb87234 crate fgos-host-runtime
f4ee31a6c3 test/runner/frozen-judge.test.mjs
f3c826034d crate fgos-process
fd9a4be4c6 test/cli/subcommand-flag-drift.test.mjs
762cb29ba1 crate fgos-holder-lock
```

The full-run miss audit (`.fgos/runtime/test-affected-audit.jsonl`) has one line: 2026-12-11, 41 failing files,
0 misses.

## Map facts behind the false picks

- 192 test entries list `bin/fgos.mjs`; 130 list `src/cli/command-registry.mjs`; 69 list the entry without the
  registry, so the importer closure through `bin/fgos.mjs` selects them for a registry change.
- `gitAddonSourceDigest` (`scripts/lib/git-addon-stage.mjs:16`) lists every workspace member directory and reads every
  `.rs`, `.toml`, `.json` file in it; every test process that runs it records all of them.

## Rust test layout and CI

- `cargo metadata --no-deps --offline`: 40 packages, 360 test targets. `cargo-nextest` is not installed.
- Integration test files per crate (top-level `tests/*.rs`): config 34, event-store 32, fgos 32, run-supervisor 31
  (28 declared `[[test]]`, `required-features = ["supervise"]`), git 24, mailbox-store 19, execution-engine 16,
  process 14, observe 14, mailbox-core 14, identity 12 (8 `[[test]]`), supervision 11, holder-lock 10, execution 10,
  yaml-doc 9, distribution 8, agent-context-engine 8, terminal-control 7, host-runtime 6, five crates with 4 to 5.
- Files that touch process-global state (`env::set_var`, `env::remove_var`, `set_current_dir`, a panic hook,
  `static mut`): config 2, event-store 3, fgos 4, run-supervisor 3, git 1, execution-engine 2, process 1, observe 1,
  identity 2, supervision 1 (`land.rs`), holder-lock 1, distribution 2, questions 1.
- Precedent for one binary from many files: `packages/work-item/rust/tests/render/main.rs` loads its siblings with
  `#[path = "<file>.rs"] mod <name>;`.
- Test targets named by `--test <name>` outside their crate: `.github/workflows/release-assets-check.yml` (8),
  `holder-lock-cross-platform.yml` (1), `process-containment.yml` (1), plus doc comments in
  `packages/identity/rust/tests/mint.rs`, `packages/terminal-control/rust/tests/herdr_driver_live.rs`,
  `apps/fgos/tests/windows_predecessor_stress.rs`, `scripts/record-mailbox-hook-fixtures.mjs`.
- `packages/supervision/rust/tests/land.rs`: 5828 lines, 164 tests, 651 s alone in the 2026-12-11 clean run; it
  calls `std::env::set_var` (line 5059) and holds a 600 s sleep in a helper child (line 1458).
- CI run 48995169471 (head `46698287b9`): job `cargo (workspace)` fails at `cargo clippy --locked --workspace
  --all-targets -- -D warnings` with two errors: `packages/session-host/rust/tests/release.rs:50` (very complex type)
  and `packages/git/rust/src/remote.rs:219` (`delete_claim_ref`, 8 arguments; its siblings in the same file carry
  `#[allow(clippy::too_many_arguments)]`). `cargo test --locked --workspace` never runs.

## Addendum: crate-path picks of one Rust source change

`node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs probe --paths packages/process/rust/src/lib.rs`:
377 selected, 308 run, **153 selected only for reading a crate path** (the `readsCrate` list in `--json`), 23 crates
in `cargo test -p`.
