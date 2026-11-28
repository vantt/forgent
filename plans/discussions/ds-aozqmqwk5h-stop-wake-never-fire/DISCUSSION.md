---
id: ds-aozqmqwk5h
title: "Session stop and wake that never fire"
status: open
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

discussion: open

# Session stop and wake that never fire

## Why open

Owner order (2026-11-28 16:30, priority report `plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md`,
wave 1 item 4): this item is blocked because a planner head binds only to an existing discussion. Shape it to a settled
hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then raise it settled. Facts are
in the source backlog rows. Seven rows, one plan. The release chain p-755psfxpmh (wave 1 item 5) needs this.

## 1. Trạng thái hiện tại

Round 1 (2026-11-28, shaper head `stop-wake-never-fire`). The seven source rows were scouted against current code
(evidence in §2 and §3). Three findings shape everything:

- **Already partly fixed by landed plans.** `261127-0016` (run supervisor in its own systemd scope, `session-gone` on a
  dead supervisor) and `261127-0018` (`session stop` ends a head whose supervisor is dead) cover the OOM cause and the
  dead-supervisor case of rows p-tep6reiuef and p-nyhaakrsvz. What remains there is the case *supervisor alive, socket
  gone or loop stuck*.
- **Three rows already have an owner in a draft plan on Wait.** Plan `261125-1125-orchestration-skeleton-players`
  (draft; listed under "Wait" in the 16:30 report, no reason written) owns phase 6 (sleep and wake of players, sleeping
  lead keeps its worktree, secretary woken on new owner input), phase 7 (settled discussion -> planner record from the
  keeper) and phase 17 (wake resumes the session). These are rows p-g6heszkdc7, p-xuazywhh56 and the event half of
  p-dgs2lsfudr. Building them here beside 1125 breaks L10.
- **The wake really never fires today.** `session stop --reason sleep --wake-at` writes `wakeAt`
  (`src/session-host/head-stop.mjs:116-171`) and the keeper raises `until-expired` once
  (`packages/supervision/rust/src/keeper.rs:212-232`), but nothing starts a head from it: no watcher definition, no
  supervisor skill line, and the keeper branch never falls through to `Start`. 1125 phase 6 step 3 assumes it does.

Open: Q1 (`q-swo2q2gvol`, §3 row R1) — move 1125 phases 6, 7, 17 into this plan, lift the Wait on 1125, or skip those rows.
Shaping of the four rows 1125 does not own (R2-R5) goes on meanwhile.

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
| R1 | p-g6heszkdc7, p-xuazywhh56, p-dgs2lsfudr (event half) | Owned by draft plan 261125-1125 phases 6, 7, 17 (`plans/261125-1125-orchestration-skeleton-players/plan.md:207-212`). `wakeAt` written (`head-stop.mjs:116-171`), read back as `waitingOn.until` (`packages/supervision/rust/src/sources.rs:31-40`), `until-expired` raised (`keeper.rs:212-232`) but nothing starts a head. `discussion-settled.query.json` is a one-shot flip, no standing form like `plan-ready-waiting`. Nothing wakes the secretary on `questions.asked`; `question-answered` wakes only the asker (`supervisor.rs:188-205`). | Who builds it: Q1. Whichever plan does must add the missing start on `until-expired`. | open — Q1 `q-swo2q2gvol` |
| R2 | p-nyhaakrsvz | Dead-supervisor branch landed (`head-stop.mjs:175`, `defaultSupervisorAlive` `:53-67`, pid + start identity only). The request socket `<16hex>.sock` under `$XDG_RUNTIME_DIR/fgos` is served inside the supervisor's `tick()` (`packages/run-supervisor/rust/src/supervise/terminal.rs:800-818`). With the supervisor alive but the socket gone or the loop stuck, stop writes `cancel-requested.json`, nobody reads it, and stop ends `stop-not-ended` (`head-stop.mjs:183`). | Stop must decide from the socket's real state too, and end such a head through the existing end-attempt door. | proposal below, not yet stable |
| R3 | p-tep6reiuef | One cause proven: kernel OOM kills of the watcher cgroup on 2026-11-26 17:00-19:37 took down several heads' supervisors (`plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md:80-88`); fixed by 0016. The ds-que32ftgg6 shaper's loss (2026-11-26 evening) falls in that window but is not tied to it by evidence. Candidate second cause, from code only: the orphan sweep `remove_orphan_attempt_sockets` (`packages/run-supervisor/rust/src/controller/runtime_dir.rs:152-198`, called from every `fgos run` via `unit_run/machine_reads.rs:21`) unlinks any `<16hex>.sock` not in `/proc/net/unix`; the request socket has that name shape. Confined heads see `/run/user/1000/fgos` read-only, so only unconfined callers can sweep. | Written diagnosis: was 2026-11-26 all OOM; can the sweep or a stuck loop remove a live socket; which heads. Fix only after cause. | open |
| R4 | p-6csvjy3oqv | Plan and phase statuses share one list `draft, ready, running, done, withdrawn` (`packages/supervision/contracts/plan-vocabulary.v1.json:3`); `scripts/plan-contract-check.mjs:195` refuses others. `leadLive` comes from identity only (`supervisor.rs:133-143`). A park exists only as an event and skill prose (`core/skills/fgos-lead/SKILL.md:20`, `fgos-supervisor/SKILL.md:62-65`). | A `parked` phase status (reason, who lifts it) read by `supervisor plans`, so restart skips a plan whose remaining phases are all parked. Note: 1125 phase 12/13 also edit `plan-contract-check.mjs` — shared-file collision for the planner. | open |
| R5 | p-fel4zoytbn | No pause, yield, urgent or preempt logic anywhere (`keeper.rs`, `packages/supervision/rust/src/*`, lead and supervisor skills); "lane" exists only as a ceiling and `lane-freed`. | Whole mechanism: pause request to a busy lead, safe pause mid-phase (worktree, unlanded work), yield record, resume. Overlaps R1's sleep record (a paused lead is a sleeping lead with a reason). | open |
| R6 | p-dgs2lsfudr (tick half) | Tick armed only by `/loop 15m` inside the secretary's own session (`core/skills/fgos-secretary/SKILL.md:29-37`); no managed timer backs it. Relay record is a `fgos.coordination.question-relayed` metric written only when she relays (`SKILL.md:137-144`). | Cause of the silent generations needs the secretary's transcripts (unconfined). If R1 lands the event wake (1125 phase 6 step 5), the tick stops being the only path. | open |
| R7 | p-i3wtdpfeyk (not a source row) | A confined `session stop` forwards only persona, name, reason (`apps/fgos/src/routing.rs:783-789`), dropping `--wake-at`, `--plan`, `--phase`. Every head is confined, so no head can sleep itself with a wake time today. | Probably belongs in this plan: without it R1's sleep cannot be written by the sleeping head. To confirm next round. | open |
| R8 | watcher live state | `core/config-standard/watcher.yaml:6` has `enabled: false`; the project config sets only `actions.session-idle`. Whether the watcher timer runs on fg-server / fg-server2 could not be checked from the confined shaper (no user bus). Every wake in R1 rides the watcher tick. | Confirm live; if off on a machine, every "wake" here is moot there. | open — fact to check |

