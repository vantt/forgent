# Phase 6: apps/fgos uses the tier-1 doors

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-rjuyelsins`, `p-uph42aohh5`.

## Inputs

- `plan.md` Outcome 6, criterion 7; both rows (Done when).
- `apps/fgos/src/wiring/mailbox_ingest.rs:238` and `mailbox_remote.rs:112`: `shared::read_cache` then a hand fold;
  the named body is `fgos_identity::shared::read_view` (reads never write the cache).
- `apps/fgos/src/wiring/doctor/confinement.rs:929` reads `std::env::var(machine::HOME_VAR)`;
  `apps/fgos/src/wiring/dispatch_subs/probes.rs:145` reads `HOME` only. The one rule: `fgos_holder_lock::state_root::home_dir`
  (`packages/holder-lock/rust/src/state_root.rs:67`) or `fgos_config::machine::home_dir` (`machine.rs:101`).

## Files it may write

`apps/fgos/src/wiring/mailbox_ingest.rs`, `apps/fgos/src/wiring/mailbox_remote.rs`,
`apps/fgos/src/wiring/doctor/confinement.rs`, `apps/fgos/src/wiring/dispatch_subs/probes.rs`, and its report.

## Steps

1. Both mailbox modules call `shared::read_view`.
2. Both home lookups call the one home rule (blank is unset; HOME then USERPROFILE).
3. Existing tests stay green and assert what they assert.

## Verify

`cargo test -p fgos`; the two `rg` checks of criterion 7. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
