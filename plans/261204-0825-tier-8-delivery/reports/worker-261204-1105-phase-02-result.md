# Phase 2 result: the watcher wakes only when it should

## Changed
- `packages/supervision/rust/src/watcher.rs`: the unhandled-event fallback wakes only for kinds whose action is `wake-supervisor` (was: anything but `StartReview`). New `Definitions::status_changed_since(since) -> Result<bool,String>` with default `Ok(false)`; the tick calls it on an idle exit and runs a full tick when it answers true.
- `packages/supervision/rust/tests/watcher.rs`: new tests for a `session-idle` row with action `none` (no wake; a wake-kind idle lead still wakes) and for a status commit making the next idle tick full while the idle interval holds otherwise. The recovery-wake test now gives its kinds the wake action explicitly.
- `core/watcher/README.md`: the `session-no-result` rule (true/false wake) and the re-measure note.

## Test
`cargo test -p fgos-supervision --test watcher`: 30 passed, 0 failed.

## Left open
- **Step 2 is half done.** The crate side is done and tested. The real `status_changed_since` belongs in `apps/fgos/src/wiring/supervision.rs` (`QueryDefinitions`), outside my write scope, so in production it still answers false. It needs a query over `fgos.plan.status` / `fgos.discussion.status` since the given instant (plan change not `priority`). I did not change `watcher-active.query.json`: it has no window of its own, and a status branch there would keep done plans active forever.
- I did not run the rest of `cargo test -p fgos-supervision` or the wiring tests.

## Criterion 3 re-measure (after activation)
Over 24 hours, count wakes per event kind from the watcher tick spans (`fgos.watcher.tick`) and wake records (`fgos.supervisor.wake`). Before: `session-idle` 146 wakes/day (about 40%), `session-no-result` 116/day. Count `session-no-result` events as true or false by the rule in `core/watcher/README.md`.
