---
id: p-owah2p45vr
title: "fgos return/approve's internal check emits \"grep config error: unknown encoding: <pattern>\" to…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos return/approve's internal check emits "grep config error: unknown encoding: <pattern>" to stderr when an item's verify command contains an rg -E '<regex>' clause, apparently misparsing the verify string's own regex as a grep/rg config encoding argument. Live repro from tsk-4lh (2026-08-27, second successful fgos return call): the item's verify field included "! rg --hidden -lE '\b(ADR|RUL|D)[0-9]{1,4}\b' <files>" as a real regression guard; the background return's own stdout captured the literal line "grep config error: unknown encoding: \b(ADR|RUL|D)[0-9]{1,4}\b" alongside "frozenJudgeHits": [] and "footprintDiffHits": [] in the JSON result -- both empty, and the call still exited 0 / landed the item at awaiting-approval, so this did not block anything this time. Root cause likely lives in src/runner/frozen-judge.mjs (same module tsk-5kt already flags for silently missing a real out-of-footprint file via footprintDiffHits) -- worth investigating whether this subsystem could silently miss a real finding (empty result on an internal error, rather than empty result on a genuine no-match). Scope: in src/runner/frozen-judge.mjs, find why a verify-field regex gets passed as a grep/rg encoding argument, and either fix the misuse or make the failure loud instead of silently returning an empty array.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5tr
old status: todo
kind: bug
deps: tsk-5kt
refs: none
