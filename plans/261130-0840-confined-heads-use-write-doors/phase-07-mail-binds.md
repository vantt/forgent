# Phase 7 — Drop writable mailbox binds (gated)

Parked: plan 261124-1853 (confinement to Rust) is draft; this phase edits its footprint and runs only after it is `done` (D3, its rule R6); lifts: plans/261124-1853-confinement-to-rust

Criterion 9 `[debt-ok]`, decision D3. Capability: `code:implement`.

## Gate

Start only when `plans/261124-1853-confinement-to-rust/plan.md` has `status: done` (its rule R6 owns
`src/runner/dispatch/confinement/**`). If it is not `done` when phase 8 is ready to close, do not run this phase:
the lead records criterion 9 as named debt on p-fuys25q5fm in the closing report and asks the secretary to update
that row. Mark this phase `withdrawn` in the phase table then.

## Inputs

`plans/261129-0800-confined-heads-locks/reports/mailbox-socket-debt.md`; the bind list under
`src/runner/dispatch/confinement/**` (or its Rust successor if 261124-1853 moved it — re-read that plan's closing
report and widen the footprint to the new location through `fgos supervisor widen`).

## Footprint

`src/runner/dispatch/confinement/**`.

## Steps

1. Remove `mailbox.lock` and `runtime/mailbox` from the writable bind list for every persona.
2. Extend the owning bind-listing test so neither path is listed writable.

## Verify

The confinement test suite for the bind listing passes and `npm test` stays green.

## Rollback

Revert the phase commit; the binds return.
