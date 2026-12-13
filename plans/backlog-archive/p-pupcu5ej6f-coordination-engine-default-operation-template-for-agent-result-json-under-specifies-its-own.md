---
id: p-pupcu5ej6f
title: "coordination-engine: default operation template for agent-result.json under-specifies its own…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

coordination-engine: default operation template for agent-result.json under-specifies its own contract, causing real dispatch failures. Found live during coord_state_root_rfc_20260909 (docs/history/agent-coordination-state-root/findings.md sec3/sec8): src/verbs/coordination/schema.mjs's expectedOutputs default ('agent-result.json (status, summary)') never lists the actual closed status enum (src/runner/dispatch/assignment.mjs ALLOWED_AGENT_CLAIM_STATUSES = done|blocked|failed|no-evidence), so real dispatched actors (claude-reviewer x2, codex-cli) wrote status:DONE/objection and failed schema validation on first attempt. Separately, src/runner/dispatch/assignment-runner.mjs requires a companion report artifact (e.g. agent-report.md) alongside agent-result.json for a read-only operation's done status to count as evidenced (classifyRunEvidence ~line 443-458) -- also undocumented in the default template, causing a second failed attempt even after the status enum was fixed. Fix shape: either document the enum+companion-artifact requirement explicitly in the default expectedOutputs hint, or have run.mjs inject a fuller per-operation contract template automatically. Related to agent-coordination-foundation's own scope (group-thinking/coordination-session engine); state-root-resolution investigation deliberately left this out of its own P0 scope.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5zim
old status: todo
kind: bug
deps: none
refs: none
