---
contract: plan-v1
title: "Clear six landing and release blockages: a lead's land carries its widened footprint and survives its plan going done, dead-runner tickets settle, the merge-slot waiters wait, bench timers stay out of systemd, fgctl repair keeps the pin"
status: withdrawn
priority: P1
blockedBy: []
host: fg-server2-jdp2bv
base: 01ab020e9b24c00a3e519249d835663f62a2f7d5
source:
  - p-izacbgl3ou
  - p-6rrwwlke77
  - p-nr4c6h5oz2
  - p-3rqqbow2zp
  - p-b74au44z64
  - p-mkhfs6wwbx
  - p-yiowsownsw
  - plans/standing-orders.md
created: 2026-12-07
footprint:
  - plans/261207-1726-clear-landing-and-release-blockages/**
  - src/session-host/head-request.mjs
  - src/session-host/head-plan.mjs
  - test/session-host/head-request.test.mjs
  - test/session-host/head-plan.test.mjs
  - apps/fgos/tests/portfolio_check.rs
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-lead/SKILL.md
  - plugins/fgOS/skills/fgos-lead/SKILL.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/supervision.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - packages/distribution/rust/src/init.rs
  - packages/distribution/rust/src/fetch.rs
  - packages/distribution/rust/src/release_rows.rs
  - packages/distribution/rust/tests/pin_drift.rs
  - packages/distribution/rust/src/timer.rs
  - scripts/event-store/v-spawn-bench.mjs
  - test/event-store/v-spawn-bench.test.mjs
  - docs/platform/packaging-distribution/spec.md
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/src/recovery.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/incidents.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/session_write_publish.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - docs/platform/session-host/spec.md
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - changelog.d/261207-1726-lead-land-footprint-and-ended-plan.md
  - changelog.d/261207-1726-dead-runner-tickets-settle.md
  - changelog.d/261207-1726-fgctl-repair-keeps-pin.md
  - changelog.d/261207-1726-scratch-projects-install-no-timer.md
  - changelog.d/261207-1726-recover-and-backlog-add-wait-for-slot.md
  - changelog.d/261207-1726-planner-claim-runs-as-ticket.md
  - plans/backlog/p-izacbgl3ou-*.md
  - plans/backlog/p-6rrwwlke77-*.md
  - plans/backlog/p-nr4c6h5oz2-*.md
  - plans/backlog/p-3rqqbow2zp-*.md
  - plans/backlog/p-b74au44z64-*.md
  - plans/backlog/p-mkhfs6wwbx-*.md
  - plans/backlog/p-yiowsownsw-*.md
---

# Clear six landing and release blockages

**Withdrawn 2026-12-07 17:37, minutes after it went ready, before admission.** The settled discussion
`plans/discussions/ds-gkn2smvs5h-speed-stability-umbrella/DISCUSSION.md` (§3 row 7, §7) already decided that no
separate plan is written for `p-izacbgl3ou`. Its rows go into plan `261207-1719-speed-stability-umbrella` (M1.1, M1.2,
M2.1, M2.2), the umbrella closes `p-izacbgl3ou`, and `p-mkhfs6wwbx` goes to plan `261205-1709` phase 1 (§3 rows 9 and
25). This plan was written from the backlog row before the umbrella landed, and it would duplicate that work. Its
phase files keep the file:line facts gathered on main at `01ab020e9b`, and the umbrella's phases may reuse them.

This is the Tier 1 small plan named in the standing order of 2026-12-07 10:40 (`plans/standing-orders.md`): six rows
that keep the merge slot, landing and release blocked. It is bound to row `p-izacbgl3ou`. `host` is fg-server2 because
the standing order puts this plan on that machine.

Each row was checked against main at `01ab020e9b`. Three read-only scouts traced the code; their file:line facts are
summarized in each phase's Facts section. Coverage by other plans:

- **`p-yiowsownsw`**: speed phase 17 (done) made only the `backlog add` catch-up wait the busy ceiling, for a plain CLI
  call. Three gaps remain: its publish step still gives up after 30 s, `git recover` waits 0 ms at every slot it takes,
  and the planner claim waits 3 s. Phase 5 and phase 6 cover them.
- **`p-3rqqbow2zp`**: unit-runs phase 10 (done) only stopped `supervisor done` from killing a running release ticket.
  A dead runner, a lost final write and a dead head socket are still open, and phase 2 covers them.
- **`p-b74au44z64`**: the plain `fgctl upgrade --from <path>` path already keeps the pin. That landed in `dd43f091f2`,
  is proven by `pin_drift.rs`, and on fg-server2 `git status .fgos/distribution.json` is clean. Two paths still rewrite
  the pin, `fgctl repair` (`init.rs:2185-2196`) and a `file://` source counted as a download (`fetch.rs:227-245`), and
  phase 3 closes both.
- **Plan `261207-1357-branch-land-gates-outside-merge-slot`** (ready) also writes `packages/git/rust/src/land.rs` and
  `apps/fgos/src/wiring/session_write_publish.rs`. This plan touches only a few lines in each: one slot-wait argument
  in each file. The overlap is left to the land door, not to a `blockedBy`. This plan does not touch
  `packages/supervision/rust/src/land.rs`.

## Outcome

- A lead's land is judged against its plan's footprint as it stands when the land runs, including every widen.
- A lead can land its final branch in the same land that sets its plan `done` and closes the cited rows, or right
  after the plan went done. The branch is never stranded.
- A head ticket whose runner died, or whose final write was lost, settles by itself.
- A head whose request socket is dead is ended and replaced by the watcher, with no manual fix.
- `fgos git recover`, `fgos backlog add` and a planner's claim wait for the merge slot up to the land door's busy
  ceiling.
- A scratch or bench project cannot install a watcher timer into the real systemd user manager, and a timer whose
  target is gone is removed.
- `fgctl repair` and a `file://` upgrade never move the tracked pin to an unpublished digest.

## Acceptance criteria

1. [core] A lead's land ticket resolves `--footprint` from `fgos supervisor footprint <dir>` when the ticket runs. A
   widen recorded after the request is honored. Proof: a new case in `test/session-host/head-request.test.mjs` (phase 1).
   Row `p-6rrwwlke77`.
2. [core] A lead whose plan reads `done` at the trunk tip, with `lead:` equal to the caller's role, can still land a
   branch or paths inside that plan's footprint. Every other verb, a `withdrawn` plan and another lead's plan stay
   refused `plan-not-found`. Proof: `test/session-host/head-plan.test.mjs` and `head-request.test.mjs` (phase 1).
   Rows `p-6rrwwlke77`, `p-nr4c6h5oz2`.
3. [core] Backlog rows read `done` together with their citing plan reading `done` in the same tree pass the backlog
   drift check. Proof: an extended `test_check_portfolio_drift_detection` in `apps/fgos/tests/portfolio_check.rs`.
   `core/skills/fgos-lead/SKILL.md` tells the lead to put the plan's `done` flip on its last land and never close rows
   by hand (phase 1). Row `p-nr4c6h5oz2`.
4. [core] A ticket whose final write failed settles `failed` with reason `write-lost`, both after a retried write and
   when the runner is still the live supervisor. A ticket whose runner is dead settles even when the owning head's
   socket is gone. `fgos request result --wait` stops when the runner is judged dead. Proof: one test each, in
   `packages/run-supervisor/rust/tests/head_request.rs` (phase 2) and `test/session-host/head-request.test.mjs`
   (phase 1). Row `p-3rqqbow2zp`.
5. [core] The watcher ends a head attempt whose request socket is unbound (cause `request-socket-unbound`) and queues
   its rotation without a manual step. Proof: `packages/supervision/rust/tests/watcher.rs` (phase 2). Row
   `p-3rqqbow2zp`.
6. [core] `fgctl repair` back to a local build, and `fgctl upgrade --from file://<dir>`, leave
   `.fgos/distribution.json` byte-identical and record the override reason in `.fgos/installation/activation.json`.
   Proof: `packages/distribution/rust/tests/pin_drift.rs` (phase 3). Row `p-b74au44z64`.
7. [core] A project whose `FGOS_STATE_ROOT` is not the default skips the watcher timer, and an owned unit whose
   `ExecStart` target or project directory is gone is removed through the orphan path. Proof: timer tests in
   `packages/distribution/rust/src/timer.rs`. The bench harness keeps systemd units under its own scratch
   `XDG_CONFIG_HOME`, proven in `test/event-store/v-spawn-bench.test.mjs` (phase 4). Row `p-mkhfs6wwbx`.
8. [core] `fgos git recover`, and the publish step of `fgos backlog add`, wait for the merge slot up to
   `BUSY_CEILING_MS` on a plain CLI call. A slot freed within that wait leads to the operation running. Proof: one test
   per door, in `packages/git/rust/tests/incidents.rs` and `apps/fgos/tests/session_write_publish.rs` (phase 5). Row
   `p-yiowsownsw`, items 1 and 3.
9. [core] A planner `session start` that claims a discussion or row, sent through the head socket, runs as a head
   ticket. Its claim waits up to `BUSY_CEILING_MS`, and a slot freed within it leads to a started planner. Proof: the
   reworked claim test in `apps/fgos/tests/supervision_verbs.rs` and a ticket case in `head-request.test.mjs` (phase 6).
   Row `p-yiowsownsw`, items 2 and 3.
10. [core] `fgos release check --worktree <integrated tree>` is green (phase 7).
11. [debt-ok] On fg-server2 the two leftover bench units in `~/.config/systemd/user` are removed by the first doctor
    run of the release that carries phase 4, recorded in `reports/closing.md`.

## Non-goals

- How long a branch land holds the merge slot. Plan `261207-1357` owns that.
- An env switch that turns timers off. The guard keys on the real state-root fact instead.
- A doctor row about an old `fgctl` binary.
- A `release.stage` recipe for this repository (the scout noted it is missing). That belongs to the rc step of the
  standing order, not to this plan.
- A shaper claim. A shaper only creates a worktree and has no slot wait.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| land ticket re-resolves the plan footprint at run time | session-host | `runTicket` asks the existing `fgos supervisor footprint` door; no new door. at: src/session-host/head-request.mjs |
| a lead's own just-ended plan is accepted for the land verb only | session-host | option on `planOfHead`; the `ENDED` filter stays for every other verb. at: src/session-host/head-plan.mjs |
| `write-lost` settle of a ticket whose final write failed | run-supervisor | grows `settle_dead_tickets`; reason value added to the existing ticket record of `run-supervisor/head-request.v1`. at: packages/run-supervisor/rust/src/head_request.rs |
| the watcher ends a dead-socket head attempt | supervision | reuses `end-dead-attempt` with `EndCause::RequestSocketUnbound` and the watcher's `dead_head_sockets`; survivor: end-dead-attempt route; retired: none. at: packages/supervision/rust/src/watcher.rs |
| timer skip for a non-default state root, and the stale-unit sweep | packaging-distribution | `Plan::Skip` and the existing `Plan::Orphan` path in `timer.rs`. at: packages/distribution/rust/src/timer.rs |
| repair and `file://` keep the pin | packaging-distribution | reuses `upgrade_pin_policy(true)`, `LOCAL_BUILD_UPGRADE_REASON`. at: packages/distribution/rust/src/init.rs |
| recover waits for the slot | git | a `wait_ms` threaded into `recover_land_within`, `acknowledge_land_within`, `release_dead_writer_land`. at: packages/git/rust/src/incidents.rs |
| planner start with a claim runs as a head ticket | session-host | reuses `startTicket`/`runTicket`; the `session start` verb in contract `run-supervisor/head-request.v1` may answer a ticket. at: src/session-host/head-request.mjs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A lead's land carries its live footprint and survives its plan going done](phase-01-lead-land-footprint-and-ended-plan.md) | - | src/session-host/head-request.mjs, src/session-host/head-plan.mjs, test/session-host/head-request.test.mjs, test/session-host/head-plan.test.mjs, apps/fgos/tests/portfolio_check.rs, core/skills/fgos-lead/SKILL.md, .agents/skills/fgos-lead/SKILL.md, plugins/fgOS/skills/fgos-lead/SKILL.md, changelog.d/261207-1726-lead-land-footprint-and-ended-plan.md | 1 | ready |
| 2 | [Dead-runner and lost-write tickets settle, dead-socket heads are replaced](phase-02-dead-runner-tickets-and-dead-socket-heads.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, changelog.d/261207-1726-dead-runner-tickets-settle.md | 1 | ready |
| 3 | [fgctl repair and file:// upgrades keep the pin](phase-03-fgctl-repair-keeps-pin.md) | - | packages/distribution/rust/src/init.rs, packages/distribution/rust/src/fetch.rs, packages/distribution/rust/src/release_rows.rs, packages/distribution/rust/tests/pin_drift.rs, changelog.d/261207-1726-fgctl-repair-keeps-pin.md | 1 | ready |
| 4 | [Scratch projects install no watcher timer and stale units are swept](phase-04-scratch-projects-install-no-timer.md) | - | packages/distribution/rust/src/timer.rs, scripts/event-store/v-spawn-bench.mjs, test/event-store/v-spawn-bench.test.mjs, docs/platform/packaging-distribution/spec.md, changelog.d/261207-1726-scratch-projects-install-no-timer.md | 1 | ready |
| 5 | [git recover and backlog add wait for the merge slot](phase-05-recover-and-backlog-add-wait-for-slot.md) | - | packages/git/rust/src/incidents.rs, packages/git/rust/src/recovery.rs, packages/git/rust/src/land.rs, packages/git/rust/tests/incidents.rs, apps/fgos/src/wiring/git_incidents.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, changelog.d/261207-1726-recover-and-backlog-add-wait-for-slot.md | 1 | ready |
| 6 | [A planner's claim runs as a head ticket and waits for the slot](phase-06-planner-claim-runs-as-ticket.md) | 1, 2 | src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/run-supervisor/contracts/head-request.v1.json, docs/platform/session-host/spec.md, core/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, changelog.d/261207-1726-planner-claim-runs-as-ticket.md | 2 | ready |
| 7 | [Integration, full gate and close](phase-07-integration-and-close.md) | 1, 2, 3, 4, 5, 6 | plans/261207-1726-clear-landing-and-release-blockages/reports/**, plans/backlog/p-izacbgl3ou-*.md, plans/backlog/p-6rrwwlke77-*.md, plans/backlog/p-nr4c6h5oz2-*.md, plans/backlog/p-3rqqbow2zp-*.md, plans/backlog/p-b74au44z64-*.md, plans/backlog/p-mkhfs6wwbx-*.md, plans/backlog/p-yiowsownsw-*.md | 3 | ready |

Every phase's capability is `code:implement`. Phase 6 waits for phases 1 and 2 only because it writes the same files
(`head-request.mjs` and its test, and `supervision.rs`). Wave 1 holds five phases with disjoint footprints, as checked
by `fgos resource-check --plan`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 7) | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
The plan splits by file boundary into five independent phases in wave 1. The claim phase follows the two phases whose
files it shares, and one integration phase closes. Every change is one step with no staged compatibility release: each
fix is internal to its door, and the reverse path is `git revert` of that phase's commit. Phase 2's watcher change and
phase 4's sweep act on live state (head attempts, systemd units) only after a release carries them, and both act only
on facts they re-prove (an unbound socket, a missing target).

## Owner questions

None. The row texts and the standing order settle the direction. Every design choice here sits inside the rows' Done
when.

## Risks and rollback

- **Ended-plan land is too wide** (phase 1). The exception covers only the land verb, only a `done` plan, and only one
  whose `lead:` equals the caller's role. The land door still judges the footprint. Rollback: revert phase 1.
- **The watcher ends a live head by mistake** (phase 2). `end-dead-attempt` re-proves that the socket is unbound and
  acts on the scope only (`scope.rs:402-450`). The test covers a bound socket that is left alone. Rollback: revert
  phase 2.
- **The stale-unit sweep removes a unit the user owns** (phase 4). It acts only on units that carry the fgOS owner
  marker `fix_managed_timer` already writes, through the existing orphan path. Rollback: revert phase 4.
- **A ticketed planner start changes what callers see** (phase 6). The reply carries a ticket id, the same shape a
  land already returns. The supervisor skill is updated in the same phase. Rollback: revert phase 6. Phases 1 to 5
  stand alone.
- **Conflict with plan 1357 at land.** The edits are a few lines of slot-wait arguments. Whichever lands second
  re-merges.

## Outstanding questions

None
