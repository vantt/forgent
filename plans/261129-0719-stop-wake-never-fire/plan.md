---
contract: plan-v1
title: "Session stop and wake that never fire: stop ends any head it can see, and every timed sleep, settled discussion, new owner question and yielded lane wakes the right head on the next watcher tick"
status: done
priority: P1
blockedBy: []
base: 9ec35a5f13e8166a8854ff11fd9786987e2454de
footprint:
  - plans/261129-0719-stop-wake-never-fire/**
  - src/session-host/head-stop.mjs
  - test/session-host/head-stop.test.mjs
  - packages/run-supervisor/rust/src/controller/scope.rs
  - apps/fgos/src/wiring/execution_routes.rs
  - src/session-host/head-start.mjs
  - test/session-host/head-start.test.mjs
  - src/runner/dispatch/confinement/authority-twin.mjs
  - src/runner/dispatch/provider-capacity.mjs
  - packages/execution/engine/src/transport_round/session_attempt.rs
  - packages/execution/engine/tests/transport_round.rs
  - apps/fgos/src/wiring/unit_run_host/session_attempt.rs
  - apps/fgos/src/wiring/unit_run_host/tests/session_attempt.rs
  - core/config-standard/runner.yaml
  - core/config-schema/runner.schema.yaml
  - packages/supervision/rust/src/keeper.rs
  - packages/supervision/rust/tests/keeper.rs
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/tests/sources.rs
  - packages/supervision/rust/src/discussion_source.rs
  - packages/supervision/rust/tests/discussion_source.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - core/watcher/definitions/discussion-settled.query.json
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/sleeping_lead_worktree.rs
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/runner/contracts/routing-handoff.md
  - changelog.d/261129-0719-stop-wake-never-fire.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - packages/execution/rust/src/runner_check.rs
  - packages/execution/contracts/accounts/credential-helpers.v1.json
  - packages/execution/contracts/executor-model.v1.json
  - test/runner/credential-store.test.mjs
  - core/skills/fgos-secretary/SKILL.md
  - src/cli/command-registry.mjs
  - packages/component-authority/model/**
  - apps/fgos/tests/git_recover_confirm_dead.rs
source:
  - plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md
  - p-nyhaakrsvz
  - p-tep6reiuef
  - p-6csvjy3oqv
  - p-xuazywhh56
  - p-fel4zoytbn
  - p-g6heszkdc7
  - p-dgs2lsfudr
  - plans/261125-1125-orchestration-skeleton-players/plan.md
created: 2026-11-29
lead: head:lead-forgent-261129-0719-stop-w-f7196
host: fg-server2-jdp2bv
---

# Session stop and wake that never fire

Written from the settled discussion `ds-aozqmqwk5h-stop-wake-never-fire` (D1-D7, §6 design). No locked decision is
reopened. Phases 2, 3 and 4 are phases 17, 6 and 7 of draft plan `261125-1125-orchestration-skeleton-players`, moved
here with their text unchanged (D1); that plan drops them in the same land and keeps its other phases on Wait.

## Outcome

No head waits on a person to be stopped or woken (product priority 2, wave 1 of the owner's 2026-11-28 order).
`fgos session stop` ends any head it can see: a live supervisor with a bound request socket is asked and waited for;
an unbound socket or a wait that times out ends the attempt through the existing `end-dead-attempt` op (D3). A slept
head is woken on the next watcher tick once its `until` passes (D2), with its worktree and unlanded work kept and its
transcript resumed when it can be (moved phases 6 and 17). A settled discussion with no plan is a standing planner
record, so a lost event no longer loses the planner (moved phase 7). A new owner question wakes the secretary. A plan
whose remaining phases are all `parked` is reported parked and not restarted (D5). An urgent plan takes a lane by
sleeping a lower-priority lead with reason `yield` (D4). Every wake rides the existing watcher tick and keeper, and
every start goes through the existing start door.

## Acceptance criteria

Marks by the owner (D6, live, 2026-11-28).

1. [core] A head whose supervisor lives but whose request socket is unbound is ended by `fgos session stop`
   (`{stopped: true}`), and a stop whose wait times out ends through `end-dead-attempt`:
   `node --test test/session-host/head-stop.test.mjs` (phase 1).
2. [core] A sleep record past its `until` starts a successor on the next keeper run; one not yet due starts nobody:
   `cargo test -p fgos-supervision --test keeper` (phase 3).
3. [core] A sleeping lead's committed-unlanded and uncommitted changes survive a land and cleanup and are its again
   on waking: `cargo test -p fgos --test sleeping_lead_worktree` (phase 3).
4. [core] A settled discussion whose event was dropped still yields one planner start on the next tick; landing a
   plan naming it closes the record: `cargo test -p fgos-supervision --test discussion_source` (phase 4).
5. [core] A new owner question makes the secretary's record actionable within one watcher interval:
   `cargo test -p fgos-supervision --test sources --test keeper` (phase 3, amendment A2).
6. [core] A running plan whose remaining phases are all parked, with no live lead, is reported parked (reason, who
   lifts it) and not offered for restart: `cargo test -p fgos-supervision --test portfolio --test sources` (phase 5).
7. [core] Live, on fg-server2: a lead slept with `--wake-at` two minutes ahead is woken by the watcher with no
   person acting; recorded in `reports/live-wake-check.md` (phase 9).
8. [core] `npm test` and `cargo test --workspace` green, through `fgos release check --worktree <path>` (phase 8).
9. [debt-ok] Resume of the kept transcript; fresh with the handoff is the working fallback:
   `node --test test/session-host/head-start.test.mjs` (phase 2).
10. [debt-ok] Written diagnosis of lost request sockets (OOM proven; orphan sweep and stuck loop confirmed or ruled
    out): `reports/diagnosis-socket-loss-and-secretary-tick.md` (phase 7).
11. [debt-ok] Cause of the secretary's silent tick generations and the missing relay records: same report (phase 7).
12. [debt-ok] Urgent yield: an urgent item is never given to a busy lead; a yield sleeps it on `lane-freed` and the
    keeper restarts it: `cargo test -p fgos-supervision --test wake` (phase 6).

## Non-goals

- The rest of plan `261125-1125` (signal entry, tool player, plan contract wave, records read port, lead in case).
- A confined head passing `--wake-at` (p-i3wtdpfeyk, its own row; D7).
- Re-attaching a supervisor to a running agent.
- A fix of the orphan sweep or of the secretary's tick, unless phase 7 proves the cause; then a follow-up row.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `end-dead-attempt` also ends an attempt whose live supervisor's request socket is unbound, or whose stop wait expired; the op re-proves the cause | `run-supervisor`, `session-host` | survivor: the `end-dead-attempt` op; retired: the `stop-not-ended` answer for a head the door can see (`src/session-host/head-stop.mjs`). No new stop path (D3). |
| A passed `until` makes a record actionable and starts a successor | `supervision/scheduling-record.v1`, `supervision` | survivor: the keeper's `Start`; retired: the consumer-less `until-expired` raise in `packages/supervision/rust/src/keeper.rs` (D2). |
| Keeper sleep of idle heads; `watcher.conversationSleepMaxSec`, `watcher.conversationPersonas` | `supervision`, `config` | Moved phase 6; defaults only in `core/config-standard/watcher.yaml`. |
| `questions` scheduling source: an unseen owner question makes the secretary's record actionable | `supervision/scheduling-record.v1`, `questions` | Facts through the question store's and mailbox's doors, never their files. |
| A settled discussion with no plan is a standing planner record | `supervision/scheduling-record.v1` | survivor: the keeper start; retired: the supervisor wake path for settled discussions (moved phase 7, L10). |
| Wake resume of a kept transcript, `credentialStore.resumeArgs` | `session-host`, `execution-core`, `config` | Moved phase 17. |
| Phase status `parked` with reason and lifter | `supervision/plan-vocabulary.v1`, `supervision` | `phaseStatuses` in the same vocabulary file; no new store (D5). |
| Urgent yield: admission sleeps a lower-priority lead with reason `yield`, waiting on `lane-freed` | `admission`, `supervision` | Reuses phase 3's sleep (D4); no second pause mechanism. |

## Decided here

| Point | Decision | Why |
|---|---|---|
| Where D3's new causes are decided | Inside the `end-dead-attempt` op, which re-proves `request-socket-unbound` (bound-socket table, attempt older than its start window) or `stop-wait-expired` (`cancel-requested.json` older than the wait) before signalling; the stop door only names the cause. | The op today refuses `supervisor-alive` (`packages/run-supervisor/rust/src/controller/scope.rs`); one authority decides what may be ended, and a caller's claim is never evidence. Stopping the attempt's scope ends the live supervisor with it. |
| `until-expired` raise | Removed in the same change as the passed-`until` start. | L10: the start replaces it; no reader of its own. |
| Secretary wake source | A `questions` scheduling source beside `plans` and `workflow-cases`. | Moved phase 6 step 5 asks for exactly this widening when the question store is not yet a keeper source; it is not (`core/config-standard/watcher.yaml` `schedulingSources`). |
| Where `parked`'s reason and lifter live | One `Parked: <reason>; lifts: <who>` line under the phase file's H1, read by `portfolio.rs` and checked by the contract check. | D5 forbids a new store; the phase file is already the plan's record of that phase. |
| What "urgent" means for the yield | Plan priority `P0`, held `held-no-lane` by admission. | The only priority signal admission already reads; no new field. |
| Watcher timer check per machine (R8) | Proven on fg-server2 by phase 9; fg-server is not in any criterion. | Every wake rides the tick, and criterion 7 fails if it is off; a separate check on fg-server proves nothing this plan delivers. |
| Order after plan 0942 (R9) | Dropped: `261128-0942-session-type-submits-enter` is `done`, so phase 2 starts in wave 1. | Read on 2026-11-29 from its plan.md. |

## Prior art (reused, and what was missing)

- Reused: the `end-dead-attempt` op and its bounds (plan `261127-0018-dead-supervisor-head-stop`); the bound-socket
  table `fgos_process::facts::bound_unix_socket_paths` the orphan sweep already reads; the keeper, its sources and
  `HostStop` (plan `261122-0056-orchestration-skeleton`, done); the sleep fields and `sleep` handoff in
  `head-stop.mjs`; the checkout door's refusals; the plan vocabulary file; admission's `held-no-lane` and the
  `lane-freed` kind.
- Moved, not rewritten: 1125 phases 6, 7 and 17 with their decisions (OS-D18, OS-D19, D1-D3 of `ds-6psli4i4xl`).
- Missing (built here): stop for a live supervisor with a lost socket or a stuck loop; a start on a passed `until`; a
  keeper source for owner questions; a standing discussion record; `parked`; the yield.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Stop ends a head whose request socket is gone or whose stop wait timed out](phase-01-stop-lost-socket.md) | - | src/session-host/head-stop.mjs, test/session-host/head-stop.test.mjs, packages/run-supervisor/rust/src/controller/scope.rs, apps/fgos/src/wiring/execution_routes.rs | 1 | done |
| 2 | [Wake resumes the kept transcript or opens fresh with the handoff](phase-02-wake-resume.md) | - | src/session-host/head-start.mjs, src/runner/dispatch/confinement/authority-twin.mjs, src/runner/dispatch/provider-capacity.mjs, packages/execution/engine/src/transport_round/session_attempt.rs, packages/execution/engine/tests/transport_round.rs, apps/fgos/src/wiring/unit_run_host/session_attempt.rs, apps/fgos/src/wiring/unit_run_host/tests/session_attempt.rs, core/config-standard/runner.yaml, core/config-schema/runner.schema.yaml, test/session-host/head-start.test.mjs, `packages/execution/rust/src/runner_check.rs`, `packages/execution/contracts/accounts/credential-helpers.v1.json`, `packages/execution/contracts/executor-model.v1.json`, `test/runner/credential-store.test.mjs` | 1 | done |
| 5 | [Parked phase status; no restart for an all-parked plan](phase-05-parked-phase.md) | - | packages/supervision/contracts/plan-vocabulary.v1.json, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/sources.rs, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, core/skills/_shared/plan-contract.md, core/skills/fgos-lead/SKILL.md, core/skills/fgos-supervisor/SKILL.md, apps/fgos/src/wiring/supervision.rs | 1 | done |
| 7 | [Written diagnoses: lost request sockets, secretary's silent ticks](phase-07-diagnoses.md) | - | plans/261129-0719-stop-wake-never-fire/reports/diagnosis-socket-loss-and-secretary-tick.md | 1 | done |
| 3 | [Sleep and wake of players, with the passed-until start and the secretary's source](phase-03-sleep-and-wake.md) | 2, 5 | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/sources.rs, core/config-standard/watcher.yaml, core/config-schema/watcher.schema.yaml, apps/fgos/src/wiring/supervision.rs, core/skills/fgos-lead/SKILL.md, apps/fgos/tests/sleeping_lead_worktree.rs | 2 | done |
| 4 | [Handoff as close one record, open the next; standing discussion record](phase-04-handoff-records.md) | 3 | packages/supervision/rust/src/sources.rs, packages/supervision/rust/src/discussion_source.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/rust/tests/discussion_source.rs, core/watcher/definitions/discussion-settled.query.json, core/skills/fgos-supervisor/SKILL.md, apps/fgos/src/wiring/supervision.rs, `core/config-standard/watcher.yaml`, `packages/supervision/rust/src/wake.rs`, `core/skills/fgos-secretary/SKILL.md` | 3 | done |
| 6 | [An urgent plan takes a lane by yield](phase-06-urgent-yield.md) | 1, 3, 4 | packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/sources.rs, src/session-host/head-stop.mjs, test/session-host/head-stop.test.mjs, apps/fgos/src/wiring/supervision.rs, core/skills/fgos-supervisor/SKILL.md, `src/session-host/head-start.mjs`, `src/cli/command-registry.mjs` | 4 | done |
| 8 | [Integration](phase-08-integration.md) | 1, 2, 3, 4, 5, 6, 7 | docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/questions/spec.md, docs/platform/runner/contracts/routing-handoff.md, changelog.d/261129-0719-stop-wake-never-fire.md, .agents/skills/, plugins/fgOS/skills/, .claude/skills/, plans/261129-0719-stop-wake-never-fire/plan.md, `core/skills/fgos-supervisor/SKILL.md`, `packages/component-authority/model/**`, `apps/fgos/tests/git_recover_confirm_dead.rs`, `core/config-standard/watcher.yaml` | 5 | done |
| 9 | [Live check on fg-server2](phase-09-live-check.md) | 8 | plans/261129-0719-stop-wake-never-fire/reports/live-wake-check.md | 6 | done |

Phase 9 is done: the live check passed (`reports/live-wake-check.md`). Closing report:
`reports/lead-261130-2042-stop-wake-closing.md` (criterion 8 red on main from plan 0940's test, named there). Phase 3
depends on phase 5 only through the shared `sources.rs` and `fgos-lead/SKILL.md`, which forces the order.

Hot files and their single writer per wave: `packages/supervision/rust/src/sources.rs` and its test (waves 1, 2, 3, 4:
phases 5, 3, 4, 6), `apps/fgos/src/wiring/supervision.rs` (waves 2, 3, 4: phases 3, 4, 6),
`core/skills/fgos-supervisor/SKILL.md` (waves 1, 3, 4: phases 5, 4, 6), `core/skills/fgos-lead/SKILL.md` (waves 1, 2:
phases 5, 3), `packages/supervision/rust/src/keeper.rs` (waves 2, 4: phases 3, 6), `src/session-host/head-stop.mjs`
(waves 1, 4: phases 1, 6). Generated skill surfaces are regenerated once, by `npm run build:skills` in phase 8; specs
and the changelog fragment are written only in phase 8.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 8) | fgos release check --worktree <path> | lead |
| release and activate the landed change on fg-server2 (phase 8 to 9) | fgos release run | supervisor |
| confirm the watcher timer runs on fg-server2 (phase 9) | fgos watcher status --json | supervisor |
| sleep a lead with a wake time two minutes ahead, from an unconfined shell (phase 9) | fgos session stop lead --name <head> --reason sleep --wake-at <now+2m> --plan <dir> --phase <NN> | owner |
| read the woken head after its wake time (phase 9) | fgos session list --json | supervisor |

`fgos release check` answers `allow` for the lead and `fgos release run` for the supervisor
(`packages/session-host/contracts/head-permissions.v1.json`). `fgos watcher status` and `fgos session list` have no
supervisor row, so they answer `ask`: the table files one owner question with the argv when sent, its normal path.
The `session stop ... --wake-at` row is the one step no head can run: a confined stop forwards only persona, name
and reason (`apps/fgos/src/routing.rs`), and fixing that is row p-i3wtdpfeyk, a non-goal (D7). It is in the batch
below.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Phase 9's sleep command, and the OS evidence for phase 7 (kernel log of 2026-11-26, `$XDG_RUNTIME_DIR/fgos` listing, the secretary's transcripts), need an unconfined shell on fg-server2; no head can run them. | q-s3a3jmspt4 (answered 2026-11-30: A, the owner runs the sleep command and the OS reads from an unconfined shell) |

### Split
Parallel by file boundary: four independent phases in wave 1, then the keeper chain (sleep and wake, discussion
record, yield) serial because they share `sources.rs`, `keeper.rs` and the supervision wiring; one integration phase
and one live check. Each phase lands as its own commit and the reverse path is reverting those commits, so no staged
releases or compatibility shims are planned; the live check runs once on the released whole.

## Owner questions

- `q-s3a3jmspt4` — answered 2026-11-30, option A: when phase 9 reaches its sleep step, the owner runs the one
  `fgos session stop ... --wake-at` command from an unconfined shell on fg-server2, and, if they can, the three OS reads
  for phase 7. Criterion 7 stays `[core]`.
- `q-qmblh7m64m` — run 2026-11-30 by the supervisor for the owner: sleep at 13:37:30Z, woken by the watcher at
  13:40:39Z; `fgos watcher status` does not exist.

## Risks and rollback

- Stop ends a healthy head: the op could judge a socket unbound in the instant of binding. Proof point: phase 1's op
  test with an attempt inside its start window refuses; the table is read, never probed by connect.
- A slept lead's work is lost if a remover skips the checkout door. Proof point: phase 3's `sleeping_lead_worktree`
  drives a real land and cleanup against a slept lead's dirty and undelivered worktree.
- A resume replays a transcript the new account refuses. Phase 2 falls back to fresh with the handoff in the same
  start (`resume-refused`); criterion 9 is `debt-ok`.
- A passed-`until` start loops if the successor sleeps again at once: the keeper's round cap (`max_rounds`) and the
  past-decision check bound it; phase 3's keeper test covers one start per passed `until`.
- A yield ping-pong between two leads: one yield per tick, only for `P0` over lower priority; phase 6's test proves
  no yield when the held plan is not `P0`.
- Rollback: revert the phase commits in reverse wave order; nothing migrates data. A plan that used `parked` must
  first set the row back before phase 5 is reverted.
