# Phase 2: Wake: supervisor ends, expired login not live, plan cap

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-7ug5z2ekpr`, `p-4gmuyocd76`.

## Inputs

- `plan.md` Outcomes 2-3, criteria 2-3, and the Risks entries "A false logged out" and "The cap blocks a plan".
- The two rows under `plans/backlog/`; `plans/reports/supervisor-261202-1135-wake-drain.md`; tally rows 2026-12-02
  06:45 and 07:11.
- `packages/supervision/rust/src/wake.rs`: `Activity`, `stop_stuck` (302), `WakeOutcome::AlreadyLive`, the admission
  ports (`capacity`, `admit`), and `supervisor.rs` (`maxLeads`, `leadsLive`).
- `apps/fgos/src/wiring/supervision.rs`: `required_capacity(.., "supervisor.maxLeads")` (about 906, 2750, 4111) and
  the host liveness ports.
- `src/session-rotation/rotate.mjs` and `test/session-rotation/rotate.test.mjs` (rotate waits on a handoff a
  logged-out head cannot write).
- `core/config-standard/supervisor.yaml` (`maxLeads`), `docs/platform/supervision/spec.md`.

## Files it may write

`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/src/supervisor.rs`,
`packages/supervision/rust/tests/wake.rs`, `apps/fgos/src/wiring/supervision.rs`, `src/session-rotation/rotate.mjs`,
`test/session-rotation/rotate.test.mjs`, `core/config-standard/supervisor.yaml`, `docs/platform/supervision/spec.md`,
and its report.

## Steps

1. Supervisor ends after one wake: a wake that finds the previous supervisor head `Idle` with its drain recorded
   stops it and starts a fresh one, instead of answering `already-live`.
2. Expired login: find the one place the agent CLI records that a session's login is gone (its credential expiry, or
   the login prompt in its pane read through terminal control), read it as a liveness fact, and treat such a head as
   not live in the wake door and in `rotate.mjs` (which then stops and starts instead of waiting on a handoff). Name
   the fact in the supervision spec. Never infer it from silence.
3. Cap: count `running` plans, not live leads, against `supervisor.maxLeads`. A running plan with no live lead
   counts. When the count reaches the cap, hold every further ready plan with a named hold code and edit no plan.
   Change the key's doc line to say it caps running plans. The value 2 is set by the plan's host step, not here.
4. Tests: a stale idle supervisor is replaced; a logged-out head is not live for wake and rotate; two running plans
   (one leadless) hold a third.

## Verify

`cargo test -p fgos-supervision --test wake`; `cargo test -p fgos --test cli_tests` if a wiring case changes;
`node --test test/session-rotation/rotate.test.mjs`. Pass condition: criteria 2 and 3.

## Rollback

Revert the phase's merge commit.
