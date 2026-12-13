---
id: p-rwd76vi7uc
title: CLAUDE.md makes impact analysis a MUST rule while the tool behind it returns confident wrong
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CLAUDE.md makes impact analysis a MUST rule while the tool behind it returns confident wrong answers on this repo hot symbols. Two independent proofs during the worker-slot batch, both on a freshly rebuilt index rather than a stale one. impact on claimWork returned impactedCount 0, risk LOW and epistemic exact, while grep found three real production callers, and context on the same symbol listed only a test file. impact on runOnce returned impactedCount 0 and risk LOW while rg found thirteen files including the real production caller bin/fgos-runner.mjs. Both symbols are precisely the highest risk edits in that batch, so the tool was most confidently wrong exactly where being wrong costs the most: a zero result that reports itself as exact is more dangerous than an index that admits it is stale, because nothing prompts a second look. Separately gitnexus analyze exits 0 even when it fails, observed dying at a WAL checkpoint step while logging at error level and leaving the index unchanged, so only the status subcommand reveals whether the index is actually fresh. The capability gate in CLAUDE.md already has a degraded branch that tells the reader to cross check and name the gap, and that branch worked here, but the Always Do section still states MUST run impact analysis before editing any symbol and NEVER edit without it, which reads as trust the tool. Wanted: reword the gate so a cross check against rg or grep is mandatory rather than advisory for any symbol the change actually depends on, and record the exit code trap so nobody reads a green analyze as a fresh index.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-fxp
old status: todo
kind: bug
deps: none
refs: none
