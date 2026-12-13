---
id: p-tx5h4mjmdj
title: "fgos-plan-loop / coordination session bug: a declared-protocol session whose open.json declares…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-plan-loop / coordination session bug: a declared-protocol session whose open.json declares the full doer/reviewer/red-team/fixer roster (per fgos-plan-loop's 'every request repeats actors[] verbatim' convention) but only dispatches reviewer+red-team steps (a code:review-only cell with no produce-candidate) can never close — closeSessionByQuorum requires every actor in manifest.actors, partialPolicy can only be declared at session OPEN (session-engine.mjs R1, openParams only applied via findExistingManifest ?? openSession on the FIRST request for a coordinationId), so a later fix-N.json/close.json cannot retroactively add partialPolicy.allowedOmissions to unstick it. Repro: open a declared-protocol session with actors=[doer,reviewer,red-team,fixer] but steps targeting only reviewer/red-team; closeSessionByQuorum refuses with 'missing required actor(s) [doer, fixer] and declares no partialPolicy'. Confirmed live 2026-09-10 on rust-host-r1-kernel--cell-01 (P00 cell). Fix direction: either fgos-plan-loop's review-only-phase guidance should tell the Lead to declare ONLY the actors a review-only cell's steps actually target (requiredActorIds derives straight from manifest.actors, session-engine.mjs:3415), or open.json authoring should always pair a review-only cell's actors[] with an explicit partialPolicy.allowedOmissions up front.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-40j
old status: todo
kind: bug
deps: none
refs: none
