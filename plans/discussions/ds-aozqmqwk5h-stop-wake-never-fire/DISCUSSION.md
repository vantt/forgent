---
id: ds-aozqmqwk5h
title: "Session stop and wake that never fire"
status: settled
source:
  - p-nyhaakrsvz
  - p-tep6reiuef
  - p-6csvjy3oqv
  - p-xuazywhh56
  - p-fel4zoytbn
  - p-g6heszkdc7
  - p-dgs2lsfudr
created: 2026-11-28
---

discussion: settled

# Session stop and wake that never fire

## Hand-off to the planner

- **Outcome:** no head waits on a person to be stopped or woken. `fgos session stop` ends any head it can see, and
  every timed sleep, settled discussion, new owner question and yielded lane wakes the right head on the next watcher
  tick (D1-D7).
- **Constraints:**
  - Phases 6, 7 and 17 of draft plan `261125-1125-orchestration-skeleton-players` move into this plan unchanged, with
    their decisions (OS-D18, OS-D19, D1-D3 of `ds-6psli4i4xl`); the planner edits 1125 to drop them and re-points its
    phase 14/15 dependencies. 1125 keeps its other phases and stays on Wait (D1).
  - Moved phase 6 also closes the gap found here: a record whose `until` passed becomes actionable and falls through
    to `Start` in `keeper.rs` (today it only raises `until-expired`, `keeper.rs:212-232`) (D2).
  - Stop decides from OS state: supervisor alive (pid + start identity) *and* request socket bound (bound-socket table,
    never a connect) -> request and wait; otherwise or on wait timeout -> the `end-dead-attempt` op of plan 0018. No new
    stop path (D3).
  - Urgent yield reuses phase 6's sleep (reason `yield`, waiting on `lane-freed`); no second pause mechanism (D4).
  - `parked` is a phase status in `packages/supervision/contracts/plan-vocabulary.v1.json`, read by
    `supervisor plans`; no new store (D5).
  - Every wake rides the existing watcher tick and keeper; every start goes through the existing start door.
  - Authority: owners are existing rows — `session-host` (stop), `supervision/scheduling-record.v1` (keeper records),
    the supervision plan vocabulary (parked). No `fgos authority declare` needed.
  - Shared files: phase 17 edits `src/session-host/head-start.mjs` and its test, held by running plan
    `261128-0942-session-type-submits-enter` phase 4 -> order after 0942 lands; the parked status and 1125 phases 12/13
    both touch `scripts/plan-contract-check.mjs` (§3 R9).
  - Host steps: confirming the watcher timer runs on fg-server and fg-server2, the socket-loss diagnosis and the
    secretary transcripts need an unconfined executor (§3 R3, R6, R8).
- **Non-goals:** the rest of 1125 (signal entry, tool player, plan contract, records port, lead in case); a confined
  head passing `--wake-at` (p-i3wtdpfeyk, own row); re-attaching a supervisor to a running agent; a sweep fix unless the
  diagnosis proves the sweep.
- **Acceptance criteria (marks by the owner, D6):**
  1. `[core]` A head whose supervisor lives but whose request socket is unbound is ended by `fgos session stop`
     (`{stopped: true}`), and a stop whose wait times out ends through `end-dead-attempt`;
     `node --test test/session-host/head-stop.test.mjs`.
  2. `[core]` A sleep record past its `until` starts a successor on the next keeper run; one not yet due starts nobody;
     `cargo test -p fgos-supervision --test keeper`.
  3. `[core]` A sleeping lead's committed-unlanded and uncommitted changes survive a land and cleanup and are its again
     on waking; `cargo test -p fgos --test sleeping_lead_worktree`.
  4. `[core]` A settled discussion whose event was dropped still yields one planner start on the next tick; landing a
     plan naming it closes the record; `cargo test -p fgos-supervision --test discussion_source`.
  5. `[core]` A new owner question makes the secretary's record actionable within one watcher interval.
  6. `[core]` A running plan whose remaining phases are all parked, with no live lead, is reported parked (reason, who
     lifts it) and not offered for restart.
  7. `[core]` Live, on fg-server2: a lead slept with `--wake-at` two minutes ahead is woken by the watcher with no
     person acting; recorded in a report.
  8. `[core]` `npm test` and `cargo test --workspace` green.
  9. `[debt-ok]` Phase 17 resume of the kept transcript (fresh with handoff is the working fallback).
  10. `[debt-ok]` Written diagnosis of lost request sockets (OOM proven; orphan sweep and stuck loop to confirm or rule
      out).
  11. `[debt-ok]` Cause of the secretary's silent tick generations and the missing relay records.
  12. `[debt-ok]` Urgent yield: an urgent item is never given to a busy lead; a yield sleeps it on `lane-freed` and the
      keeper restarts it.
