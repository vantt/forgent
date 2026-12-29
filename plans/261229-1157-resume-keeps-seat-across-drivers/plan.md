---
contract: plan-v1
title: "A resumed unit run keeps its seats and its case reservation, whatever terminal resumes it"
status: ready
blockedBy: []
footprint:
  - plans/261229-1157-resume-keeps-seat-across-drivers/**
  - packages/seat-binding/rust/src/rank.rs
  - packages/seat-binding/rust/src/model.rs
  - packages/seat-binding/contracts/seat-binding.golden.v1.json
  - packages/seat-binding/rust/tests/golden.rs
  - packages/execution/contracts/bind.v1.json
  - packages/execution/engine/src/unit_run/start.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/workflow/rust/src/admission/port.rs
  - packages/workflow/rust/src/admission/rules.rs
  - packages/workflow/rust/src/runtime.rs
  - packages/workflow/rust/src/projection.rs
  - packages/workflow/rust/src/proposer.rs
  - packages/workflow/rust/tests/admission.rs
  - packages/workflow/rust/tests/case_state.rs
  - packages/workflow/rust/tests/projection.rs
  - packages/workflow/rust/tests/proposer.rs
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
  `packages/workflow/rust/src/projection.rs`; `apply_settle` in `runtime.rs`). A resume does not ask
  for a new one.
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
3. *Reservation.* A resume of a case run goes through the existing `admit` door again, with its own `unitRunId`, and gets a **new**
   reservation. It is asked after the answer is accepted in memory and the worktree's custody is held, and before the first write of the
   resume. `admit` already drains the case inbox, checks overlap, worktree, entry milestones, confinement and the playbook rule, and binds
   the worktree. What changes for a run that asks again:
   - its live reservation, if it still has one (a crashed run), is handed back, found by `unitRunId` only, never by activity and unit id;
   - the wrong-brief guard is skipped, also for the mark of another blocked unit of the activity. Its own mark is cleared only when the new
     reservation settles with a real outcome;
   - when an earlier reservation of the run spent its dispatch, the new one costs nothing (`counters` 0) and the two "none left" checks of the
     frame are skipped; ceiling and rigor are still judged. Otherwise it costs one and the whole frame guard applies;
   - its route is not judged or recorded a second time;
   - it is refused `run-superseded` when a later run, of any activity, settled `pass` or `findings` with overlapping writes (gate runs do not count).
4. *Nothing changes on a refusal.* The resume holds no case reservation until `admit` says yes, so a refused resume settles nothing. Today any
   error while loading a resume settles `execution-failure` and clears the wrong-brief mark. An error after the yes and before the first record
   write settles `not-started`, which clears nothing.
5. *Settle.* Each reservation settles once; the exception for a wrong brief in `apply_settle` goes away, since the resume has its own
   reservation. A run settles its case before it releases its control, so a resume can never be handed a reservation about to end.
6. *What to do next.* A `seat-continuity-unavailable` refusal says what removes the cause (wait for the pool, restore the config line, install the
   CLI) and ends with `fgos run --resume <id>`. The answer stays in the record, so that command needs no answer again.
   In a playbook case the step has ended (RUL-WF-38 reopens infrastructure failures only), so the refusal says that a new case is needed and
   names no resume command (see Beyond the rule).

**Callers of the continuity walk.** `bind_seat` (the resume), `bind_in_queue` (next candidate), the account rotation and lost-brief walks
(`provider_limit.rs`): after a crash and a resume elsewhere these may move between the cli and herdr invocation too, which is wanted. The
legality replay (`legality.rs`) compares executor, pool, tier, effort and posture, never the invocation, so it stays valid.

**Rejected.**

- *Pin the kept invocation.* A run started inside herdr and resumed outside would need a pane that is not there.
- *Move the seat to another model when the kept one is gone.* The row allows it, but the spec refuses on purpose: a multi-round seat that
  changes model is a different judge. See Beyond the rule.
- *Bind the next seats before recording the answer.* It would cover one of the two real refusals, and the run is already recorded when the
  seats are known. With points 3 to 6 a used answer is not lost, for any seat.
- *Reopen the old reservation with a second event of the same id.* An earlier draft did this. A late or crashed settle would land on the
  reopened one, a refund would erase a spent dispatch, and an older release would misread the ledger.
- *Skip the recheck on a resume, or never settle a wrong brief.* The first removes the guard against two writers. The second keeps the
  paths locked for as long as nobody answers.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| Two runs write the same paths after a resume | high | phase 2, on the real `CasePort`: another live run on the paths refuses the resume |
| A refused resume still changes the case | high | phase 2: `events.jsonl` and `unit.json` are byte-identical after it, and the wrong-brief guard still holds |
| A crash between the new reservation and the first record write | high | phase 2: a writing unit's is released as not started, a read-only one's is handed back to the next resume; the spent dispatch and the mark stay; the next resume works |
| A crash later in the resume | medium | unchanged from any crashed run: the paths stay reserved until it is resumed or the case is closed. Phase 2: that next resume gets the same reservation and settles once |
| The run is counted twice, or free when it was never paid | medium | phase 2: frame counts after `blocked` and after `not-started` |
| A run is handed another run's reservation | high | phase 2: a resume beside a live sibling with the same unit id; a playbook recovery run after a dead one |
| Blocked units of one activity lock each other out | high | phase 2: two blocked units, each answered and resumed |
| An old case reads differently | medium | phase 2: `fold.v1.json` unchanged and green |
| A kept seat drifts to another model or pool | medium | phase 1 golden cases |

## Acceptance criteria

1. [core] The cause of both refusals is measured from the two records. This file, "Cause, measured"; the one inferred fact is named there.
2. [core] A kept seat bound without herdr binds again inside herdr with the same executor, model, pool and effort, and the reverse. `cargo test -p fgos-seat-binding`.
3. [core] A different model, pool, effort or pinned invocation is refused `seat-continuity-unavailable`, naming what differs, the kept value and what is offered; exhausted accounts are named by pool and reason. `cargo test -p fgos-seat-binding` and `cargo test -p fgos-execution golden_bind`.
4. [core] A settled case run that is resumed holds a live reservation, its new result is settled in the case, and it is charged one dispatch in all; when another run holds the paths it is refused and nothing is recorded. `cargo test -p fgos-workflow admission` and `cargo test -p fgos-workflow --test case_state`.
5. [core] A writing unit blocked by a wrong brief, first driven without herdr, resumed with herdr present and an answer, passes through a seat with an earlier round and commits. `cargo test -p fgos-execution-engine --test unit_run`.
6. [core] In a conductor case or outside a case, a resume whose seat is refused names what removes the cause and the command to repeat; repeated once the cause is gone, without the answer, it goes on. `cargo test -p fgos-execution-engine --test unit_run`.
7. [core] Both specs say so: `docs/platform/seat-binding/spec.md` 5.4 point 6 and `docs/platform/workflow/spec.md` (wrong brief, admission, settle).

## Non-goals

- Letting a head send `fgos run --resume` through its request socket (`p-uakc3mczcz`), and telling a head that a command it waited
  for has run (`p-izxxegvpuq`). The owner chose to keep them
  apart (`q-2xzfcmlqhx`). `p-uakc3mczcz` also touches the release of dead reservations, so it is best done after this plan.
- Continuing the two incident units; their plan has moved on.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Compare a kept seat's invocation only when pinned; name what differs | seat-binding | the existing rule in `rank.rs` |
| Admit a run that asks again | workflow | the existing `admit`; `workflow` owns reservations and admission (`components.yaml`) |
| Ask for it on resume | execution-core | the existing `CaseAdmission` port, no new operation |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Keep the seat and name the reason](phase-01-keep-the-seat.md) | - | `packages/seat-binding/rust/src/rank.rs`, `packages/seat-binding/rust/src/model.rs`, `packages/seat-binding/contracts/seat-binding.golden.v1.json`, `packages/seat-binding/rust/tests/golden.rs`, `packages/execution/contracts/bind.v1.json`, `docs/platform/seat-binding/spec.md` | 1 | draft |
| 2 | [Give a resumed run its own reservation](phase-02-admit-the-resumed-run.md) | - | `packages/execution/engine/src/unit_run/start.rs`, `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`, `packages/workflow/rust/src/admission/port.rs`, `packages/workflow/rust/src/admission/rules.rs`, `packages/workflow/rust/src/runtime.rs`, `packages/workflow/rust/src/projection.rs`, `packages/workflow/rust/src/proposer.rs`, `packages/workflow/rust/tests/admission.rs`, `packages/workflow/rust/tests/case_state.rs`, `packages/workflow/rust/tests/projection.rs`, `packages/workflow/rust/tests/proposer.rs`, `docs/platform/workflow/spec.md` | 1 | draft |
| 3 | [Prove the whole resume and land](phase-03-prove-the-whole-resume.md) | 1, 2 | `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`, `apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs`, `changelog.d/261229-1157-resume-keeps-seat-across-drivers.md` | 2 | draft |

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
| The row lets a seat move to a declared fallback model when the kept one is gone. This plan refuses clearly instead, as the seat binding spec decides. | q-2xzfcmlqhx |
| The row wants the same executors. The executor, model and effort are the same; the way the CLI is launched may change between a herdr pane and a plain process. | q-2xzfcmlqhx |
| The row wants both causes measured. For the first run, that the resume was inside herdr is inferred. | q-2xzfcmlqhx |
| The row speaks of resuming any blocked unit. A closed case, a superseded run and an outside `fgos run --resume` of a playbook unit are refused, and a playbook step whose kept seat is gone ends, so a new case is needed. | q-2xzfcmlqhx |
| The row wants the refusal before the answer is used. This plan lets it come after, and makes the answer reusable. | q-2xzfcmlqhx |

### Split

One release; two independent phases side by side, then one that joins them. Nothing outside the worktree changes before the land.

## Owner questions

- `q-2xzfcmlqhx`: "Duyệt: sửa để lượt chạy bị chặn, khi chạy tiếp từ terminal khác, giữ được agent cũ và lưu được việc đã làm?" Answered
  2026-12-29: Approve. It covers the five items under Beyond the rule and keeps `p-uakc3mczcz` and `p-izxxegvpuq` out of this plan.

## Reality check

Reader: two fresh agents that did not write the plan (the first read the one-phase draft, the second the later drafts and two rechecks), and a red team on two drafts. The last two rows were corrected as the reader proposed and not read again.
Worst case: a blocked run is resumed after a later run on the same paths failed but had committed. It is admitted free of charge and goes on
from its old brief on the newer branch. Today `unit-run-1798506115836-add5ed01` is in that state; the other incident run is refused as superseded.
Not checked: no test was run and nothing was reproduced; whether a playbook step left open after a passing refusal keeps its answer; why the first
resume took 14 minutes. The host step was checked in `domains/coding/pack.yaml`: a lead is allowed, as a ticket.

| finding | disposition |
|---|---|
| A resumed writer has no live reservation and is refused at commit | accepted: Approach 3, phase 2 |
| A second settle of a resumed run is dropped | accepted: each resume has its own reservation |
| The engine test filter skipped the intended test | accepted: `--test unit_run` |
| Binding the next seats early is not feasible as written and misses the second incident | accepted: dropped; the answer is reusable instead |
| Narrowings of the row were not listed | accepted: all under Beyond the rule |
| The later refusal blames accounts for every cause | accepted: Approach 2, phase 1 step 4 |
| A failed candidate could be tried again under the other invocation | accepted: Approach 1, phase 1 step 2 |
| The callers of the continuity walk were not listed | accepted: Approach |
| A pending or late settle ends a reopened reservation | accepted: a new reservation, `admit` drains first, settle before control release |
| A crash after a reopen refunds a spent dispatch and drops the mark | accepted: the old reservation is never touched |
| A resume that dies after its record write keeps the paths | accepted: stated in the risk map as today's behaviour, with a test of the next resume |
| A refused resume still settles `execution-failure` | accepted: Approach 4 |
| Reopening a run that never started could pass the frame | accepted: it costs one dispatch and the frame guard applies |
| A refused resume fails a playbook step for good | accepted: phase 2 step 7 |
| The rollback text understated an older release | accepted: the ledger shape no longer changes; rewritten |
| An old run could be resumed over newer work | accepted: `run-superseded` |
| The last outcome of an activity is read in the wrong order | accepted: a new reservation takes its own later place |
| `peer.rs`, its contract and `consent.rs` do not belong here; `run.rs` and `case_state.rs` were missing | accepted: footprint corrected |
| Commit-time checks should be asked at the start of the resume | accepted: `admit` judges entry milestones and consent |
| Closed, playbook and confined cases were undecided | accepted: `admit`'s rules hold: closed is refused, a playbook case only through its proposer, a confined writer is refused |
| No test joins the engine to the real port | accepted: phase 3 step 3 |
| More spec text to update | accepted: phase 2 step 8 |
| Two blocked units of one activity would refuse each other's resume | accepted: the guard is skipped for a run that asks again |
| The lookup by activity and unit id can hand over another run's reservation | accepted: by `unitRunId` only; the proposer settles an abandoned run before its recovery run asks |
| The frame guard would refuse a run that took the last dispatch | accepted: Approach 3 |
| An error between the yes and the first record write clears the mark | accepted: Approach 4, phase 2 step 5 |
| `run-superseded` refused good resumes and missed other activities | accepted: Approach 3. A later run that failed does not count, though it may have committed; a fresh run would start on the same tree |
| The command named in a refusal cannot work in a playbook case | accepted: Approach 6; criterion 6 narrowed and listed |
| The resume's proposal needs its own sources for worktree, unit id and seat launches | accepted: phase 2 step 4 |
| `fgos workflow resume` does not reopen a step that ended on a refused seat | accepted: Approach 6, phase 3 step 1, Beyond the rule |
| A recovery run after an answered wrong brief would be refused | accepted: phase 2 step 7 |

## Risks and rollback

The ledger keeps its shape: a resumed run is one more `reservation` and one more `settle`, which an older release reads. After a revert, a
case whose wrong brief was answered under the new code may still show the mark of the first reservation and refuse new runs of that
activity; `fgos workflow close` and a new case get past it. Before a revert, let running resumes end. Then revert the merge commit.
