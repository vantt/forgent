---
id: p-rzxmumkgyd
title: main-checkout.lock's wait/error messaging labels contention as 'likely your own session's other…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
mergedInto: p-ktwlw3j2cs
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

main-checkout.lock's wait/error messaging labels contention as 'likely your own session's other in-flight call' whenever the holder pid string matches the caller's own environment-derived session identity -- but that identity is shared across ALL subagents/sub-sessions spawned under the same top-level Claude Code session, so the message is misleading whenever the real lock holder is actually a different SIBLING subagent (not the same in-flight call). Confirmed live 2026-08-24: while driving tsk-67o's approve retries, the lock was actually held by a concurrently-running sibling subagent (tsk-4dk-1's long retro-loop sweep, doing near-continuous main-checkout commits) but every wait/timeout message attributed it to 'your own session's other in-flight call', which sent debugging down the wrong path (suspected a self-contention bug in the retrying subagent's own Monitor/retry loop, which was a real secondary issue but not the primary cause) before the real holder was found by checking git log timestamps directly. Suggest: either the lock file record additional identifying info beyond the shared session pid (e.g. a per-subagent/per-tool-call token) so contention messaging can distinguish 'you, literally this call' from 'a sibling under the same session', or the message wording itself be softened to acknowledge the ambiguity ('same session identity, possibly a different concurrent call') instead of asserting it's the caller's own in-flight call.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-bvi
old status: todo
kind: bug
deps: none
refs: none
