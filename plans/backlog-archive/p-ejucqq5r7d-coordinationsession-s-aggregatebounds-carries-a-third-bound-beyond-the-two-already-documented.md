---
id: p-ejucqq5r7d
title: CoordinationSession's aggregateBounds carries a THIRD bound beyond the two already documented…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CoordinationSession's aggregateBounds carries a THIRD bound beyond the two already documented (maxRounds, maxAssignments): wallTimeMs, defaulting to 3600000 (1 hour, DEFAULT_AGGREGATE_BOUNDS, src/runner/coordination/schema.mjs:76). Neither the fgos-architecture-panel how-to guide nor SKILL.md's own aggregateBounds guidance (which explicitly walks through raising maxRounds/maxAssignments for this exact protocol) ever mentions wallTimeMs -- a caller who only reads that guidance and declares {maxRounds, maxAssignments} still silently inherits the 1-hour wall-clock default. Confirmed live during P05.2: a real session with maxRounds/maxAssignments budget still unused hit 'wall-time budget (aggregateBounds.wallTimeMs: 3600000ms) has elapsed... refusing to materialize a new Assignment' (dispatchDeclaredOperation) purely because real-world delays (two OOM kills from unrelated system memory pressure, investigation time) pushed the session's wall-clock age past an hour -- unrelated to how much real dispatch work the session had actually done. Like maxRounds/maxAssignments, once elapsed this appears to have no CLI retry/extension door -- a new session is the only way forward, same class of gap as tsk-47l's crash-recovery finding and P05.1's own maxRounds discovery, but for a third, previously-undocumented bound. Fix direction: SKILL.md/the how-to guide's aggregateBounds section should name all three fields (maxRounds, maxAssignments, wallTimeMs) together, since a caller who reasons only from the documented two will be silently exposed to the third exactly when a session runs long for reasons unrelated to work volume (waiting on a person, resource contention, retries after a false-positive).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-oed
old status: todo
kind: bug
deps: none
refs: none