**Proposal for R2 (round 1, not settled).** Stop keeps one decision, made from OS state: the supervisor is alive *and*
its request socket is bound (in the bound-socket table the sweep already reads, `fgos_process::facts::bound_unix_socket_paths`)
→ today's request-and-wait. Supervisor alive but socket not bound, or a wait that times out → end the attempt through the
same `end-dead-attempt` op 0018 uses (it signals only that attempt's scope), never `stop-not-ended`. Socket-bound check
by table, never by connecting (a connect would take the gate, `runtime_dir.rs:150`). Risk: a socket judged unbound in the
instant of binding; mitigated by requiring the attempt to be older than its start window.

## 4. Quyết định đã chốt

| ID | Decision | Rounds held | Source |
|---|---|---|---|

None yet: no point has held across more than one round.

## 5. Q&A log

- 2026-11-28 ~19:40 (+07), round 1, shaper. Scouted all seven rows against code (three read-only scouts, claims
  rechecked at `head-stop.mjs:53-67,175-183`, `runtime_dir.rs:152-198`, `keeper.rs:205-235`,
  `discussion-settled.query.json`, `261125-1125/plan.md:204-213`). Found R1's overlap with draft plan 261125-1125 and the
  missing start on `until-expired`. Asked Q1 `q-swo2q2gvol` (move / lift Wait / skip; recommended A, move). Recorded R2 proposal, R3 hypothesis, R7 and R8 as
  new points.

## 6. Thiết kế đã chốt {#design}

Not yet settled. Working shape after round 1, for orientation only:

```mermaid
flowchart LR
  subgraph Stop
    S[fgos session stop] --> J{supervisor alive AND socket bound?}
    J -- yes --> W[request and wait]
    W -- closed --> E[ended]
    W -- timeout --> X[end-dead-attempt op]
    J -- no --> X
    X --> E
  end
  subgraph Wake
    R[durable record: sleep wakeAt / settled discussion / parked phase / owner question] --> T[watcher tick -> keeper]
    T -- due or actionable --> ST[start door: fresh head]
    T -- parked --> SK[skip, report parked]
  end
```

Every wake reads durable state on the existing watcher/keeper tick (no new process, no in-session cron as the only
path); every stop decides from OS state and ends through the existing end-attempt door.

## 7. Danh mục hạng mục / task {#tasks}

Draft candidates, to firm up once Q1 is answered.

### Stop ends a head whose socket is gone or whose loop is stuck {#task-stop-lost-socket}

Goal: R2. D-IDs: none yet. Verify draft: `node --test test/session-host/head-stop.test.mjs` with a fixture whose
supervisor lives and whose request socket is removed -> `{stopped: true}`.

### Diagnose lost request sockets {#task-socket-loss-diagnosis}

Goal: R3, written report naming the cause with evidence before any fix; needs an unconfined session for logs and
`journalctl`. Sibling of task-stop-lost-socket (the stop fix is needed whatever the cause).

### Parked phase status {#task-parked-phase}

Goal: R4. Verify draft: one owning test — a running plan whose remaining phases are parked and with no live lead is not
offered for restart.

### Urgent item takes a lane by pause and yield {#task-urgent-yield}

Goal: R5. Design open; likely reuses R1's sleep record with reason `yield`.

### Sleep, timed wake, settled-discussion planner, secretary wake {#task-wake}

Goal: R1 (+ R7). Owner: depends on Q1.