- **Open points blocking only some parts:** none.
- **Source ids:** p-nyhaakrsvz, p-tep6reiuef, p-6csvjy3oqv, p-xuazywhh56, p-fel4zoytbn, p-g6heszkdc7, p-dgs2lsfudr;
  moved phases from `plans/261125-1125-orchestration-skeleton-players/` (06, 07, 17).
- discussion: settled

## Why open

Owner order (2026-11-28 16:30, priority report `plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md`,
wave 1 item 4): this item is blocked because a planner head binds only to an existing discussion. Shape it to a settled
hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then raise it settled. Facts are
in the source backlog rows. Seven rows, one plan. The release chain p-755psfxpmh (wave 1 item 5) needs this.

## 1. Trạng thái hiện tại

Settled, round 3 (2026-11-28). The owner answered Q1 = A (move 1125 phases 6, 7, 17 here) and Q2 = A (criteria 1-8
`core`, 9-12 `debt-ok`), both live in this chat. The round 1-2 proposals for stop (R2), until start (R1) and urgent yield
(R5) held unrevised across rounds and are minted D1-D7. Hand-off at the top; next is a planner run.

## 2. Mục tiêu & đề bài

The owner wants Miu and the supervisor to run the release by themselves (wave 1 of the 16:30 order). Today they fall
back on a person in two ways that this discussion owns. First, *stop never fires*: `fgos session stop` answers
`stop-not-ended` for a head that lost its request socket, so only a SIGTERM from an unconfined session ends it
(p-nyhaakrsvz), and nobody knows why shaper heads lose their socket after hours (p-tep6reiuef). Second, *wake never
fires*: a lead that sleeps until a clock time is never woken (p-g6heszkdc7), a settled discussion whose one-shot
`discussion-settled` event was lost is never planned (p-xuazywhh56), the secretary's 15-minute question tick silently
stops for hours (p-dgs2lsfudr), a parked running plan reads as a gone lead and gets restarted for nothing
(p-6csvjy3oqv — a wrong wake), and an urgent item is pushed onto a lead already busy instead of taking a lane through a
recorded pause and yield (p-fel4zoytbn). The outcome is that each of these either fires from durable state on the
existing watcher/keeper tick, or is refused visibly — never left to a person noticing.

## 3. Vấn đề rõ / chưa rõ

