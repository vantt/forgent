---
id: ds-fg6qvhqlql
title: "Discovery: Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)"
status: settled
source:
  - p-kyen4k2k7z
created: 2026-12-24
case: wf-run-1798156405969-c8535e02
---

# Discovery: Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise is out of date. The runner loop and the workflow unit-handoff modules were deleted on 2026-12-15, no worktreesKept field remains in apps or packages, and the keeper records what it leaves alone in one present-state file. No report needs to move into the removal door and no code change is needed; what remains is closing the backlog row with this evidence, through a plan as the work-item door requires.

## 4. Quyết định đã chốt

**D1**

> No kept report is added to the worktree removal door: the three lists the item names are gone and the keeper's report is the one that remains.

**D2**

> The listLeftovers Node export, which has no caller, is outside this item and is reported as discovered work.

## Hand-off

**Outcome (the item as written)**

> Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)
> 
> 
> # Why
> 
> The land door (`worktreesKept`, apps/fgos/src/wiring/supervision.rs run_land), the workflow (`cleanupWorkflowWorktree`, src/workflow/unit-handoff.mjs) and the runner (`listLeftovers`/kept, src/runner/loop.mjs) each keep their own list of kept worktrees.
> 
> # Done when
> 
> A check settles whether one report belongs in the door; if so every consumer moves to it and the other lists are removed. Anchor: `plans/discussions/ds-6psli4i4xl-workspace-ownership-survey-for-sleeping-leads/DISCUSSION.md#task-overlap-kept-lists`.
> 
> # Notes
> 
> Relayed by the shaper of ds-6psli4i4xl; the secretary has not read the owner's words directly.

**Verify command**

> ! git grep -qE 'worktreesKept|cleanupWorkflowWorktree' -- apps packages && cargo test -p fgos --test supervision_verbs only_report_the_rest

**Evidence**

> plans/discussions/ds-6psli4i4xl-workspace-ownership-survey-for-sleeping-leads/DISCUSSION.md:183 - the survey named the three lists and asked whether one report belongs in the door
> src/runner/loop.mjs (deleted) - removed by commit 6943966d04, 2026-12-15, with the fgos-runner loop
> src/workflow/unit-handoff.mjs (deleted) - removed by commit 8841d6acb0, 2026-12-15
> docs/platform/supervision/spec.md:441 - land door removal, with worktreesKept, is marked superseded on 2026-12-24; git grep finds no worktreesKept in apps or packages
> docs/platform/supervision/spec.md:121 - cleanup at the end of a role: the keeper removes delivered, clean worktrees after cleanup.ttlDays
> apps/fgos/src/wiring/supervision/tidy.rs:205 - record_kept merges everything left alone into keeper/cleanup-kept.json, the present state
> apps/fgos/src/wiring/supervision/cleanup.rs:204 - scanned_kept feeds the watcher's last scan into that same report
> apps/fgos/tests/supervision_verbs.rs:878 - the keeper test that removes a delivered worktree and only reports the rest
> packages/execution/node-addon/src/checkout.rs:367 - listLeftovers is still exported; git grep finds no non-Rust caller under apps or packages

Source: p-kyen4k2k7z

discussion: settled
