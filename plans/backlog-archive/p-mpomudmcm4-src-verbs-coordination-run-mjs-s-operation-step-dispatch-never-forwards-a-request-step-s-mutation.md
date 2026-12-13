---
id: p-mpomudmcm4
title: src/verbs/coordination/run.mjs's operation-step dispatch never forwards a request step's mutation…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

src/verbs/coordination/run.mjs's operation-step dispatch never forwards a request step's mutation field to dispatchDeclaredOperation (session-engine.mjs), so P01.1's entire mutation-unlock mechanism (mutation:'mutating' on an operation step) has ZERO reachable surface through the real 'fgos coordination run' CLI door today -- every real, correct mutating dispatch through this door is silently graded status:'failed' regardless of the work's actual correctness, since dispatchDeclaredOperation defaults to mutation='read-only' when the field is omitted. Confirmed live 4 separate times during group-thinking-plan-loop's P03.1 R5 proof on a separate host project (real codex-cli commits genuinely landing correctly but graded failed). Fix: thread step.mutation through run.mjs's operation-step branch (~run.mjs:431-455) into the dispatchDeclaredOperation call, with the same rigor (independent review+red-team) this track's own P01.1 kernel cell required, since this re-opens the mutation-unlock surface at the CLI layer.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-371
old status: awaiting-approval
kind: bug
deps: none
refs: commit:da078125, branch:group-thinking-plan-loop
