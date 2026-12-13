---
id: p-z6uqmwo5du
title: "Bug: fgos-coding-planning never syncs a real verify command onto a decompose-root item itself,…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: fgos-coding-planning never syncs a real verify command onto a decompose-root item itself, only onto pass-through items and children -- confirmed live on tsk-1vc (2026-08-21): after all 3 children merged into the root's own branch, fgos sync-root tsk-1vc failed with a confusing "merge-failed-unclassified" outcome. Direct reproduction (calling mergeRunnerItem directly against a safe throwaway worktree) revealed the real cause: tsk-1vc's own verify field was still the discovery-stage placeholder text "chưa xác định — bổ sung thủ công", and mergeRunnerItem's goal-check executed it literally as a shell command -- /bin/sh: 1: chưa: not found, exit 127. Root cause: fgos-coding-planning's own verify-sync-and-gap.md explicitly scopes the verify-sync step to "a pass-through (non-split) item only" and says "Split children need no such step: the normalizer already forces a real verify onto each one at creation time" -- but this leaves a THIRD case, the split ROOT item itself, with no verify-sync step at all. A decompose root still needs a real verify (sync-root's own mergeRunnerItem runs a goal-check against it), but nothing in the planning flow ever sets one. Existing precedent found in this same repo (tsk-3ik, another decompose root) uses node --test 'test/**/*.test.mjs' as its own verify -- suggesting the intended convention already exists informally but is undocumented and unenforced, so most decompose roots probably still carry the raw placeholder silently until someone tries to sync-root them. Fix direction (not locked): either fgos-coding-planning's Step 4 (split decision) should also sync a real verify onto the root item itself when writing child specs, following the same "smaller/broader proof" logic tsk-3ik already uses informally, or the engine should refuse the decompose-write itself when the root's own verify is still a known placeholder, the same way discovery-stage placeholder detection already exists elsewhere (return already refuses a branch-source claim whose verify is still a discovery-stage placeholder). Related: docs/history/tsk-1vc-silent-eventlog-loss-detection/plan.md and CONTEXT.md, the events-jsonl-lost-update-race doc's own tsk-2xt story (same exit-127 signature, different root cause).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-13g
old status: blocked
kind: bug
deps: none
refs: none
