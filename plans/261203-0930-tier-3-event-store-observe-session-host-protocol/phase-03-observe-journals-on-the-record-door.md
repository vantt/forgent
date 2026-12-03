# Phase 3: Observe journals use the record door

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-o4uzgelsb5`, `p-6aljlkph2p`.

## Inputs

- `plan.md` Outcome 3, criterion 3; the two rows (Done when).
- The door: `RecordDoor` in `packages/observe/rust/src/record/store/door.rs:61,135,158`; kinds from an embedded JSON
  file or `core|domains/**/observe/kinds/*.json` (`record/registry/discover.rs:11`). The precedent is friction:
  `friction.rs:27,488`, `packages/observe/rust/friction-kinds.json`, `migrate_to_records` (about 667-830) and
  `friction_cli.rs:118-126` (`friction migrate --to-records`), registered in `src/cli/command-registry.mjs:409-418`.
- Case journal: `packages/observe/rust/src/case_journal.rs:3,191` writes `.fgos/observe/cases/`; readers
  `metrics_cli/case.rs:39,92,119`, `runs.rs:59`, `harness.rs:34`, `snapshot.rs:25`, `scorecard.rs:6`; contract
  `packages/observe/contracts/observe.case.v1.json`.
- Snapshots: `metrics_cli/snapshot.rs:36-54` writes `v:1` shards via `shard::append_lines(.., "snapshots", ..)`;
  contract `observe.snapshot.v1.json`; an old tracked shard `.fgos/observe/snapshots/pid-2260757.jsonl`.
- Tests: the two in `case_journal.rs`, `packages/observe/rust/tests/fixture_test.rs`,
  `packages/observe/rust/tests/store_lock_multiprocess.rs`, `test/rust-host/observe-store-lock.test.mjs`,
  `test/observe/observe-contracts-fixtures.test.mjs`.

## Files it may write

`packages/observe/rust/src/case_journal.rs`, `packages/observe/rust/src/metrics_cli/case.rs`,
`packages/observe/rust/src/metrics_cli/snapshot.rs`, `packages/observe/rust/src/metrics_cli/harness.rs`,
`packages/observe/rust/src/metrics_cli/mod.rs`, `packages/observe/rust/src/metrics_cli/runs.rs` (the reader line
only), `packages/observe/rust/src/metrics_cli/scorecard.rs` (the reader line only),
`packages/observe/rust/case-kinds.json`, `packages/observe/rust/snapshot-kinds.json`, `packages/observe/contracts/**`,
`packages/observe/rust/tests/**`, `test/observe/**`, `test/rust-host/observe-store-lock.test.mjs`,
`src/cli/command-registry.mjs`, `changelog.d/261203-0930-observe-records-migrate.md`, and its report. The command
manifest is regenerated at land.

## Steps

1. Declare case open, case close and snapshot as kinds (embedded JSON, as friction does) and write them through
   `RecordDoor`, with deterministic record ids.
2. Add one explicit, idempotent migration that copies the old case and snapshot shards into records (a `migrate`
   subcommand wired like `friction migrate`, registered in `command-registry.mjs`); prove it by running it twice.
3. Move every reader to the records, keeping each verb's output contract.
4. Delete the old writers and the v1 contracts and fixtures once the migration test proves the copy (L10). Readers
   do not fall back to shards after this phase; the changelog fragment tells operators to run the migration.

## Verify

`cargo test -p fgos-observe`; `node --test test/observe/ test/rust-host/observe-store-lock.test.mjs`. Pass condition:
criterion 3.

## Rollback

Revert the phase's merge commit. The old shards are never deleted by the migration, so the reverted writers find
them in place.
