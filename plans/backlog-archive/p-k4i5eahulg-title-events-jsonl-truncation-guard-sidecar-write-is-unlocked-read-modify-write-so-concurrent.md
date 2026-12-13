---
id: p-k4i5eahulg
title: "Title: events-jsonl truncation guard sidecar write is unlocked read-modify-write, so concurrent…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Title: events-jsonl truncation guard sidecar write is unlocked read-modify-write, so concurrent sessions can lose guard marks

Status: todo

Severity: P2, potentially P1 if guard is promoted to hard safety gate.

Description:

The truncation guard sidecar is a shared JSON map keyed by event file. writeGuardMark(guardPath, fileKey, mark) reads the whole map, updates one key, then writes the whole map back without any lock or atomic compare. Concurrent sessions advancing marks for different files can overwrite each other's updates.

This does not directly delete event-log entries, but it can make the detector forget the last known-good seq/hash for a file. That weakens or defeats the guard exactly when multiple sessions are active, which is the same operating mode where event loss is being observed.

Relevant code:

- src/state/events-jsonl-truncation-guard.mjs: readGuardMarks.
- src/state/events-jsonl-truncation-guard.mjs: writeGuardMarks.
- src/state/events-jsonl-truncation-guard.mjs: writeGuardMark performs unlocked read-modify-write.
- test/runner/concurrent-claim-eventlog-loss.test.mjs: existing test name says it reproduces unlocked guard mark race, but assertion only checks typeof report.ok === 'boolean', so it does not prove marks are preserved.

Acceptance criteria:

1. Guard sidecar updates must be serialized with a lock, or written through an atomic CAS/retry loop.
2. Concurrent writes to marks for different file keys must preserve both keys.
3. Concurrent writes to the same file key must never move the mark backward.
4. Existing weak test should be replaced or strengthened to fail on lost mark updates.
5. Add a deterministic multi-process regression test: two children update different file keys from the same initial sidecar; final sidecar must contain both.
6. If mark write fails or detects conflicting regression, caller must not silently re-bootstrap from current truncated content.

Related:

- Supports tsk-4uv.
- Should be fixed before relying on guard as a hard fail-closed mechanism.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5ie
old status: awaiting-approval
kind: bug
deps: none
refs: none
