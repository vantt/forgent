---
id: ds-so2h4lo3zf
title: "Discovery: A unit's --sync refresh fails when the trunk changed a file the worktree hides with skip-worktree and modified or deleted locally"
status: settled
source:
  - p-e3arjew7jh
created: 2026-12-24
case: wf-run-1798081200423-c3568642
planner: head:planner-ds-so2h4lo3zf
host: fg-server2-jdp2bv
---

# Discovery: A unit's --sync refresh fails when the trunk changed a file the worktree hides with skip-worktree and modified or deleted locally

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> start_sync_inner (packages/git/rust/src/sync.rs) calls git merge --no-commit with no step for skip-worktree paths whose disk bytes differ from the index; its store-path handling runs only after the merge. The land candidate already clears the flag and restores committed .fgos bytes (materialize_committed_state), so that is the precedent to reuse. No change to sync.rs since 2026-12-18 addresses this. The plan 261217-2011 named in the item now reads status: done, so the acceptance rests on the owning test.

## 3. Câu hỏi mở

**Gap found while planning (2027-01-02).** On 2027-01-02 the row gained a second half that D1 to D5 do not cover: a unit's commit silently leaves out a
hidden `.fgos/` file it declared. Checked: the cause is the same flag, in the same component (`packages/git/rust/src/scoped_commit.rs`), and no decision
here speaks against it. Plan `270102-1313-sync-and-commit-hidden-state-files` proposes to include it; its approval question asks the owner.

## 4. Quyết định đã chốt

**D1**

> Handle it inside the Sync port before the merge, so --sync gets the fix from one place; the land candidate already materializes committed .fgos state.

**D2**

> Act only on skip-worktree paths under .fgos that the trunk changed since the merge base and whose disk bytes differ from the index: clear the flag, restore, merge, then set the flag again. This takes the trunk's version as the item asks and discards the local bytes of those files. A path the branch changed still returns to the producer's HEAD, as today.

**D3**

> An absent skip-worktree file is the normal state of a worker worktree and stays absent; a path the trunk did not change keeps its local bytes.

**D4**

> Skip-worktree paths outside .fgos (the tracked .cargo/config.toml that provisioning marks) are left out of this decision because overwriting it would drop the land cargo target; planning must say if it widens the scope.

**D5**

> A refused or aborted sync must leave the skip-worktree flags set as before; docs/platform/git/spec.md states the new Sync behavior.

## Hand-off

**Outcome (the item as written)**

> A unit's --sync refresh fails when the trunk changed a file the worktree hides with skip-worktree and modified or deleted locally
> 
> 
> # Why
> 
> Plan 261217-2011-macos-node-suite-portable cannot refresh its plan worktree for land: .fgos/instructions/effective/rules.json (modified locally) and .fgos/config.yaml (deleted locally) carry skip-worktree, main changed both, so git refuses the merge. Neither the lead nor the supervisor sandbox can write that worktree's git index, so the only route today is the owner running git update-index by hand (q-2rr2cdk4og defaulted to waiting).
> 
> # Done when
> 
> A --sync run (or the land door's refresh) on a linked worktree whose skip-worktree files the trunk changed clears the flag and takes the trunk's version of those generated or config files before merging, with an owning test; the macOS node-suite plan's refresh then succeeds without an owner command.
> 
> # Notes
> 
> Related done rows: p-z5swnbvzm2 (sync kept a stale skip-worktree config.yaml), p-imgwkzc7zs (land restores tracked .fgos). Worktree: /home/vantt/projects/forgent-worktrees/261217-2011-macos-node-suite-portable-plan.

**Verify command**

> cargo test -p fgos-git --test scoped_commit_sync

**Evidence**

> packages/git/rust/src/sync.rs:292 - git merge --no-commit --no-ff runs on the worktree with no prior skip-worktree handling; a failed merge ends as merge-refused (lines 303-314)
> packages/git/rust/src/sync.rs:316 - store paths are restored to the producer's HEAD only after the merge, and only for paths the branch changed
> packages/git/rust/src/worktree.rs:1085 - materialize_committed_state clears skip-worktree on .fgos and restores a commit's bytes; main checkout refused
> packages/git/rust/src/land.rs:953 - build_candidate materializes committed state before merging
> packages/execution/engine/src/unit_run/git_port.rs:645 - a unit's sync goes through GitDriver::start_sync
> packages/execution/checkout/src/provision.rs:442 - a tracked .cargo/config.toml is also marked skip-worktree
> packages/git/rust/tests/scoped_commit_sync.rs:368 - existing sync tests cover skip-worktree files that are absent, not locally modified ones
> plans/261217-2011-macos-node-suite-portable/plan.md:4 - status: done
> commit 1df43f1375 parked that refresh on p-e3arjew7jh; commit d8f93a94d8 removed the park line the same day

Source: p-e3arjew7jh

discussion: settled
