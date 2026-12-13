---
id: p-zcb3osw2hd
title: "Bug: excludeFgosPaths's FGOS_NOISE_ONLY_PATHS regex doesn't cover…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: excludeFgosPaths's FGOS_NOISE_ONLY_PATHS regex doesn't cover .fgos/events-jsonl.truncation-guard.json, a new noise file introduced by tsk-3ve's event-log sharding migration. Consequence: fgos return's re-verify of test/cli/fgos-return.test.mjs fails 2-3 pre-existing assertions (tsk-x5r self-exempt test, 'ONLY .fgos/ is dirty' test, a sha-mismatch test at ~line 796) that used to pass before tsk-3ve merged, because this new file now shows as unexpectedly-dirty .fgos/ noise that the exemption regex doesn't recognize. Confirmed unrelated to any specific item's own diff -- reproduces identically on main checkout and on multiple unrelated branches (discovered while driving tsk-67o). Fix: extend FGOS_NOISE_ONLY_PATHS (bin/fgos.mjs, near excludeFgosPaths) to also match .fgos/events-jsonl.truncation-guard.json, then re-verify test/cli/fgos-return.test.mjs's sha-mismatch assertion.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-vim
old status: blocked
kind: bug
deps: none
refs: none
