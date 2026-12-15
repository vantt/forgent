# Phase 7: One test binary per crate, other crates

Parked: the land of branch narrow-test-evidence/p07 (phases 6 and 7) fails in prepare with git-output-limit, row p-w5meuxhkgy; lifts: supervisor

The same change as [phase 6](phase-06-rust-binaries-large-crates.md), for every other workspace crate with at least
three integration test files. Plan: [plan.md](plan.md), criterion 8.

Crates (top-level `tests/*.rs` count at the base): `packages/mailbox/rust/store` 19, `packages/execution/engine` 16,
`packages/process/rust` 14, `packages/observe/rust` 14, `packages/mailbox/rust/core` 14, `packages/identity/rust` 12
(8 declared `[[test]]`), `packages/supervision/rust` 11 (after phase 5's `land*.rs` files), `packages/holder-lock/rust`
10, `packages/execution/rust` 10, `packages/yaml-doc/rust` 9, `packages/distribution/rust` 8,
`packages/agent-context-engine/rust` 8, `packages/terminal-control/rust` 7, `packages/host-runtime/rust` 6,
`packages/session-host/rust` 5, `packages/run-result/rust` 5, `packages/questions/rust` 5, `packages/secrets/rust` 4,
`packages/durable-file/rust` 4, `packages/component-authority/rust` 4, `apps/fgctl` 4. Vendored crates under
`packages/yaml-doc/third-party/` are left as they are.

## Inputs

Phase 6's file (rules in its steps 2-4 apply unchanged), `reports/baseline-261213-selector-and-suite.md`, each
crate's `Cargo.toml` and `tests/` helpers. Names kept separate because something outside the crate calls them:
`fgos-holder-lock --test windows_lockfileex`, `fgos-process --test windows_scan`, `fgctl --test
git_wal_activation_gate`, `fgos-identity --test confined_from_os` and `--test mint` (doc comment),
`fgos-terminal-control --test herdr_driver_live`, `fgos-mailbox --test fixtures_contract`
(`scripts/record-mailbox-hook-fixtures.mjs`). `packages/supervision/rust/tests/land*.rs` keep phase 5's layout
(kept separate: they use `set_var`).

## Footprint

For each crate above: `<crate>/Cargo.toml` and `<crate>/tests/**`.

## Steps

1. Rebase on `origin/main` (phases 4 and 5 landed edits in `session-host`, `mailbox/core` and `supervision` tests).
   Record base target and test counts per crate as in phase 6 step 1.
2. Apply phase 6 steps 2-4, 6 and 7 crate by crate (step 2 includes the rule that a file in another active plan's
   footprint stays separate: today `packages/supervision/rust/tests/{fast_lane,wake,portfolio,watcher,land}.rs`,
   `packages/questions/rust/**`, `packages/agent-context-engine/rust/tests/**`,
   `packages/execution/engine/tests/{unit_run,confinement_policy}.rs`, `packages/distribution/rust/tests/native_addon.rs`,
   `packages/session-host/rust/tests/permissions.rs`; re-read the portfolio at start); skip a crate whose joinable
   files are fewer than two. Phase 6's guard test covers these crates once they set `autotests = false`.
3. Run `cargo test -p <crate>` per crate and compare counts; report wall before/after for the five slowest crates.

## Verify

```sh
node scripts/run-tests.mjs test/scripts/rust-test-targets.test.mjs
cargo metadata --no-deps --format-version 1 --offline | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{let n=0;for(const p of JSON.parse(s).packages)for(const t of p.targets)if(t.kind.includes("test"))n++;console.log(n)})'
cargo test -p fgos-mailbox -p fgos-mailbox-core -p fgos-process -p fgos-observe -p fgos-identity -p fgos-supervision -p fgos-holder-lock -p fgctl
cargo clippy --workspace --all-targets -- -D warnings
cargo test --no-run -p fgos-identity --test confined_from_os -p fgos-terminal-control --test herdr_driver_live
```

(Confirm package names in each `Cargo.toml`.) Pass: per-crate counts equal the base; tests and clippy green; the
workspace count, together with phase 6, heads to at most 120 (the phase 8 check is the gate); every externally named
`--test` target builds.

## Rollback

Revert the phase's merge (per crate it is `Cargo.toml` lines plus one `tests/all.rs`).
