---
id: ds-d5oxtu7ahc
title: "Discovery: Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)"
status: settled
source:
  - p-kyen4k2k7z
created: 2026-12-24
case: wf-run-1798156044791-09948270
---

# Discovery: Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise is out of date. The land door no longer answers worktreesKept, and the runner's kept list is gone with src/runner/loop.mjs. What remains is the workflow's kept list, now in Rust as settle_unit_worktrees (ledger event workflow.worktrees), and the keeper's cleanup-kept.json. The keeper judges only worktrees directly under <main>-worktrees, while workflow unit worktrees are created in the system temp directory, so the two do not overlap. The first records the outcome of one case and the second is the project's present state. The check therefore answers no: move no consumer and remove no list, record that finding on the row and close it through a thin plan.

## 4. Quyết định đã chốt

**D1**

> No single kept-worktree report is added to the checkout door.

**D2**

> The workflow.worktrees ledger record and the keeper's cleanup-kept.json both stay.

**D3**

> The unused listLeftovers path is separate work, not part of this item.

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

> ! git grep -nE 'worktreesKept|cleanupWorkflowWorktree|listLeftovers\(' -- apps src

**Evidence**

> changelog.d/261224-2130-role-end-frees-build-keeps-worktree.md:2 - the land answer no longer carries worktreesRemoved, worktreesKept or worktreeListError, and land removes no worktree
> packages/execution/checkout/src/leftovers.rs:14 - list_leftovers lists fgw/* branches, not kept worktrees; git grep outside docs, plans and archive finds no product caller, only the napi export and its crate test
> packages/workflow/rust/src/proposer.rs:968 - settle_unit_worktrees builds removed and kept lists for the unit worktrees of one case
> packages/workflow/rust/src/proposer.rs:1132 - the lists are written once as the workflow.worktrees event when the case ends
> apps/fgos/src/wiring/workflow_advance.rs:127 - workflow worktrees are created under the system temp directory as fgos-wf-wt-*
> apps/fgos/src/wiring/supervision/cleanup.rs:331 - the keeper scan skips any worktree whose parent is not <main>-worktrees
> apps/fgos/src/wiring/supervision/tidy.rs:204 - cleanup-kept.json holds the keeper's present-state list of what it left alone

Source: p-kyen4k2k7z

discussion: settled