| # | Row | State in code today (evidence) | What remains | Status |
|---|---|---|---|---|
| R1 | p-g6heszkdc7, p-xuazywhh56, p-dgs2lsfudr (event half) | Owned by draft plan 261125-1125 phases 6, 7, 17 (`plans/261125-1125-orchestration-skeleton-players/plan.md:207-212`). `wakeAt` written (`head-stop.mjs:116-171`), read back as `waitingOn.until` (`packages/supervision/rust/src/sources.rs:31-40`), `until-expired` raised (`keeper.rs:212-232`) but nothing starts a head. `discussion-settled.query.json` is a one-shot flip, no standing form like `plan-ready-waiting`. Nothing wakes the secretary on `questions.asked`; `question-answered` wakes only the asker (`supervisor.rs:188-205`). | This plan, by moving 1125 phases 6, 7, 17 (owner, Q1 = A). Phase 6 also gets the missing start: a record whose `until` passed becomes actionable and falls through to `Start` instead of only raising `until-expired`. | settled by owner (Q1 = A); D-ID at next round |
| R2 | p-nyhaakrsvz | Dead-supervisor branch landed (`head-stop.mjs:175`, `defaultSupervisorAlive` `:53-67`, pid + start identity only). The request socket `<16hex>.sock` under `$XDG_RUNTIME_DIR/fgos` is served inside the supervisor's `tick()` (`packages/run-supervisor/rust/src/supervise/terminal.rs:800-818`). With the supervisor alive but the socket gone or the loop stuck, stop writes `cancel-requested.json`, nobody reads it, and stop ends `stop-not-ended` (`head-stop.mjs:183`). | Stop must decide from the socket's real state too, and end such a head through the existing end-attempt door. | proposal below, not yet stable |
| R3 | p-tep6reiuef | One cause proven: kernel OOM kills of the watcher cgroup on 2026-11-26 17:00-19:37 took down several heads' supervisors (`plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md:80-88`); fixed by 0016. The ds-que32ftgg6 shaper's loss (2026-11-26 evening) falls in that window but is not tied to it by evidence. Candidate second cause, from code only: the orphan sweep `remove_orphan_attempt_sockets` (`packages/run-supervisor/rust/src/controller/runtime_dir.rs:152-198`, called from every `fgos run` via `unit_run/machine_reads.rs:21`) unlinks any `<16hex>.sock` not in `/proc/net/unix`; the request socket has that name shape. Confined heads see `/run/user/1000/fgos` read-only, so only unconfined callers can sweep. | Written diagnosis: was 2026-11-26 all OOM; can the sweep or a stuck loop remove a live socket; which heads. Fix only after cause. | open |
| R4 | p-6csvjy3oqv | Plan and phase statuses share one list `draft, ready, running, done, withdrawn` (`packages/supervision/contracts/plan-vocabulary.v1.json:3`); `scripts/plan-contract-check.mjs:195` refuses others. `leadLive` comes from identity only (`supervisor.rs:133-143`). A park exists only as an event and skill prose (`core/skills/fgos-lead/SKILL.md:20`, `fgos-supervisor/SKILL.md:62-65`). | A `parked` phase status (reason, who lifts it) read by `supervisor plans`, so restart skips a plan whose remaining phases are all parked. Note: 1125 phase 12/13 also edit `plan-contract-check.mjs` — shared-file collision for the planner. | open |
| R5 | p-fel4zoytbn | No pause, yield, urgent or preempt logic anywhere (`keeper.rs`, `packages/supervision/rust/src/*`, lead and supervisor skills); "lane" exists only as a ceiling and `lane-freed`. | Proposal round 2: the supervisor never hands an urgent item to a busy lead; to take its lane it stops that lead through the phase 6 sleep with reason `yield` and a wait on the lane (`lane-freed`) instead of a time, then starts a separate lead on the urgent item. The worktree is safe the same way a sleeping lead's is (checkout door refusals, phase 6 hand-off f); on `lane-freed` the keeper starts the yielded lead again (phase 17 picks resume or fresh). No second pause mechanism. | proposal, not yet stable |
| R6 | p-dgs2lsfudr (tick half) | Tick armed only by `/loop 15m` inside the secretary's own session (`core/skills/fgos-secretary/SKILL.md:29-37`); no managed timer backs it. Relay record is a `fgos.coordination.question-relayed` metric written only when she relays (`SKILL.md:137-144`). | With Q1 = A this plan carries the event wake (moved phase 6 step 5), so the tick becomes the slow fallback. The cause of the silent generations still needs the secretary's transcripts (unconfined session); proposed `debt-ok`. | open, mark pending |
| R7 | p-i3wtdpfeyk (not a source row) | A confined `session stop` forwards only persona, name, reason (`apps/fgos/src/routing.rs:783-789`), dropping `--wake-at`, `--plan`, `--phase`. Every head is confined, so no head can sleep itself with a wake time today. | Out of this plan (non-goal). Phase 6 puts heads to sleep from the keeper, whose `HostStop` adapter (`apps/fgos/src/wiring/supervision.rs:958,1110`) runs in the watcher tick, not inside a confined head; so no step here needs a confined head to pass `--wake-at`. The row stays its own item. | decided round 2 |
| R9 | shared files | Moved phase 17 edits `src/session-host/head-start.mjs` and `test/session-host/head-start.test.mjs`, which running plan `261128-0942-session-type-submits-enter` phase 4 holds in its footprint (`plan.md:38-39,133`). Moved phase 12/13 are not moved, but 1125 phase 12/13 and R4 both edit `scripts/plan-contract-check.mjs`. | Planner orders phase 17 after 0942 lands; R4 edits the vocabulary file and the check in one phase. | note for planner |
| R8 | watcher live state | `core/config-standard/watcher.yaml:6` has `enabled: false`; the project config sets only `actions.session-idle`. Whether the watcher timer runs on fg-server / fg-server2 could not be checked from the confined shaper (no user bus). Every wake in R1 rides the watcher tick. | Host step for the planner: confirm with `fgos watcher status` (or doctor) on fg-server and fg-server2 from an unconfined executor; the live acceptance check fails anyway if it is off. | host step |

