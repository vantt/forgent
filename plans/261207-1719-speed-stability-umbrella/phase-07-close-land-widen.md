# Phase 7: Close-land and widened paths

Rows: p-nr4c6h5oz2, p-6rrwwlke77. Discussion §3 row 18. Capability: `code:implement`.

## Inputs
- `apps/fgos/src/wiring/portfolio.rs` :1290-1301 (`drift-done-item-plan-running`).
- `src/session-host/head-plan.mjs` :18 and `apps/fgos/src/wiring/supervision.rs` :3889, :3968-3976 (`run_footprint`,
  `plan-not-found` once the plan is done).
- `apps/fgos/tests/portfolio_check.rs`, `apps/fgos/tests/supervision_verbs.rs`, `test/session-host/head-plan.test.mjs`.
- `docs/platform/supervision/spec.md` ("Lead to land").
- p-6rrwwlke77 notes: branch `stabilize-land-door-gate-and-reads/p06` tip `afa4488796`, ticket c-94442.

## Footprint
`apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/tests/portfolio_check.rs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/tests/supervision_verbs.rs`, `src/session-host/head-plan.mjs`, `test/session-host/head-plan.test.mjs`,
`docs/platform/supervision/spec.md`, `plans/261207-1719-speed-stability-umbrella/reports/m1-widen-repro.md`,
`changelog.d/261207-1719-umbrella-close-land.md`.

## Steps
1. The drift check accepts a row `done` citing a plan when the same land sets that plan `done`; it still refuses a
   done row while the plan stays `running` after the land.
2. A lead's request doors resolve the plan it just closed in that same land (no `plan-not-found` for the closing
   land).
3. Reproduce the widen half: a pending `fgos supervisor widen` on a running plan, then the lead's paths land through
   the request route; check the footprint `run_footprint` sends includes the widened paths. Fix in the request-route
   footprint owner if reproduced; otherwise record the attempt in `reports/m1-widen-repro.md` (criterion 7, debt-ok).
4. Owning proofs: extend `portfolio_check.rs` (one land with code, row closes, plan done: accepted; rows done without
   plan done: refused) and, if reproduced, one case in `supervision_verbs.rs`.
5. Spec: one paragraph in "Lead to land" stating the closing land; changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos --test portfolio_check --test supervision_verbs` and
`node --test test/session-host/head-plan.test.mjs` green.

## Rollback
`git revert` the phase commit.
