---
id: p-7bq7bgscnd
title: "Bug: docs/specs/distribution.md's Data Dictionary #7 and #7b rows (\"Today's registered…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: docs/specs/distribution.md's Data Dictionary #7 and #7b rows ("Today's registered checks"/"Today's registered fixes") are missing the `no-stuck-merge-abort` id that tsk-40a registered in src/setup/registrations.mjs (registerCheck + registerFix, both real, confirmed present in the live registry). This leaves `npm test` red at HEAD right now — test/setup/registrations.test.mjs's own "Data Dictionary #7/#7b names exactly the registered doctor checks/fixes" tests fail (confirmed live: `node --test test/setup/registrations.test.mjs` -> 2 failing, both AssertionError deepStrictEqual diffs showing `no-stuck-merge-abort` present in the real registry but absent from the spec doc's enumerated row). tsk-40a (status: delivered, not yet done) added the check/fix code but never updated the two Data Dictionary rows in docs/specs/distribution.md — exactly the drift these two tests exist to catch. Fix: add `no-stuck-merge-abort (tsk-40a)` to both Data Dictionary #7 and #7b rows in docs/specs/distribution.md, matching the existing citation format every other entry uses. Found unrelated to and during work on tsk-1ml (a pane-rename $PWD-token fix) — surfaced only because I ran the full `npm test` suite as a driver-level sanity check.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-22b
old status: blocked
kind: bug
deps: none
refs: none
