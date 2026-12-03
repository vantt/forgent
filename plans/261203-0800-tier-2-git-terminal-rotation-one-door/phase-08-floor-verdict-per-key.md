# Phase 8: One floor verdict per key

Capability: `code:implement`. Wave 2, after phase 1 (same `driver.rs`). Rows: `p-ez232qhrbo`, `p-kum6n4k3wf`,
`p-w26qcthj37`.

## Inputs

- `plan.md` Outcome 8, criterion 8; the three rows (Done when).
- `packages/git/rust/src/driver.rs`: `FLOOR_RECORD` (26), `floor_record` (28), `read_floor_record` (40),
  `record_floor` writes the record whole (1506-1520), the key with `hostVersion` and the `probeCode` digest
  (1560-1571), the temp fallback (1618-1625). Owning tests: `floor_record_is_reused_only_for_the_same_key_and_consistent_verdict`
  (3120), `floor_key_names_the_git_binary_and_config_identities` (3177),
  `a_floor_probed_in_temp_is_not_recorded_even_if_the_state_root_becomes_writable` (3063).
- `packages/event-store/rust/src/resolve.rs:57` (opens through `GitDriver::new`).

## Files it may write

`packages/git/rust/src/driver.rs`, `packages/event-store/rust/tests/**`, and its report.

## Steps

1. Keep one verdict per key in the record (a map, bounded), so two builds stop evicting each other; extend the owning
   test to prove two keys coexist.
2. Reduce the key to what changes Git's floor: the Git binary identity, its version and the config stamps. Drop
   `hostVersion` and the probe-code digest; record the reason in the test name.
3. Add a test that opens the event store from a process whose state root is read-only (the temp-probe path), which
   also proves the census scan's driver path finishes in a sandbox. Record in the report the seat-sandbox census run
   (`node scripts/git-one-door-scan.mjs --root .` under the seat sandbox) if the lead's machine offers one.

## Verify

`cargo test -p fgos-git -p fgos-event-store`. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit. The old single-record file is overwritten on first use; a revert rewrites it again.
