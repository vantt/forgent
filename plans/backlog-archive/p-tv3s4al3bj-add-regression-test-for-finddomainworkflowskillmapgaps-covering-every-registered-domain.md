---
id: p-tv3s4al3bj
title: Add regression test for findDomainWorkflowSkillMapGaps covering every registered domain
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Add a test in test/setup/checks.test.mjs that calls findDomainWorkflowSkillMapGaps (src/setup/registrations.mjs) against every domain in DOMAINS (src/state/workflow-stage-graphs.mjs) and asserts zero gaps -- a lightweight regression guard against a future workflow registration silently omitting a skillMap entry. Small, well-scoped.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1yf
old status: todo
kind: feature
deps: none
refs: none
