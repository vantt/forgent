---
id: p-aaneguhc25
title: checkMergeStillResolves has no fallback for a root/parent branch (fgw/<rootId>) that still exists
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

checkMergeStillResolves has no fallback for a root/parent branch (fgw/<rootId>) that still exists but was rebased (not pruned) -- a leaf item's own branchHeadAtReturn sha becomes permanently stale ancestry-wise even though the content genuinely landed on main, unlike the already-fixed pruned-ref case (docs/explanation/why-checkmergestillresolves-can-false-positive-after-a-root-branch-prune.md). Confirmed live on tsk-2sr (parent tsk-3cx): fgw/tsk-3cx was rebased (git reflog: rebase (continue) (finish): refs/heads/fgw/tsk-3cx onto eee5e74f), replaying tsk-2sr's return commit 93d8e653 as a new sha 7cd06e83 with byte-identical content (verified: diff of added/removed lines matches exactly, and the actual deliverable text is confirmed present on main). 7cd06e83 is reachable from both fgw/tsk-3cx and main, but the recorded 93d8e653 is not, so checkMergeStillResolves (src/state/cleanup-harness.mjs) blocks tsk-2sr with parkReason system-error on every TTL cleanup attempt, permanently, unless the recorded sha or the check itself is fixed. fgos catchup does not apply here -- its CATCHUP_REASONS set only covers merge-related parks (merge-conflict, verify-fail-post-merge, verify-timeout-post-merge, integration-drift, merge-failed-unclassified, merge-blocked-other-item), not system-error. This is exactly the case-1 'history restructuring while branch still exists' scenario the doc names as a theoretical cause but never confirms/fixes with real evidence (only the pruned-branch case 2, reset-diverged case 3/tsk-3ft, decomposed-parent-wrong-sha case 4/tsk-psb, and decomposed-root-never-checked case 5/tsk-5j0 got real fixes). Proposed fix direction: either (a) when the named-ref ancestry check fails but the ref still exists, also try ancestry against main directly as a fallback (same diagnostic-only stance the pruned-ref fallback already uses), or (b) resync branchHeadAtReturn to the rebased sha once a human/session manually confirms content parity, so the record stops being permanently wrong. tsk-2sr itself was manually unblocked already (2026-08-14) via fgos move --override-reason with cited evidence -- this item is about fixing the underlying checker, not about tsk-2sr's own current state.

Second confirmed occurrence (tsk-4n7, 2026-08-14, folded into this item per user request instead of a separate submission): tsk-4n7 (parent tsk-19y, itself decomposed into tsk-3wl+tsk-bvh) was blocked 2026-08-09 with the identical parkReason system-error shape -- this is literally the tsk-psb example cited in the false-positive doc (decomposed-parent-wrong-sha, already fixed in code via children-recursion). But the fix landing in checkMergeStillResolves never retroactively re-checked items already sitting in status:blocked from before the fix -- tsk-4n7 stayed stuck for 5 days. Fresh verification (2026-08-14) confirmed no data loss: a sync-root on 2026-08-12 (decision log: sync-root merged fgw/tsk-4n7 into fgw/tsk-19y at 65738bf8) already fixed the ancestry -- d893da2f (tsk-4n7's own recorded sha) IS now an ancestor of fgw/tsk-19y, both children's shas (tsk-3wl 42a8e1c, tsk-bvh f077b675) are ancestors of fgw/tsk-19y, root tsk-19y is status:done, and the actual deliverable (herdr-plugin/src/{app,ui}.rs focus_cycle/mouse_click_to_focus tests, docs/reference/herdr-dashboard-layout-and-action-queues.md) is directly confirmed on main. Manually unblocked the same way as tsk-2sr (fgos move --override-reason, evidence cited).

This adds a THIRD angle to this item's scope beyond the original rebase-not-pruned gap: there is no sweep/audit that revisits status:blocked items after a checkMergeStillResolves fix lands to see if the fix now clears them -- a fixed false-positive shape can still leave old victims stranded indefinitely with no automatic recovery path, only manual discovery. Fix direction (c): a periodic or fix-triggered re-check of blocked items with parkReason system-error and a merge-related detail, re-running checkMergeStillResolves and auto-transitioning back to cleanup when it now passes (still diagnostic -- never skip the ancestry re-check itself, just stop requiring a human to notice and re-run it by hand).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2q8
old status: blocked
kind: bug
deps: none
refs: none
