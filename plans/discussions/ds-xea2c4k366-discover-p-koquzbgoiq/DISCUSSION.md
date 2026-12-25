---
id: ds-xea2c4k366
title: "Discovery: Path-only lands are not held by the worktree disk floor"
status: settled
source:
  - p-koquzbgoiq
created: 2026-12-24
case: wf-run-1798112206601-84333005
---

# Discovery: Path-only lands are not held by the worktree disk floor

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> `fgos land --paths` is held only by the early check in run_land (apps/fgos/src/wiring/land.rs:262-269), which asks the start-gate floors for every land. The land library asks capacity only for branch attempts, so gating that check by command shape fixes path lands and leaves branch lands as they are.

## 4. Quyết định đã chốt

**D1**

> For a paths command, do not apply supervisor.diskFreeFloorGb; add no new direct-commit floor or config key (the item allows 'not refused').

**D2**

> Keep supervisor.memoryFreeFloorMb on paths lands as today: the item asks only about the disk floor.

**D3**

> Leave branch lands unchanged: the early check and the per-attempt check in refuse_early keep both floors.

**D4**

> Update the git spec, which records that both branch and --paths lands are refused below the floor (2026-12-08), and add a changelog.d file.

## Hand-off

**Outcome (the item as written)**

> Path-only lands are not held by the worktree disk floor
> 
> 
> # Why
> 
> Every fgos land --paths is refused capacity-held under supervisor.diskFreeFloorGb (20 GiB), although a path land writes one direct commit and creates no worktree or build. 19 refusals 2026-12-13..17, at least 11 of them path or status lands, stalled plan status, checkpoints and reports while disk was low. Evidence: plans/reports/coach-261218-1523-learning-loop-capacity-land-window.md, Problem 1.
> 
> # Done when
> 
> A fgos land --paths under the disk floor is not refused capacity-held (or is held only by a small direct-commit floor), branch lands keep the full disk and memory floor, and a test owns both behaviours.
> 
> # Notes
> 
> Raised by the coach as coordination-help 90ccd897cd56af08. Code sites named in the report: apps/fgos/src/wiring/land.rs worker_start_hold call and packages/land/rust/src/land.rs land entry.

**Verify command**

> cargo test -p fgos --test supervision_verbs below_the_disk_floor

**Evidence**

> apps/fgos/src/wiring/land.rs:262-269 - run_land refuses capacity-held before anything, for branch and paths commands alike
> packages/land/rust/src/land.rs:1420-1438 - refuse_early asks capacity, for branch attempts only
> packages/land/rust/src/land.rs:2121-2196 - land_paths takes the merge slot, syncs and commits; it asks no capacity and makes no candidate
> apps/fgos/src/wiring/land.rs:750 - the CLI land verb goes through run_land
> packages/run-supervisor/rust/src/controller/launch.rs:614-636 - read_capacity_floors is public, and worker_start_hold applies memory and disk floors together
> apps/fgos/tests/supervision_verbs.rs:2188-2217 - owning proof that a branch land below the disk floor is refused and makes no candidate
> docs/platform/git/spec.md:437 and :1220 - the spec states that --paths lands are refused too

Source: p-koquzbgoiq

discussion: settled
