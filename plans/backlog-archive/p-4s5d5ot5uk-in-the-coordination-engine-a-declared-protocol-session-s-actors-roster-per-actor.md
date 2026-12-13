---
id: p-4s5d5ot5uk
title: In the coordination engine, a declared-protocol session's actors[] roster (per-actor…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

In the coordination engine, a declared-protocol session's actors[] roster (per-actor executor/tier/persona overrides) is read fresh from each fgos coordination run request only -- run.mjs's findActor(request.actors, ...) never persists it to the session manifest and never reads it back on a later resumed call. Verified live: opening a session with actors[] binding a role to a confined executor (e.g. claude-bwrap), then a second, separate CLI invocation resuming the SAME coordinationId but omitting actors[] entirely, silently dispatches that role through the global default executor instead -- with no warning, no refusal. In this repo that default currently resolves to an unconfined, git-write-capable claude invocation (--permission-mode acceptEdits --allowedTools Bash(git add:*),Bash(git commit:*)). This is the same class of risk as tsk-1o4 (silent fallback to an unconfined executor) but for a different mechanism: tsk-1o4 is about unregistered executor names falling back; this is about a CORRECTLY-registered, CORRECTLY-confined roster silently losing its own confinement on any later call that forgets to repeat actors[] verbatim. Found and confirmed independently by both the Doer and Red-Team while building/attacking the architecture-advisory-panel-v1 skill's P04.2 examples (see docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P04.2/ for both independent confirmations, including exact run.mjs line numbers). Currently worked around by prose discipline only (the how-to guide now tells callers to repeat actors[] on every call) -- Red-Team's own assessment: 'repeat it every call or lose confinement is a sharp edge prose won't hold across many sessions.' Real fix options: persist the opening roster onto the session manifest and use it as the default for later calls unless explicitly overridden, or refuse (rather than silently downgrade) a resumed dispatch for an actor that was previously confined and is now unbound.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3bf
old status: todo
kind: bug
deps: none
refs: none
