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

## Review fixes
- **Blocking 1 not fixed; stopped as instructed.** `watcher-active.query.json` cannot express "a status change in the last N minutes, or running": Observe has no per-record age filter. `where`/`where_latest` take no `ts` condition, `having` sees only group aggregates (`age:ts` would also cut off long-running plans, which have no recent record), `without` anti-joins cannot keep a record because it is recent, and a query `since` cuts before `latest_per`, so a short window drops running plans. A status branch with no window keeps every done plan active forever. So the `status_changed_since` seam stays, and in production it still answers false (`QueryDefinitions` in `apps/fgos/src/wiring/supervision.rs`, outside scope). Options for the owner: (A) implement it there as a query over `fgos.plan.status` / `fgos.discussion.status` since the instant; (B) let the pace definition setting take a list so a second short-window pace query can be added, which needs a wiring change.
- Blocking 2 fixed: `core/watcher/README.md` now says what `session-no-result` counts (every settled run, no verdict filter, limit 0) and lists a settle with a result and one settle per run id as false wakes; the status-commit line states the production gap.
- Nit 3 fixed: the recovery-wake test uses `plan-no-progress` with no explicit action entry.
- Nit 4 fixed: the status test asserts the `since` values asked (`[1000, 1100]`).
- Nit 5: re-measure with `fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.trigger --by fgos.supervisor.outcome --where fgos.supervisor.trigger=session-idle --agg count --since <start> --until <end>`. The `--where k=v` form is from `docs/platform/observe/spec.md`, not run here.
- Test: `cargo test -p fgos-supervision --test watcher`: 30 passed.
