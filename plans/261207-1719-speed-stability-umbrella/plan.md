---
contract: plan-v1
title: "Speed and stability umbrella: release path, lands and head recovery in three rc milestones"
status: running
priority: P0
blockedBy:
  - 261205-1653-stabilize-unit-runs-release-and-heads
  - 261205-1653-stabilize-speed-resources-and-flaky-tests
footprint:
  - plans/261207-1719-speed-stability-umbrella/**
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/src/wiring/identity_log.rs
  - packages/git/rust/src/driver.rs
  - .github/workflows/ci.yml
  - herdr-dashboard/Cargo.toml
  - herdr-dashboard/Cargo.lock
  - scripts/**/*.sh
  - packages/observe/**
  - packages/agent-protocol/rust/src/terminal/claude.rs
  - packages/agent-protocol/contracts/fixtures/terminal/claude/**
  - packages/session-host/rust/src/pane_io.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/portfolio_check.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - src/session-host/head-plan.mjs
  - test/session-host/head-plan.test.mjs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - .fgos/config.yaml
  - test/config/**
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/wake.rs
  - src/state/runtime-coordination.mjs
  - docs/platform/git/spec.md
  - docs/platform/supervision/spec.md
  - plans/backlog/p-724nd5ouro-*.md
  - plans/backlog/p-eiwz6yypdg-*.md
  - plans/backlog/p-nncz5kvdtl-*.md
  - plans/backlog/p-sr2f5prpnl-*.md
  - plans/backlog/p-hegep72cd2-*.md
  - plans/backlog/p-mqxnwwhnf4-*.md
  - plans/backlog/p-nr4c6h5oz2-*.md
  - plans/backlog/p-6rrwwlke77-*.md
  - plans/backlog/p-yiowsownsw-*.md
  - plans/backlog/p-33ekaafjer-*.md
  - plans/backlog/p-hp7nru5cwz-*.md
  - plans/backlog/p-52fegurlvx-*.md
  - plans/backlog/p-3rqqbow2zp-*.md
  - plans/backlog/p-du3gbevrs5-*.md
  - plans/backlog/p-b74au44z64-*.md
  - plans/backlog/p-izacbgl3ou-*.md
  - plans/backlog/p-2rrz76g6lv-*.md
  - changelog.d/261207-1719-umbrella-*.md
base: 551e7184736b29766e3bcd1d6869e9d4cce3c046
host: fg-server2-jdp2bv
source:
  - plans/discussions/ds-gkn2smvs5h-speed-stability-umbrella/DISCUSSION.md
  - p-2rrz76g6lv
created: 2026-12-07
lead: head:lead-forgent-261207-1719-speed-2c4b3
---

# Speed and stability umbrella

Answers the settled discussion `ds-gkn2smvs5h` (hand-off block, D1, D2). It holds only rows no other plan holds,
cut into three release milestones; each milestone ends with one rc built by lead:SUPERVISOR by the manual route, so
heads run the fixes before the next milestone starts (D2). Plan `261207-1357-branch-land-gates-outside-merge-slot`
runs beside it in slot 2, unchanged. The running plans `261205-1653-*` close first and are never edited here.

## Outcome

- **M0.** The next rc can be built: `fgos doctor` fits in 4 GB so `fgctl upgrade` finishes, a full disk can no
  longer poison the git floor verdict, main CI is green on Linux, the supervisor can type into a stalled claude
  2.1.337 lead, and a read-only report says where the last five plans' non-unit time went (D1). rc1.
- **M1.** A land is not refused, stranded or starved: a last phase lands code, row closes and plan-done together,
  a lead's land carries widened paths, `fgos git recover` waits for the slot, a release check of a skill-editing tip
  is green, a stale `.fgos/config.yaml` is refused at land, and finished transfer chains leave the git journal. rc2.
- **M2.** Heads and tickets recover by themselves: orphaned and ENOSPC-lost tickets settle, dead-socket wakes close
  or are replaced, and doctor's remaining time is measured against the 12 s target. rc3.
- Every row of discussion §7 shows its disposition on main; the umbrella closes p-izacbgl3ou and p-2rrz76g6lv.

## Acceptance criteria

1. [core] `systemd-run --user --scope -p MemoryMax=4G fgos doctor --json` exits 0 on fg-server2 and `fgctl upgrade`
   completes its last step; the identity shared-directory row reads the state root and one doctor run's
   `ssh-keygen` spawn count falls by that row's share; `reports/m0-doctor-memory.md` names what used the memory
   (phase 1).
2. [core] A unit test in `packages/git/rust/src/driver.rs` proves a floor probe failing on an I/O error (ENOSPC)
   leaves no stored verdict and the next run probes again (phase 2).
3. [core] The first Linux CI run of `.github/workflows/ci.yml` on main after M0 passes shell-lint, cargo workspace
   and herdr-dashboard `--locked`; run id recorded in `reports/m0-close.md` (phases 3, 6).
4. [core] `packages/session-host/rust/tests/typed_wake.rs` types into an idle claude 2.1.337 pane from a recorded
   frame, and an untested version answers a named refusal, not `unknown` (phase 4).
5. [core] `reports/plan-time-split.md` names the largest non-unit cause of the last five done plans from records
   already kept (land and release tickets, question times, unit summaries) (phase 5, D1).
6. [core] A test in `apps/fgos/tests/portfolio_check.rs` lands a plan's last-phase code, its row closes and
   `status: done` in one land and is accepted (phase 7).
7. [debt-ok] p-6rrwwlke77's widen half is reproduced and fixed with a test in `apps/fgos/tests/supervision_verbs.rs`,
   or recorded in `reports/m1-widen-repro.md` as not reproducible with the attempt (phase 7).
8. [core] A test in `packages/git/rust/tests/land.rs` proves `fgos git recover` waits for a held merge slot up to
   its ceiling and then proceeds (phase 8).
9. [core] A release check of a tip that edits a skill source is green (test in
   `packages/run-supervisor/rust/tests/head_request.rs`), and a land whose `core/config-standard` change lacks its
   regenerated `.fgos/config.yaml` is refused (test under `test/config/`) (phase 9).
10. [core] A test in `packages/git/rust/tests/incidents.rs` drains finished RemoteFetch/RemotePush chains and keeps
    recovery of an interrupted transfer; `time fgos git status` on this repository answers in under 10 s after
    compaction, recorded in `reports/m1-close.md` (phases 10, 11).
11. [core] A ticket whose unit is gone or whose write hit ENOSPC settles (owning test in
    `packages/run-supervisor/rust/tests/head_request.rs`); a wake whose head lost its socket is closed or replaced
    (owning test in `packages/supervision/rust/tests/wake.rs`) (phases 12, 13).
12. [debt-ok] Doctor's remaining wall time is measured against the 12 s target in `reports/m2-doctor-time.md`, with
    the seat-binding spawns, `lock-status` and `getMainFgosDir` costs fixed where the fix stays inside an existing
    door (phase 14).
13. [core] rc1, rc2 and rc3 are each built on fg-server2 and staged to fg-server with the same digest after M0, M1
    and M2; each digest is recorded in `reports/m0-close.md`, `reports/m1-close.md`, `reports/closing.md`
    (phases 6, 11, 15).
14. [core] Every row in discussion §7 shows its disposition on main; the umbrella's rows close with their fixing
    commits; p-du3gbevrs5 (with its 24 h false-wake count, debt-ok) and p-b74au44z64 close citing `e5833f6a2e` and
    `dd43f091f2`; p-izacbgl3ou and p-2rrz76g6lv close citing this plan (phase 15).
15. [core] `npm test` and `cargo test --workspace` are green and `fgos release check --worktree <path>` passes on the
    integrated tree at each milestone close (phases 6, 11, 15).

## Non-goals

From the hand-off: p-r3qqgwtcai (merge queue with review), p-vyzy7isj3z (build once), phases 4-9 of
`261205-2218`, phase 2 of `261205-1709`, the eval engine (`261201-2353`), any change to the two running plans, to the
cap of two running plans, or to a protected config key beyond the speed plan's answered ones. The edits to the ready
plans (1709 trimmed and widened, 2218 phases 1-3 recorded shipped and 4-9 deferred, phase 7's footprint) and the
stale `open` markers of ds-pr6dpmhutx and ds-dprl34qtmj are applied by the supervisor and the secretary, not here
(hand-off "Applied elsewhere"). No new mechanism, door or Node file (RUL104, constraint list).

## Prior art

- **Reused.** Every phase corrects an existing door (discussion §3 row 12): doctor's identity rows
  (`doctor/identity.rs`, siblings already pass `state_root`), the floor probe's existing non-persistent path for
  EACCES/EROFS (`driver.rs` `probe_floor`/`record_floor`), the claude `Profile` pin and `also_tested` list
  (`terminal/claude.rs`) with the recorded-frame proof in `typed_wake.rs`, the backlog drift check
  (`portfolio.rs` `drift-done-item-plan-running`), `recover_land_within`'s existing `wait_ms` (the CLI passes 0
  today), `compact_git_journal` (`incidents.rs`, drains Worktree and Refs chains since p-djrgdijd2c),
  `settle_dead_runner`/`settle_dead_tickets` (`head_request.rs`, since `afdae23439`), and the wake's idle-stop path
  (`wake.rs`).
- **Missing.** Each row's gap named in discussion §3 rows 14-24; nothing is built that the rows do not name.
- **Fixed already, close only.** p-du3gbevrs5 (`e5833f6a2e`), p-b74au44z64 (`dd43f091f2`) (§3 rows 16, 17).

## Decisions taken in planning (inside the approved frame, reported)

- **Order inside a milestone.** Phases with disjoint files run in parallel; each milestone has one close phase that
  runs the full gate and asks lead:SUPERVISOR for the rc (D2).
- **Row closes wait for the last phase.** Closing a row while its plan runs is refused
  (`drift-done-item-plan-running`) until phase 7 lands and is released in rc2; all row closes therefore go in phase
  15's single closing land, which is also the live proof of criterion 6.
- **Preconditions, not `blockedBy`.** Phase 8 starts only after phase 1 of `261207-1357` is `done` on main (same
  `packages/git/rust/src/land.rs`). Phase 9 needs the speed plan closed, which `blockedBy` already guarantees for the
  whole plan.
- **Changelog.** Each code phase writes its own fragment `changelog.d/261207-1719-umbrella-<slug>.md`, so no fragment
  is a hot file.
- **`.fgos/config.yaml` in phase 9.** Only regenerated `@fgos:doc` lines change; if the render would change a key
  value, the phase stops and raises coordination-help instead (no protected key changes, non-goals).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| identity shared-directory row judged against the state root | identity | correction of an existing doctor row. at: apps/fgos/src/wiring/doctor/identity.rs |
| floor verdict not persisted after an I/O probe failure | git | widens the existing non-persistent branch of `probe_floor`. at: packages/git/rust/src/driver.rs |
| claude 2.1.337 pin and a named refusal for an untested version | agent-protocol | the existing `Profile` pin; refusal name in session-host's existing `TypedWake`. at: packages/agent-protocol/rust/src/terminal/claude.rs |
| done rows accepted in the same land as plan done | supervision | correction of the existing backlog drift check. at: apps/fgos/src/wiring/portfolio.rs |
| `git recover` waits for the slot up to the ceiling | git | the existing `recover_land_within` `wait_ms`. at: apps/fgos/src/wiring/git_incidents.rs |
| release check regenerates before tests; stale config refused at land | run-supervisor | existing release-check and land gate paths; config render owned by `config`. at: packages/run-supervisor/rust/src/head_request.rs |
| finished transfer chains compacted | git | grows `compact_git_journal`. at: packages/git/rust/src/incidents.rs |
| orphan and ENOSPC-lost tickets settle | run-supervisor | grows `settle_dead_runner`. at: packages/run-supervisor/rust/src/head_request.rs |
| dead-socket wake closed or replaced | supervision | the existing wake stop path. at: packages/supervision/rust/src/wake.rs |

No `declare:` row: nothing new is created.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Doctor identity row and memory under 4 GB](phase-01-doctor-identity-memory.md) | - | apps/fgos/src/wiring/doctor/identity.rs, apps/fgos/src/wiring/identity_log.rs, plans/261207-1719-speed-stability-umbrella/reports/m0-doctor-memory.md, changelog.d/261207-1719-umbrella-doctor-identity.md | 1 | done |
| 2 | [Git floor verdict not stored after an I/O error](phase-02-git-floor-io-error.md) | - | packages/git/rust/src/driver.rs, changelog.d/261207-1719-umbrella-git-floor.md | 1 | done |
| 3 | [Main CI green on Linux](phase-03-ci-green.md) | - | .github/workflows/ci.yml, herdr-dashboard/Cargo.toml, herdr-dashboard/Cargo.lock, scripts/**/*.sh, packages/observe/**, plans/261207-1719-speed-stability-umbrella/reports/m0-ci.md | 1 | done |
| 4 | [Session type on claude 2.1.337](phase-04-session-type-claude.md) | - | packages/agent-protocol/rust/src/terminal/claude.rs, packages/agent-protocol/contracts/fixtures/terminal/claude/**, packages/session-host/rust/src/pane_io.rs, packages/session-host/rust/tests/typed_wake.rs, changelog.d/261207-1719-umbrella-session-type.md | 1 | done |
| 5 | [Read-only plan time-split report](phase-05-plan-time-split.md) | - | plans/261207-1719-speed-stability-umbrella/reports/plan-time-split.md | 1 | done |
| 6 | [M0 close and rc1](phase-06-m0-close-rc1.md) | 1, 2, 3, 4, 5 | plans/261207-1719-speed-stability-umbrella/reports/m0-close.md | 2 | done |
| 7 | [Close-land and widened paths](phase-07-close-land-widen.md) | 6 | apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/portfolio_check.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, src/session-host/head-plan.mjs, test/session-host/head-plan.test.mjs, docs/platform/supervision/spec.md, plans/261207-1719-speed-stability-umbrella/reports/m1-widen-repro.md, changelog.d/261207-1719-umbrella-close-land.md | 3 | done |
| 8 | [git recover waits for the slot](phase-08-recover-waits.md) | 6 | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, apps/fgos/src/wiring/git_incidents.rs, changelog.d/261207-1719-umbrella-recover-wait.md | 3 | done |
| 9 | [Skill-edit release check and config render guard](phase-09-release-check-config-guard.md) | 6 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, .fgos/config.yaml, test/config/**, changelog.d/261207-1719-umbrella-config-guard.md | 3 | done |
| 10 | [Finished transfer chains leave the git journal](phase-10-git-journal-transfers.md) | 6 | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, docs/platform/git/spec.md, changelog.d/261207-1719-umbrella-git-journal.md | 3 | done |
| 11 | [M1 close and rc2](phase-11-m1-close-rc2.md) | 7, 8, 9, 10 | plans/261207-1719-speed-stability-umbrella/reports/m1-close.md | 4 | parked |
| 12 | [Orphan and ENOSPC-lost tickets settle](phase-12-orphan-tickets.md) | 11 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, changelog.d/261207-1719-umbrella-orphan-tickets.md | 5 | done |
| 13 | [Dead-socket wakes close or are replaced](phase-13-dead-socket-wakes.md) | 11 | packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, changelog.d/261207-1719-umbrella-dead-socket-wakes.md | 5 | done |
| 14 | [Doctor remaining time](phase-14-doctor-remaining-time.md) | 11 | apps/fgos/src/wiring/doctor/**, src/state/runtime-coordination.mjs, plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md, changelog.d/261207-1719-umbrella-doctor-time.md | 5 | done |
| 15 | [M2 close, rc3 and plan close](phase-15-m2-close-rc3.md) | 12, 13, 14 | plans/261207-1719-speed-stability-umbrella/reports/closing.md, plans/backlog/p-724nd5ouro-*.md, plans/backlog/p-eiwz6yypdg-*.md, plans/backlog/p-nncz5kvdtl-*.md, plans/backlog/p-sr2f5prpnl-*.md, plans/backlog/p-hegep72cd2-*.md, plans/backlog/p-mqxnwwhnf4-*.md, plans/backlog/p-nr4c6h5oz2-*.md, plans/backlog/p-6rrwwlke77-*.md, plans/backlog/p-yiowsownsw-*.md, plans/backlog/p-33ekaafjer-*.md, plans/backlog/p-hp7nru5cwz-*.md, plans/backlog/p-52fegurlvx-*.md, plans/backlog/p-3rqqbow2zp-*.md, plans/backlog/p-du3gbevrs5-*.md, plans/backlog/p-b74au44z64-*.md, plans/backlog/p-izacbgl3ou-*.md, plans/backlog/p-2rrz76g6lv-*.md | 6 | ready |

Milestones: M0 = waves 1-2, M1 = waves 3-4, M2 = waves 5-6 (D2). A milestone's next wave starts only after its close
phase recorded the rc digest, because the heads must run the fixes first.

Hot files: none shared inside a wave. `packages/run-supervisor/rust/src/head_request.rs` is written by phase 9
(wave 3) and phase 12 (wave 5); `apps/fgos/src/wiring/doctor/**` by phase 1 (wave 1) and phase 14 (wave 5). Across plans: phase 8 shares `packages/git/rust/src/land.rs` and its test with 1357 phase 1 (precondition
above); phase 7 shares `docs/platform/supervision/spec.md` with 1357 phase 3 (conflict met at land, advice only);
1709 shares `doctor/**` and runs after rc2 (D2). `plans/backlog.md` is regenerated at land, never hand-edited.

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its
dependencies; phases in one wave have disjoint footprints (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`).

**Capabilities.** Phases 1-4, 7-10, 12-14 are `code:implement`; phase 5 is a read-only report (`code:review`);
phases 6, 11, 15 are `code:test`. No executor, provider or model is named.

**Impact analysis.** Each code phase runs `fgos dispatch decide --for impact-analysis --json` and, when GitNexus is
full, `impact` upstream on the symbols it changes, with an `rg` cross-check of callers (large files: `land.rs`,
`head_request.rs`, `supervision.rs`, `driver.rs`, `wal.rs`); the blast radius goes in the phase's land message
notes or its report.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree at M0, M1 and M2 close (phases 6, 11, 15) | fgos release check --worktree <integration worktree> | lead |
| ask for rc1, rc2, rc3 built on fg-server2 and staged to fg-server by the manual route (standing orders 2026-12-06 07:22, 2026-12-07 10:40) | fgos supervisor raise --kind coordination-help --ref plan:261207-1719-speed-stability-umbrella --reason "<rcN: tip sha, release check ticket>" | lead |
| record a pending footprint widen inside the plan's acceptance (phase 3's flagged scripts, any traced caller) | fgos supervisor widen <plan> <paths> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Parallel phases inside each milestone and three staged releases between them: the owner chose staged rc milestones
(D2) because heads run the activated release, so a fix helps only after its rc; inside a milestone every phase is
one step whose reverse path is `git revert` of its commit and touches no outside state before it lands.

## Owner questions

None. D1 and D2 settled every direction (owner answers in chat, 2026-12-07; q-w5fytc5rlx, q-y7ud7obagy,
q-lytjlk2pvl cancelled as answered).

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| The 16 GB is not the identity row (other suspect: full event-store read in `identity_log.rs`) | medium | phase 1 measures under the 4 GB cap with and without the row before fixing; both suspects are in its footprint |
| A floor probe that now skips persistence on I/O error re-probes every run and slows lands | low | phase 2's test also asserts a successful probe still persists |
| The CI failure needs files outside phase 3's traced footprint | medium | phase 3 reads the failed-job logs first and widens through `fgos supervisor widen` |
| A new claude bump breaks typing again | medium | phase 4's named refusal makes it visible instead of `unknown`; pin bump stays a one-line change with a recorded frame |
| Accepting done rows with plan-done in one land lets a row close while the plan still runs | medium | phase 7's test keeps the refusal when the same land does not set the plan `done` |
| Compaction drops a transfer chain recovery still needs | high | phase 10's test keeps recovery of an interrupted transfer; rule written in the git spec first |
| A dead-socket wake replacement kills a live head | high | phase 13 replaces only when the host confirms the socket dead and the pane idle; owning test covers a busy pane |
| An rc is not built (supervisor busy) and the next milestone waits | low | the close phase parks with `lifts: lead:SUPERVISOR` instead of starting the next wave |

Rollback: each phase is one commit on main; `git revert` it. An rc is rolled back by activating the previous release
through lead:SUPERVISOR (fgctl), as for any rc.

## Outstanding questions

None
