---
id: p-fojkdsjaqr
title: findLatestRunResult (src/runner/coordination/session-engine.mjs:262) reads runs/<n>/result.json…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

findLatestRunResult (src/runner/coordination/session-engine.mjs:262) reads runs/<n>/result.json off disk and trusts it as the genuine RunResult with NO shape validation and NO authenticity/cross-check against what the engine itself actually dispatched (which executor/provider/model/tier was requested, or whether an executor subprocess even ran). Verified live during P05.1's red-team round: hand-writing a result.json claiming a different executor/provider/tier than the one actually requested was accepted and linked as genuine provenance, exit 0, zero executors spawned. This is a real cross-trust-boundary vulnerability, not a same-privilege-as-coordinator issue: executor subprocesses run with cwd=workspace and can read/write ANY assignment directory including ones that are not their own (a separate but related finding -- assignment directories are not filesystem-isolated from each other or from the executors dispatched into them), so the LEAST trusted actor in the system (a dispatched executor, effectively running arbitrary LLM-driven tool calls) can fabricate or overwrite another assignment's result.json and have the engine report it as real dispatch provenance. This undermines the routing/provenance guarantee this whole coordination engine's heterogeneous-dispatch and distinct-model-per-tier claims depend on (used throughout the architecture-advisory-panel track: P00.1's admitted allowlist, P03.2's real distinct-model conformance assertion, P04.1/P04.2's heterogeneous-roster claims) -- those claims were made in good faith without an active adversary and are not false, but they were never adversarially hardened against this. Fix: validate result.json's shape and cross-check its claimed executor/provider/tier against the engine's own dispatch-plan/run.json record (what was ACTUALLY requested/spawned for that specific run attempt) before linking it as genuine; also close the underlying filesystem-isolation gap (an executor subprocess should not be able to read/write assignment directories other than its own). Found and reproduced live by Red-Team during docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.1/ (F1 and F8 in redteam-findings.json).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-63z
old status: todo
kind: bug
deps: none
refs: none
