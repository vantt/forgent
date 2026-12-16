# Closing report: a plan that closes brings its source rows to done

The code landed on main as `d30d6d36de` on 2026-12-16. The `keepOpen` lists landed earlier as `5951fd95d7`.

## Acceptance criteria

| # | Evidence |
|---|---|
| 1 | `a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_when_its_own_land_commits`. At `e45712e405`, before the fix, it failed: the land succeeded and the row read `backlog` where `done` was expected. It passes now. |
| 2 | `apps/fgos/tests/session_write_publish.rs`: the same plan rendered by another plan's paths land and by a branch land. |
| 3 | `packages/supervision/rust/tests/land.rs` (187 tests) and `session_write_publish.rs` (54 tests): own plan refused, another plan held with a warning, for both land kinds. |
| 4 | Tests for a `keepOpen` row in an own land, another plan's land and a branch land. |
| 5 | `apps/fgos/tests/backlog_door.rs` (29 tests). |
| 6 | Recovery tests in `session_write_publish.rs`: a failed close, a row set `todo` after the last render, an empty render record, and a hand-set `done` with no closing plan, which is still refused. |
| 7 | `rows-under-done-plans.md`: 3 rows finished, 17 open on purpose and under `keepOpen`. The contract check printed the same errors with and without the change. |
| 8 | `fgos release check` on `61c4439e4d`, ticket `c-1540306-1797350174316`: green, all three checks exit 0. |
| 9 | Live proof, owner supervisor: follow-up row p-drdv6kh4m4. |

`node scripts/test-affected.mjs` was not run on its own. The release check ran the full recipe on the same tip.

## What review changed

An independent reviewer read phase 1 once and phase 2 four times. The last round's two fixes were checked by the lead and the tests, not by the reviewer.

| Finding | Disposition |
|---|---|
| `set` read its evidence from the caller's worktree; an unreadable `keepOpen` counted as empty; stale help text | accepted, fixed |
| A row blocked while a land runs stopped every later portfolio land | accepted, fixed |
| Recovering a failed close put a closed row back to `todo` | accepted, fixed |
| A left-over `status: done` in a working file could land unjudged | accepted, fixed |
| A plan's own land passed over a blocked row set `done` by hand | accepted, fixed |
| Holding one plan could leave a shared row open under another `done` plan | accepted, fixed: the land judges again without the held plan |
| A pending widen was lost or regated on a branch land | accepted, fixed; the last part (which plans a widen applies to) has no test of its own |

## Known limits

- A row blocked while its plan closes reads `blocked` again, but its file stays in `plans/backlog-archive/`. Nothing moves a file back.
- If a finished plan's working `plan.md` has an uncommitted edit that drops a row from `source`, and that row's close also failed, lands are refused until the edit is reverted.

## Footprint

Widened for criterion 5: `src/cli/command-registry.mjs` and `packages/host-runtime/contracts/command-manifest.json`.

## This plan's own close

It runs on the release without the fix, so p-5lz7q2w5ub still reads `backlog`. It is the last call in p-drdv6kh4m4.

## Cleanup for the supervisor

| Worktree | State |
|---|---|
| `261215-2006-plan-close-brings-source-rows-to-done-p04` | landed; one uncommitted change to `AGENTS.md`, made by rendering in a linked worktree and not wanted |
| `261215-2006-plan-close-brings-source-rows-to-done-p01`, `261215-2006-plan-close-brings-source-rows-to-done-p02` | clean, every commit on main |
