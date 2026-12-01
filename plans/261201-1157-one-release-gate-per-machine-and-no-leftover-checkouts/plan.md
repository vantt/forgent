---
contract: plan-v1
title: "At most one release gate runs per machine, gate checkouts share the land Cargo target, and no check checkout or running ticket outlives its gate"
description: "Step 1b item 3 of the order of all work (machine capacity): a machine-wide gate lane admits release check and release run up to a configurable ceiling (default 1, owner answer A on q-tsonah3u7m) and refuses gate-lane-busy after a bounded wait; check commands build into the land door's shared Cargo target; a check checkout is removed on every exit, leftovers of crashed gates are reaped at the next gate start and by fgos git recover, and a running ticket whose runner is dead is settled runner-gone on disk."
status: running
priority: P1
blockedBy: []
base: 0aab4ea6da6088c4a03d59d3a17dd8f88945f9f3
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-sk6z2kthec-release-stops-filling-disk-and-memory/DISCUSSION.md
  - plans/standing-orders.md
  - q-tsonah3u7m
  - p-4bz6upn27k
  - p-ibbgkehpsx
  - p-444wtbb46w
created: 2026-12-01
footprint:
  - plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/**
  - packages/run-supervisor/rust/src/lanes.rs
  - packages/run-supervisor/rust/tests/lanes.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/holder-lock/contracts/lock-registry.v1.json
  - core/config-standard/release.yaml
  - core/config-schema/release.schema.yaml
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - apps/fgos/tests/git_recover_confirm_dead.rs
  - src/session-host/head-request.mjs
  - test/session-host/head-request.test.mjs
  - docs/platform/run-supervisor/spec.md
  - docs/platform/session-host/spec.md
  - changelog.d/261201-1157-one-release-gate-per-machine.md
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/lib.rs
lead: head:lead-forgent-261201-1157-one-re-296e7
host: fg-server2-jdp2bv
---

# At most one release gate runs per machine, gate checkouts share the land Cargo target, and no check checkout or running ticket outlives its gate

Step 1b item 3 of the order of all work. The owner order of 2026-11-30 evening in `plans/standing-orders.md` names
the three parts: "One gate per machine (`q-tsonah3u7m`, answered A), a shared Rust build directory, gate checkouts
reaped". The operator session repeated the order on 2026-12-01. The design comes from discussion `ds-sk6z2kthec`
(branch `discussion/ds-sk6z2kthec-release-stops-filling-disk-and-memory`, round 3): its settled D1, plus its
provisional G3, G4, G5 and G8, which the owner's order names one by one.

That discussion is still open. This plan takes only the three ordered parts. It leaves three things to the
discussion: running the gate in its own unit and slice (G2), the `TMPDIR=/tmp/r` recipe wrapper (G6, a protected
config path, asked below), and the land track (L3-L8, D2, D3).

No `host`: no machine is named. The measured check (criterion 7) runs on whichever machine runs the plan.

## Outcome

1. **One gate per machine (D1).** Before they make a check checkout, `fgos release check --worktree` and
   `fgos release run` take a machine-scope gate lane, up to `release.gate.ceiling` (default 1).
   - A gate that gets no lane within `release.gate.waitSec` (default 1800) is refused `gate-lane-busy`. It makes
     nothing, and its ticket says why.
   - The kernel frees the lane when the gate's process dies.
   - The lane reuses the worker-seat lane mechanism (`lanes.rs` `take`), not a second lock door.
2. **Shared build directory (G3).** Check commands run with `CARGO_TARGET_DIR` set to the land door's shared target
   (`.fgos/runtime/land/cargo-target` under the main checkout). Land and release read that path from one
   definition. Each checkout is then only the source tree.
3. **No leftover checkout (G4, G5).**
   - A check checkout is removed on every exit of the gate, including an error or a panic in a check. This needs a
     guard, not a line at the end.
   - Before it makes a checkout, a gate reaps leftover `release-check-*` checkouts: those whose ticket is settled or
     whose runner is dead, and that no live process uses. It removes them through the existing
     `fgos worktree remove --delivered-to <tip> --discard-ignored` door. `fgos git recover` runs the same reaper.
   - `--keep-checkout` keeps one checkout for debugging; the reaper removes a kept checkout after 24 hours.
4. **No stale running ticket (G8).** The reaper writes a `running` release ticket whose recorded runner is judged
   dead to disk as `failed`, code `runner-gone`. Today `runner-gone` is computed only when the ticket is read
   (`src/session-host/head-request.mjs` `viewOf`), so a dead gate's file says `running` forever.

## Acceptance criteria

1. [core] With ceiling 1, a second gate started while another holds the lane waits, is refused `gate-lane-busy`
   after the configured wait, and makes no checkout. With ceiling 2 both run. A gate whose process is killed frees
   the lane (`cargo test -p fgos-run-supervisor --test lanes`, `cargo test -p fgos-run-supervisor --test head_request`).
2. [core] `release.gate.ceiling` and `release.gate.waitSec` have their defaults only in
   `core/config-standard/release.yaml` and their types in `core/config-schema/release.schema.yaml`, per the
   install/setup/doctor gate. The project config is not edited.
3. [core] A check command's environment carries `CARGO_TARGET_DIR` set to the land door's shared target, and land
   and release read the path from one definition (`cargo test -p fgos-run-supervisor --test head_request`,
   `cargo test -p fgos-supervision --test land`).
4. [core] A check that returns an error or panics leaves no checkout behind, and `--keep-checkout` keeps it
   (`cargo test -p fgos-session-host --test release`).
5. [core] Given a leftover `release-check-*` checkout of a settled ticket and one of a ticket whose runner is dead,
   both the next gate start and `fgos git recover` remove them through the worktree door, and the dead one's ticket
   is written `runner-gone`. A checkout of a live gate is never touched (`cargo test -p fgos-run-supervisor --test
   head_request`, `cargo test -p fgos --test git_recover_confirm_dead`).
6. [core] `--keep-checkout` reaches both verbs through the head request socket: it is carried in the frame, never
   dropped (`cargo test -p fgos routing`, `node --test test/session-host/head-request.test.mjs`).
7. [debt-ok] Measured on the run machine after land: two leads asking for a gate at the same time produce no ENOSPC,
   EDQUOT or OOM kill. A warm check run's `npm test` step time is recorded against the cold 1435 s, which
   `p-ibbgkehpsx` asks for. Both go in the closing report.
8. [debt-ok] `docs/platform/run-supervisor/spec.md` and `docs/platform/session-host/spec.md` state the lane, the
   shared target, the reaper and the settled ticket, and `changelog.d/261201-1157-one-release-gate-per-machine.md`
   exists.
9. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
   <integration worktree>`).

## Non-goals

- Running the gate in its own systemd unit and slice, detached from the head (G2). A head that ends still kills its
  gate's runner. After this plan that leaves no checkout and no `running` ticket behind, which is the disk and
  ticket half of `p-444wtbb46w`. The "outlives its head" half stays in `ds-sk6z2kthec`.
- Removing the `env -u FGOS_STATE_ROOT TMPDIR=/tmp/r` wrapper from the project's `release.checks` (G6). `release` is a
  protected config path (`head-permissions.v1.json` line 11), so it stays with the discussion and its owner question.
- The land track of `ds-sk6z2kthec`: per-step timing, no build when Rust is unchanged, land gates without sccache,
  CI builds the release, git-timeout under load.
- A capacity gate for seats and plan admission based on measured memory and disk (`p-kvqp2ih4mf`).

## Authority map

`fgos authority locate` answered `run-supervisor/gate-go.v1` and `gate-exit.v1` (contracts) and `runner` for the gate
sentences. Those contracts are the worker-unit gate, not the release gate. Release gates are served by the head
request door in `run-supervisor` (`release_run` and `release_check` in `head_request.rs`), with the checks rule in
`session-host` (`release.rs`), so both stay there.

| New thing | Model row | Note |
|---|---|---|
| Machine gate lane for release gates | run-supervisor | survivor: `lanes.rs` `take` (worker-seat lanes), generalised to a named pool; no new lock door. The registry gains the pool's path. If no code reads the `full-suite` lease in `lock-registry.v1.json` (only tests and fixtures mention the word), that row is renamed and reused instead of adding one |
| Config keys `release.gate.ceiling`, `release.gate.waitSec` | run-supervisor | defaults in `core/config-standard/release.yaml`; `release` is protected, and the keys are approved by q-tsonah3u7m ("one gate per machine, configurable") |
| Shared Cargo target for check commands | supervision | survivor: `LAND_CARGO_TARGET` (`packages/supervision/rust/src/land.rs:30`); moved to the lowest crate that both run-supervisor and supervision already depend on, so neither imports upward |
| Checkout removal guard on every exit | session-host | survivor: `remove_check_checkout` of the `CheckoutPorts` port; the guard calls it, with no second removal path |
| Reaper of leftover checkouts and dead running tickets | run-supervisor | survivor: the worktree remove door; called at gate start and from `fgos git recover` (`git_incidents.rs`) |
| Flag `--keep-checkout` | run-supervisor | a head request frame key, under the same carry-or-refuse rule as the other frame flags |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Gate lane, one per machine](phase-01-gate-lane.md) | - | packages/run-supervisor/rust/src/lanes.rs, packages/run-supervisor/rust/tests/lanes.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/holder-lock/contracts/lock-registry.v1.json, core/config-standard/release.yaml, core/config-schema/release.schema.yaml | 1 | done |
| 2 | [Checkout removed on every exit, shared target, keep flag](phase-02-cleanup-guard-shared-target.md) | 1 | packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/release.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json, apps/fgos/src/routing.rs, src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, `packages/git/rust/src/land.rs`, `packages/git/rust/src/lib.rs` | 2 | ready |
| 3 | [Reaper and dead tickets settled](phase-03-reaper-and-dead-tickets.md) | 2 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/src/wiring/git_incidents.rs, apps/fgos/tests/git_recover_confirm_dead.rs | 3 | ready |
| 4 | [Specs and changelog](phase-04-specs-changelog.md) | 3 | docs/platform/run-supervisor/spec.md, docs/platform/session-host/spec.md, changelog.d/261201-1157-one-release-gate-per-machine.md | 4 | ready |
| 5 | [Integrate, gate and measure](phase-05-integrate-gate-measure.md) | 1, 2, 3, 4 | plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/reports/** | 5 | ready |

The phases are serial because every code phase writes `packages/run-supervisor/rust/src/head_request.rs`, where both
gates live: one writer of that hot file per wave. Capabilities: phases 1-4 `code:implement`, phase 5 `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule. The leftover check checkouts on disk today are removed by the first gate that runs the new reaper,
never by hand.

### Beyond the rule

None. The two new keys `release.gate.ceiling` and `release.gate.waitSec` sit under the protected `release` path, but
this plan adds only their standard defaults in `core/config-standard/release.yaml` (source, reviewed at land) and
writes no project config; the owner already approved a configurable ceiling (q-tsonah3u7m, answer A, acked
2026-12-01). No grant, component, decision kind or irreversible step.

### Split

Serial phases in one release, because one file carries both gate doors. Each phase is reversible by reverting its
merge, and nothing touches state outside its worktree before it lands. The reaper's first live run removes old
leftovers through the delivery-checked worktree door, which refuses undelivered work.

## Owner questions

None. The gate ceiling keys are covered by q-tsonah3u7m. The `TMPDIR=/tmp/r` wrapper in the project's
`release.checks` (a protected path, G6) stays with discussion `ds-sk6z2kthec`, whose shaper asks it, so the owner is
not asked twice; no phase here depends on it.

## Risks and rollback

- **A long gate holds the only lane.** The second gate waits up to 30 minutes and is then refused by name. The owner
  chose that cost (q-tsonah3u7m), and the ceiling is configurable per machine.
- **Shared target and parallel builds.** Cargo locks a target directory, so two builds on it take turns instead of
  corrupting it. With ceiling 1 only a land and one gate can meet. The land test keeps proving its own path.
- **The reaper removes something live.** It touches only `release-check-*` checkouts whose ticket is settled or whose
  recorded runner the process-facts door judges dead, and the worktree door refuses undelivered work.
- **The tip for `--delivered-to`.** It is taken from the ticket's result, or else from the checkout's `HEAD` (a
  detached checkout of the released tip). Phase 3 proves both in tests.
- **Rollback.** Each phase is one branch; revert their merge commits in reverse order. The new config keys are
  additive.
