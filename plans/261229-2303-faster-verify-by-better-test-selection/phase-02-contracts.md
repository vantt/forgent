# Phase 2: contracts and configuration keys

Capability: `code:implement`. Implements D11, D12, D13, D20, F7, F8. After this phase the three adapters can be written in parallel.

## Inputs

- Discussion section 6 (boundaries, adapter table, configuration). Plan, "Approach" 1, 7 and 8.

## Files

As in the phase table.

## Steps

1. `test/adapter.rs` replaces the `Toolchain` trait. An adapter answers `list` (units of choice: a test file, or a test
   binary; with the test names and their ignored mark where they can be known before a run), `run` (some or all; a JUnit
   path, the exit code, and any failure that belongs to no test) and optionally `inputs` and `reach`, "unknown" by default.
   No type of the contract names a language.
2. Test identity in `test/outcome.rs`: adapter, suite, classname, name. Suite is the binary for Rust and the file for Node.
   "Missing" is judged per test where names were listed, else per unit.
3. Both adapters answer the new contract from today's output: the Node adapter from the failed-files list, the Rust adapter
   from libtest lines or the nextest report. The core takes failing names from that answer, so the old map keeps working
   until phase 8.
4. The check report: one JSON line holding `testsRun` and, beside it, the failing, flaky, deferred, skipped and missing
   identities and whether the names are the whole failure. The active release reads `testsRun` from that line and ignores
   the rest; test it with today's reader.
5. All configuration keys at once, in schema, standard and `settings.rs`. Project: `verify.tests.adapters.<name>` with
   `list`, `run`, `inputs`; for each adapter `parallel`, `suiteSizedFrom` (Node 100 files, Rust 6 crates) and `inputs`, a
   map from a unit name, or `*`, to globs; `verify.tests.rust.untraced`, a list of test binaries;
   `verify.tests.deferOverSeconds` 20; `verify.tests.rerunLimit` 10. Machine, global-only: `verify.machine.testsAtOnce`
   (null: cores), `compilesAtOnce` 3, `compileSeatWaitSeconds` 600, `resultDays` 14, `compileCacheGb` 10.
   `verify.compileCache` becomes the machine's permission, default `sccache`.
   The description of every key that `.fgos/config.yaml` already holds stays word for word until follow-up step 2, because
   `test/config/committed-config-render.test.mjs` compares them; describe new behaviour on new keys.
6. Register one adapter per `verify.tests.adapters` name, beside those of the project's languages; `--only` takes any name.
7. Flags in `pack.yaml` and `cli.rs`: `--scope own|affected|all`, `--compile-cache`. Until phases 8 and 9 a value they do
   not serve yet is refused by name.
8. Add `rusqlite` with the features the store adapter uses, the allowed path with its reason, and the manifest in
   `SQL_USERS` of `test/architecture.test.mjs`. Write
   `core_is_language_neutral` with a list of files still to clean, which phase 10 empties.

## Verification

`cargo test -p fgos-coding -p fgos-host-runtime -p fgos-execution-engine`, `node --test "test/config/*.test.mjs" test/architecture.test.mjs`,
`fgos coding authority check --diff <base>`, then `fgos coding test run --base <plan branch>`. Pass: green, and
`npm run fgos:dev -- coding test plan --json` answers the same as the active release for three sample changes.

## Rollback

Revert the phase merge, later phases first.
