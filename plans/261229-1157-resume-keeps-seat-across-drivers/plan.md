---
contract: plan-v1
title: "A resumed unit run keeps its seats and its case reservation, whatever terminal resumes it"
status: draft
blockedBy: []
footprint:
  - plans/261229-1157-resume-keeps-seat-across-drivers/**
  - packages/seat-binding/rust/src/rank.rs
  - packages/seat-binding/rust/src/model.rs
  - packages/seat-binding/contracts/seat-binding.golden.v1.json
  - packages/seat-binding/rust/tests/golden.rs
  - packages/execution/contracts/bind.v1.json
  - packages/execution/rust/src/admission/mod.rs
  - packages/execution/engine/src/unit_run/consent.rs
  - packages/execution/engine/src/unit_run/peer.rs
  - packages/execution/contracts/admission-peer/admission-peer.v1.json
  - packages/execution/engine/src/unit_run/start.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/workflow/rust/src/admission/port.rs
  - packages/workflow/rust/src/admission/rules.rs
  - packages/workflow/rust/src/runtime.rs
  - packages/workflow/rust/src/projection.rs
  - packages/workflow/rust/tests/admission.rs
  - packages/workflow/rust/tests/projection.rs
  - apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs
  - docs/platform/seat-binding/spec.md
  - docs/platform/workflow/spec.md
  - changelog.d/261229-1157-resume-keeps-seat-across-drivers.md
source:
  - p-ucomzh3ugx
created: 2026-12-29
base: ebd715313654f8185d1e8d16f282cd59156134d6
---

# A resumed unit run keeps its seats and its reservation

Mode: high-risk. Flags: existing covered behavior (the continuity rule, the settle rule), stored event semantics (a case ledger), a run
dying halfway. A smaller lane is not honest: three components change. `impact-analysis: full` by the gate, not used: the callers were
found with grep and are listed under Approach.

## Outcome

A blocked unit run can be resumed from any terminal, inside herdr or not. It goes on with the same executor, model and effort,
commits its work, and its result counts in its case. When a kept seat really cannot go on, the refusal says what is missing and what
to do, and the same resume can be given again with nothing lost.

## Cause, measured

Read from `unit.json` of the two runs on fg-server2 (`.fgos/assignments/`):

| | `unit-run-1798502095004-aa251948` | `unit-run-1798506115836-add5ed01` |
|---|---|---|
| first driver | every binding `transport: cli`, source `default-cli`: no herdr | the same |
| refused seat, kept invocation | `red-team` round 2, `pi-cli-bwrap` | `producer` round 2, `claude-cli-bwrap` |
| resume | a new controller process, about 08:44 | a new controller process, about 08:58 |
| seen in the resume | refused before any launch | `red-team/1-fb1` bound `pi-herdr-bwrap`, source `herdr-invocation-present` |

- The config did not change: both records carry the snapshot hash `fe1a699b…`.
- An unpinned seat takes the invocation of the driver's surroundings: the herdr one inside herdr, else the cli one
  (`chosen_invocation`, `packages/execution/rust/src/executor_model.rs`).
- A seat with an earlier round must also match the earlier *invocation* (`packages/seat-binding/rust/src/rank.rs`, the
  `walk.continuity` filter). Resumed inside herdr, the candidate says `*-herdr-bwrap`, the kept one `*-cli-bwrap`, nothing is
  left, and the seat is refused.
- It was not quota. The refusal text is that of the identity filter, which runs before any account is looked at. An account
  shortage gives the other text ("has no usable account left").
- For the first run the herdr surroundings are inferred, because nothing was launched to record them. The inference is strong: its
  controller released at 1798509519712 and the second run's resume took control at 1798509521580, 1.9 s later, so both were chained in
  one terminal, and the second was inside herdr. The first step of phase 1 reproduces the refusal.
- The rule in `docs/platform/seat-binding/spec.md` 5.4 point 6 keeps executor, model and effort. It never named the invocation.
  The filter has compared it since the crate was written (`dc65c10495`), so this is a defect against the spec, not a changed decision.

**A second fault behind the first.** Fixing the seat alone would not have saved the work of the second run.

- The settle of the blocked round ends the case reservation and unbinds the worktree (`settle` in
  `packages/workflow/rust/src/projection.rs`; `apply_settle` in `runtime.rs`). Nothing on the resume path reopens it.
- Before a passing writing round is committed, the engine asks the case whether the reservation still holds
  (`recheck`, `unit_run/run.rs`). The answer would be `reservation-not-live`: a full producer round, then no commit.
- Once a resume has settled with a real outcome, a later settle is dropped (`fresh` in `apply_settle`), so repeating the resume could
  pass and the case would never know. Both ledgers are in that state now: `blocked` with `wrongBrief`, then `policy-refusal`.
- This comes from the code, its tests and the ledgers; it was not seen live.

## Approach

**Chosen.**

1. *Seat rule.* In the continuity filter, compare the invocation only for a candidate whose invocation is pinned (`prefer` entry or
   override). An unpinned one takes what the current surroundings give, as every first round does. Executor, model, pool and effort are
   still compared. A kept candidate that already failed stays failed when only its unpinned invocation differs.
2. *Reason.* A refusal names the first thing that differs (executor no longer a candidate, model, pool, effort, pinned invocation,
   already failed), the kept value, what is offered now, and the config line where there is one. The later refusal stops saying "no
   usable account" for every cause and gives the inner reason; for quota that is the pool and why its accounts are out.
3. *Reservation.* A resume of a case run whose reservation is settled asks the case to reopen it, before anything of the resume is
   recorded. The case judges it under its `advance` hold with the overlap and worktree-binding guards of a new admission, binds the
   worktree again, and appends the existing `reservation` event with the same id. The projection already turns that into a live
   reservation, so there is no new event kind. If another run holds the paths, the resume is refused with that guard's code and nothing changes.
4. *Settle.* `apply_settle` looks only at settles after the last `reservation` event of that id, so each reopened run settles once and counts.
5. *What to do next.* A `seat-continuity-unavailable` refusal of a unit run ends with `fgos run --resume <id>`. The answer stays in the
   record, so that command needs no answer again.

**Callers of the continuity walk.** `bind_seat` (the resume), `bind_in_queue` (next candidate), the account rotation and lost-brief walks
(`provider_limit.rs`): after a crash and a resume elsewhere these may move between the cli and herdr invocation too, which is wanted. The
legality replay (`legality.rs`) compares executor, pool, tier, effort and posture, never the invocation, so it stays valid.

**Rejected.**

- *Pin the kept invocation.* A run started inside herdr and resumed outside would need a pane that is not there.
- *Move the seat to another model when the kept one is gone.* The row allows it, but the spec refuses on purpose: a multi-round seat that
  changes model is a different judge. See Beyond the rule.
- *Bind the next seats before recording the answer.* It would cover one of the two real refusals, and the run is already recorded when the
  seats are known. With points 3 to 5 a used answer is not lost, for any seat.
- *Skip the recheck on a resume, or never settle a wrong brief.* The first removes the guard against two writers. The second keeps the
  paths locked for as long as nobody answers.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| Two runs write the same paths after a reopen | high | phase 2: another live run on the paths makes the reopen refused, on the real `CasePort` |
| A crash between reopen and the end leaves the reservation live | high | phase 2: the existing release of dead reservations frees it, and a further resume reopens it |
| The reopened run is counted twice in the case frame | medium | phase 2: the used dispatches are the same before and after |
| A settle is written twice, or an old case reads differently | medium | phase 2: a second settle with no reopen is still dropped; `fold.v1.json` stays unchanged and green |
| A kept seat drifts to another model or pool | medium | phase 1 golden cases |

## Acceptance criteria

1. [core] The cause of both refusals is measured from the two records. This file, "Cause, measured"; the one inferred fact is named there.
2. [core] A kept seat bound without herdr binds again inside herdr with the same executor, model, pool and effort, and the reverse. `cargo test -p fgos-seat-binding`.
3. [core] A different model, pool, effort or pinned invocation is refused `seat-continuity-unavailable`, naming what differs, the kept value and what is offered; exhausted accounts are named by pool and reason. `cargo test -p fgos-seat-binding` and `cargo test -p fgos-execution golden_bind`.
4. [core] A settled case run that is resumed holds its reservation again, or is refused before anything is recorded when another run holds the paths; its new result is settled in the case. `cargo test -p fgos-workflow admission`.
5. [core] A writing unit blocked by a wrong brief, first driven without herdr, resumed with herdr present and an answer, passes through a seat with an earlier round and commits. `cargo test -p fgos-execution-engine --test unit_run`.
6. [core] A resume whose seat is refused names the command to repeat; repeated once the cause is gone, without the answer, it goes on. `cargo test -p fgos-execution-engine --test unit_run`.
7. [core] Both specs say so: `docs/platform/seat-binding/spec.md` 5.4 point 6 and the wrong-brief paragraph of `docs/platform/workflow/spec.md`.

## Non-goals

- Letting a head send `fgos run --resume` through its request socket (`p-uakc3mczcz`), and telling a head that a command it waited
  for has run (`p-izxxegvpuq`). Another agent's mail said the owner wants the three rows in one plan. That was not confirmed here, so
  the approval question offers it as an option. They touch other components (session host, supervision) and may widen a permission.
- Continuing the two incident units; their plan has moved on.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Compare a kept seat's invocation only when pinned; name what differs | seat-binding | the existing rule in `rank.rs` |
| Reopen a settled reservation | workflow | a method of the existing case admission; reuses its guards and the `reservation` event |
| The engine asks for it on resume | execution-core | one operation on the existing `CaseAdmission` port |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Keep the seat and name the reason](phase-01-keep-the-seat.md) | - | `packages/seat-binding/rust/src/rank.rs`, `packages/seat-binding/rust/src/model.rs`, `packages/seat-binding/contracts/seat-binding.golden.v1.json`, `packages/seat-binding/rust/tests/golden.rs`, `packages/execution/contracts/bind.v1.json`, `docs/platform/seat-binding/spec.md` | 1 | draft |
| 2 | [Reopen the reservation of a resumed run](phase-02-reopen-the-reservation.md) | - | `packages/execution/rust/src/admission/mod.rs`, `packages/execution/engine/src/unit_run/consent.rs`, `packages/execution/engine/src/unit_run/peer.rs`, `packages/execution/contracts/admission-peer/admission-peer.v1.json`, `packages/execution/engine/src/unit_run/start.rs`, `packages/workflow/rust/src/admission/port.rs`, `packages/workflow/rust/src/admission/rules.rs`, `packages/workflow/rust/src/runtime.rs`, `packages/workflow/rust/src/projection.rs`, `packages/workflow/rust/tests/admission.rs`, `packages/workflow/rust/tests/projection.rs`, `apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs`, `packages/execution/engine/tests/unit_run.rs`, `docs/platform/workflow/spec.md` | 1 | draft |
| 3 | [Prove the whole resume and land](phase-03-prove-the-whole-resume.md) | 1, 2 | `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`, `changelog.d/261229-1157-resume-keeps-seat-across-drivers.md` | 2 | draft |

Estimate: about 200 lines of source and 400 of tests and contract cases, about two days.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The row lets a seat move to a declared fallback model when the kept one is gone. This plan refuses clearly instead, as the seat binding spec decides. | asked with the approval |
| The row wants the refusal before the answer is used. This plan lets it come after, and makes the answer reusable. | asked with the approval |

### Split

One release; two independent phases side by side, then one that joins them. Nothing outside the worktree changes before the land.

## Owner questions

The approval question; its id is added when it is asked.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

A ledger written by the new code may hold a second `reservation` event of one id. Older code folds it as live again, but drops the settle that
follows, so after a revert a case resumed meanwhile may show a live reservation; `fgos workflow close` ends such a case. Otherwise revert the merge commit.
