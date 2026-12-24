---
contract: plan-v1
title: "Free agent slots per machine: one seat pool for every project, a level that follows disk pressure, and a published free count"
status: running
blockedBy: []
footprint:
  - plans/261222-1321-free-agent-slots-per-machine/**
  - packages/run-supervisor/rust/src/lanes.rs
  - packages/run-supervisor/rust/src/machine_capacity.rs
  - packages/run-supervisor/rust/src/lib.rs
  - packages/run-supervisor/rust/src/supervise.rs
  - packages/run-supervisor/rust/src/adopt.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/rust/tests/lanes.rs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - packages/run-supervisor/rust/tests/adopt_matrix.rs
  - packages/run-supervisor/contracts/envelope.v3.json
  - packages/run-supervisor/contracts/controller/launch.v1.json
  - packages/execution/engine/src/assignment_runner/seat.rs
  - packages/execution/engine/src/transport_round/session_attempt.rs
  - packages/execution/engine/tests/assignment_runner.rs
  - packages/execution/contracts/assignment-runner/lanes.v1.json
  - apps/fgos/src/wiring/unit_run_host/session_attempt.rs
  - apps/fgos/src/wiring/unit_run_host/tests/terminal.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - docs/platform/holder-lock/spec.md
  - docs/platform/run-supervisor/spec.md
  - packages/process/rust/src/facts.rs
  - packages/process/rust/src/platform/linux.rs
  - packages/component-authority/model/doors/process-facts-proc.yaml
  - docs/platform/process/spec.md
  - packages/supervision/rust/src/machine_level.rs
  - packages/supervision/rust/src/lib.rs
  - packages/supervision/rust/tests/machine_level.rs
  - packages/supervision/rust/tests/all.rs
  - packages/identity/rust/src/presence.rs
  - packages/identity/rust/src/provider.rs
  - packages/identity/rust/tests/presence.rs
  - apps/fgos/src/wiring/presence.rs
  - apps/fgos/tests/backlog_door.rs
  - docs/platform/identity/spec.md
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/src/keeper.rs
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/tests/keeper.rs
  - packages/supervision/rust/tests/sources.rs
  - packages/supervision/rust/tests/standing_order_source.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/watcher.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/scheduler.rs
  - apps/fgos/src/wiring/doctor/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/scheduler_verbs.rs
  - core/config-standard/workerSlots.yaml
  - core/config-schema/workerSlots.schema.yaml
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - core/config-standard/scheduler.yaml
  - core/config-schema/scheduler.schema.yaml
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/knowledge/fgos-slots-cli-verb-output-shape-and-the-worker-slot-ceiling/fgos-slots-verb-output-fields.md
  - docs/platform/supervision/spec.md
  - docs/platform/scheduler/spec.md
  - domains/coding/rust/Cargo.toml
  - Cargo.lock
  - domains/coding/rust/src/test/run.rs
  - domains/coding/rust/tests/test_run.rs
  - changelog.d/261222-1321-agent-seats-shared-by-every-project.md
  - changelog.d/261222-1321-hints-count-free-lead-seats.md
  - changelog.d/261222-1321-test-runs-record-pressure.md
  - packages/holder-lock/rust/src/port.rs
  - packages/holder-lock/rust/tests/multiprocess.rs
  - apps/fgos/src/wiring/head_session/start.rs
  - apps/fgos/src/wiring/head_session/rotate.rs
  - apps/fgos/src/wiring/head_session/vectors.rs
  - packages/session-host/contracts/head-session-refusals.v1.json
  - apps/fgos/src/wiring/doctor/mod.rs
  - packages/supervision/rust/src/keep.rs
  - domains/coding/rust/src/cli.rs
  - packages/execution/engine/src/confinement/policy/resolver.rs
  - packages/execution/engine/tests/confinement_policy.rs
  - docs/platform/agent-confinement/spec.md
  - packages/run-supervisor/rust/tests/machine_capacity.rs
  - packages/run-supervisor/rust/tests/all.rs
  - packages/execution/engine/src/assignment_runner/execute.rs
  - packages/execution/engine/tests/transport_round.rs
  - packages/execution/contracts/execution-routes/execution-routes.v1.json
  - packages/execution/contracts/confinement-policy/resources.v1.json
  - packages/git/contracts/mutation-census.v1.json
source:
  - plans/discussions/ds-wp7ibx6xtx-free-lead-slots-trusted-capacity/DISCUSSION.md
  - p-ylxxt3ehx3
  - p-vetmecol6r
lead: head:lead-forgent-261222-1321-free-a-c802f
host: fg-server-sqs7es
base: 6c0ac6e85f042bdcdeb8dc16fef8c78947c38a8c
created: 2026-12-22
---

# Free agent slots per machine

Settled discussion: `plans/discussions/ds-wp7ibx6xtx-free-lead-slots-trusted-capacity/DISCUSSION.md` (hand-off block,
decisions D1-D6 in §4, design §6, tasks §7). Below, "D1".."D6" and "Q1".."Q12" are that file's. None is reopened.
Where §3 and §6 of the discussion differ, §6 (the settled design) wins, except for the amendments below.

## Owner amendments

The owner answered four questions in the planner's chat on 2026-12-22 13:43 (+07): "A A B A". They are recorded in the
question store under the id in "Owner questions".

1. **The lowest level is the start level** (`workerSlots.ceiling`, default 4), not 2 (amends D6). Replaying §6 over 657
   ten-minute windows of fg-server (18 to 22 December, 172 red), with work assumed always waiting, leaves one seat for a
   lead or planner in 33 % of the windows with a floor of 2; with 4 there are always two. Cost: less load is shed under
   heavy disk pressure.
2. **Three departures from the settled wording.** (a) A rotation successor may hold one seat above L until its
   predecessor ends. (b) L rises when the level itself refused a fresh waiter, not only when every seat is held: at L = 4
   with two leads and no worker, a third lead is refused by the level while seats are free. (c) The published number is
   how many more leads the machine would take *for this project*, not L minus the held seats.
3. **A worker sandbox gets one more writable directory**, `.fgos/runtime/capacity/inbox` of its project, so that every
   test run is recorded (criterion 7). What a worker writes there is untrusted input.
4. **The run frame and the `validateApprove` grant** ("Unattended run" below), so the lead does not stop to ask.

## Reading of one phrase

"The admission door reads fresh before opening" (§6) is read as: free RAM and disk, the seats held and the waiters are
read at that moment. Disk pressure acts through the level only, which is about a minute old while the measure job runs;
`fgos slots` shows its age and doctor warns when it is older than 10 minutes.

## Facts checked on main at `f60d51ce78`

- **One seat pool exists, for workers only.** `packages/run-supervisor/rust/src/lanes.rs`: a seat is a held kernel lock
  `<lockRoot>/lane/<k>.lock`. The run supervisor takes it (`supervise.rs`, `lanes::take_for`), so the kernel frees it when
  that process dies. The pool size travels in the envelope (`lanes {ceiling, waitMs}`), written by `lane_transport`
  (`controller/launch.rs`) at dispatch depth 0. `build_envelope` drops it for a session and `config_of` ignores it
  there, so heads take none. The release gate uses the same file with its own pool (`GATE_POOL`); this plan leaves
  the gate pool alone.
- **Head launches already pass the same function** (`assignment_runner/seat.rs` `prepare_attempt_seat`, session set), so
  a head seat needs no second launch path.
- **A rotation runs two heads at once.** `apps/fgos/src/wiring/head_session/rotate.rs` starts the successor beside the
  old head, which ends only after the successor answered. A successor refused a seat would break rotation.
- **Admission.** `HostAdmission::capacity` and `resource_hold`/`start_hold` (`apps/fgos/src/wiring/supervision.rs`), then
  `ready_plan_hold` (`packages/supervision/rust/src/wake.rs`): lead cap, `held-no-lane`, RAM and disk floors. The keeper
  starts a running plan's lead without judging its `maxLeads` slot again. `KeeperSnapshot` uses `free_lanes` as the cap
  on every start, including heads that will hold no seat (`keeper::decide`, `Caps.starts`).
- **Two hint readers.** `judge_preference` -> `portfolio::preference_holds` (guesses the other machine's load from its
  running plans and this machine's `maxLeads`) and `watcher::claim_moves` (freshness only).
- **Presence.** `PresenceRecord::check` verifies the signature over the re-serialized struct, so an unknown signed field
  breaks it (F6). The last-publish mark is one file per machine (`identity/presence-published`), row `p-vetmecol6r`.
- **Pressure is readable from a sandbox.** `/proc/pressure/io` was read from inside this head's confinement. `/proc` reads
  belong to `packages/process/rust/src/platform/linux.rs` (door `process-facts-proc`, which counts the matches).
- **A verb's wiring set** is that of commit `9c37e2e537` (`fgos presence heartbeat`).
- **Impact analysis.** `fgos dispatch decide --for impact-analysis` answers `in-process`, not stale: each phase runs
  `impact` upstream on every symbol it edits before editing. No impact run was made while planning; the callers named
  here come from `rg`.

**Reused:** the lane pool, its kernel-lock liveness, `fgos slots`, the RAM and disk floors, the scheduler job table, the
presence ref, the test-run metrics line. **Missing:** head seats, a project name on a seat, an order between waiting
projects, a pressure reader, a level that moves, a published count.

## Design choices this plan makes

Each stays inside the settled design as amended above.

1. **Where the level lives.** `supervision` decides it (a pure function, D2); the file sits beside the pool, in
   `run-supervisor`, because the process that takes a seat is a run supervisor and may not know the layer above.
2. **One short lock around a decision.** Counting seats, checking the order and taking the seat happen under one
   machine lock (`lane-door`). Without it two projects could both count one free seat.
3. **Two modes, one code path.** *Measured*: the machine has a level. *Fixed*: it has none (not Linux, the first
   minute after the upgrade), or a running job has failed to read the pressure for 10 minutes. In fixed mode workers are bounded by
   `workerSlots.ceiling` and heads only by `maxLeads`, as today (criterion 5). A stopped job leaves the last level in
   force, so a reboot or a pause never opens the pool wide.
4. **Two directories, one count.** Workers keep `<lockRoot>/lane/<k>.lock`; heads take `<lockRoot>/head-seat/<k>.lock`.
   The count is over both. An older release sweeps only `lane/`, so heads never take the files its workers need.
5. **Seat rules in measured mode**, level L: a head may take a seat while total held < L and heads held < max(1, L/2
   rounded down); a worker while total held < L; and when no worker on the machine holds a seat, one seat counts as free
   for workers whatever L is (criterion 3).
6. **Order.** A waiter leaves a marker (project, kind, since, fresh until, refused by level, order or floor). Projects are
   ranked by seats held, then by oldest wait; a project takes a seat only if its rank is below the number of free seats,
   the always-free worker seat included. Only a waiter that *could* take a free seat now is ranked: a head waiter blocked
   by the half-of-L rule must never keep a worker out.
7. **A waiting project keeps its turn until it sits down.** Its marker, with the first `since`, stays through admission
   and launch. Each keeper run sets the project's head markers to exactly the roles now held for room or launching, so a
   start that fails for another reason, or a withdrawn plan, gives the turn up. Other projects count a marker only while
   it is fresh; only its own project deletes it. While a project has a head marker, fresh or expired, every keeper run
   also runs its admission, event or not: a seat freed by another project, or a reboot, raises no event here.
8. **A rotation successor and an adopted live agent always get a seat**, above L when needed: the first replaces a seat
   about to free, the second is already running. The rotation says so with an explicit flag; `beside` is no sign of it.
9. **What is published**: 0 with the watcher off (§6), below a floor, or at the project's own `maxLeads`; otherwise the
   free head seats, or in fixed mode today's count.
10. **The start level and the lowest level are `workerSlots.ceiling`** (default 4), so no second key holds the number.
    The 10-minute step is a constant (D6 fixes it).
11. **One path for test-run facts.** Every run, in a sandbox or not, writes one small file into its project's inbox; the
    measure job, outside any sandbox, checks and collects it. A worker can at worst skew the learned thresholds, which
    are clamped to 20..80 %.

**Effect to expect on activation.** At the start level 4, at most two leads and planners together run at once on a
machine, fewer than `maxLeads` plus the fast-lane reserve allow today. That is D6's half-of-L rule; the level rises by
one per 10 minutes while the disk is calm and heads wait, and never drops below 4.

## Outcome

Every project on a machine draws leads, planners and workers from one pool. Its size follows disk pressure by itself,
shrinking without stopping anybody. Another machine reads, in the signed presence record, how many more leads this one
would take, and leaves a hinted plan or claim to it only when that number is above 0.

## Acceptance criteria

1. [core] Two projects on one machine never hold more seats than L; when both reach for the last seat exactly one gets
   it. The exceptions are the one worker always allowed (D6) and the rotation successor (amendment 2a); an agent already
   running is never stopped, so adopting it opens nothing. Proof:
   `packages/run-supervisor/rust/tests/lanes.rs`, two projects over one lock directory (phase 1).
2. [core] L goes up, stays, or goes down exactly by the three zones of §6 with the amended floor, at most once per 10
   minutes, and a lower L stops no agent. Proof: `packages/supervision/rust/tests/machine_level.rs` with a fake clock and pressure (phase 2);
   the no-stop half in `packages/run-supervisor/rust/tests/lanes.rs` (phase 1).
3. [core] However low L is, a running lead can at some moment open one worker. Proof: `tests/lanes.rs` of run-supervisor
   (phase 1).
4. [core] With one seat left and several projects waiting, the project with the fewest agents goes first; on a tie, the
   one that waited longer. Proof: `tests/lanes.rs` of run-supervisor (phase 1); the wiring proof over a real lock
   directory in `apps/fgos/tests/supervision_verbs.rs` (phase 5).
5. [core] With pressure unreadable, or not on Linux, `maxLeads`, the worker seats and the RAM and disk floors decide as
   today. Proof: `tests/lanes.rs` of run-supervisor (no level) and `tests/machine_level.rs` (unknown pressure is not 0).
6. [core] The presence record carries the free number under its signature; both hint readers pass over a machine whose
   number is 0 or missing; the guess in `portfolio::preference_holds` is deleted. Proof:
   `packages/identity/rust/tests/presence.rs` (phase 3), `packages/supervision/rust/tests/portfolio.rs` and
   `tests/watcher.rs` (phase 6); `rg running_there packages/supervision` finds nothing.
7. [core] Every `fgos coding test run`, a confined worker's included, records the number of agents and the mean pressure
   during the run. Proof: `domains/coding/rust/tests/test_run.rs` and
   `packages/execution/engine/tests/confinement_policy.rs` (phase 7); the collecting half in
   `apps/fgos/tests/supervision_verbs.rs` (phase 4).
8. [debt-ok] A report of 1, 2, 3 and 4 standard test runs at once on fg-server exists, and `CARGO_SLOTS` is kept or
   changed by its result. Proof: `reports/phase-08-parallel-test-runs.md` (phase 8).
9. [debt-ok] A machine with 30 or more standard runs computes its own thresholds. Proof: `tests/machine_level.rs`
   (phase 2) and the job's wiring test (phase 4).
10. [core][live-proof: supervisor] On the activated release, L changes at least once from real pressure, and a hint to a
    full machine is taken by another machine. Proof: `fgos slots` on the machine and `fgos backlog show` of the claim.
11. [core] Two projects with different origins on one machine both publish presence within one interval (row
    `p-vetmecol6r`). Proof: `apps/fgos/tests/backlog_door.rs` (phase 3).

## Non-goals

- The bus, the connector and fgosd (`ds-64l3h22msc`); choosing a machine per job (`p-6l2wynngvu`); the fast write path
  before git (`p-visehu5hoy`).
- Pressure readers for macOS and Windows (Q9): those machines stay in fixed mode.
- Per-process measurement each minute, raising `maxLeads` automatically, an even split across the cluster.
- The release gate pool and its waiting marker, and the test queue beyond the one constant of criterion 8.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Seats for lead, planner and worker, the order between projects | `run-supervisor` | extends the worker pool in `lanes.rs`; no second pool |
| Machine capacity files (level, samples, hardware, standard runs) | `run-supervisor` | at: packages/run-supervisor/rust/src/machine_capacity.rs |
| `lane-door` and `head-seat` locks | `holder-lock/lock-registry.v1` | two more rows, owner run-supervisor |
| Writable inbox of a worker sandbox | `agent-confinement` | one more resource beside `seat-cargo-target`; owner answer in "Owner questions" |
| Envelope `lanes` fields for a head, a project and a replacement | `run-supervisor/envelope.v3` | additive optional fields |
| Level policy and learned thresholds | `supervision` | at: packages/supervision/rust/src/machine_level.rs |
| Machine pressure and hardware facts | `process` | beside the memory and disk readers in `facts.rs` |
| `measure` job row | `scheduler/job-table.v1` | a built-in row; the schema does not change |
| `fgos presence measure` | `supervision` | the host verb the job starts, wired in `apps/fgos` beside `presence heartbeat` |
| Free-lead number in presence, verification on received content | `identity` | survivor: identity; retired: packages/supervision/rust/src/portfolio.rs (the load guess only) |
| Agents and pressure of a test run | `coding-pack` | hands the record to `run-supervisor`'s inbox |
| `machine-pressure-readable` doctor row | `doctor-readiness-registry` | read-only, warns only |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [One seat pool for every project](phase-01-seat-pool.md) | 2 | packages/run-supervisor/rust/src/lanes.rs, packages/run-supervisor/rust/src/supervise.rs, packages/run-supervisor/rust/src/adopt.rs, packages/run-supervisor/rust/src/controller/launch.rs, packages/run-supervisor/rust/tests/lanes.rs, packages/run-supervisor/rust/tests/controller_launch.rs, packages/run-supervisor/rust/tests/adopt_matrix.rs, packages/run-supervisor/contracts/envelope.v3.json, packages/run-supervisor/contracts/controller/launch.v1.json, packages/execution/engine/src/assignment_runner/seat.rs, packages/execution/engine/src/transport_round/session_attempt.rs, packages/execution/engine/tests/assignment_runner.rs, packages/execution/contracts/assignment-runner/lanes.v1.json, apps/fgos/src/wiring/unit_run_host/session_attempt.rs, apps/fgos/src/wiring/unit_run_host/tests/terminal.rs, packages/holder-lock/contracts/lock-registry.v1.json, docs/platform/holder-lock/spec.md, docs/platform/run-supervisor/spec.md, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/head_session/rotate.rs, apps/fgos/src/wiring/head_session/vectors.rs, packages/session-host/contracts/head-session-refusals.v1.json, packages/execution/engine/src/assignment_runner/execute.rs, packages/execution/engine/tests/transport_round.rs, packages/execution/contracts/execution-routes/execution-routes.v1.json | 2 | running |
| 2 | [Pressure facts, the level policy and the capacity files](phase-02-pressure-and-level.md) | - | packages/process/rust/src/facts.rs, packages/process/rust/src/platform/linux.rs, packages/component-authority/model/doors/process-facts-proc.yaml, docs/platform/process/spec.md, packages/supervision/rust/src/machine_level.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/tests/machine_level.rs, packages/supervision/rust/tests/all.rs, packages/run-supervisor/rust/src/machine_capacity.rs, packages/run-supervisor/rust/src/lib.rs, packages/holder-lock/rust/src/port.rs, packages/holder-lock/rust/tests/multiprocess.rs, packages/run-supervisor/rust/tests/machine_capacity.rs, packages/run-supervisor/rust/tests/all.rs | 1 | running |
| 3 | [Presence carries a free number, per project](phase-03-presence-record.md) | - | packages/identity/rust/src/presence.rs, packages/identity/rust/src/provider.rs, packages/identity/rust/tests/presence.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/tests/backlog_door.rs, docs/platform/identity/spec.md | 1 | running |
| 4 | [Measure job and its settings](phase-04-measure-job.md) | 1, 2 | apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/scheduler.rs, apps/fgos/src/wiring/doctor/supervision.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/scheduler_verbs.rs, core/config-standard/workerSlots.yaml, core/config-schema/workerSlots.schema.yaml, core/config-standard/scheduler.yaml, core/config-schema/scheduler.schema.yaml, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/distribution/contracts/doctor-registry.v1.json, docs/platform/packaging-distribution/spec.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, docs/platform/scheduler/spec.md, apps/fgos/src/wiring/doctor/mod.rs | 3 | running |
| 5 | [Admission on the pool](phase-05-admission.md) | 4 | packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/rust/tests/standing_order_source.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, packages/host-runtime/contracts/command-manifest.json, docs/knowledge/fgos-slots-cli-verb-output-shape-and-the-worker-slot-ceiling/fgos-slots-verb-output-fields.md, docs/platform/supervision/spec.md, changelog.d/261222-1321-agent-seats-shared-by-every-project.md, packages/supervision/rust/src/keep.rs | 4 | running |
| 6 | [Hints read the free number](phase-06-hint-readers.md) | 3, 5 | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/watcher.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md, changelog.d/261222-1321-hints-count-free-lead-seats.md | 5 | running |
| 7 | [Test runs record agents and pressure](phase-07-test-run-facts.md) | 2 | domains/coding/rust/Cargo.toml, Cargo.lock, domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/test_run.rs, changelog.d/261222-1321-test-runs-record-pressure.md, domains/coding/rust/src/cli.rs, packages/execution/engine/src/confinement/policy/resolver.rs, packages/execution/engine/tests/confinement_policy.rs, docs/platform/agent-confinement/spec.md, packages/execution/contracts/confinement-policy/resources.v1.json | 2 | running |
| 8 | [Measure parallel test runs](phase-08-parallel-test-runs.md) | 6, 7 | domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/test_run.rs, plans/261222-1321-free-agent-slots-per-machine/reports/phase-08-parallel-test-runs.md, plans/261222-1321-free-agent-slots-per-machine/reports/parallel-test-runs.sh | 6 | done |
| 9 | [Integration](phase-09-integration.md) | 1, 2, 3, 4, 5, 6, 7, 8 | plans/261222-1321-free-agent-slots-per-machine/reports/phase-09-integration.md, `packages/git/contracts/mutation-census.v1.json` | 7 | running |

Capability of phases 1 to 7: `code:implement`. Phase 8: `code:test`. Phase 9: `code:review` for the reading, the lead
for the gate.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land free-agent-slots-per-machine/plan | lead |
| live proof after activation: level, seats and last change | fgos slots --json | supervisor |

### Run frame

| Phase | Runs, at most | Of them writing |
|---|---|---|
| 1 to 7, each | 12 | 3 |
| 8 and 9, each | 8 | 2 |
| Total | 100 | 25 |

One `coding/deliver` case per phase, opened from this frame even where `fgos workflow propose` cannot answer; at most 12
seat starts per run (8 in phases 8 and 9). The numbers are an estimate after q-r2q6omyomd, not a computed proposal. The
subject of the grant is `reports/validate-approve-subject.json`; it names the footprint of this file.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| the four Owner amendments: lowest level 4, three departures, one writable directory for worker sandboxes, run frame and `validateApprove` | q-qb5hgxn2ia |

### Split
One plan branch landed once: the level, the seats and the published number only make sense together, a partial land would
publish a number nobody computes, and the reverse path (below) is one revert plus ignoring machine-local files, so
staged releases would buy nothing.

## Owner questions

- q-qb5hgxn2ia: the four Owner amendments and the grant to run (answered in chat "A A B A"; recorded by the owner's own command).

## Risks and rollback

| Risk | Handling | Proof point |
|---|---|---|
| Deadlock: leads hold every seat and wait for workers | the half-of-L rule and the worker that is always allowed | phase 1 tests for criterion 3 |
| A waiter that cannot use the seat blocks those who can | only waiters able to take a free seat now are ranked | phase 1 test |
| A lead or planner cannot rotate on a full machine | the successor takes a seat above L | phase 1 test |
| Heads that hold no seat (shaper, supervisor) stop starting when the pool is full | the keeper's start cap counts only starts that take a seat | phase 5 test |
| An old release on the machine holds worker seats without naming a project | the new release counts its workers (for the project the sidecar last named, or none), so new takers wait for them. The old release itself knows only its own ceiling and can start workers past L; a transitional exception to criterion 1 until every project runs the new release, said in the release note | phase 1 test |
| Leads and planners already running at activation hold no seat | a transitional exception to criterion 1: they are not counted until they end or rotate | said in the release note |
| A worker floods or forges the inbox | one file per run, 16 KiB each, at most 200 regular files per pass, anything else skipped, numbers range-checked | phase 2 test |
| A freed seat wakes nobody, or a project loses its turn while its lead is launching | design choice 7 | phase 5 tests |
| Presence versions differ between machines | an old reader answers `unknown` for a new record: no hint is honored, no claim taken, one owner line per claim (F6, accepted in Q3); activate the release on both machines close together | the supervisor's release step |
| The thresholds come from 39 runs on one machine | config keys, and learning after 30 runs | phases 2, 4 |
| Another active plan touches `command-manifest.json` and `command-routes.json` | conflicts are met at land; refresh between waves | `fgos resource-check --portfolio` |

**Rollback.** Revert the plan branch's merge commit. State outside git is machine-local under `<stateRoot>/capacity/` and
`<stateRoot>/locks/` (`head-seat/`, `seat-waiting/`, `lane-door.lock` and the sidecars), plus the project's
`.fgos/runtime/capacity/`; the old code reads none of it, so nothing has to be deleted. A
presence record with the extra field is replaced by the next heartbeat of the reverted release, at most T/6 later.
Without a revert, deleting `<stateRoot>/capacity/level.json` returns a machine to today's rule until the next
measurement.
