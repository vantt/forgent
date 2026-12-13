---
id: p-vb3vvxlya2
title: "Bug: `footprintDiffHits` (bin/fgos.mjs, computed at both `fgos return` call sites ~line 3181 and…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: `footprintDiffHits` (bin/fgos.mjs, computed at both `fgos return` call sites ~line 3181 and ~line 3312, function defined in src/runner/frozen-judge.mjs:89) fires guaranteed noise on `docs/history/<feature>/RESEARCH.md` for nearly every item that runs `fgos-researching` during discovery/planning/validating, because `fgos-coding-planning`'s footprint-sync convention (`.agents/skills/fgos-coding-planning/references/verify-sync-and-gap.md`) only requires syncing `plan.md` into an item's `footprint` field as the minimum — it never mentions `RESEARCH.md`, so a real item's declared footprint almost never lists it. This is the exact same "100% guaranteed noise" pattern bin/fgos.mjs already documents and fixed twice before for other paths: tsk-4hl (`docs/history/<id>/iron-law-evidence.md`, exempted via `excludeIronLawEvidence`) and tsk-x5r/tsk-5iv (`.fgos/events.jsonl` etc, exempted via `excludeFgosPaths`/`FGOS_NOISE_ONLY_PATHS`). Confirmed live during tsk-22b's own return: `fgos return tsk-22b` output included "footprintDiffHits": [{ "file": "docs/history/data-dictionary-no-stuck-merge-abort-drift/RESEARCH.md" }] even though passed: true and the item's footprint had been correctly synced per the documented convention (plan.md + docs/specs/distribution.md). Currently advisory-only (never blocks return), but defeats the purpose of the advisory the same way the two prior instances did before their fix. Open question for exploring/planning to resolve: fix via a narrow path-exemption like the two precedents (blocked by the fact RESEARCH.md lives under docs/history/<feature>/ where <feature> is a free-form slug, NOT guaranteed to equal the item id, unlike iron-law-evidence.md's docs/history/<id>/ path), or fix by changing verify-sync-and-gap.md's footprint-sync convention so footprint always includes RESEARCH.md when it exists for the item's docsRef feature dir.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-67o
old status: blocked
kind: bug
deps: none
refs: none
