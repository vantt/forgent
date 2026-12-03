# Phase 6: The engine stops gating on session verbs

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-7vhbq46shs`, `p-etfeqaaz3c`.

## Inputs

- `plan.md` Outcome 6, criterion 6; both rows (Done when). The owner answered `q-ulx4nkztpq`; no new decision.
- `packages/execution/engine/src/transport_round/session_attempt.rs:53-57,361-375`: the engine decides on and writes
  `session.verbs`. Tests `packages/execution/engine/tests/transport_round.rs:294-321,565-595`.
- `can-i` is answered only when a head socket exists (`apps/fgos/src/routing.rs:532-534,816-817`); outside a head it
  stays unknown. The permission table: `packages/session-host/contracts/head-permissions.v1.json` (read only).
- The door-row allowance lines (Done when lists four: head-start's seam import; `bind` and
  `readAccountStateOverlay` with no door; head-request's three imports with no seam row) under
  `packages/component-authority/model/doors/`.
- Wall-clock handover: `tests/transport_round.rs:1821-1834` times with `Instant::now()`/`elapsed()` against
  `DEFAULT_KILL_WAIT_MS/4`.

## Files it may write

`packages/execution/engine/src/transport_round/session_attempt.rs`,
`packages/execution/engine/tests/transport_round.rs`, `apps/fgos/src/routing.rs`,
`packages/component-authority/model/doors/**`, and its report.

## Steps

1. Remove the `session.verbs` write and gate from the engine; the tests assert the behaviour without it.
2. `fgos can-i` outside a head reads the same permission table and answers for the caller's persona (or answers that
   no head persona applies); one test in `apps/fgos`.
3. Give `bind`, `readAccountStateOverlay` and head-request's imports their door or seam rows, so no allowance line is
   left; re-run the source plan's step-9 rg check and record it.
4. The handover test asserts the order of events, not elapsed time.

## Verify

`cargo test -p fgos-execution-engine -p fgos`; `node --test test/architecture.test.mjs`. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
