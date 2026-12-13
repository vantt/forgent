---
id: p-m3bnevfuai
title: Crash-killed coordination dispatch has no owner-identity recording, no CLI reconciliation door,…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found live during P05.1's real crash/fresh-process-resume proof (architecture-advisory-panel track, group-thinking-plan-loop branch): session-engine.mjs's createAndExecuteSessionTask deliberately fails closed on a SIGKILL'd in-flight dispatch (see its own doc comment: 'a crashed in-flight dispatch still needs manual reconciliation, not silent auto-retry'), by design, not a defect in that function. But the ONLY reconciliation path today is direct filesystem access (rm the dispatch.claim file after confirming the OS-level PID is dead) -- there is no fgos coordination CLI door (run/show/chain) that detects a claim's owning process is dead and clears it. This means the SKILL.md/coordinator-facing promise that a fresh agent can resume a crashed session 'using only fgos coordination show/chain plus the session id' is incomplete for this one failure mode: a genuine process crash mid-dispatch requires an operator with filesystem access, not just the documented CLI doors.

CORRECTION 1, added after independent Red-Team re-attack (same proof round, findings F2/F3 in docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.1/redteam-findings.json): the fix premise above ("a claim whose owning process is verifiably dead") is NOT implementable as stated. `dispatch.claim` is a zero-byte file -- it records no PID, host, or owner identity anywhere, and no file under the assignment records one either. The Doer's own manual-reconciliation demo only worked because they had insider knowledge from their own test harness's marker file, not from anything a real incident responder could read. Any real fix must FIRST add owner identity (PID, host, start-time) to the claim record before "verify it's dead" can mean anything.

Two related, WORSE failure modes found in the same round, not covered by the above and worth fixing together since they touch the same lock/reconciliation surface:
- F2: if a stale dispatch.claim is removed while the underlying per-cwd dispatch lock (src/runner/dispatch/cli.mjs:480, `releaseOnExit: true`) is STILL held, re-running does not fail cleanly -- the engine writes a `status: "failed"` RunResult and LINKS it. The actor flips `late` -> `failed` PERMANENTLY: every later run short-circuits at `priorLink` and returns that cached failure forever. `retrySessionTask` exists in the engine but no CLI door reaches it.
- F3: a SIGKILL during the event-log append itself (a narrower timing window than F2, but real) leaves the log in a shape where BOTH `fgos coordination show` and `fgos coordination run` exit 5 -- the session becomes undiagnosable, not merely unrecoverable. `events.mjs` already has a `repair()` function for exactly this shape, but no CLI door exposes it.

CORRECTION 2 (Red-Team's own upward self-correction after re-verifying their report against this repo's real config, not their sandbox's): the F2 exposure window is NOT "only while the orphan executor happens to still be running" -- it is a DETERMINISTIC 35-minute window in this repo's real configuration, unconditionally. `main-checkout-lock.mjs`'s `tryAcquireOnce` judges lock validity by TTL freshness ALONE, with NO PID-liveness probe -- `cli.mjs` acquires the lock with `ttlMs: cfg.timeoutMs`, and this repo's real `.fgos/config.json` sets `runner.timeoutMs: 2100000` (= 2,100,000 ms = exactly 35 minutes). So after ANY SIGKILL of an in-flight dispatch, the second lock reads as validly held for the full 35 minutes regardless of whether the owning process is alive or dead -- and any resume attempted inside that window (which is exactly when an operator would naturally attempt one, right after confirming the process is dead) hits the permanent-poisoning failure mode described in F2 above. This is large and deterministic, not an edge case.

Real fix now needs, in order: (1) record real owner identity (PID/host/start-time) on dispatch.claim acquisition so "is the owner dead" becomes answerable; (2) add a PID-liveness probe to main-checkout-lock.mjs's own validity check (or an equivalent mechanism) so a SIGKILL'd owner's lock does not read as validly held for the full 35-minute TTL; (3) a CLI door (`fgos coordination show`/`run`/a new subcommand) that detects a claim whose recorded owner is verifiably dead and safely reconciles it, without requiring direct filesystem access; (4) expose `events.mjs`'s existing `repair()` through a CLI door for the F3 log-corruption case; (5) once (1)-(4) exist, either expose `retrySessionTask` through a CLI door or make reconciliation call it automatically so a `late`->`failed` mislink from a race during recovery can itself be corrected.

Full repro, exact commands/output, and evidence for all failure modes are in docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.1/crash-state-snapshot.md, doer-report.md (Area 6, "Corrected conclusion" table), and redteam-findings.json/redteam-report.md (F2, F3, and F2's own appended correction).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-47l
old status: todo
kind: bug
deps: none
refs: none
