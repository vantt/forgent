---
id: p-rw6bp6fdha
title: assignment-runner.mjs's mutation-detection (evidence.json's gitBefore/gitAfter +…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

assignment-runner.mjs's mutation-detection (evidence.json's gitBefore/gitAfter + dirtyBefore/dirtyAfter diff) is not causally isolated: it attributes ANY change to the cwd's git working tree between dispatch start/end to the dispatched executor, with no way to tell a real confinement breach apart from an unrelated concurrent editor touching the same repo during the same wall-clock window. Confirmed live during P05.2 (architecture-advisory-panel): a claude-bwrap dispatch (fully read-only OS mount, confirmed safe by repeated live attack-probe testing) against a real external project (herdr-gateway) produced a correct, schema-valid, on-topic agent-result.json (status: done) about block-classify.ts strategy, but the run's own evidence.json showed web/test/terminal.test.ts newly dirty after the run -- a real file mutation, unrelated in content to anything the dispatch's own prompt discussed (zero mentions of that file or its test names anywhere in the dispatch's own stdout/report/result). The machine had ~16 other long-running claude --dangerously-skip-permissions processes active at the time, and the target repo's OTHER file (web/src/views/terminal.ts) was already dirty BEFORE this dispatch even started -- strong evidence a different, unrelated, concurrent session was actively editing the same repo, and the framework's own before/after diff simply caught that unrelated edit and blamed it on this dispatch, overriding a correct agentClaim (status: done) into status: failed. Any advisory (or other) dispatch against a real project that has ANY other concurrent editor -- a live developer, another agent session, a CI job -- is exposed to this same false-failure class, and conversely a genuine confinement breach happening to land during a quiet window could be missed if evidence.json only checks git state, not what the confined process itself actually touched. Fix direction: evidence.json's mutation check needs some causal narrowing beyond a bare before/after git diff of the whole cwd -- e.g. correlating against the confined process's own file-access trace (strace/audit, or bwrap's own event log if bind-mounted with logging), or at minimum flagging in the result when other filesystem activity in cwd was independently detected during the dispatch window, so a false failed/failed is distinguishable from a real one instead of looking identical. Found and analyzed in docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.2/.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3yo
old status: todo
kind: bug
deps: none
refs: none
