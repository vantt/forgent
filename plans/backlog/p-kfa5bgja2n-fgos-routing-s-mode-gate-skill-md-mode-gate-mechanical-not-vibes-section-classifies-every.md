---
id: p-kfa5bgja2n
title: fgos-routing's Mode gate (SKILL.md "Mode gate (mechanical, not vibes)" section) classifies every…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-routing's Mode gate (SKILL.md "Mode gate (mechanical, not vibes)" section) classifies every planning-stage coding item into a lane (tiny/small/standard/high-risk/spike) but that classification never actually skip-loads any of the heavy stage-skill chain for a tiny/small item -- the gate's own text already says so plainly: "every planning-shaping item still gets routed to fgos-coding-planning below regardless of lane, so this alone does not save that skill's own load cost... A genuine skip-load optimization (e.g. routing a tiny/small item straight to a lighter path) would need an actual routing-table change, which this decision does not make." Confirmed live 2026-08-20 driving tsk-1uf end-to-end, a genuinely tiny item (2 independent additive doc-only edits mirroring an already-proven pattern, 0 hard-gate flags, Mode: tiny per its own plan.md): the drive still had to load and follow the FULL text of fgos-coding-driving, fgos-coding-discovering, fgos-researching, fgos-coding-planning (+ its 3 reference files: bootstrap-and-lane.md, approach-and-shape.md, verify-sync-and-gap.md), fgos-coding-validating (+ its 3 reference files: bootstrap-and-reality-gate.md, gate-tier-a-b-triggers.md, gate-auto-approve-mechanics.md), and fgos-coding-implement (+ its 4 reference files: worker-contract-and-orient.md, implement-and-collaboration.md, verify-commit-and-iron-law.md, return-mechanics.md) -- roughly a dozen skill/reference files and several thousand lines of prose read into the driving session's own context, to process a change whose entire diff was 6 lines added to 2 files. This is the direct, reproducible source of the "dispatch feels cumbersome, not smooth" friction a person observed live watching this same drive. Fix direction (not locked): build the actual skip-load routing fgos-routing's own Mode gate section already names as the missing piece -- e.g. a tiny/small-lane item takes a genuinely lighter path through planning/validating (a condensed combined pass, or skipping straight from a trivially-clear plan to executing) instead of the full standard/high-risk chain, while still recording the same Mode/lane provenance in plan.md the gate already writes today. [Recreated 2026-08-20: original tsk-2yog vanished from .fgos/events.jsonl under confirmed concurrent-write data loss, see tsk-24e.]

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2yog
old status: blocked
kind: bug
deps: none
refs: none
