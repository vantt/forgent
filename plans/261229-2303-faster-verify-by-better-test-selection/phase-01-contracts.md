# Phase 1: settle the contracts

Capability: `code:implement`. Implements D11, D12, D20, F7, F8. No behaviour changes in this phase: it fixes the shapes the
three adapters and the core are then written against in parallel.

## Inputs

- Discussion section 6 (boundaries, adapter table, fingerprint, outcomes); plan "Approach".
- `domains/coding/rust/src/test/{toolchain,cargo,node,run,plan}.rs`, `settings.rs`, `cli.rs`.

## Files

`domains/coding/rust/**`, `domains/coding/pack.yaml`, the two `verify` config files, `verify_contract.rs`,
`sql-on-store-data.yaml`, `Cargo.lock`.

## Steps

1. Replace the `Toolchain` trait with the adapter contract in `test/adapter.rs`: `list` (the units that can be chosen: a
   test file, or a test binary for Rust), `run` (some or all, writing JUnit to a given path, answering the exit code and
   any failure that belongs to no test, such as a compile error), and optional `inputs` and `reach`, which answer
   "unknown" by default. No type of the contract names a language. `Reached.rust`, `PlanOutcome.crates` and
   `require_tests` lose their Cargo names.
2. Move `cargo.rs` and the Cargo half of `run.rs` to `test/adapters/rust/`, `node.rs` and the Node half to
   `test/adapters/node/`. The core loop walks a list of adapters. `--only` takes any adapter id.
3. Define the test identity (adapter, suite, classname, name) and the five outcomes in `test/outcome.rs`.
4. Extend the check report (`FGOS_VERIFY_REPORT`): beside `{"testsRun": n}`, one line with the failing identities, the
   flaky, deferred, skipped and missing ones, and whether the names are the whole failure. An unknown line stays invalid.
5. Add every new config key at once, with its meaning, scope and default:
   - project: `verify.tests.<adapter>` for a declared adapter (`list`, `run`, `inputs`); for every adapter `parallel`,
     `inputs`, `suiteSizedFrom`; `verify.tests.deferOverSeconds` 20, `rerunLimit` 10;
   - machine (global-only): `verify.machine.testsAtOnce` (null: cores), `buildsAtOnce` 3, `buildSeatWaitSeconds` 600,
     `resultDays` 14, `compileCacheGb` 10. `verify.compileCache` stays the machine's permission.
6. Add the flags `--scope own|affected|all` and `--compile-cache` to `test run` in `pack.yaml` and `cli.rs`. Until phase 5
   `--scope` other than `affected` is refused by name.
7. Add `rusqlite` to the pack with the feature set the store adapter uses, and the allowed path with its reason in the door
   row. Declare the empty test files of phases 2, 3, 4 and 7 in `tests/all.rs`.
8. Write `core_is_language_neutral`: it scans the pack's sources outside `test/adapters/` and the authority readers for
   language and tool names. It may list the files phases 5 and 6 still have to clean; phase 6 empties that list.

## Verification

`cargo test -p fgos-coding -p fgos-host-runtime`, then `fgos coding test run --base <plan branch>` and
`fgos coding authority check --diff <base>`. Pass: every test green, and `fgos coding test plan --json` for a sample change
chooses the same tests as before the phase.

## Rollback

Revert the phase branch's merge into the plan branch.
