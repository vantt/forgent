# Phase 06: Watcher definitions raise no false rows

Rows: p-kd6dthfwkq (session-no-result for runs that settled pass or findings), p-ksba6jri66 (done plan raises a
stall row), p-7km3tedgez (wake-failed row names no cause). Capability: `code:implement`.

## Inputs

- `core/watcher/definitions/session-no-result.query.json`: counts every `fgos.run.settled`.
- `packages/run-result/rust/observe-kinds.json` (read only): `fgos.run.settled` attrs, including
  `fgos.run.verdict`.
- `core/watcher/definitions/supervisor-wake-failed.query.json`: `where` on `fgos.supervisor.outcome`, `by
  subject.id`.
- `core/watcher/definitions/coach-due-floor.query.json` (read only): a `where` clause and a `{count}` reason.
- `core/watcher/pace/watcher-active.query.json` and the `plan-*` definitions (read only): which read
  `fgos.plan.status`.
- `packages/supervision/rust/tests/definitions.rs`: how definitions are run against fixture records.

## Footprint

`core/watcher/definitions/session-no-result.query.json`,
`core/watcher/definitions/supervisor-wake-failed.query.json`, `packages/supervision/rust/tests/definitions.rs`,
`changelog.d/261220-1401-session-no-result-real.md`.

## Steps

1. `session-no-result`: count only settled runs whose `fgos.run.verdict` is not `pass` or `findings` (use the
   operator the query language has; read its evaluator before choosing).
2. `supervisor-wake-failed`: the row reason names the newest `fgos.supervisor.error` (add it to `by` or use the
   placeholder form the row supports; do not add an attr).
3. Tests in `tests/definitions.rs`: (a) pass and findings runs give no `session-no-result` row, a run with no result
   still does; (b) the wake-failed row reason carries the error; (c) a plan whose newest `fgos.plan.status` is
   `done` gives no row from any shipped definition or the pace definition that reads plan status (p-ksba6jri66: if
   one does, fix it here).
4. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos-supervision --test definitions` pass; `fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
