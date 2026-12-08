---
contract: plan-v1
title: "Unblock land and the gate: a full disk is refused and swept, heads' build directories have a budget, a land or gate run is not lost to a bad test path, a missing format, a trap in the gate environment, a flaky test, an unreadable seat refusal, an idle head or a plan started twice"
status: done
priority: P1
blockedBy: []
keepOpen:
  - p-llul5d2tzw
  - p-oltzcvhioi
  - p-r6xet7742u
  - p-uasaspfcmd
  - p-zeudjtunww
footprint:
  - plans/261208-1153-land-gate-blockers-group1/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/tests/cli_tests.rs
  - apps/fgos/tests/mailbox_routes.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/lanes.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/mailbox/rust/core/src/delivery.rs
  - packages/mailbox/rust/store/src/verbs.rs
  - packages/mailbox/rust/store/tests/nudge.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - core/watcher/definitions/**
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - .fgos/config.yaml
  - test/config/**
  - scripts/run-tests.mjs
  - test/scripts/run-tests.test.mjs
  - test/scripts/mailbox-live-confined.test.mjs
  - test/holder-lock/**
  - src/holder-lock/driver.mjs
  - src/session-host/head-start.mjs
  - test/session-host/head-start.test.mjs
  - docs/platform/supervision/spec.md
  - docs/platform/git/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/agent-confinement/spec.md
  - plans/backlog/p-inh62ci72t-*.md
  - plans/backlog/p-sted27obso-*.md
  - plans/backlog/p-r6xet7742u-*.md
  - plans/backlog/p-zeudjtunww-*.md
  - plans/backlog/p-uasaspfcmd-*.md
  - plans/backlog/p-llul5d2tzw-*.md
  - plans/backlog/p-oltzcvhioi-*.md
  - plans/backlog/p-uknpx5rgp5-*.md
  - plans/backlog/p-yold5al67r-*.md
  - changelog.d/261208-1153-land-gate-blockers-*.md
host: fg-server-sqs7es
source:
  - p-inh62ci72t
  - p-sted27obso
  - p-r6xet7742u
  - p-zeudjtunww
  - p-uasaspfcmd
  - p-llul5d2tzw
  - p-oltzcvhioi
  - p-uknpx5rgp5
  - p-yold5al67r
  - plans/reports/handoff-261208-1148-throughput-planners.md
created: 2026-12-08
---

# Unblock land and the gate (throughput group 1)

One plan for the nine backlog rows of group 1, in the owner's rank order. The owner's principle: do first what makes
every later item less blocked, faster and more stable. So the disk comes first (a full disk killed a land, a lead's
request door and a supervisor land on 2026-12-07/08), then the lost cycles of the land and gate door, then the
residual flakes, then the supervision rows. Every phase corrects a door that already exists (L10, RUL104: better,
not bigger); the one thing that is built new in spirit, a sweep on the watcher tick, calls doors that already exist.

Not duplicated: `261207-1357-branch-land-gates-outside-merge-slot` (ready), `261207-1719-speed-stability-umbrella`
(ready), `261207-1726-clear-landing-and-release-blockages` (withdrawn), `261205-1709-stabilize-install-and-other-projects`
(running), `261205-1653-stabilize-speed-resources-and-flaky-tests` (done). Where a phase of this plan writes a file
that one of them also writes, the phase file names the order.

## Outcome

- A land or a release gate on a machine below its free-disk floor is refused at the start, by name, with the
  measured value and the floor; nothing is built first.
- A machine that is short of disk heals itself on the watcher tick, with no person and no land: finished and dead
  land candidates, delivered idle worktrees, over-budget build targets (land, release, seat and now each head's own)
  and leftover check checkouts go through the doors that already own them.
- Each head's cargo directory has a stated budget and is trimmed to it when idle; the measured size before and after
  is on record.
- A `--test` path the runner cannot run is refused by name in milliseconds, not after a land cycle; a branch that is
  only unformatted lands (the land formats Rust); a worktree gate no longer goes red from the calling session's
  `CLAUDE_CONFIG_DIR`; test leaks into `/tmp` stop.
- The known flaky tests are named and each is fixed or bounded with evidence; the full gate is green twice in a row
  on an idle machine.
- A caller refused on the gate seat is told who holds it and when it should free; an idle head with queued mail or an
  open event is woken, proven on a real idle lead; a plan already held by another machine cannot be started on this one.

## Row status against main (checked 2026-12-08)

| Row | State on main | Evidence | What this plan does |
|---|---|---|---|
| p-inh62ci72t | partly fixed | Each land frees finished candidates of its writer and of dead writers, and dead gate candidates (`free_retained_candidates`, `packages/supervision/rust/src/land.rs:601`; git spec 2026-11-29). A reaper removes leftover `release-check-*` checkouts (`reap_release_checkouts`, `head_request.rs`). No start gate on land or release gate reads free disk (`capacity_hold` is called only for worker seat starts, `launch.rs:639`, and lead admission, `wake.rs:613`). Delivered worktrees are removed by hand (standing rule). The 23 candidates of 11-27 pre-date the 11-29 fix. | Phases 1, 5, 8. Staged releases (160, 11 GB) have no pruner at all: left to the owner (Ideas). |
| p-sted27obso | open | `fgos worktree targets` lists `<worktrees>/targets/head-<key>` as lane targets and `--reap` would remove a whole head build; the budget trim covers land, release and seat only (`trim_land_target`, `worktree.rs:335`). | Phases 2, 8. |
| p-r6xet7742u | open, cause found | `scripts/run-tests.mjs` forwards every argument that does not end in `.test.mjs` to `node --test` when other files are chosen (`forwardedArgs`, line 1152), so a `.rs` path reaches node and fails `ERR_UNKNOWN_FILE_EXTENSION`. | Phase 3. |
| p-zeudjtunww | mostly fixed, one gap left | The land merges the trunk itself and settles conflicts in files `land.regenerate` declares, the census included (`a_conflicting_census_lands_regenerated`, `packages/supervision/rust/tests/land.rs:334`); a lead merges the trunk only on `land-conflict-aborted`. What still refuses is `cargo fmt --all --check`, a land gate that nothing runs for the lead first. | Phase 10 (needs an owner answer: `land` is a protected config key). |
| p-uasaspfcmd | half fixed | The land candidate and the release-check checkout both write the committed `.fgos` back (`materialize_committed_state`, `packages/git/rust/src/land.rs:872`, `head_request.rs:3527`); a release check clears its environment (`env_clear`), a land gate runs `sh -c` with the caller's environment (`ShellRunner`, `packages/supervision/rust/src/land.rs:386`). The stripped worktree is by design; only a direct `cargo test` or `npm test` inside it goes red. The cargo test reads `CLAUDE_CONFIG_DIR` from the test process itself. | Phase 4 (fixture), phase 12 (land gate environment, debt-ok). |
| p-llul5d2tzw | open | The failing tests are named only by number or partly (npm 1513, 2497, 3893; cargo `an_interrupt_of_the_host_ends_the_bridge_child`; `mailbox_*`; a run-tests tmp leak). `ROUTE_CALL_TIMEOUT_MS = 2000` in `src/holder-lock/driver.mjs`. | Phases 11, 13. |
| p-oltzcvhioi | open | `take_gate` refuses `gate-lane-busy` with a count and a wait only (`head_request.rs:2570`); the seat pool is a plain sweep with 25 ms retries, no order (`lanes.rs`). | Phase 9. |
| p-uknpx5rgp5 | open | `session-idle` counts activity rows (`core/watcher/definitions/session-idle.query.json`, `watcher.sessionIdleLimit: 0`), and a mail nudge is sent at send time only; nothing re-nudges an idle head that never read. | Phases 6, 14. |
| p-yold5al67r | open | Admission and the planner claim are one-machine-at-a-time through origin (`held-other-machine:<host>`, `portfolio.rs`), but starting a lead head by hand checks nothing. | Phase 7. |

## Acceptance criteria

1. [core] `fgos land` and `fgos release run|check` on a machine below `supervisor.diskFreeFloorGb` are refused
   `capacity-held` naming the measured value and the floor, before any candidate or checkout is made; owning proofs: a
   land-route test in `apps/fgos/tests/supervision_verbs.rs` and a release-gate test in
   `packages/run-supervisor/rust/tests/head_request.rs` (phase 1).
2. [core] Each head's cargo directory is a kept target with its own budget (`cleanup.headTargetBudgetGb`): an idle one
   over budget is trimmed, one a process uses is kept whole, `worktree targets --reap` no longer removes it, and the
   budgets of every shared and head target still fit the disk minus the floor; owning proofs in
   `packages/distribution/rust/tests/targets.rs`; the measured size before and after is in
   `reports/head-target-budget.md` (phase 2).
3. [core] `scripts/run-tests.mjs` refuses a path that is not a test file the runner can run, naming it, before it builds
   or starts a child; owning proof in `test/scripts/run-tests.test.mjs` (phase 3).
4. [core] `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` passes with `CLAUDE_CONFIG_DIR`
   set in the caller (owning proof: that test in `apps/fgos/tests/cli_tests.rs`); the lead skill's `release check`
   step is recorded as the way to gate a worktree, because a direct run in the stripped worktree is by design
   (phase 4).
5. [core] `test/scripts/mailbox-live-confined.test.mjs` leaves no `/tmp/mbx-confined-*` directory after a pass, a
   failure or a kill by the run-tests watchdog; owning proof: an `after` assertion in that file (phase 5).
6. [core] One watcher tick on a machine below the floor frees finished and dead candidates, removes delivered, clean,
   idle worktrees through `worktree remove --delivered-to`, trims every shared and head target and reaps leftover
   check checkouts, each through its existing door, and keeps a fresh or in-use worktree; owning proof in
   `apps/fgos/tests/supervision_verbs.rs`; before and after sizes on this machine in `reports/disk-sweep-measure.md`
   (phase 8).
7. [core] A land that carries an unformatted Rust file lands with the file formatted by the land's regeneration
   instead of refusing `land-gate-failed` on `cargo fmt --all --check` (owning proof: a test under `test/config/` that
   reads the real `land.regenerate` and runs it on a fixture; the integration land is the live proof). Waits for the
   owner's answer to question Q2 (phase 10).
8. [core] The tests the full gate loses under load are named in `reports/flaky-tests-named.md` with their cause, and
   each is fixed or bounded in its own file with the evidence; `fgos release check --worktree` is green twice in a row
   on an idle machine, both ticket ids in `reports/gate-twice-green.md` (phases 11, 13).
9. [core] A `gate-lane-busy` refusal and the log of a waiting gate name the holder (ticket id, verb, start time) and
   the expected free time; owning proof in `packages/run-supervisor/rust/tests/head_request.rs` (phase 9).
10. [core] An idle head with queued mail or an open event naming it is woken within `watcher.sessionIdleLimit` periods
    (unit proof in `packages/supervision/rust/tests/watcher.rs`) and the supervisor records the wake on a real idle
    lead in `reports/idle-lead-live-proof.md` (phases 6, 14).
11. [core] Starting a lead head for a plan whose `plan.md` at the origin tip names another machine as `host`, or a lead
    on another machine, is refused `held-other-machine:<host>` (or `held-lead:<role>@<host>`), naming it; owning proof
    in `test/session-host/head-start.test.mjs` (phase 7).
12. [debt-ok] A land gate runs without the calling session's agent variables (`CLAUDE_CONFIG_DIR`,
    `CLAUDE_PROJECT_DIR`, `FGOS_HEAD_REQUEST_SOCKET`, `FGOS_CONFINED`), as a release check already does; owning proof in
    `packages/supervision/rust/tests/land.rs` (phase 12; starts only after plan `261207-1357` phase 2 is done on main).
13. [debt-ok] A release run does not take the gate seat ahead of a lead check already waiting (phase 9, second step);
    when not met inside the frame the remainder is named debt in the closing report.
14. [debt-ok] The floor holds at the start of a land, a gate and a head, and at rest through the sweep; growth of a
    build already running past the floor is not stopped (it needs an in-flight guard, a new mechanism). The remainder
    is named debt in `reports/closing.md`.
15. [core] `npm test` and `cargo test --workspace` are green and `fgos release check --worktree <path>` passes on the
    integrated tree (phase 16).
16. [core] Each of the nine rows shows its disposition on main with the fixing commit (done, or open with the named
    debt: row p-inh62ci72t keeps the staged-release prune open as an idea) in one closing land (phase 16).

## Non-goals

Pruning the machine's staged release store (no pruner exists; an idea below). Any new daemon, store, verb or Node
file. An in-flight guard that stops a running build (criterion 14). Changing the cap of two running plans, the
land-gate order, `release.checks` or the speed umbrella's rc milestones. Rows of groups 2 and 3 of the hand-off.
Re-doing what is on main: the candidate free on each land, the check-checkout reaper, `materialize_committed_state`,
the regenerated-file conflict settlement of the land door.

## Authority map

Each row names the component that owns the door it corrects; the survivor door is in the Note.

| New thing | Model row | Note |
|---|---|---|
| start gate on land and release gate | run-supervisor, process | survivor: `fgos_process::facts::capacity_hold`, `worker_start_hold`; calls the one free-disk reading, no second reader |
| head targets as a kept, budgeted target kind | packaging-distribution | survivor: `packages/distribution/rust/src/targets.rs` (`trim_shared_to_budget_and_floor`, `effective_budgets`); one more member of the shared trim |
| tick sweep of disk | supervision | survivor: `free_retained_land_chains`, `free_dead_gate_candidates`, `reap_release_checkouts`, `trim_land_target`, `worktree remove --delivered-to`; the tick calls them, owns none |
| runner refuses a stray path | runner | survivor: `scripts/run-tests.mjs` argument parsing; one refusal in the existing parser |
| land formats Rust | config | survivor: `land.regenerate`; one command added to the existing regeneration |
| gate seat names its holder | run-supervisor | survivor: `packages/run-supervisor/rust/src/lanes.rs` `holders` use, release tickets; no new store |
| idle head wake | agent-mailbox | survivor: mailbox nudge (one outstanding per address), `session-idle` definition; threshold and trigger corrected |
| lead start reads origin plan | supervision | survivor: `held-other-machine` of `packages/supervision/rust/src/portfolio.rs`; same code, one more caller |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Land and release gate refuse below the disk floor](phase-01-start-gates-refuse-low-disk.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, changelog.d/261208-1153-land-gate-blockers-start-gates.md | 1 | done |
| 2 | [Each head's cargo directory has a budget](phase-02-head-target-budget.md) | - | packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json, .fgos/config.yaml, plans/261208-1153-land-gate-blockers-group1/reports/head-target-budget.md, changelog.d/261208-1153-land-gate-blockers-head-budget.md | 1 | done |
| 3 | [The runner refuses a path it cannot run](phase-03-runner-refuses-stray-path.md) | - | scripts/run-tests.mjs, test/scripts/run-tests.test.mjs, changelog.d/261208-1153-land-gate-blockers-runner-path.md | 1 | done |
| 4 | [Gate fixture ignores the caller's agent directory](phase-04-gate-fixture-environment.md) | - | apps/fgos/tests/cli_tests.rs | 1 | done |
| 5 | [The confined mailbox test removes its base](phase-05-confined-test-leak.md) | - | test/scripts/mailbox-live-confined.test.mjs | 1 | done |
| 6 | [Diagnose the idle head that never sees mail](phase-06-idle-head-diagnosis.md) | - | plans/261208-1153-land-gate-blockers-group1/reports/idle-head-diagnosis.md | 1 | done |
| 7 | [A lead start refuses a plan held elsewhere](phase-07-lead-start-refuses-held-plan.md) | - | src/session-host/head-start.mjs, test/session-host/head-start.test.mjs, changelog.d/261208-1153-land-gate-blockers-lead-start.md | 1 | done |
| 8 | [The watcher tick sweeps the disk](phase-08-tick-sweeps-disk.md) | 1, 2 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, plans/261208-1153-land-gate-blockers-group1/reports/disk-sweep-measure.md, changelog.d/261208-1153-land-gate-blockers-disk-sweep.md | 2 | done |
| 9 | [The gate seat refusal names its holder](phase-09-gate-seat-names-holder.md) | 1 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/lanes.rs, packages/run-supervisor/rust/tests/head_request.rs, changelog.d/261208-1153-land-gate-blockers-gate-seat.md | 2 | done |
| 10 | [The land formats Rust](phase-10-land-formats-rust.md) | 2 | .fgos/config.yaml, test/config/land-regenerate-formats-rust.test.mjs, changelog.d/261208-1153-land-gate-blockers-land-format.md | 2 | done |
| 11 | [Name the tests the full gate loses](phase-11-name-flaky-tests.md) | 3, 4, 5 | plans/261208-1153-land-gate-blockers-group1/reports/flaky-tests-named.md | 2 | draft |
| 12 | [A land gate runs without the session's agent variables](phase-12-land-gate-environment.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, changelog.d/261208-1153-land-gate-blockers-gate-env.md | 2 | done |
| 13 | [Fix or bound each named flaky test](phase-13-fix-flaky-tests.md) | 11 | test/holder-lock/**, src/holder-lock/driver.mjs, apps/fgos/tests/cli_tests.rs, apps/fgos/tests/mailbox_routes.rs, test/scripts/mailbox-live-confined.test.mjs, scripts/run-tests.mjs, plans/261208-1153-land-gate-blockers-group1/reports/gate-twice-green.md, changelog.d/261208-1153-land-gate-blockers-flaky-tests.md | 3 | draft |
| 14 | [An idle head with mail or an event is woken](phase-14-idle-head-woken.md) | 6, 8 | packages/mailbox/rust/core/src/delivery.rs, packages/mailbox/rust/store/src/verbs.rs, packages/mailbox/rust/store/tests/nudge.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, apps/fgos/src/wiring/supervision.rs, core/config-standard/watcher.yaml, core/config-schema/watcher.schema.yaml, core/watcher/definitions/**, packages/config/contracts/fixtures/registry-defaults.v1.json, plans/261208-1153-land-gate-blockers-group1/reports/idle-lead-live-proof.md, changelog.d/261208-1153-land-gate-blockers-idle-wake.md | 3 | done |
| 15 | [Specs record the settled behaviour](phase-15-specs.md) | 1, 2, 3, 8, 9, 10, 12, 13, 14 | docs/platform/supervision/spec.md, docs/platform/git/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/agent-confinement/spec.md | 4 | done |
| 16 | [Integration and closing](phase-16-integration-and-closing.md) | 15 | plans/261208-1153-land-gate-blockers-group1/reports/closing.md, plans/backlog/p-inh62ci72t-*.md, plans/backlog/p-sted27obso-*.md, plans/backlog/p-r6xet7742u-*.md, plans/backlog/p-zeudjtunww-*.md, plans/backlog/p-uasaspfcmd-*.md, plans/backlog/p-llul5d2tzw-*.md, plans/backlog/p-oltzcvhioi-*.md, plans/backlog/p-uknpx5rgp5-*.md, plans/backlog/p-yold5al67r-*.md | 5 | draft |

Order inside a rank (the owner's principle). Wave 1 holds what unblocks the rest and is disjoint: the start gate and
head budget (disk), the three fixes that stop a lost cycle (runner path, fixture, leak), the read-only diagnosis, and
the lead-start refusal. Wave 2 builds on them: the sweep needs the start gate and head budget; the seat names its
holder after the start gate (same file); the Rust format after the budget phase (same `.fgos/config.yaml`); the flaky
tests are named only after the three fixes, so they are not named noise. Wave 3 fixes the named flakes and the idle
wake (the wake shares `supervision.rs` with the sweep). Wave 4 writes the specs once, wave 5 integrates and closes.

Hot files. `apps/fgos/src/wiring/supervision.rs`: phases 1 (wave 1), 8 (wave 2), 14 (wave 3), one writer per wave.
`packages/run-supervisor/rust/src/head_request.rs`: phases 1 (wave 1), 9 (wave 2). `.fgos/config.yaml`: phases 2
(wave 1), 10 (wave 2). `apps/fgos/tests/cli_tests.rs`: phases 4 (wave 1), 13 (wave 3). `scripts/run-tests.mjs`: phases 3
(wave 1), 13 (wave 3). `test/scripts/mailbox-live-confined.test.mjs`: phases 5 (wave 1), 13 (wave 3).
`packages/config/contracts/fixtures/registry-defaults.v1.json`: phases 2 (wave 1), 14 (wave 3). Across plans:
`packages/supervision/rust/src/land.rs` and its test are also written by `261207-1357` (phases 1-2) and the umbrella
(phase 7 through `supervision.rs`, phase 8 through `land.rs`); phase 12 is the only phase here that writes them and it
starts only after `261207-1357` phase 2 is done on main. `apps/fgos/src/wiring/supervision.rs` and
`packages/run-supervisor/rust/src/head_request.rs` are also umbrella files (phases 7, 9, 12): overlap is advice, met
at land. `plans/backlog.md` is regenerated at land, never hand-edited.

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its
dependencies; phases in one wave have disjoint footprints (run `node scripts/plan-contract-check.mjs --plan
plans/261208-1153-land-gate-blockers-group1` and `fgos resource-check --plan`, then `--portfolio`, before `ready`).

**Capabilities.** Phases 1-5, 7-10, 12-14 are `code:implement`; phases 6 and 11 are read-only reports
(`code:review`) whose host step runs the gate; phases 15 is documentation; phase 16 is `code:test`. No executor,
provider or model is named.

**Impact analysis.** Each code phase runs `fgos dispatch decide --for impact-analysis --json` and, when GitNexus is
full, `impact` upstream on the symbols it changes, with an `rg` cross-check of callers (large files:
`head_request.rs`, `supervision.rs`, `land.rs`, `cli_tests.rs`, `run-tests.mjs`); the blast radius goes in the phase's
land message notes or its report.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| free the candidates that pre-date the per-land free, once, and record the sizes (phase 8 evidence) | fgos git recover | supervisor |
| list every cargo target with its size and use, before and after phases 2 and 8 | fgos worktree targets --json | supervisor |
| write the floor value the owner accepts (answer to Q1) into project config; `supervisor` is not a protected key | fgos config patch .fgos/config.yaml --reason "disk floor accepted by the owner (Q1)" | supervisor |
| write the land regeneration with the format command after the owner answers Q2 (`land` is a protected key, so only through the owner's answer) | fgos config patch .fgos/config.yaml --reason "land formats Rust (Q2)" | supervisor |
| keep the machine idle while the two full gates of phase 11 and phase 13 run | fgos supervisor raise --kind coordination-help --ref plan:261208-1153-land-gate-blockers-group1 --reason "idle machine needed for two full gates, no other release check or run" | lead |
| full gate on a tree with the phases' commits, twice in a row on an idle machine | fgos release check --worktree <integration worktree> | lead |
| live proof of the idle wake: read the real idle lead's pane before and after the wake | fgos session read <lead role> --json | supervisor |
| record a pending footprint widen inside the plan's acceptance (phases 6 and 14 name files by diagnosis) | fgos supervisor widen plans/261208-1153-land-gate-blockers-group1 --phase <id> --path <p> --criterion <n> | lead |

The validator confirms each row against the head permission table with `fgos can-i` before `ready`; a row that
answers `deny` keeps the plan from `ready`.

### Cleanup
Standing rule. Phase 1 changes what the disk does at the start of every gate, so the lead removes its superseded
worktrees only after phase 8 is on main and in an activated release; until then the supervisor removes them by
`fgos worktree remove --delivered-to <ref>` as today.

### Beyond the rule
| item | question |
|---|---|
| Q1: the free-disk floor value and the per-head budget default (a threshold the owner accepts, row p-sted27obso "a floor the owner accepts") | answered by the owner 2026-12-08 (no q- id; given in the session): `supervisor.diskFreeFloorGb: 20` (equal to `cleanup.diskFreeFloorGb`, so the tick sweep runs whenever a start would be refused) and `cleanup.headTargetBudgetGb: 15` (the standard default, nothing to write). Only the floor needs `fgos config patch` by the supervisor |
| Q2: add `cargo fmt --all` to `land.regenerate` (`land` is a protected config key; widens what the land rewrites) | to ask before `ready`, no q- id yet; only phase 10 waits |

### Split
Parallel phases inside five waves, one plan: ranks 1 to 5 share the land and gate door, so one plan with one writer per
hot file per wave avoids the collisions that nine plans would meet at land. No staged releases between waves: every
phase is one commit whose reverse path is `git revert` and touches no outside state before it lands, except
phases 1, 2, 8 and 14, which change what a running machine does; those four are the ones the supervisor activates in
an rc before the integration gate, so heads run them.

## Owner questions

Both are to be asked once, batched, in the five-part form with `fgos questions ask` by the secretary or supervisor
before `ready` (this planner did not touch the live question store). Each carries `parts.default`.

**Q1. Which free-disk floor and which per-head budget?**
1. What is happening: `/` reached 100% twice on 2026-12-07/08; land and gate do not read free disk; the start gate
   `supervisor.diskFreeFloorGb` is 2 GiB (a CI-runner-safe default) while `cleanup.diskFreeFloorGb`, the trim threshold,
   is 20 GiB. One cold build of one head is about 46 GB.
2. Cause: the floor that gates a start is far below one cold build, and heads' build directories have no budget.
3. Options. A (recommended): project config `supervisor.diskFreeFloorGb: 40` and `cleanup.headTargetBudgetGb: 15`
   (default in the standard 15); a start waits until a sweep frees 40 GiB, and an idle head directory keeps at most
   15 GiB; cost: on a 457 GB disk with 5 heads, shared targets (60+60+20) and heads (75) take 215 GB, within the
   clamp. B: floor 20 (equal to the trim threshold), budget 25; less safe against a cold build, fewer holds. C: keep
   floor 2 and only add the budget; cost: the start gate does not prevent the 100% case.
4. Recommendation: A.
5. Scope: values in project config and the one new standard default; no code differs by answer. Default if no answer:
   the lead ships the code with the standard default 15 and leaves the floor at 2, and says so in the closing report.

**Q2. May the land run `cargo fmt --all` as part of its regeneration?**
1. What is happening: every branch built on one machine reached land unformatted and was refused on
   `cargo fmt --all --check` after a full cycle, twice on 2026-12-08.
2. Cause: nothing formats before the land gate; a lead's release check does not include the format check.
3. Options. A (recommended): append `&& cargo fmt --all` to `land.regenerate.run` with the Rust globs as regenerated
   files; the land rewrites formatting only, the check then always passes; cost: a land can add a formatting diff to
   files the branch did not touch if main was ever unformatted (the check keeps main formatted today). B: no config
   change; the lead's close step runs `cargo fmt --all` through a worker and commits before the gate; cost: depends
   on prose, a lead that forgets loses a cycle again.
4. Recommendation: A.
5. Scope: one protected key, `land.regenerate`; reversible by a config patch. Default if no answer: phase 10 stays
   `draft` and the plan runs without it (criterion 7 becomes named debt).

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| A start gate refuses lands on a full disk, and the per-land free of candidates (which frees disk) never runs: a deadlock | high | phase 8 frees through the watcher tick, not the land; phase 1's refusal names the sweep and `fgos git recover` as the way out; phase 8's test starts below the floor with no land |
| The sweep removes a worktree a lead is about to use (a fresh worktree equals the trunk tip, so it looks delivered) | high | phase 8 removes only a clean worktree whose tip is delivered AND that no process uses AND older than an idle period; test keeps a fresh one |
| `--reap` no longer removes head build directories, so closed heads leave builds | low | the budget trim bounds them; phase 2 keeps a reap of a head directory whose role no longer exists in Identity out of scope and says so |
| `cargo fmt` in the land rewrites files beyond the branch | medium | phase 10's fixture proves only formatting changes; Q2 asks the owner |
| Naming flaky tests costs two 35-minute gates | medium | phase 11 uses the gate logs already kept first (`.fgos/runtime/land/logs`, ticket logs) and runs a gate only for tests it cannot name |
| An idle wake nudges a head mid-turn | high | phase 14 wakes only an `Idle` head, one outstanding nudge per address (the mailbox rule), covered by a busy-pane test |
| Lead start reads origin and origin is unreachable | medium | phase 7 refuses only on a positive finding; an unreadable origin is a named warning, never a start refusal |

Rollback: each phase is one commit on main; `git revert` it. Phases 1, 2, 8 and 14 are rolled back by activating the
previous release through the supervisor (fgctl), as for any rc; no data is lost by a revert (a trimmed build is
rebuilt, a removed worktree was delivered).

## Ideas for the owner (RUL104: none is done without a choice)

| Idea | Why (problem, evidence) | Benefit |
|---|---|---|
| Prune staged releases no activation names | 160 staged releases hold 11 GB on fg-server2 (supervisor report 2026-12-08); only `fgctl uninstall --purge` removes any (packaging spec) | frees about 11 GB per machine and stops the growth |
| `fgos land --check` (gates only, no push) for a lead's close | a lead learns of a land refusal only after the full release check | catches fmt, census and plan-contract refusals in seconds; phase 10 makes the fmt case moot, so only worth it if other land-only gates keep losing cycles |
| An in-flight disk guard that stops a build before the floor | criterion 14 | closes the one gap this plan leaves |

## Outstanding questions

Q2 above, not yet asked. Q1 is answered (see Beyond the rule).

Q1 answered 2026-12-08: floor 20, head budget 15 (not the option A of the question: a floor of 40 above the sweep's trigger of 20 would refuse starts while no sweep runs). Q2 answered 2026-12-08: option A (the land formats Rust).
