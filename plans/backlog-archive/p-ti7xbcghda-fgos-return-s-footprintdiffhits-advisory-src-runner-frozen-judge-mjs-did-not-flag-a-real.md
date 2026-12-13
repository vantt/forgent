---
id: p-ti7xbcghda
title: fgos return's footprintDiffHits advisory (src/runner/frozen-judge.mjs) did not flag a real…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos return's footprintDiffHits advisory (src/runner/frozen-judge.mjs) did not flag a real out-of-footprint file: tsk-2tmk's dispatched out-of-process worker committed a change to docs/specs/distribution.md, which was NOT listed in the item's own declared footprint field (only plan.md + plugins/fgOS/skills/submit/SKILL.md were listed) -- yet the fgos return output carried no footprintDiffHits entry at all for the real committed diff (confirmed by grepping the raw return JSON output). Root cause not yet investigated -- unclear whether footprintDiffHits only fires for docs/history/feature paths, only fires under certain conditions, or has a genuine gap. This is the opposite failure mode from tsk-67o (false-positive noise on RESEARCH.md) and adjacent to tsk-5yc (a worker widening a ratchet/baseline file to route around a failing check) -- but distinct from both: here the advisory itself appears to have silently missed a real, verifiable out-of-footprint write. If confirmed as a real gap, this defeats the whole purpose of the footprint-drift advisory for exactly the case it exists to catch.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5kt
old status: todo
kind: feature
deps: none
refs: none
