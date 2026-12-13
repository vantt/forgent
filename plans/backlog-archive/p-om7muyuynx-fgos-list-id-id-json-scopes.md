---
id: p-om7muyuynx
title: fgos list --id <id> --json scopes…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos list --id <id> --json scopes decisions/discovery/gates/settlements/outcomes/frictions/learnings/decisionsById to the requested item (tsk-2u9's own prior fix, status done), but never scopes callThreads -- confirmed live in bin/fgos.mjs:2201-2263 (the case 'list': --id handler): singleView spreads ...rawView first then overrides every OTHER id-keyed section via scopedById(...), but callThreads is absent from that override list, so it leaks EVERY item's call-summary thread on every single-item request. Confirmed by direct repro: fgos list --id tsk-2vn --json today (2026-08-20) returned callThreads entries for unrelated items (tsk-3ki, tsk-1yf, and many more), ballooning a single-item read to 100+KB and growing unbounded with total backlog size, not the size of the one requested item. This is paid on every fresh-read call across the whole coding-domain lifecycle: fgos-coding-driving's own loop re-reads list --id at the top of every iteration, and every stage-skill's own Orient step does the same. Fix: add callThreads: scopedById(rawView.callThreads) to the singleView object at bin/fgos.mjs around line 2246-2257, same shape as the other seven sections already there. Fix must be applied to list --id -- it stays the correct target, not a migration to the show verb (checked, bin/fgos.mjs:2365-2382): show is already correctly scoped for what it returns (work/discovery/decisions/gates/outcome/friction/settlement/learning) and never includes callThreads at all -- but its JSON shape is genuinely different (de-keyed: show's discovery field IS the item's array directly, work IS the item object directly, e.g. data.work.holder) versus list --id's shape (still id-keyed dicts after scoping, e.g. data.work[id].holder, view.discovery[id]) -- the exact access pattern every stage-skill's own Orient step already uses today (grep confirmed: fgos-coding-discovering/SKILL.md line 102/109 reads view.discovery[id] and data.work[id].holder). Migrating call sites from list --id to show would require rewriting those field-access patterns across every coding-domain skill file, a much larger and riskier change than the single-line callThreads fix here -- out of this item's own scope, noted as a possible separate follow-up, not a substitute for this fix. Also confirmed: grep across .agents/skills finds zero references to callThreads anywhere -- no skill reads it back from a list --id response, so every byte of the current leak is pure waste with no reader.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5dnt
old status: blocked
kind: bug
deps: none
refs: none
