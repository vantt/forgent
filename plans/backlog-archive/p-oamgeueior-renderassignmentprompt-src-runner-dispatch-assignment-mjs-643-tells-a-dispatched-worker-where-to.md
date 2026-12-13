---
id: p-oamgeueior
title: renderAssignmentPrompt (src/runner/dispatch/assignment.mjs:643) tells a dispatched worker WHERE to…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

renderAssignmentPrompt (src/runner/dispatch/assignment.mjs:643) tells a dispatched worker WHERE to write its result (absolute agent-result.json/agent-report.md paths, added per Step 04 5.1) but never explains WHAT SHAPE that JSON must take -- the allowed status enum (done|blocked|failed|no-evidence, assignment.mjs's ALLOWED_AGENT_CLAIM_STATUSES), the required summary field, or the conditional blocker/error fields. A real advisory-panel dispatch (architecture-advisory-panel-v1, P05.2) with no taskSpec set (a bare declared-protocol operation, objective text only) produced a substantive, correct, high-quality real answer but wrote status: "DONE_WITH_CONCERNS" -- a plausible status string from a DIFFERENT, unrelated convention (orchestration-protocol.md's own DONE | DONE_WITH_CONCERNS | BLOCKED | NEEDS_CONTEXT) -- and failed schema validation outright (assignment-runner.mjs: "agent-result.json was present but failed schema validation", producing status:failed instead of accepting real, usable evidence). Any dispatch relying on renderAssignmentPrompt's own default template, without a taskSpec doc separately explaining the schema, is exposed to this: real analytical work done correctly, discarded on a naming mismatch the worker was never told about. Fix direction: renderAssignmentPrompt's 'Result artifact:' block (assignment.mjs:685-692) should also state the exact required shape (status enum, required summary, conditional blocker/error) inline, not rely on a taskSpec to carry it -- the coding domain's own task-specs already explain this per-domain, but any protocol/operation without one (e.g. a fresh declared-protocol coordination session) currently gets no schema guidance at all. Found live while dispatching P05.2 (architecture-advisory-panel P05.2, forgentX).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1ed
old status: todo
kind: bug
deps: none
refs: none
