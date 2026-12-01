# Phase 3: Keeper rotates stale heads and keeps logins fresh

Capability: `code:implement`. Wave 2, after phases 1 and 2.

## Inputs

- `plan.md` Outcomes 1-4 and criteria 1, 4, 6; phase 1 and 2 branches and `reports/phase-02-claude-reread.md`.
- `packages/supervision/rust/src/keeper.rs` (`decide` 206, ports `Snapshot`/`History`/`Players`/`Raise`/`Sleepers`
  271-320, `sleep_orders` 330, `run_sleeps` 389) and `packages/supervision/rust/src/wake.rs` (`run_keeper` 202).
- `apps/fgos/src/wiring/supervision.rs`: the host side of the keeper ports (`sleep_argv` about 1233, `successor`
  about 2352).
- `src/session-host/head-list.mjs` for `fgos session list`.

## Files it may write

`packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/tests/keeper.rs`,
`apps/fgos/src/wiring/supervision.rs`, `src/session-host/head-list.mjs`, `test/session-host/head-list.test.mjs`.

## Steps

1. Add a keeper decision: a live head whose recorded `activationId` differs from the active one, and which is idle
   (the same idle fact the keeper already uses for sleeps), gets one rotation order with reason `release`; a head
   mid-turn gets none this tick. Do not order twice for the same head and activation.
2. Add a keeper step that, for each account with a live confined head, calls phase 2's refresh-and-push through a
   port. If phase 2's report says the CLI does not re-read the file, order a `login` rotation for that account's
   heads after a push that changed their copies.
3. Wire both ports in `supervision.rs` (rotation through the existing `session rotate` door, refresh through the
   phase 2 function).
4. `fgos session list` prints each head's leased account, read from the run's
   `provider-capacity-selection.json` record (as the row's evidence did).
5. Tests in `tests/keeper.rs`: stale head idle gets one order, stale head mid-turn gets none, current head none,
   refresh called once per account with a live head; head-list test for the account column.

## Verify

`cargo test -p fgos-supervision --test keeper` and `node --test test/session-host/head-list.test.mjs` pass. Pass
condition: criteria 1, 4 and 6.

## Rollback

Revert the phase's merge commit; the keeper stops ordering these rotations and refreshes.