**Proposal for R2 (round 1, not settled).** Stop keeps one decision, made from OS state: the supervisor is alive *and*
its request socket is bound (in the bound-socket table the sweep already reads, `fgos_process::facts::bound_unix_socket_paths`)
→ today's request-and-wait. Supervisor alive but socket not bound, or a wait that times out → end the attempt through the
same `end-dead-attempt` op 0018 uses (it signals only that attempt's scope), never `stop-not-ended`. Socket-bound check
by table, never by connecting (a connect would take the gate, `runtime_dir.rs:150`). Risk: a socket judged unbound in the
instant of binding; mitigated by requiring the attempt to be older than its start window.

## 4. Quyết định đã chốt

| ID | Decision | Rounds held | Source |
|---|---|---|---|
| D1 | 1125 phases 6, 7, 17 move into this plan unchanged; 1125 keeps the rest and stays on Wait. | 2-3 | Owner, Q1 = A (`q-swo2q2gvol`, answered live, cancelled in store with that reason) |
| D2 | A sleep record whose `until` passed becomes actionable and starts a successor; `until-expired` alone is not a wake. | 1-3 | Shaper, from `keeper.rs:212-232` |
| D3 | Stop: supervisor alive and request socket bound -> request and wait; else or on timeout -> `end-dead-attempt`. | 1-3 | Shaper, from `head-stop.mjs:53-67,175-183`, `runtime_dir.rs:150-198` |
| D4 | Urgent yield is phase 6's sleep with reason `yield`, waiting on `lane-freed`. | 2-3 | Shaper; owner rule of 2026-11-21 in p-fel4zoytbn |
| D5 | `parked` is a phase status in the plan vocabulary, read by `supervisor plans`; restart skips all-parked plans. | 1-3 | p-6csvjy3oqv done-when; `plan-vocabulary.v1.json:3` |
| D6 | Acceptance criteria 1-8 `core`, 9-12 `debt-ok`. | 2-3 | Owner, Q2 = A (live) |
| D7 | A confined head passing `--wake-at` (p-i3wtdpfeyk) is not in this plan. | 2-3 | Shaper; keeper's `HostStop` runs in the watcher tick (`supervision.rs:958,1110`) |

## 5. Q&A log

- 2026-11-28 ~19:40 (+07), round 1, shaper. Scouted all seven rows against code (three read-only scouts, claims
  rechecked at `head-stop.mjs:53-67,175-183`, `runtime_dir.rs:152-198`, `keeper.rs:205-235`,
  `discussion-settled.query.json`, `261125-1125/plan.md:204-213`). Found R1's overlap with draft plan 261125-1125 and the
  missing start on `until-expired`. Asked Q1 `q-swo2q2gvol` (move / lift Wait / skip; recommended A, move). Recorded R2 proposal, R3 hypothesis, R7 and R8 as
  new points.

- 2026-11-28, round 2. Owner (live in shaper chat): "A, move phases 6, 7, 17 into this plan". Cancelled
  `q-swo2q2gvol` with that reason. Read 1125 phases 6 and 17 in full. Shaper decisions inside the goal: until-expired
  start joins phase 6; R7 out (keeper stops from the watcher tick); R5 reuses phase 6 sleep with reason `yield`; found
  R9 (head-start.mjs held by running plan 0942). Asked Q2 live: confirm the proposed core / debt-ok marks.

- 2026-11-28, round 3. Owner (live): "A, 1-8 core, 9-12 debt-ok". Authority located: session-host,
  supervision/scheduling-record.v1, supervision plan vocabulary; no declare needed. Minted D1-D7, wrote the hand-off,
  set `discussion: settled`.

## 6. Thiết kế đã chốt {#design}

Settled shape (D1-D7), written for a stranger.

**One rule for both halves.** A stop decides from OS state and ends through the existing end-attempt door. A wake
reads durable state on the existing watcher tick through the keeper and starts heads through the existing start door.
Nothing new runs in the background, and no in-session cron is the only path.

**Stop (R2).** `stopHeadSession` keeps one decision: supervisor alive (pid + start identity, as today) *and* its
request socket bound (the bound-socket table the orphan sweep already reads, never a connect) → request and wait;
otherwise, or when the wait times out, the `end-dead-attempt` op that plan 0018 added ends only that attempt's scope.
`stop-not-ended` is no longer an answer for a head the door can see. Diagnosis of *why* sockets go (R3: OOM proven, the
orphan sweep a code-read candidate) is a written report; a sweep fix follows only if the report proves it.

**Wake (R1, moved phases 6, 7, 17).** Phase 6: the keeper puts an idle head whose records all wait to sleep through
`HostStop` (`session stop --reason sleep --wake-at`); a record whose `until` has passed becomes actionable and falls
through to `Start` (the gap found in round 1); a sleeping lead's worktree is kept by the checkout door's refusals and
reused by name `<plan dir>-p<NN>`; a new owner question or mail makes the secretary's record actionable. Phase 7: a
settled discussion that no plan's `source` names is a standing planner record of the discussion source, so a lost
`discussion-settled` event no longer loses the planner. Phase 17: the woken head resumes its kept transcript when below
soft and same provider, else fresh with the handoff.

**Not a wake (R4).** A phase can be `parked` (reason, who lifts it) in the plan vocabulary; `supervisor plans` reports a
running plan whose remaining phases are all parked as parked, and the restart rule skips it.

**Urgent yield (R5).** The supervisor never hands an urgent item to a busy lead: it sleeps that lead with reason
`yield` and a wait on `lane-freed`, starts a separate lead on the urgent item, and the keeper restarts the yielded lead
when the lane frees.

```mermaid
flowchart LR
  subgraph Stop
    S[fgos session stop] --> J{supervisor alive AND request socket bound?}
    J -- yes --> W[request and wait]
    W -- closed --> E[ended]
    W -- timeout --> X[end-dead-attempt op]
    J -- no --> X
    X --> E
  end
  subgraph Wake [watcher tick -> keeper]
    R1[sleep record: until passed] --> A[record actionable]
    R2[settled discussion, no plan names it] --> A
    R3[new owner question or mail] --> A
    R4[yielded lead: lane-freed] --> A
    A --> ST[start door: resume or fresh, phase 17]
    P[remaining phases all parked] --> SK[skip restart, report parked]
  end
```

### Hand-off draft (superseded by the hand-off block at the top, marks confirmed D6)

- **Outcome:** no head waits on a person to be stopped or woken: `fgos session stop` ends any head it can see, and every
  timed sleep, settled discussion, new owner question and yielded lane wakes the right head on the next watcher tick.
- **Acceptance criteria (proposed marks):**
  1. `[core]` A head whose supervisor lives but whose request socket is unbound is ended by `fgos session stop`
     (`{stopped: true}`), and a stop whose wait times out ends through `end-dead-attempt`;
     `node --test test/session-host/head-stop.test.mjs`.
  2. `[core]` A sleep record past its `until` starts a successor on the next keeper run; a record not yet due starts
     nobody; `cargo test -p fgos-supervision --test keeper`.
  3. `[core]` A sleeping lead's committed-unlanded and uncommitted changes survive a land and cleanup and are its
     again on waking (`cargo test -p fgos --test sleeping_lead_worktree`).
  4. `[core]` A settled discussion whose event was dropped still yields one planner start on the next tick; landing a
     plan naming it closes the record (`--test discussion_source`).
  5. `[core]` A new owner question makes the secretary's record actionable within one watcher interval.
  6. `[core]` A running plan whose remaining phases are all parked, with no live lead, is reported parked and not
     offered for restart.
  7. `[core]` Live, on fg-server2: a lead slept with `--wake-at` two minutes ahead is woken by the watcher with no
     person acting; recorded in a report.
  8. `[core]` `npm test` and `cargo test --workspace` green.
  9. `[debt-ok]` Phase 17 resume of the kept transcript (fresh with handoff is the working fallback).
  10. `[debt-ok]` Written diagnosis of lost request sockets (needs an unconfined session).
  11. `[debt-ok]` Cause of the secretary's silent tick generations (the event wake of 5 makes the tick a fallback).
  12. `[debt-ok]` Urgent yield: an urgent item is never given to a busy lead; a yield sleeps it on `lane-freed` and the
      keeper restarts it.
- **Non-goals:** the rest of 1125 (webhook signal entry, tool player, plan contract, records port, lead in case); a
  confined head passing `--wake-at` (p-i3wtdpfeyk); re-attaching a supervisor to a running agent.

## 7. Danh mục hạng mục / task {#tasks}

### Stop ends a head whose socket is gone or whose loop is stuck {#task-stop-lost-socket}

Goal: R2, criterion 1. Footprint guess: `src/session-host/head-stop.mjs`, its test. Reuses 0018's `end-dead-attempt`.

### Diagnose lost request sockets {#task-socket-loss-diagnosis}

Goal: R3, criterion 10. Report only; a sweep fix is a follow-up row if proven. Needs an unconfined executor.

### Sleep and wake of players (moved 1125 phase 6, plus the until start) {#task-sleep-wake}

Goal: R1, criteria 2, 3, 5. Source text: `plans/261125-1125-orchestration-skeleton-players/phase-06-sleep-and-wake.md`.
Depends on task-wake-resume.

### Settled discussion as a standing planner record (moved 1125 phase 7) {#task-discussion-record}

Goal: R1, criterion 4. Source: `phase-07-handoff-records.md`. Depends on task-sleep-wake.

### Wake resumes or opens fresh (moved 1125 phase 17) {#task-wake-resume}

Goal: R1, criterion 9. Source: `phase-17-wake-resume.md`. After plan 0942 lands (R9).

### Parked phase status {#task-parked-phase}

Goal: R4, criterion 6. Footprint guess: `packages/supervision/contracts/plan-vocabulary.v1.json`,
`scripts/plan-contract-check.mjs`, `packages/supervision/rust/src/supervisor.rs`, `portfolio.rs`.

### Urgent item takes a lane by yield {#task-urgent-yield}

Goal: R5, criterion 12. Depends on task-sleep-wake.

### Live check and integration {#task-live}

Goal: criteria 7, 8, R8 (watcher running per machine).
