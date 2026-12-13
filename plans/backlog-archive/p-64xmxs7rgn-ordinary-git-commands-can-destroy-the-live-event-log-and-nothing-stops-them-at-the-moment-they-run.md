---
id: p-64xmxs7rgn
title: Ordinary git commands can destroy the live event log, and nothing stops them at the moment they run
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Ordinary git commands can destroy the live event log, and nothing stops them at the moment they run. Two real near misses during the worker-slot batch, both on shared state, neither currently guarded where it matters. First, every linked worktree reports the whole of .fgos as deleted, which is correct per ADR0020 because a worktree never carries it, but it means a single git add -A followed by a commit stages the deletion of events.jsonl and every other state file. The existing protection, the fgos-write-rejected check, only fires at merge time, so the destructive commit itself is never refused and the damage is only caught later, if at all. Second, the shared main checkout is where every session resolves its fgos calls, and stashing there to clear a dirty tree can sweep .fgos/events.jsonl into the stash. That does not just hide a file, it rolls the whole repository state back to an older commit for as long as the stash is held: during this batch an approve run consequently misread an item as doing when it was really awaiting-approval. It was recovered by applying the stash back by SHA rather than popping it, and nothing was lost, but the stash stack is shared across every session and worktree so the same move can silently strand another session too. AGENTS.md already warns about a bare git reset --hard on the main checkout for exactly this class of reason and offers fgos main-checkout-reset as the safe path, but it says nothing about stash or about the add -A case. Wanted: a guard that refuses to stage a deletion under .fgos at commit time rather than merge time, and a matching warning in AGENTS.md naming both moves.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-56u
old status: blocked
kind: bug
deps: none
refs: none
