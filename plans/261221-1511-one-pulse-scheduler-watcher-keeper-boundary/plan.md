---
contract: plan-v1
title: "One pulse, one scheduler: watcher detects, keeper keeps, leftovers freed or reported before the disk floor"
status: draft
base: d37cf60fdc182ec93759616792d10217cbb2df28
blockedBy: []
footprint:
  - plans/261221-1511-one-pulse-scheduler-watcher-keeper-boundary/**
  - Cargo.toml
  - Cargo.lock
  - packages/scheduler/**
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/component-authority/model/doors/managed-timer.yaml
  - packages/execution/checkout/src/remove.rs
  - packages/execution/checkout/src/lib.rs
  - packages/execution/checkout/tests/checkout.rs
  - apps/fgos/Cargo.toml
  - apps/fgos/src/wiring/scheduler.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/presence.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/src/wiring/doctor/mailbox.rs
  - apps/fgos/src/wiring/doctor/identity.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/tests/scheduler_verbs.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/rust/src/catalog.rs
  - packages/supervision/rust/src/**
  - packages/supervision/rust/tests/**
  - packages/supervision/contracts/scheduling-record.v1.json
  - packages/distribution/rust/src/timer.rs
  - packages/distribution/rust/tests/goldens/managed-timer-units.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - core/config-standard/scheduler.yaml
  - core/config-schema/scheduler.schema.yaml
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - AGENTS.md
  - .fgos/instructions/**
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - docs/platform/scheduler/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/platform/system-overview/spec.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/reading-map.md
  - test/architecture.test.mjs
  - changelog.d/**
source:
  - plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md
  - p-doniwoyqn7
created: 2026-12-21
---

# One pulse, one scheduler: watcher detects, keeper keeps

Settled discussion: `plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md` (hand-off
block, decisions D1-D7 in §4, the design and placement table in §6, the task draft in §7). Bound row: `p-doniwoyqn7`.
Every choice below cites the decision it honors; none is reopened.

Facts checked on main at `d37cf60fdc` before writing (each phase file repeats the ones it needs):

- **One clock, three units.** `packages/distribution/rust/src/timer.rs` renders three per-project OS timers
  (`Schedule::{MailboxSync, AccountProbe, WatcherTick}`), each with its own switch and interval
  (`mailbox.crossMachine.enabled` + `eventStore.sync.intervalSec`; `dispatch.probeAccount.intervalSec`;
  `watcher.enabled` + `watcher.activeIntervalSec`). Their callers: `apps/fgos/src/wiring/doctor/mailbox.rs` (rows
  `mailbox-sync-timer`, `account-probe-timer`, `watcher-timer`, `stranded-timer-units`, check and fix),
  `apps/fgos/src/wiring/doctor/identity.rs:95` (presence timer check), `apps/fgos/src/wiring/uninstall.rs:754`
  (`Schedule::ALL`). The watcher unit must leave started processes running (`leaves_started_processes_running`),
  because a tick can start a supervisor head.
- **The tick acts.** `packages/supervision/rust/src/watcher.rs` `tick` publishes presence (`claims.heartbeat`), takes
  claims over (`claim_sweep` -> `claims.take_over`), wakes the supervisor (`wake`), stops a stuck head
  (`wake.stop_stuck`), starts a review and notifies (`run_action`). Then `apps/fgos/src/wiring/supervision.rs`
  `run_tick` calls `tend_on_tick` (`tend_heads`, `tend_tickets`, `tend_disk`, `tend_question_defaults`,
  `act_on_lead_turn_ended`) when `tick_needs_tending`; `run_wake` tends heads, disk and question defaults again but not
  tickets (D6 drift b).
- **Presence twice.** `apps/fgos/src/wiring/mailbox_sync.rs:74` and the tick both call
  `presence::heartbeat_if_due`.
- **Keeper time waits.** `packages/supervision/rust/src/keeper.rs` `wait_due` compares a record's `until` with the
  clock inside `decide`; lead `wakeAt` becomes such an `until` in `packages/supervision/rust/src/sources.rs`;
  `tend_question_defaults` applies defaults past their deadline; backlog `notBefore` (store-owned,
  `packages/work-item/contracts/backlog-item.schema.v2.json`, flag `--not-before` on `backlog set`) is read by no
  supervision code.
- **Branch delete exists once.** `apps/fgos/src/wiring/workflow_advance.rs:57` deletes a branch with the Git port's
  compare-and-swap `delete_ref(&repo, .., &name, &expected_oid, ..)` (`packages/git/rust/src/refs.rs:822`). `fgos
  worktree remove` (`apps/fgos/src/wiring/worktree.rs` `remove_delivered` -> `fgos_checkout::remove`,
  `packages/execution/checkout/src/remove.rs`) removes a checkout only.
- **Disk sweep is floor-gated.** `tend_disk` -> `sweep_candidates`, `sweep_check_checkouts`, `sweep_targets`,
  `sweep_worktrees`, plus `git_housekeeping::sweep_journal` (D6 drift a), all below the free-disk floor.
- **Authority.** `fgos coding authority locate` returns no row for a scheduler (best matches
  `event-store-maintain-policy`, `coding-pack`, unrelated). Watcher and keeper live under component `supervision`
  (`packages/component-authority/model/components.yaml:492`). The OS-timer door is `managed-timer`
  (`packages/component-authority/model/doors/managed-timer.yaml`).
- **Impact analysis.** `fgos dispatch decide --for impact-analysis` answers `in-process`, not stale: each phase runs
  `impact` upstream on every symbol it edits before editing (GitNexus rules in `AGENTS.md`).

## Outcome

One OS unit per project pulses one scheduler. The scheduler alone knows what is due when: it runs each due recurring
job (presence, mailbox sync, account probe, detect, keep, cleanup digest) in its own process under its own lock,
skips one still running, records each run, and raises one event for each one-off entry that falls due (a lead's
`wakeAt`, a question deadline, a record's `until`, a backlog row's `notBefore`). It does no job's work itself (D1, D2,
D7). The watcher only detects and raises events by stable id. The keeper decides and acts only through doors that
already exist, including every step that used to ride the tick, and it waits on events, never on time. The
supervisor is woken only for judgement. Delivered worktrees, closed-lane build directories and merged local branches
are freed while disk is still fine. Never-delivered work, unmerged and remote branches and leftover timer units are
reported once per id in one daily digest per machine, and nothing deletes them (D4). A released plan's live-proof
re-check is raised at its due instant and reaches its owner.

## Acceptance criteria

1. [core] One timer unit per project runs `fgos scheduler pulse`; `Schedule::MailboxSync`, `AccountProbe` and
   `WatcherTick` and their units are gone; `fgos doctor --fix` on an upgraded project removes the three old units of
   that project and installs the one unit; doctor checks the one unit in one row (`scheduler-timer`), and the rows
   `mailbox-sync-timer`, `account-probe-timer` and `watcher-timer` are removed from
   `packages/distribution/contracts/doctor-registry.v1.json`. Owning tests: the unit tests in
   `packages/distribution/rust/src/timer.rs`, the golden `packages/distribution/rust/tests/goldens/managed-timer-units.json`,
   and `apps/fgos/src/wiring/doctor/mailbox.rs` tests (phase 05).
2. [core] `fgos scheduler pulse` starts each due job of the job table in its own process under the job's own lock,
   skips (and records as skipped) a job whose previous run still holds its lock, records each run (start, end, exit,
   skipped), and runs no job's work in its own process; `fgos scheduler jobs` lists every job with its switch, its
   interval, its last run and its next due instant; the pulse reaches the scheduler through a `Pulse` port that a
   test drives with no OS timer (D7). Owning tests: `packages/scheduler/rust/tests/` (phase 01) and
   `apps/fgos/tests/scheduler_verbs.rs` (phase 04).
3. [core] `watcher::tick` holds no port that changes state other than raising events, its own tick state and the
   read-side views it already refreshes: `Wake`, `Review` start, `Notifier`, `stop_stuck`, `ClaimWatch::take_over`
   and `ClaimWatch::heartbeat` are gone from `watcher::Ports`; presence is published once per pulse by the presence
   job, and `mailbox_sync.rs` no longer publishes it. Owning test: `packages/supervision/rust/tests/watcher.rs`
   (phase 06).
4. [core] Claim takeover, supervisor wake, review start, notify, stuck-head stop, head tending (sleep, release
   rotation, login refresh, idle nudge), ticket closing, the disk sweep and question defaults run as keeper rules of
   `fgos keeper run`; a failed rule raises one keeper event and the next rule still runs; `run_tick`'s
   `tend_on_tick`, `tick_needs_tending`, `act_on_lead_turn_ended` and the tending calls in `run_wake` are deleted.
   Owning tests: `packages/supervision/rust/tests/keeper.rs` and `apps/fgos/tests/supervision_verbs.rs`
   (phases 06, 07).
5. [core] `keeper::decide` reads no clock to release a wait: `wait_due` is gone; a record's `until`, a lead's
   `wakeAt`, a question's default deadline and a backlog row's `notBefore` reach the keeper as one `due` event each,
   raised by the scheduler at or after the instant, once per stable id. Owning tests:
   `packages/supervision/rust/tests/keeper.rs`, `packages/scheduler/rust/tests/` (phase 08).
6. [core] With free disk above the floor, the keeper removes delivered worktrees through `fgos worktree remove
   --delivered-to <trunk> --discard-ignored` (same idle floor `max(3600 s, leafTtlDays)`), reaps closed-lane build
   directories through `fgos worktree targets --reap`, and deletes merged local branches through `fgos worktree
   remove`, extended to delete a local branch whose tip is contained in the trunk, with or without a checkout, through
   the Git port's compare-and-swap `delete_ref` (no process in it, no live claim on it); the shared build-directory
   trim stays floor- and budget-gated. Owning tests: `packages/execution/checkout/tests/checkout.rs` (phase 02),
   `packages/supervision/rust/tests/keeper.rs` (phase 09).
7. [core] Never-delivered worktrees (idle past `cleanup.ttlDays`, no live session in them, no running plan or open
   discussion naming the branch, no held claim), unmerged local branches, remote branches and leftover timer units
   are raised once per stable id and sent in one daily digest per machine to the secretary; nothing deletes them.
   Owning test: `packages/supervision/rust/tests/keeper.rs` (phase 09).
8. [core] A `[core][live-proof: <owner>]` follow-up row opened at a plan's close carries its due instant
   (`notBefore`) and its owner; at that instant the scheduler raises its `due` event and the keeper delivers it to the
   owner's mailbox. Owning test: `packages/supervision/rust/tests/keeper.rs` (phase 10).
9. [debt-ok] The job table is a contract (`packages/scheduler/contracts/job-table.v1.json`) that a project extends
   with its own rows in `.fgos/config.yaml`, documented in `docs/platform/scheduler/spec.md`; no project job is
   shipped (D3). Phases 01 and 11.
10. [core] `docs/platform/supervision/spec.md` §1/§1.2 rewritten to D1; `docs/platform/scheduler/spec.md` exists and
    the `scheduler` component row is declared (D5, `--approved-by discussion:ds-5o4n4rmclt#D5`); the drift of D6 is
    fixed (the sweep's `journal` step in the spec, `tend_tickets` on both paths as a keeper rule, the stale
    `cleanup.ttlDays` text rewritten); the supervision spec's decision history records that D1 supersedes
    ds-64l3h22msc D11 (D7); one `changelog.d/` fragment. Check: `fgos coding authority render --check`,
    `fgos doc locate` (phases 01, 11).

## Non-goals

- Retired head records under `.fgos/runtime/session-rotation` (discussion row 8).
- Deleting remote branches; they are reported only (D4).
- Shipping scheduled jobs of other projects or business workflows: the contract only (D3).
- A "run now" trigger between jobs; up to one pulse of lag is accepted (D2).
- Real-time cross-machine wake; deciding whether `fgosd` replaces the OS unit (D7, ds-64l3h22msc).
- Changing the supervisor skill on a guess: only where the phase 03 measure shows time spent on work a keeper rule
  now does (hand-off "Open points").
- Moving the host id on events: it stays in `packages/supervision/rust/src/queue.rs` (hand-off "Constraints").

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Scheduler: job table, one-off due entries, pulse port, per-job lock, run records | declare: component scheduler | new crate packages/scheduler/rust; stack=T3-event, hexagon=use-case, orchestration-ring=none, domain-scope=core; uses: packages/holder-lock/rust/src/lib.rs; approved by discussion:ds-5o4n4rmclt#D5 |
| Job table contract a project can extend | declare: contract scheduler-job-table-v1 | provider `scheduler`; file `packages/scheduler/contracts/job-table.v1.json` (D3) |
| `fgos scheduler pulse` and `fgos scheduler jobs` verbs, process/lock/event-store adapters, due sources | host-surface | at: apps/fgos/src/wiring/scheduler.rs; uses: packages/scheduler/rust/src/lib.rs, packages/supervision/rust/src/queue.rs |
| One pulse unit replaces three timers | managed-timer | survivor: `packages/distribution/rust/src/timer.rs` with one schedule; retired: `Schedule::MailboxSync`, `Schedule::AccountProbe`, `Schedule::WatcherTick` units and doctor rows `mailbox-sync-timer`, `account-probe-timer`, `watcher-timer` |
| Keeper rules (former tending, watcher actions, cleanup, digest, due delivery) and `fgos keeper run` | supervision | survivor: `keeper.rs` decisions run by the keeper job; retired: `tend_on_tick`, `tick_needs_tending`, `act_on_lead_turn_ended`, tending calls of `run_wake`, `watcher::run_action`/`wake`/`stop_stuck`, `ClaimWatch::take_over`/`heartbeat` in `watcher.rs` |
| Keeper waits on `due` events, not time | supervision/scheduling-record.v1 | survivor: the `until` field as data the scheduler reads; retired: `keeper::wait_due` |
| Presence published once per pulse | identity | survivor: `apps/fgos/src/wiring/presence.rs` `heartbeat_if_due` called by the presence job; retired: the calls in `mailbox_sync.rs` and the watcher tick |
| Merged local branch delete in `fgos worktree remove` | checkout-make-provision-remove | extends `fgos_checkout::remove` (`packages/execution/checkout/src/remove.rs`); survivor: the Git port's `delete_ref` with expected oid, the only branch-delete primitive (q-4vnchzgdew A) |
| Scheduler config keys | config | `core/config-standard/scheduler.yaml` + `core/config-schema/scheduler.schema.yaml`; jobs read their existing switch and interval keys, no copy |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 01 | [Scheduler component core](phase-01-scheduler-core.md) | - | Cargo.toml, Cargo.lock, packages/scheduler/**, packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, core/config-standard/scheduler.yaml, core/config-schema/scheduler.schema.yaml, docs/platform/scheduler/spec.md, docs/reading-map.md, docs/platform/system-overview/spec.md | 1 | draft |
| 02 | [Merged local branch delete in worktree remove](phase-02-merged-branch-delete.md) | - | packages/execution/checkout/src/remove.rs, packages/execution/checkout/src/lib.rs, packages/execution/checkout/tests/checkout.rs, apps/fgos/src/wiring/worktree.rs | 1 | draft |
| 03 | [Measure supervisor wake time per step](phase-03-supervisor-wake-measure.md) | - | plans/261221-1511-one-pulse-scheduler-watcher-keeper-boundary/reports/supervisor-wake-measure.md | 1 | draft |
| 04 | [Scheduler verbs and due entries](phase-04-scheduler-verbs.md) | 01 | apps/fgos/Cargo.toml, apps/fgos/src/wiring/scheduler.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/cli_projector.rs, apps/fgos/tests/scheduler_verbs.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/rust/src/catalog.rs | 2 | draft |
| 05 | [One pulse unit](phase-05-one-pulse-unit.md) | 04 | packages/distribution/rust/src/timer.rs, packages/distribution/rust/tests/goldens/managed-timer-units.json, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/doors/managed-timer.yaml, apps/fgos/src/wiring/doctor/mailbox.rs, apps/fgos/src/wiring/doctor/identity.rs, apps/fgos/src/wiring/uninstall.rs, test/architecture.test.mjs | 3 | draft |
| 06 | [Watcher detects only, keeper job](phase-06-watcher-detects-keeper-job.md) | 04 | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/watcher.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/mailbox_sync_child.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/rust/src/catalog.rs, core/config-standard/watcher.yaml, core/config-schema/watcher.schema.yaml | 3 | draft |
| 07 | [Tending steps as keeper rules](phase-07-tending-as-keeper-rules.md) | 06 | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs | 4 | draft |
| 08 | [Keeper waits on events, not time](phase-08-keeper-waits-on-events.md) | 07 | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/contracts/scheduling-record.v1.json, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/scheduler.rs, apps/fgos/tests/scheduler_verbs.rs | 5 | draft |
| 09 | [Cleanup rules and daily digest](phase-09-cleanup-and-digest.md) | 08, 02 | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/watcher.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml | 6 | draft |
| 10 | [Release re-check reaches its owner](phase-10-release-recheck.md) | 09 | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, core/instructions/ready-plan-runs-unattended.md, core/skills/fgos-lead/SKILL.md, core/skills/fgos-secretary/SKILL.md | 7 | draft |
| 11 | [Specs, docs, supervisor skill, changelog](phase-11-specs-and-docs.md) | 10, 05, 03 | docs/platform/supervision/spec.md, docs/platform/scheduler/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, core/skills/fgos-supervisor/SKILL.md, AGENTS.md, .fgos/instructions/**, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/** | 8 | draft |
| 12 | [Integration and closing gate](phase-12-integration.md) | 11 | plans/261221-1511-one-pulse-scheduler-watcher-keeper-boundary/reports/** | 9 | draft |

Phases 01, 02 and 03 run in parallel (new crate; checkout crate and the worktree verb; a read-only measure). Phase 05
(timer and doctor) runs beside phase 06 (watcher and keeper), both after the verbs of phase 04 exist. Phases 06-10
are serial: `apps/fgos/src/wiring/supervision.rs` (9000 lines) and `packages/supervision/rust/src/keeper.rs` are one
hot file set that each of them changes (one writer per hot file per wave). Phase 06 edits the command manifest after
phase 04, never beside it.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| declare the scheduler component (phase 01) | fgos coding authority declare --kind component --row packages/scheduler/authority-row.json --approved-by discussion:ds-5o4n4rmclt#D5 | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land one-pulse-scheduler-watcher-keeper-boundary/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. The new component was approved by the owner in the settled discussion (D5, declared with
`--approved-by discussion:ds-5o4n4rmclt#D5`); the merged-branch delete was answered by the owner (q-4vnchzgdew A,
D4); no locked law changes (D1 supersedes a discussion decision, ds-64l3h22msc D11, not a law; D7); no new trust
boundary: every free goes through an existing door, and the pulse unit runs the same host binary under the same
user manager as the three units it replaces.

### Split
One plan, split by owning component and by the hot file set `supervision.rs` + `keeper.rs`: the scheduler core, the
branch delete and the measure run first in parallel; the verbs follow; the timer change and the watcher/keeper split
run beside each other; the keeper work then goes one contract at a time with every caller moved and the old path
deleted (L10). No staged compatibility release: the old units are removed by the same doctor fix that installs the
new one, and the revert path is one revert of the plan's merge followed by `fgos doctor --fix`, which reinstalls the
three units from the reverted code.

## Owner questions

None. q-txuwxpfwpp ("may the keeper delete branches already merged into main, or only report them?") was filed by
the secretary before round 4; the owner had answered the same question with q-4vnchzgdew A in round 2 and approved
the hand-off (D4) at settle, so this plan does not wait on it. If an answer to q-txuwxpfwpp contradicts D4, only
phase 02 and the branch rule of phase 09 change.

## Risks and rollback

- **The pulse unit kills a head the keeper started.** The watcher unit had to leave started processes running
  (`leaves_started_processes_running`). Proof point at validating: phase 05 keeps that property on the one unit, and
  the scheduler starts each job detached (own process group) so a job's start of a head survives the pulse's exit.
- **A slow job delays the others.** D2 answer: own process, own lock, skip-if-running; a test in phase 01 holds one
  job's lock and shows the pulse still runs the others.
- **Lag from no-dependency jobs.** Up to one pulse (60 s) between a detection and the keeper's act (D2, accepted);
  today a watcher event's wake runs in the same tick. Measured in phase 12's report against the 16.8 min mean wake.
- **A keeper free removes wanted work.** Only delivered worktrees (the door proves tip on trunk, clean, idle, no
  process) and merged branches (tip contained in trunk, expected-oid delete, no process, no claim) are freed;
  never-delivered work is reported only (D4).
- **Old units left on a machine that never runs doctor.** They still call verbs that exist (`watcher tick`, `hook
  mailbox-sync`, `dispatch probe-account`); the detect job reports them as leftover timer units (criterion 7), and the
  watcher tick on an old unit becomes detect only, so no action runs twice.
- **Rollback.** Revert the plan's merge commit on main, then `fgos doctor --fix` reinstalls the three units and
  removes the pulse unit. Branches and worktrees already freed were delivered work (recoverable from trunk); run
  records and `due` events are additive and ignored by the old code.

## Outstanding questions

None.
