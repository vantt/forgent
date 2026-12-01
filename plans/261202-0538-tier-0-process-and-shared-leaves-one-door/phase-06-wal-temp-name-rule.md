# Phase 6: One temp-name rule for the WAL

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-wo7rsefi7n`.

## Inputs

- `plan.md` Outcome 6, criterion 8, and the Risks entry "WAL temp sweep changes its verdict".
- The row under `plans/backlog/`.
- `packages/durable-file/rust/src/lib.rs`: the temp naming used by its writes and `sweep_stale_temps` (442).
- `packages/git/rust/src/wal.rs`: `is_durable_temporary` (about 3564) and its callers; the module's tests.
- Fixtures naming temp files: `packages/git/rust/tests/safe_restore.rs:716`, `publication.rs:1296`,
  `scoped_commit_sync.rs:1146,1515` (read only; they must stay green unchanged).
- Door row `packages/component-authority/model/doors/temp-file-name-of-a-node-write-then-rename.yaml` (read only).

## Files it may write

`packages/durable-file/rust/src/lib.rs`, `packages/git/rust/src/wal.rs`,
`changelog.d/261202-0538-wal-temp-names.md`, and its report.

## Steps

1. Export the durable-file temp-name predicate, the one `sweep_stale_temps` uses, with a unit test in `lib.rs`.
2. Make `wal.rs` call it and delete `is_durable_temporary`.
3. Add a unit test in `wal.rs` that names one file name the old match and the new predicate judge differently. If
   none differs, the test pins one name both accept and one both refuse, and the report says the verdict did not
   change.
4. Write the changelog fragment naming the verdict difference, or "no change in practice".

## Verify

`cargo test -p fgos-durable-file -p fgos-git` passes, the existing fixtures unchanged. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
