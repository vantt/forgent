# Integration: backlog meaning graph

Checked on main at `52343d4278` and later (all ten phases landed through the door; phase 08 is a runbook and two skill edits, written in the integration worktree).

| Criterion | Evidence |
|---|---|
| 1 | Phase 01 `8ef39dbe6a`: `cargo test -p fgos-graph`, 42 passed; `graph.v1.json` declares `closure` and `redundant_edges`. |
| 2 | Phase 04 `61996c9fd5`: top-unblock and the goal scope call the closure; the work-item tests and the bench (all under the 10 ms budget) passed. |
| 3, 4 | Phase 02 `0837919756`: typed-edge flags, `--proposed`, `--accept`, `--remove`, `not-proposed`; `backlog_door` wiring tests pass. |
| 5 | Phase 03 `b1fcdc8c48`: `reports/measure-candidates.md` (recall, precision per signal, the 1.7% number). |
| 6 | Phase 06 `079ee67395`: `backlog add` answers `related` (at most three, one line each) and writes no edge. |
| 7 | Phase 09: `backlog query health`; phase 05 `75b5d45113`: `backlog query suggest`. |
| Skills | `npm run build:skills` leaves no diff on a second run; both skills name the keep and drop argv. |

## Closing gate

The last full `coding verify` of the phases was red only on checks outside this plan: the detached-HEAD `business-discussion` test (known) and the architecture door test on `packages/durable-file/rust/src/beneath_windows.rs:170`, owned by trunk-red row `p-j6viqliokf`. The release check was not run (owner order); `noNewRed` is that comparison.

## Named debt

- **p-ma642qgxb6** (criterion 8, `[core][live-proof: supervisor]`): after the release carrying this plan, run the sweep of `reports/sweep-runbook.md` once and record the before and after `health` numbers.
- **p-ma642qgxb6** (criterion 9, `[debt-ok]`): `backlog add` does not answer `suggestedArea`; `area` is a free label today.
- **p-avf5zciyua** (criterion 10, `[debt-ok]`): the wide space `rows-closed` and its reader `nearest_done` exist and are measured (floor 0.93); nothing calls them. Open decision: where closed-row text comes from at run time (the event record keeps titles only; plan files alone reach 5 of the 10 measured cases).
- Left out by measurement: the shared-footprint and sibling signals of `suggest`.
