---
id: p-77nngd2yjm
title: "docs/specs/distribution.md's Data Dictionary rows #7 (Doctor check) and #7b (Doctor fix) are…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

docs/specs/distribution.md's Data Dictionary rows #7 (Doctor check) and #7b (Doctor fix) are missing the no-stuck-merge-abort id in their enumerated lists, even though no-stuck-merge-abort is registered as both a doctor check and a doctor fix in src/setup/registrations.mjs. This causes exactly 2 pre-existing test failures in test/setup/registrations.test.mjs (Data Dictionary #7 names exactly the registered doctor checks and Data Dictionary #7b names exactly the registered doctor fixes), confirmed present identically on main (not introduced by any in-flight branch). Fix is a small doc-sync addition: add no-stuck-merge-abort to both row #7 and row #7b's registered-checks/registered-fixes lists in docs/specs/distribution.md, in a plausible position matching the existing list's own ordering convention. Discovered 2026-08-23 while driving tsk-2yog: its own verify command needed a full npm test pass and hit this unrelated pre-existing red baseline, worked around by excluding just that one test file from tsk-2yog's own verify rather than fixing this doc-sync gap as part of that item's scope.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1ax
old status: todo
kind: bug
deps: none
refs: none
