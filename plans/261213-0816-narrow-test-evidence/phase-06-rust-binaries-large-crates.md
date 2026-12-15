# Phase 6: One test binary per crate, large crates

Parked: the land of branch narrow-test-evidence/p07 (phases 6 and 7) fails in prepare with git-output-limit, row p-w5meuxhkgy; lifts: supervisor

Collect each large crate's integration test files into one test binary, keeping the files where they are. Crates:
`apps/fgos` (32 files), `packages/config/rust` (34), `packages/event-store/rust` (32), `packages/git/rust` (24),
`packages/run-supervisor/rust` (31). Plan: [plan.md](plan.md), criterion 8 (with phase 7).

## Inputs

- The layout precedent: `packages/work-item/rust/tests/render/main.rs` (one binary loading sibling files with
  `#[path = "<file>.rs"] mod <name>;`).
- `reports/baseline-261213-selector-and-suite.md` "Rust test layout and CI": files per crate, files that touch
  process-global state, test targets named by `--test <name>` in `.github/workflows/*.yml` and doc comments.
- Each crate's `Cargo.toml` (`autotests`, existing `[[test]]` entries; run-supervisor declares 28 with
  `required-features = ["supervise"]`) and its `tests/` helper modules (`common/`, `support/`, `*_support/`).

## Footprint

For each of the five crates: `<crate>/Cargo.toml` and `<crate>/tests/**`; plus the guard
`test/scripts/rust-test-targets.test.mjs` (new test file). No source file, no workflow file.

## Steps

1. Rebase on `origin/main`. For each crate record the base numbers: test targets (`cargo metadata`, see criterion 8)
   and `cargo test -p <crate> -- --list 2>/dev/null | grep -c ': test$'`.
2. Keep a file in its own target when any of these holds: it calls `std::env::set_var`/`remove_var` or
   `set_current_dir`, installs a panic hook or signal handler, uses `static mut`, or forks/execs itself expecting to
   be the only test process; it is named by `--test <name>` in a workflow, a doc comment or another active plan
   (`packages/git/rust/tests/land.rs` is run as `cargo test -p fgos-git --test land` by
   `261213-0816-land-and-run-fail-early-visible`); it is in the footprint of another `ready` or `running` plan
   (read them with `fgos resource-check --portfolio --plan plans/261213-0816-narrow-test-evidence` and the sibling
   plan files); it is `#[ignore]`-only live or Windows-only stress; or its `[[test]]` entry carries settings the
   aggregate cannot share (`harness = false`, a different `required-features`).
3. Every other file joins one target per crate: add `tests/all.rs` with one `#[path = "<file>.rs"] mod <file>;` per
   joined file (sorted), set `autotests = false` in `[package]`, declare `[[test]] name = "all" path = "tests/all.rs"`
   (with the crate's common `required-features` if every joined file had it), and keep a `[[test]]` entry with the
   old name for each file that stays separate. Files stay at their paths, so doc citations stay valid.
4. Shared helpers: declare each helper module (`common`, `support`, ...) once in `tests/all.rs` and change a joined
   file's own `mod common;` to `use crate::common;` (or the matching path); separate targets keep their own `mod`
   line. Resolve name clashes between joined files' top-level items by keeping them inside their module (no renames
   of tests).
5. Guard (owning proof that no test file is dropped): `test/scripts/rust-test-targets.test.mjs`, one test, title
   "every top-level crate test file is built by some test target": for every workspace crate whose `Cargo.toml` sets
   `autotests = false`, each top-level `tests/*.rs` is either the `src_path` of a test target in
   `cargo metadata --no-deps --offline` or named by a `#[path = "..."]` line of an aggregate it lists; a failure names
   the file and the one line to add. Also prove it fails on a fixture crate with an undeclared file.
6. Build and run each crate: `cargo test -p <crate>`; compare the test count with step 1 (must be equal) and note wall
   before/after. A test that turns red only when joined (shared temp dir, port, global) goes back to its own target in
   this phase, with one line saying why.
7. `cargo clippy -p <crate> --all-targets -- -D warnings` (dead-code warnings from shared helpers are fixed by the
   single declaration, not by new `allow`s).

## Verify

```sh
node scripts/run-tests.mjs test/scripts/rust-test-targets.test.mjs
for c in fgos fgos-config fgos-event-store fgos-git fgos-run-supervisor; do cargo test -p "$c" -- --list 2>/dev/null | grep -c ': test$'; done
cargo test -p fgos -p fgos-config -p fgos-event-store -p fgos-git -p fgos-run-supervisor
cargo clippy -p fgos -p fgos-config -p fgos-event-store -p fgos-git -p fgos-run-supervisor --all-targets -- -D warnings
cargo test --no-run --release -p fgos --test windows_cwd_lease_owner -p fgos-git --test worktree 2>&1 | tail -2
```

(Crate package names: confirm with each `Cargo.toml` `name`.) Pass: counts equal the base; tests and clippy green;
every `--test <name>` named in workflows still builds; the five crates together hold at most 5 aggregate targets plus
the kept-separate ones, listed in the unit result with the reason per file.

## Rollback

Revert the phase's merge: `Cargo.toml` loses `autotests = false` and the `[[test]]` lines, `tests/all.rs` goes, and
cargo discovers every file as before.
