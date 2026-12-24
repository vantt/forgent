---
id: ds-xapbzwteij
title: "Discovery: fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a…"
status: settled
source:
  - p-vy7ovg75de
created: 2026-12-24
case: wf-run-1798072823438-80165806
---

# Discovery: fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a…

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The asked behaviour (a branch land starts over from a fresh fetch when the target or remote moves) is already in the current source. Plan a thin confirm-and-close, not new code: run the owning proofs and close the row through that plan.

## 4. Quyết định đã chốt

**D1**

> Add no second retry loop: fgos-land's land_branch already retries a rejected push (MAX_RETRIES 3) and re-reads a moved target (MAX_REREADS 16) within a 15-minute budget.

**D2**

> The paths the item cites are out of date: the land door is now packages/land/rust, and packages/supervision/rust/src/land.rs no longer exists.

**D3**

> A land-base-overlap or conflict refusal stays non-retried; the land spec makes the caller refresh the branch.

**D4**

> The sync-step refusals (land-remote-diverged on a refused fetch or push of local commits, land-target-ahead) are returned, not retried; they are outside this row, which asks for start-over when the target moves.

## Hand-off

**Outcome (the item as written)**

> fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a…
> 
> 
> # Why
> 
> fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a branch land (docos/citation-roles) failed land-target-changed three times and land-remote-diverged once, because main moved (supervisor reports every few minutes) while the gate ran. packages/git/rust/src/land.rs refuses stale at prepare; packages/supervision/rust/src/land.rs retries Attempt::RemoteMoved only for its own paths/head lands. A branch land needs the same start-over-from-a-fresh-fetch loop.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-55rx2ye3g4
> old status: todo
> kind: task
> deps: none
> refs: none

**Verify command**

> cargo test -p fgos-land --test land

**Evidence**

> packages/land/rust/src/land.rs:1509 - land_branch loops: each attempt starts over, bounded by RETRY_BUDGET
> packages/land/rust/src/land.rs:1552 - TargetMoved re-reads without spending a retry, up to MAX_REREADS; RemoteMoved retries up to MAX_RETRIES
> packages/land/rust/src/land.rs:1795 - a land-target-changed refusal at prepare becomes Attempt::TargetMoved
> packages/land/rust/tests/land.rs:461 - test: target moved before the slotted prepare is read again and the land delivers
> packages/land/rust/tests/land.rs:733 - test: remote moving every time ends land-retries-exhausted after 4 attempts
> docs/platform/land/spec.md:80 - spec: the attempt restarts from sync on land-target-changed; a lost race loops within 15 minutes
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:314 - the row was left to the outcome of ds-aj3jnoasai (merge slot hold time)

Source: p-vy7ovg75de

discussion: settled
