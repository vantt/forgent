---
contract: plan-v1
title: "Ops blockers: a head's request socket outlives an OOM, a finished or logged-out supervisor never blocks a wake, admission holds the two-plan cap, leftovers are reaped, and a lead's dirty unit work can be committed"
description: "Owner order narrow B (2026-12-02 ~17:45, relayed by lead:SUPERVISOR): one small stabilization plan with only the five faults that stall the machine, run in the slot 261201-1206 frees, ahead of tier 1 (261202-1059). Footprints stay off the running tier-0 plan's files."
status: running
priority: P1
blockedBy: []
base: b4a196f1caf7f1b370b59e3cda6a5f49e6fc5b1e
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-5bcerxiz6e
  - p-7ug5z2ekpr
  - p-4gmuyocd76
  - p-2pv5c5o25g
  - p-764oahrzmy
  - p-copmhjykio
  - p-sflqb47hog
created: 2026-12-02
footprint:
  - plans/261202-1740-ops-blockers-the-five-faults-that-stall-the-machine/**
  - packages/run-supervisor/rust/src/controller/scope.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - docs/platform/run-supervisor/spec.md
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/tests/wake.rs
  - apps/fgos/src/wiring/supervision.rs
  - src/session-rotation/rotate.mjs
  - test/session-rotation/rotate.test.mjs
  - core/config-standard/supervisor.yaml
  - docs/platform/supervision/spec.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - apps/fgos/tests/git_recover_confirm_dead.rs
  - scripts/run-tests.mjs
  - scripts/test-select-coverage-map.mjs
  - test/scripts/run-tests.test.mjs
  - packages/execution/engine/src/settlement/**
  - packages/execution/engine/src/assignment_runner/execute.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/rust/src/run_result/attribution.rs
  - packages/execution/rust/tests/run_result.rs
  - docs/platform/runner/contracts/unit-run-result.md
  - changelog.d/261202-1740-ops-blockers.md
  - plans/backlog/p-5bcerxiz6e-*.md
  - plans/backlog/p-7ug5z2ekpr-*.md
  - plans/backlog/p-4gmuyocd76-*.md
  - plans/backlog/p-2pv5c5o25g-*.md
  - plans/backlog/p-764oahrzmy-*.md
  - plans/backlog/p-copmhjykio-*.md
  - plans/backlog/p-sflqb47hog-*.md
  - core/config-schema/supervisor.schema.yaml
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/src/unit_run/git_port.rs
  - packages/git/rust/src/scoped_commit.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/keeper.rs
  - packages/execution/engine/tests/unit_run.rs
  - test/scripts/test-select-mutate.test.mjs
  - packages/run-supervisor/rust/src/controller/launch.rs
lead: head:lead-forgent-261202-1740-ops-bl-26ed6
host: fg-server2-jdp2bv
---

# Ops blockers: the five faults that stall the machine

The owner gave the order "narrow B" on 2026-12-02 at about 17:45, relayed by lead:SUPERVISOR by mail at 17:38. It
replaces that afternoon's A order for these items. It asks for one small stabilization plan holding only the five faults
that stall the machine, run in the slot `261201-1206` frees, before the tier-1 plan `261202-1059`. The other debt rows
(`p-x27xexadzk`, `p-rx55njw5fq`) stay on A and join their component's tier.

The evidence is the supervisor's tally for 2026-12-01 and 12-02 (`.fgos/runtime/tmp/supervisor-help-tally.tsv`):
- Request sockets died with their scope: 1240's lead three times, 2A's lead once, and every head after lead:SUPERVISOR
  crashed at 17:10. This planner's own socket was also gone when the order arrived.
- A stale supervisor head blocked a wake for 30 minutes (06:45).
- Three plans ran when the cap is two (07:11).
- Stale `fgos-test-run-*` directories filled the `/tmp` quota (22:13, 17:10).
- Tier 0 lost about two hours re-applying uncommitted unit work by patch
  (`plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261202-1340-tier-0-phase-9-handoff.md`,
  "Pre-existing dirt").

**Rows.** Fault 1 is `p-5bcerxiz6e`, fault 2 is `p-7ug5z2ekpr` and fault 3 is `p-4gmuyocd76`. Fault 4 is `p-2pv5c5o25g`
plus `p-copmhjykio` (`fgos-test-run-*` directories filling `/tmp`). Fault 5 is `p-sflqb47hog` ("a lead cannot git
commit in its own unit worktree"), which is the same failure as `p-764oahrzmy` (`fgos run` never commits a file that
was dirty before the run). Its Done-when accepts a named door or a refusal by name, so it needs no new Git grant.
Phase 5 closes both rows with the rest.

## Outcome

1. **A head's request socket outlives an OOM.** The cause is named. A run supervisor's scope has `OOMPolicy=stop`
   (`controller/scope.rs`, settled in `ds-rig5dsai5l`), so one memory-heavy child (a gate's `cargo` or `npm test`)
   stops the whole scope, and with it the head's request-socket server. After this plan, a memory-heavy child
   breaching the cap ends without taking the socket server down. Each head keeps its own failure domain, as
   `ds-rig5dsai5l` requires. A live head whose socket has no listener is also detected from outside the head and
   raised on the supervision queue, so the supervisor rotates it without the head's help (p-5bcerxiz6e).
2. **A finished or logged-out supervisor never blocks a wake.** The supervisor head ends after one wake, as the
   stateless wake was designed to. Liveness and `session rotate` treat a head whose login has expired as not live, so
   a wake or rotate starts a replacement instead of answering `already-live`, or answering `started` with no
   successor (p-7ug5z2ekpr).
3. **Admission holds the two-plan cap.** With as many plans running as the cap allows, the wake door holds every
   further ready plan with a hold code, and no per-plan `blockedBy` edit is needed. The cap counts running plans,
   whether or not their lead is live (a parked-without-lead plan counts, so the cap means plans, as the owner said).
   Its value lives in the one existing key `supervisor.maxLeads`, set to 2 for this project (p-4gmuyocd76).
4. **Leftovers are reaped.** Every running release ticket whose runner is dead is settled or named in the reap
   result. `fgos git recover` also reaps under the project's linked worktrees. Recover and a gate-start reaper no
   longer race over one checkout. A test run's `fgos-test-run-*` directory is removed when the run ends, however it
   ends, and a later run sweeps directories whose owning run is dead (p-2pv5c5o25g and the new row).
5. **A lead's dirty unit work can be committed.** A unit run commits a file inside its declared `writes` that was
   already dirty before the run, when the run passes and the file's content is the content the run ended with. Or it
   refuses by name. It is never silently judged inconclusive. A lead that inherits a worktree with uncommitted work
   commits it through `fgos run` with those paths in `writes`: no patch, no fresh worktree, no new grant (new row for
   fault 5, p-764oahrzmy).

## Acceptance criteria

1. [core] A scope fixture in which a child breaches the memory cap ends that child while the request-socket server
   keeps answering, proven in `controller/scope.rs`'s own tests: argument shape always, and a live breach where systemd is
   reachable (skipped by name where it is not). `docs/platform/run-supervisor/spec.md` names the cause and the fix. A watcher
   tick that finds a live head whose socket is not in the kernel's bound-socket table raises one
   `head-socket-dead` event naming the head (`cargo test -p fgos-supervision --test watcher`).
2. [core] A supervisor head whose wake drain is done is stopped by the next wake, which starts a fresh one, and a
   head whose login is expired counts as not live for `wake` and `session rotate`
   (`cargo test -p fgos-supervision --test wake`, `node --test test/session-rotation/rotate.test.mjs`).
3. [core] With two plans `running` (one of them with no live lead) and `supervisor.maxLeads: 2`, a wake holds a
   third ready plan with a named hold code and edits no plan (`cargo test -p fgos-supervision --test wake`). The
   config standard's doc line for `supervisor.maxLeads` says it caps running plans.
4. [core] A dead runner's release ticket is settled or named in the reap result. `fgos git recover` reaps a ticket
   and checkout under a linked worktree. A recover racing a gate-start reaper on one checkout leaves one reap and no
   error (`cargo test -p fgos-run-supervisor --test head_request`, plus a linked-worktree case in `apps/fgos/tests/git_recover_confirm_dead.rs`). A killed test run leaves no `fgos-test-run-*` directory after the next run starts
   (`node --test test/scripts/run-tests.test.mjs`).
5. [core] A unit run whose `writes` contain a file dirty before the run, and which passes, commits that file, or
   refuses with a named code (`pre-existing-dirt-...`). It is never `verdict-inconclusive`
   (`cargo test -p fgos-execution --test run_result`, `cargo test -p fgos-execution-engine --test settlement`).
   `unit-run-result.md` states the rule.
6. [core] The host step below set `supervisor.maxLeads` to 2 in the project file with its reason, and `fgos config
   show supervisor.maxLeads` answers 2.
7. [core] Each source row, and the two new rows, is set `done` with its commit, or stays open with a named reason.
   `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
   worktree>`).

## Non-goals

- `p-x27xexadzk` and `p-rx55njw5fq`, which stay on the A order and join their component's tier.
- Giving a confined lead write access to its worktree's Git admin directory, which would widen confinement. Fault 5
  is fixed through the existing run door instead. If the secretary's new row asks for the grant itself, phase 5 stops
  and the lead asks the owner once (see Beyond the rule).
- Merging failure domains or dropping the per-head scope of `ds-rig5dsai5l`.
- A capacity gate based on measured memory (`p-kvqp2ih4mf`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Socket server outlives a child's OOM | run-supervisor | survivor: the per-head scope (`controller/scope.rs`); the fix changes how a memory-heavy child is contained, not the domain boundary |
| `head-socket-dead` detection | supervision | extends the watcher tick; raised on the existing supervision queue; no new event store |
| Supervisor ends after one wake; expired login is not live | supervision | survivor: the wake door's liveness (`wake.rs` `Activity`, `stop_stuck`) and `src/session-rotation/rotate.mjs`; no second liveness rule |
| Running-plan cap at admission | supervision | survivor: key `supervisor.maxLeads` (no new key); retired: the hand `blockedBy` hold |
| Reap settles every dead ticket, also under linked worktrees | run-supervisor | survivor: `reap_leftovers` / `reap_release_checkouts` in `head_request.rs`; `fgos git recover` calls the same reaper |
| Test-run temp directories removed and swept | run-supervisor | survivor: the watchdog cleanup in `scripts/run-tests.mjs`; no second cleaner |
| Run commits pre-existing dirt inside `writes` | runner | survivor: the settlement commit and run-result attribution (`pre-existing-dirt-mutated`); retired: the silent inconclusive verdict |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The request socket outlives an OOM](phase-01-socket-outlives-oom.md) | - | packages/run-supervisor/rust/src/controller/scope.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, docs/platform/run-supervisor/spec.md | 1 | done |
| 2 | [Wake: supervisor ends, expired login not live, plan cap](phase-02-wake-door.md) | - | packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/tests/wake.rs, apps/fgos/src/wiring/supervision.rs, src/session-rotation/rotate.mjs, test/session-rotation/rotate.test.mjs, core/config-standard/supervisor.yaml, docs/platform/supervision/spec.md, `core/config-schema/supervisor.schema.yaml`, `apps/fgos/tests/supervision_verbs.rs`, `packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/tests/keeper.rs` | 1 | done |
| 3 | [Leftovers reaped](phase-03-leftovers-reaped.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/src/wiring/git_incidents.rs, apps/fgos/tests/git_recover_confirm_dead.rs, scripts/run-tests.mjs, scripts/test-select-coverage-map.mjs, test/scripts/run-tests.test.mjs | 1 | done |
| 4 | [Dirty unit work can be committed](phase-04-dirty-unit-work-committed.md) | - | packages/execution/engine/src/settlement/**, packages/execution/engine/src/assignment_runner/execute.rs, packages/execution/engine/tests/settlement.rs, packages/execution/rust/src/run_result/attribution.rs, packages/execution/rust/tests/run_result.rs, docs/platform/runner/contracts/unit-run-result.md, `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/src/unit_run/git_port.rs`, `packages/git/rust/src/scoped_commit.rs`, `packages/execution/engine/tests/unit_run.rs` | 1 | done |
| 5 | [Integrate, set the cap, close the rows](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261202-1740-ops-blockers-the-five-faults-that-stall-the-machine/reports/**, changelog.d/261202-1740-ops-blockers.md, plans/backlog/p-5bcerxiz6e-*.md, plans/backlog/p-7ug5z2ekpr-*.md, plans/backlog/p-4gmuyocd76-*.md, plans/backlog/p-2pv5c5o25g-*.md, plans/backlog/p-764oahrzmy-*.md, plans/backlog/p-copmhjykio-*.md, plans/backlog/p-sflqb47hog-*.md, `test/scripts/test-select-mutate.test.mjs`, `packages/run-supervisor/rust/src/controller/launch.rs` | 2 | parked |

The four fault phases share no file and may run at once. Phase 2 owns `apps/fgos/src/wiring/supervision.rs`, and
phase 1's watcher change stays inside the supervision crate. None of them touches a file of the running tier-0 plan
(`261202-0538`) or of `261201-1206`. Waves state only what may run together. The lead starts no more phases at once
than the machine's capacity allows. Capabilities: phases 1-4 `code:implement`, phase 5 `code:test`.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261202-1740-ops-blockers-the-five-faults-that-stall-the-machine`
and `fgos resource-check --plan plans/261202-1740-ops-blockers-the-five-faults-that-stall-the-machine`.

Prior art reused: the per-head scope and `end_dead_attempt`'s bound-socket check (`controller/scope.rs`), the
watcher tick and supervision queue, the wake door's `Activity` and `stop_stuck`, the existing key
`supervisor.maxLeads`, `reap_leftovers`/`reap_release_checkouts`, the `run-tests.mjs` watchdog cleanup, and run-result
attribution's dirty-before hashes. Missing and added: a login-expired liveness fact. Phase 2 reads it from the one
place the agent CLI records it and names that place in the supervision spec.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| set the two-plan cap in the project config | fgos config set supervisor.maxLeads 2 --reason "owner order 2026-12-01 12:50: at most two plans run at once" | supervisor |
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change. The cap is a project value the owner already ordered. If the
secretary's row for fault 5 turns out to ask for write access to the Git admin directory (a widened confinement)
rather than a way to commit, phase 4 still lands as written. The lead then asks the owner once with the five-part
question before doing more, and only that remainder waits.

### Split

Four parallel phases by file boundary, then one integration phase, landed as one plan. Each fault is one phase and
one branch, reversible by reverting its merge. The config value is reversed by `fgos config set supervisor.maxLeads 4`
with a reason.

## Owner questions

None.

## Risks and rollback

- **Containing the OOM differently changes how a gate fails.** A gate whose child is OOM-killed now fails that gate
  alone and reports it, instead of taking the head down. Phase 1 proves the socket answers after the kill, and that
  the gate reports `oom` instead of `runner-gone`.
- **A false "logged out".** A head judged logged out when it is not would be replaced while working. Phase 2 reads
  only a recorded fact (never a guess from silence) and keeps `Activity::Idle` as the stop condition, so a working
  head is never stopped.
- **The cap blocks a plan the owner wants.** The cap is one config value, and a hold names its code. The owner or
  supervisor raises the value with one `fgos config set`.
- **Committing pre-existing dirt commits something unintended.** Only paths inside the unit's declared `writes`, and
  only on a passing run, are committed. Anything else is refused by name.
- **Rollback.** Each phase is one branch; revert its merge commits, and reverse the config value as in Split.
