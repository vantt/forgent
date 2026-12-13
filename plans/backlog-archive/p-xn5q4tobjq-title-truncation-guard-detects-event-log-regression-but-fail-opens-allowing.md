---
id: p-xn5q4tobjq
title: "Title: truncation guard detects event-log regression but fail-opens, allowing…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Title: truncation guard detects event-log regression but fail-opens, allowing approve/catchup/claim to continue after known data loss

Status: todo

Severity: P1

Description:

runOpportunisticMainCheckoutChecks can detect event-log regression/truncation and records warnings, but the caller treats the check as advisory. When breakFlagged is true, the function only returns from the guard/fallback path; approve/catchup/claim continues running against a repo state where the event log is already known to have regressed.

This is unsafe for the recent data-loss incidents: once the guard reports current tip seq lower than mark or content-mismatch, the system must fail closed before any merge, state transition, or retry mutates additional state.

Observed evidence in live repo:

.fgos/logs/main-checkout-guard-warnings.jsonl contains repeated warnings for event shards where current seq/hash regressed from previously marked seq/hash. Despite that, later approve attempts continued and produced raw CAS/merge errors.

Relevant code:

- src/state/events-jsonl-truncation-guard.mjs: advanceEventsJsonlTruncationGuard detects mismatch/regression.
- src/state/events-jsonl-truncation-guard.mjs: runOpportunisticMainCheckoutChecks records warning and sets breakFlagged.
- src/state/events-jsonl-truncation-guard.mjs: when breakFlagged, function returns instead of throwing/reporting a hard failure.
- Callers such as approve/claim/catchup do not receive a typed failure.

Acceptance criteria:

1. When guard detects regression, approve/catchup/claim must stop before mutating work state or running merge.
2. CLI/API result should be structured, e.g. { outcome: "blocked", reason: "event-log-regressed", file, mark, current }.
3. The warning log should still be written, but warning must not be the only effect.
4. Add regression test proving an event shard with prior mark seq/hash higher than current disk content blocks approve before merge.
5. Add regression test proving no moveWork(... awaiting-approval -> blocked/delivered) happens after a guard break.
6. Recovery path should be explicit: operator must restore/reconcile event log, then acknowledge/reset guard mark intentionally.

Related:

- Strongly related to tsk-4uv.
- This item is not the root cause of truncation, but it prevents compounding damage after truncation is detected.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5l0
old status: awaiting-approval
kind: bug
deps: none
refs: none
