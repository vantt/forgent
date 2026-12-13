---
contract: plan-v1
title: "Rust verb migration program (F0 through S7)"
description: "Move the legacy-Node CLI verbs onto the Rust host, foundations first, one layer at a time, retiring each Node path in the same change."
status: done
priority: P1
effort: 22d (F0 only; S2-S6a sized in their own plans; S1, S6b, S7 moved to 261124-1026)
branch: plan/rust-verb-migration-program
tags: [refactor, infra, host, rust, migration]
blockedBy: []
blocks: []
created: 2026-11-14
source:
  - plans/reports/research-261114-1142-rust-verb-migration-assessment.md
---

# Rust verb migration program

**Closed 2026-12-13 (status `done`).** F0, S2, S3, S4, S5 and S6a landed on `main`. Steps S1, S6b and S7 were never
started here: owner decisions D12 and D18 of `plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md` made them
phases of `plans/261124-1026-harden-next-round` (one owner each), whose T7 phase opens with the decision 78 council
(keep, shrink or delete Work; D18 and D-ADR0076, "Work is the surface"). The step rows below point to those phases. "S6b" and "S7" in `retiredBy` lines, `bridge:S6b`/`bridge:S7` labels
and test regexes are owned by that plan, whose phase 0 step 5 assigns each such row to T6, T7 or T9. See "Program close" at the end.

Program index. The research that defines the steps is
`plans/reports/research-261114-1142-rust-verb-migration-assessment.md` (on `main`; first read from `origin/main` `4f76cb385`; this plan re-read every named symbol on `origin/main` `781537524`).

**Only F0 has phase files.** (Historical: S2-S6a got their own plans; S1, S6b and S7 moved, see the close note above.) S1-S7 each get their own detailed plan (facts phase, file-disjoint phases,
parallel map) when they start, written against the code as it is then. The step rows below fix scope,
order, entry and exit, and where the owner questions fall.

## Outcome

Delivered by this plan: F0 (host foundations) and steps S2 to S6a, each landed green on its own. The end state below
("zero `legacy-cli` routes, no Node process") is re-owned by `plans/261124-1026-harden-next-round` (its acceptance items
on `legacy-cli` routes and the `legacy-node` payload); it is not this plan's acceptance any more (D18).

Original outcome: every `fgos` verb runs in the Rust host with no Node process, one step at a time, foundations first.
Each step moves a whole use-case boundary, retires the Node arm, its Node tests and its registry
special-casing in the same change (L10, design principle 8), and lands green on its own.

## Non-goals

- No new verbs, flags or behaviours (RUL104); no dual-run of a write (migration doc §11).
- No change to the `fgos.v1` envelope or the exit-code table.
- No Windows-without-Node commitment (Q2 answered (b) at S4: Node stays required until the runner layers move).
- S1, S6b and S7: re-owned by `plans/261124-1026-harden-next-round` phases 1, 3 and 5 (D12, D18, N3), not done here.
  That plan may shrink or delete Work at its decision 78 council, so their exit items are its to keep or drop.

## One-door guard (every step)

Besides the Git scan (`scripts/git-one-door-scan.mjs` and its census), three partial guards exist today: process facts
(`test/process/one-door.test.mjs`), YAML (`test/architecture.test.mjs:1278-1332`) and the holder-lock capability scan
(`test/holder-lock/driver-unavailable.test.mjs:110-140`); none scans `scripts/` or Rust (door census, section 3). F0
replaces the three with **one mechanism**: a `doors` table in `docs/architecture-manifest.json`, checked by
`test/architecture.test.mjs` (no new tool), and retires the old checks in the same change (L10).

Row shape (phase 01): `job`, `kind` (`door` or `ratchet`), `patterns`, `allowed` (paths or globs; every `scripts/` entry
carries a reason), `debt` (known leaks, visible; an entry that no longer matches fails as stale, so a fixed leak must
be removed; every entry needs a reason, and adding one is a manifest diff that review catches), `reason`, `retiredBy` (for a Node/Rust twin). The scan covers every product file in Node, Rust
and scripts (`bin/`, `src/`, `scripts/`, `apps/`, `packages/`, `.githooks/`); comment lines and Rust `#[cfg(test)] mod`
blocks do not count. A `ratchet` row (verb-wide patterns such as `renameSync(`, `Command::new(`, `child_process`) only
stops growth: it is never cited as proof of one path, here or in any later step.

*Where this lives now (re-checked 2026-12-13 on `46698287b9`):* `docs/architecture-manifest.json` is gone. The rows are
one YAML file each under `packages/component-authority/model/doors/` (85 files), owned by the `component-authority`
component; `test/architecture.test.mjs` still runs them (`checkDoors`), reading them through `fgos authority model
--json`. The rules have tightened since: every row is `kind: door` (no `ratchet` row is left), every row has a
`severity`, an `allowed` entry's `count` is exact (more matches fail, fewer are stale), and `debt` is allowed only on
the rows listed in `NAMED_DOOR_DEBT` (`test/architecture.test.mjs:1286-1287`, `:1334-1344`). A later step's leftover leak
therefore goes on a `NAMED_DOOR_DEBT` row, with its reason, or is fixed; the exit criterion below reads that way.

**Exit criterion of every step F0-S7:** each job the step owns has a `door` row that fails on any other path in the
repository, including the old Node path the step retired; any leak the step does not fix is in that row's `debt` with
its reason, and any debt the step fixed is removed (the stale check enforces it); Git jobs stay on the Git scan, whose count must not rise. F0's rows:
phase 01 (mechanism and the manifest-projection row), phase 00 part B (kernel lock primitive, holder-lock take, process
control, process facts `/proc`, canonical JSON bytes, YAML parser loads, replacing the three old guards), phase 08 (help,
lane, root, global directory, admission, fault record, argument parser, Event Store maintain and config), phase 09
(retired help names).

## Order (owner-approved, do not reorder)

```text
F0 host foundations
 -> S2 (lock, lock-status, git)  ||  S3 (events, session, gateway)
 -> S4 packaging (retire setup; port wire-agents, uninstall, init, doctor)
 -> S5 bind / dispatch decide / tool
 -> S6a Execution (tier 5) -> S6b Workflow (tier 6) -> S7 Work (tier 7)
S1 hooks (delete guard, decision-question): any time after F0 and Q1, file-disjoint, may run beside any step
```

Re-pointed 2026-12-13 (D12, D18, N3 of ds-wqsrwmiier): S6b = phase 3 (T6) and S7 = phase 5 (T7) of
`plans/261124-1026-harden-next-round`, whose order is T2–T3, T8, T6, T9, then T7 (Work last). S1 is split: the
delete guard goes to its phase 1 (T2–T3), `decision-question` and `runner/hook.mjs` go to its phase 5 (T7).

Layers stay serial. Inside one step every file-disjoint phase starts at once. Packaging (S4) comes
once the layers it reads are Rust, so `doctor`/`init` never call back into Node for a layer that has
already moved.

## Steps

| Step | Goal | Verbs | Main files (today) | Entry | Exit | Depends on | Owner question |
|---|---|---|---|---|---|---|---|
| **F0** host foundations (landed on main 2026-11-15; close report `reports/phase-261115-0117-f0-p11-docs.md`, `fd053bdcd5`) | Host owns help; route data names a native sub-verb; parity lane; the cross-cutting doors (invocation root, global directory, argument parse, store admission, fault record, Event Store maintain) have one Rust owner or a proven twin; one one-door guard mechanism with first-tier rows | none flipped (help door moves) | see "F0 file set" | this plan approved | see "F0 exit" | T9 `main()` doors settled (on main) | none |
| **S1** hook verdicts (moved 2026-12-13, not started here: the delete guard `src/git/main-checkout-delete-guard.mjs` and its hook script `scripts/main-checkout-delete-guard-hook.mjs` go to `261124-1026-harden-next-round` phase 1, T2–T3, whose council settles its authority (D12); Q1 is in backlog row `p-kmjpeyui2e`; `src/state/decision-question.mjs` and `src/runner/hook.mjs` go to phase 5, T7 (N3)) | `hook decision-question` and `hook main-checkout-delete-guard` run natively | `hook` kinds | `src/runner/hook.mjs`, `src/state/decision-question.mjs`, `scripts/main-checkout-delete-guard-hook.mjs`, `src/git/main-checkout-delete-guard.mjs` | F0 landed; **Q1 answered yes** | both kinds in the registry `native` list of `hook`; Node verdict code deleted; shared vector file read by Rust tests; `doors` rows for both verdicts | F0 | **Q1 asked here** |
| **S2** T0-T2 verbs (landed on main dfcec566b, 2026-11-15) | `lock`, `lock-status`, `git` native | 3 | `src/runner/lock-status.mjs`, `src/runner/lock-fence.mjs`, `src/git/status.mjs` | F0 landed | each verb native; Node arm, use case and their tests retired; the first store-touching native verb proves the F0 doors through the binary; every ported verb removes its own argv-parser entry from the `parse` row's debt (the last verb's step decides whether `--flag=value` stays accepted everywhere or goes away everywhere, an owner question); `doors` rows per verb | F0 | none |
| **S3** T3 verbs (landed on main 5723d8453, 2026-11-15) | `events`, `session`, `gateway` native | 3 | `src/verbs/events/*`, `src/runner/session.mjs`, `src/runner/gateway-control.mjs` | F0 landed; runs beside S2 with a file split agreed in both plans | as S2 | F0 | none |
| **S4** packaging (landed on main ec27d2be8, 2026-11-17; was planned, owner answers recorded 2026-11-15: Q3 = (a), Q2 = (b)) | retire `setup`; native `wire-agents`, `uninstall`, `init`, `doctor` | 5 | `src/setup/setup-use-case.mjs`, `src/setup/agent-wiring.mjs`, `src/setup/uninstall-project.mjs`, `src/verbs/state/init.mjs`, `src/setup/checks.mjs`, `src/setup/registrations.mjs`, `packages/distribution/rust/src/init.rs` | S2+S3 landed; **Q2, Q3 answered** | `setup` gone; the other four native or hybrid per Q3; `requires.node` per Q2 with its doctor row; `doors` rows (doctor row registry, init steps) | S2, S3 | **Q2, Q3 asked here** |
| **S5** Execution read door (all 16 phases closed on the integration head, 2026-11-18; closing commit on main `56c909b09e`; report `plans/261115-2328-execution-read-door/reports/erd-p12-close.md`; deviations: the `tool` verb was already retired, `seat-binding-route` and `agent-type-names-unique` stay on the Node bridge as `bridge:S6a`, the Node twins launch code needs are declared `debt` with `retiredBy` S6a, the parity runner was restored once and deleted, and capability step 2 and the llmAccounts-only reader rode along) | `bind()` and the executor model in Rust; `dispatch decide`/`explain`, `hook dispatch-decide`, `tool`, `agents` native | 4 | `src/runner/agent-listing.mjs`, `src/runner/execution/bind.mjs`, `src/runner/dispatch/decide.mjs`, `src/runner/dispatch/config.mjs`, `src/state/tool-registry.mjs`, `src/runner/dispatch/hook.mjs` | S4 landed; executor-model contract written (Execution owns it) S4 phase 07 item: `agent_config.rs` carries `find_agy_sub_homes` and `check_agy_sub_homes_configured` with no caller; S5 moves the `agy-sub-homes-configured` row onto them or deletes them. | one `bind()`; a `doors` row allowing only the Rust `bind` plus the remaining Node callers, named with S6a as their owner; S4 plan item: move the step's bridged doctor rows into Rust and remove them from the bridge; restore the parity runner from history for those rows and keep the S4 doctor fixtures. (`plans/261115-1501-rust-verb-migration-s4/plan.md`, Items for the program plan) | S4 | none (S6 scope follows Q2)  |
| **S6a** Execution | runner core, remaining `dispatch` subs, `run` (plan `261118-1341-s6a-execution-tier-rust`: landed 2026-11-22, last `8ed5e8cdb`; tier-5 Node partly deleted per owner decision B, the dead Node closure is backlog p-24xw2cwdvo; D-ADR0083); `worktree`, `resync-worktree` and Work's checkout wrappers (plan `261118-1455-s6a-worktree-door`, lands first, one series) | 4 | `src/verbs/worktree/*`, the checkout-lifecycle part of `src/runner/worktree.mjs`, `src/runner/execution/**`, `src/runner/dispatch/**`, `src/run-supervisor/**` (Node side) | S5 landed | tier-5 Node deleted; `doors` rows retire every tier-5 Node name; S4 plan item: move the step's bridged doctor rows into Rust and remove them from the bridge; restore the parity runner from history for those rows and keep the S4 doctor fixtures. (`plans/261115-1501-rust-verb-migration-s4/plan.md`, Items for the program plan) | S5 | scope per Q2  |
| **S6b** Workflow (moved 2026-12-13: = phase 3, T6, of `plans/261124-1026-harden-next-round`, D18; the exit items below are carried there) | `workflow` | 1 | `src/workflow/**` | S6a landed | tier-6 Node deleted; `doors` rows; S4 plan item: move the step's bridged doctor rows into Rust and remove them from the bridge; restore the parity runner from history for those rows and keep the S4 doctor fixtures. (`plans/261115-1501-rust-verb-migration-s4/plan.md`, Items for the program plan) | S6a | none  |
| **S7** Work (moved 2026-12-13: = phase 5, T7, of `plans/261124-1026-harden-next-round`, D18, after the decision 78 council; also carries S1's `src/state/decision-question.mjs` and `src/runner/hook.mjs`, N3) | Work core (replay first, writers with the §11 gates), about 52 Work and Knowledge arms, tier-7 rest of `src/runner` (`work-dispatch.mjs`, `fanout-batch.mjs`, `work-compat.mjs`, `merge.mjs`, ...), knowledge/docs verbs, `fgos-runner` entry (`bin/fgos-runner.mjs`; moved from S6a, S6a plan D3/D5) | ~52 | `src/state/**`, `src/intake/**`, `src/report/**`, `src/verbs/state/**`, `src/runner/*.mjs` tier 7 | S6b landed; Work council (decision 78) held | zero `legacy-cli` routes; migration doc §12 removal gates; every F0 twin row (argument parse, invocation fault) retired; S4 plan item: move the step's bridged doctor rows into Rust and remove them from the bridge; restore the parity runner from history for those rows and keep the S4 doctor fixtures, and move `init`'s Work-store step into Rust; delete the bridge module `src/setup/doctor-bridge.mjs` and its host caller. (`plans/261115-1501-rust-verb-migration-s4/plan.md`, Items for the program plan) | S6b | Work council  |

S2 and S3 detailed plan (one plan, file split, parallel map, owner questions Q1 and Q2): [`plans/261115-0759-rust-verb-migration-s2-s3/plan.md`](../261115-0759-rust-verb-migration-s2-s3/plan.md).
S4 detailed plan (packaging; Q2 and Q3 refined there): [`plans/261115-1501-rust-verb-migration-s4/plan.md`](../261115-1501-rust-verb-migration-s4/plan.md).

(Historical; S1 moved, see row S1.) S1 is the one step allowed to run beside another: its files (`hook` registry entry, hook verdict
modules, a new host hook handler) do not overlap S2-S7. If S1 starts while F0's phase 08 is open, it
waits: both touch `apps/fgos/src/main.rs` and `routing.rs`.

## F0 phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 00 | [Facts and baselines (part A); first-tier door rows, old guards retired (part B)](phase-00-facts-and-baselines.md) | - | docs/platform/component-boundary.md, docs/architecture-manifest.json, test/architecture.test.mjs, test/holder-lock/driver-unavailable.test.mjs, test/suite-baseline.json, test/process/one-door.test.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 1 | done |
| 01 | [Manifest artifact and one-door guard mechanism](phase-01-manifest-artifact.md) | - | packages/host-runtime/contracts/command-manifest.json, scripts/lib/rust-source.mjs, scripts/git-one-door-scan.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, scripts/export-command-selectors.mjs, test/rust-host/command-routes.test.mjs, test/cli/fgos-manifest.test.mjs, docs/architecture-manifest.json, test/architecture.test.mjs, packages/git/contracts/mutation-census.v1.json, plans/261114-2051-rust-verb-migration-program/reports/** | 1 | done |
| 02 | [Host help door](phase-02-host-help-door.md) | 00, 01, 10 | apps/fgos/src/help.rs, apps/fgos/src/main.rs, apps/fgos/tests/cli_tests.rs, apps/fgos/tests/mailbox_routes.rs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 03 | [Native and store declarations as data](phase-03-native-and-store-declarations.md) | 00, 01 | test/rust-host/fixtures/store-declaration-vectors.json, src/cli/command-registry.mjs, scripts/export-command-selectors.mjs, packages/host-runtime/contracts/command-route-annotations.json, packages/host-runtime/contracts/command-routes.json, bin/fgos.mjs, src/runner/hook.mjs, test/rust-host/command-routes.test.mjs, test/cli/fgos-manifest.test.mjs, test/cli/unknown-flag-rejection.test.mjs, test/cli/subcommand-flag-drift.test.mjs, test/cli/fgos-disconnected-worktree-guard.test.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 04 | [Worktree-tier doors: invocation root and store admission](phase-04-store-admission-authority.md) | 00 | packages/git/rust/src/invocation_root.rs, packages/git/rust/src/store_admission.rs, packages/git/rust/src/lib.rs, packages/git/node-addon/src/git.rs, src/runner/paths.mjs, packages/work-state/rust/src/lib.rs, src/runner/worktree.mjs, test/rust-host/fixtures/invocation-root-table.json, test/rust-host/invocation-root-table.test.mjs, test/runner/worktree.test.mjs, test/runner/session.test.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 05 | [Invocation-fault record: Rust writer, shared contract](phase-05-invocation-fault-authority.md) | 00 | packages/observe/rust/src/invocation_fault.rs, test/rust-host/fixtures/invocation-fault-vectors.json, packages/observe/rust/src/lib.rs, test/observe/invocation-fault-log.test.mjs, src/observe/invocation-fault-log.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 06 | [Event Store maintain, config authority and the global directory](phase-06-event-store-lifecycle-authority.md) | 00 | packages/event-store/rust/src/lifecycle.rs, packages/event-store/rust/src/lib.rs, packages/config/rust/src/lib.rs, packages/config/rust/src/machine.rs, packages/git/node-addon/src/event_store.rs, packages/git/node-addon/src/config.rs, src/event-store/maintenance.mjs, src/event-store/config.mjs, src/config/facade.mjs, src/setup/bin-discovery.mjs, src/setup/runner-config-conversion.mjs, src/runner/dispatch/confinement/backend-registry.mjs, src/runner/dispatch/confinement/resources.mjs, src/runner/dispatch/provider-capacity.mjs, test/event-store/triggers.test.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 07 | [Parity lane](phase-07-parity-lane.md) | 00, 01, 03 | test/rust-host/parity-cases/help.cases.mjs, test/rust-host/verb-parity.test.mjs, test/rust-host/harness.mjs, test/rust-host/harness.test.mjs, test/cli/helpers/fgos-cli-harness.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 10 | [Rust argument parser, shared contract](phase-10-rust-argument-parser.md) | 00 | packages/host-runtime/rust/src/cli_args.rs, test/rust-host/fixtures/parse-args-vectors.json, test/cli/parse-args-vectors.test.mjs, packages/host-runtime/rust/src/lib.rs, plans/261114-2051-rust-verb-migration-program/reports/** | 2 | done |
| 08 | [Host routing, doors and F0 guard rows](phase-08-host-routing-and-doors.md) | 02, 03, 04, 05, 06, 10 | apps/fgos/src/routing.rs, apps/fgos/src/invocation_doors.rs, apps/fgos/src/main.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/wiring/mailbox_config.rs, apps/fgos/src/wiring/mailbox_hook.rs, apps/fgos/tests/cli_tests.rs, scripts/export-command-selectors.mjs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-routes.json, packages/distribution/rust/src/lib.rs, docs/architecture-manifest.json, test/rust-host/command-routes.test.mjs, test/rust-host/help-routes.test.mjs, scripts/explain-command-route.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 3 | done |
| 09 | [Node help retirement](phase-09-node-help-retirement.md) | 07, 08 | bin/fgos.mjs, docs/architecture-manifest.json, test/architecture.test.mjs, scripts/test-proof-inventory.mjs, test/cli/fgos-manifest.test.mjs, test/rust-host/help-routes.test.mjs, test/rust-host/harness.mjs, test/rust-host/harness.test.mjs, test/rust-host/command-routes.test.mjs, test/cli/fgos-claim-2.test.mjs, test/cli/fgos-gateway.test.mjs, test/cli/dispatch-operability.test.mjs, test/cli/run-verb.test.mjs, test/rust-host/internal-routes.test.mjs, apps/fgos/src/help.rs, test/suite-baseline.json, src/cli/deprecation.mjs, test/cli/fgos-help.test.mjs, test/cli/fgos-verb-help-json.test.mjs, test/rust-host/parity-cases/help.cases.mjs, test/rust-host/verb-parity.test.mjs, plans/261114-2051-rust-verb-migration-program/reports/** | 4 | done |
| 11 | [F0 close: docs, proof consolidation, gates](phase-11-f0-close.md) | 00, 01, 02, 03, 04, 05, 06, 07, 08, 09, 10 | test/cli/fgos-disconnected-worktree-guard.test.mjs, scripts/check-decision-citation-drift.baseline.json, docs/platform/**, plans/261114-2051-rust-verb-migration-program/reports/** | 5 | done |

Waves above are the original letters as numbers (A = 1 ... E = 5; phase 00 part B ran in wave 2). Footprints are
the paths each phase file names under "Files"; the complete set, with what execution added, is "F0 file set" below.
Efforts as planned: 00 0.5d + 1d, 01 1.5d, 02 2d, 03 1.5d, 04 3d, 05 1d, 06 3.5d, 07 1.5d, 10 1d, 08 3d, 09 1.5d, 11 1d.

Critical path: 00 (part A) -> 06 -> 08 -> 09 -> 11, about 9.5 lead-days (0.5 + 3.5 + 3 + 1.5 + 1); the next longest
is 01 -> 02 -> 08 at 3.5 days before 08. Total work about 22 lead-days (the research said 11.5; the difference is that
each door's authority moves instead of being copied, the root and argument-parse doors the research counted as shared
are not equivalent yet, and the big lead's review added the guard shape, the first-tier rows and census leak rank 4).

### Parallel map

```text
Wave A:  [00 part A facts] [01 manifest + guard mechanism]                       (start together)
Wave B:  [00 part B rows] [02 help] [03 decl] [04 root+admit] [05 fault] [06 maintain+global dir] [07 parity] [10 argv]
         (04/05/06/10 need only 00A; 00B/02/03/07 need 00A+01; 02 lands after 10; 07 lands after 03)
Wave C:  [08 routing + doors + F0 guard rows]
Wave D:  [09 Node help retirement]
Wave E:  [11 close]
```

Hot files, one writer at a time, in this order:

| File | Writers in order |
|---|---|
| `apps/fgos/src/main.rs` | 02 -> 08 |
| `apps/fgos/tests/cli_tests.rs` | 02 -> 08 |
| `scripts/export-command-selectors.mjs` | 01 -> 03 -> 08 |
| `src/cli/command-registry.mjs` | 01 -> 03 -> 08 |
| `packages/host-runtime/contracts/command-routes.json` (generated) | 03 -> 08 |
| `packages/host-runtime/contracts/command-manifest.json` (generated, new) | 01 (03 and 08 regenerate; bytes must not change) |
| `test/rust-host/command-routes.test.mjs` | 01 -> 03 -> 08 -> 09 |
| `bin/fgos.mjs` | 01 -> 03 -> 09 |
| `docs/architecture-manifest.json` | 01 -> 00 (part B) -> 08 -> 09 |
| `test/architecture.test.mjs` | 01 -> 00 (part B) -> 09 |
| `test/suite-baseline.json` | 00 (part B) -> 09 |
| `test/cli/fgos-manifest.test.mjs` | 01 -> 03 -> 09 |
| `test/rust-host/harness.mjs` | 07 -> 09 |
| `test/rust-host/help-routes.test.mjs` | 08 -> 09 |
| `test/cli/fgos-disconnected-worktree-guard.test.mjs` | 03 -> 11 |
| `packages/git/node-addon/src/*.rs` | `git.rs`: 04 only; `event_store.rs`, `config.rs`: 06 only |
| `src/config/facade.mjs` and the five global-directory callers | 06 only |
| `packages/git/contracts/mutation-census.v1.json` (generated) | every phase regenerates its own; on rebase never hand-merge, rerun `node scripts/git-one-door-scan.mjs --root . --write-census` |

### Integration and landing

- Integration branch `rust-verb-migration-program/f0`, cut from `origin/main` when wave A starts.
  Each phase works in its own linked worktree on branch `rust-verb-migration-program/f0-pNN`, cut
  from the integration head when the phase starts, rebased onto it to land (fast-forward only).
- F0 lands on `main` as one series, after phase 11, by the big lead. Nothing of F0 reaches `main` alone:
  two transitional states exist only inside the branch (the route table carries both `native_kinds`
  and `native_subcommands` between 03 and 08; Node and the host both render help between 02 and 09).
- Each phase runs every test file that imports or reads a file it changes (`rg -l <symbol|file> test`),
  not only its owning test, so a break does not wait for phase 11's full suite.
- Phases never edit `CHANGELOG.md` or `Cargo.lock`. A phase that needs a new crate dependency edge
  stops and asks the F0 lead. Each phase report names the user-visible line it would add to
  `## [Unreleased]`; the big lead writes them at landing.

## Milestone: release v0.2.0-rc.9

Cut `v0.2.0-rc.9` after **both** F0 and the concurrent plan
`plans/261114-2051-capability-reads-one-door` have landed on `main` (in either order), and `npm test`,
`cargo test --workspace` and the release check are green on the merged head. The big lead confirms
no file of the "F0 file set" below is in the other plan's set before either lands; the "Collision
risk" section lists the files where a shared edit is possible.

## F0 file set (complete, for the overlap check)

Create:
- `apps/fgos/src/help.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/src/invocation_doors.rs`
- `packages/host-runtime/rust/src/cli_args.rs`
- `packages/host-runtime/contracts/command-manifest.json` (generated)
- `packages/git/rust/src/store_admission.rs`, `packages/git/rust/src/invocation_root.rs`
- `packages/observe/rust/src/invocation_fault.rs`
- `packages/event-store/rust/src/lifecycle.rs` (and, if phase 06 moves the store constructor out of the addon, the crate module that receives it)
- `packages/config/rust/src/` event-store section reader (one module; phase 06 names it)
- `test/rust-host/parity-cases/help.cases.mjs`, `test/rust-host/verb-parity.test.mjs` (both deleted again in 09)
- `test/rust-host/fixtures/store-declaration-vectors.json`, `test/rust-host/fixtures/parse-args-vectors.json`, `test/rust-host/fixtures/invocation-fault-vectors.json`
- `test/cli/parse-args-vectors.test.mjs`
- reports under `plans/261114-2051-rust-verb-migration-program/reports/`

Modify:
- `apps/fgos/src/main.rs`, `apps/fgos/src/cli_projector.rs`, `apps/fgos/src/wiring/mailbox_hook.rs`, `apps/fgos/src/wiring/mailbox_config.rs`, `apps/fgos/tests/cli_tests.rs`, `apps/fgos/tests/mailbox_routes.rs`
- `packages/host-runtime/rust/src/lib.rs`, `packages/distribution/rust/src/lib.rs`, `packages/work-state/rust/src/lib.rs` (its root walk)
- `packages/git/rust/src/lib.rs`, `packages/git/node-addon/src/git.rs`, `packages/git/node-addon/src/event_store.rs`, `packages/git/node-addon/src/config.rs`
- `packages/observe/rust/src/lib.rs`, `packages/event-store/rust/src/lib.rs`, `packages/config/rust/src/lib.rs`, `packages/config/rust/src/machine.rs`
- `packages/host-runtime/contracts/command-routes.json` (generated), `packages/host-runtime/contracts/command-route-annotations.json`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `scripts/export-command-selectors.mjs`, `scripts/test-proof-inventory.mjs` (`cliCost` help probe), `scripts/explain-command-route.mjs` (only if phase 00 finds it reads the help selectors or `native_kinds`)
- `src/cli/command-registry.mjs`, `bin/fgos.mjs`, `docs/architecture-manifest.json`
- `src/runner/hook.mjs` (one constant), `src/runner/worktree.mjs` (`admitStoreAccess`, `isSessionWorktree`), `src/runner/paths.mjs` (`resolveInvocationRoot` becomes an adapter)
- `src/observe/invocation-fault-log.mjs` (only if a shared vector row shows Node disagrees)
- `src/event-store/maintenance.mjs`, `src/event-store/config.mjs`
- global-directory choosers (phase 06): `src/config/facade.mjs`, `src/setup/bin-discovery.mjs`, `src/setup/runner-config-conversion.mjs`, `src/runner/dispatch/confinement/backend-registry.mjs`, `src/runner/dispatch/confinement/resources.mjs`, `src/runner/dispatch/provider-capacity.mjs`
- tests: `test/architecture.test.mjs`, `test/holder-lock/driver-unavailable.test.mjs` (source-scan part out), `test/rust-host/command-routes.test.mjs`, `test/rust-host/help-routes.test.mjs`, `test/rust-host/harness.mjs`, `test/rust-host/harness.test.mjs`, `test/rust-host/internal-routes.test.mjs`, `test/rust-host/invocation-root-table.test.mjs`, `test/rust-host/fixtures/invocation-root-table.json` (rows for the policies), `test/cli/helpers/fgos-cli-harness.mjs`, `test/cli/fgos-manifest.test.mjs`, `test/cli/unknown-flag-rejection.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`, `test/cli/fgos-disconnected-worktree-guard.test.mjs`, `test/cli/dispatch-retired-doors.test.mjs` (only if the hook refusal text changes), `test/cli/fgos-claim-2.test.mjs`, `test/cli/fgos-gateway.test.mjs`, `test/cli/dispatch-operability.test.mjs`, `test/cli/run-verb.test.mjs`, `test/cli/command-registry.test.mjs` and `test/rust-host/release-tree.test.mjs` (only where they read help through Node), `test/runner/worktree.test.mjs`, `test/runner/session.test.mjs`, `test/event-store/triggers.test.mjs`, the Event Store config test phase 06 names, `test/observe/invocation-fault-log.test.mjs`, `test/suite-baseline.json` (rows of the two deleted test files)
- docs: `docs/platform/component-boundary.md` (phase 00 part B: the lines naming the retired guard tests); phase 11 only: `docs/platform/host-invocation-routing/spec.md`, `.../contracts/command-route-descriptor.md`, `.../contracts/legacy-payload.md`, `docs/platform/agent-mailbox/spec.md`, `docs/platform/packaging-distribution/spec.md`, `docs/platform/observe/spec.md` and `docs/platform/observe/decisions/observe-component-architecture.md` (`nativeOnly` mentions), the Event Store, Observe, Config and Git area specs' decision-history sections, `AGENTS.md` (the "Legacy-Node CLI Ownership Boundary" paragraph only), `docs/reading-map.md` (line 144 and rows for the new source paths), `docs/platform/architecture-map.md` (one paragraph on the `doors` table), `scripts/check-decision-citation-drift.baseline.json` (only if the drift check asks)

Delete:
- `src/cli/deprecation.mjs` (its last reader is the Node help code)
- `test/cli/fgos-help.test.mjs`, `test/cli/fgos-verb-help-json.test.mjs` (owners named in phase 09)
- `test/rust-host/parity-cases/help.cases.mjs`, `test/rust-host/verb-parity.test.mjs` (created in 07, deleted in 09 with Node help; S2 re-adds the test file with its own table)
- `test/process/one-door.test.mjs` (phase 00 part B; owner: the two process rows of the `doors` table)

Added during execution (found by the phase 11 comparison of `git diff --stat origin/main...HEAD` with this list; each was needed by the phase that touched it, none is owned by another plan's collision table):
- Event Store and Config: `packages/event-store/rust/src/resolve.rs`, `packages/event-store/rust/tests/lifecycle.rs`, `src/event-store/index.mjs`, `src/event-store/native.mjs`, `test/event-store/verbs.test.mjs`; `packages/config/rust/src/event_store.rs`, `packages/config/rust/src/provider.rs`, `packages/config/rust/tests/event_store_section.rs`, `packages/config/rust/tests/machine_view.rs`, `test/config/config-door.test.mjs`, `test/config/facade.test.mjs`
- Addon and its Node loader: `packages/git/node-addon/src/lib.rs`, `packages/git/node-addon/src/marshal.rs`, `packages/git/rust/src/driver.rs` (disk-only topology read), `src/native/door.mjs`, `src/git/inspect.mjs`, `test/git/native-load.test.mjs`
- Host: `apps/fgos/src/wiring/mailbox_sync.rs`, `packages/process/rust/src/mapped.rs`, `packages/process/rust/tests/spawn_mapped.rs` (publish child without the recursion guard), `packages/observe/rust/src/sources/invocation_faults.rs`
- Node help forwarder and its proofs: `src/util/host-bin.mjs`, `test/helpers/command-manifest.mjs`, `test/rust-host/fixtures/` (spy and caller fixtures), `test/scripts/test-proof-inventory.test.mjs`, `test/cli/fgos-post-merge-2.test.mjs`, `test/cli/fgos-tool.test.mjs`, `test/runner/paths.test.mjs`, `test/setup/bin-discovery.test.mjs`
- Docs, phase 11: `docs/platform/config/spec.md`, `docs/platform/event-store/spec.md`, `docs/platform/git/spec.md`, the descriptor and legacy-payload contracts, three packaging verification docs
- `package.json` (one line: `check:before-merge` passes `--skills-dir plugins/fgOS/skills` to the drift check), `packages/git/rust/src/store_admission.rs` (a store-less mutating case)

Read-only checks (not edited): `src/setup/registrations.mjs:467-472` and `src/setup/shell-rc.mjs:122`
(the doctor probe runs `fgos --help`, which keeps working through the Node forwarder of phase 09).

### Collision risk (with `plans/261114-2051-capability-reads-one-door`)

Checked against `origin/plan/capability-reads-one-door` at `023b35130` (its plan.md and every phase file's
Modify list). F0 edits no file in that plan's Modify sets except the shared ones below. F0 does touch five files
under `src/setup/` and `src/runner/dispatch/` (phase 06, global directory: `bin-discovery.mjs`,
`runner-config-conversion.mjs`, `confinement/backend-registry.mjs`, `confinement/resources.mjs`, `provider-capacity.mjs`);
none is in the other plan's Modify sets (`provider-capacity.mjs` is only named there as prose). F0 does not edit
`src/setup/registrations.mjs` or `src/runner/execution/seat-policy.mjs`, which the other plan modifies; both appear
in F0 only as `debt` entries of `doors` rows. Shared or possibly shared files:

| File | F0 change | The other plan | Mitigation |
|---|---|---|---|
| `bin/fgos.mjs` | help code deleted (3817-4006, `main()` help branches) and replaced by a forwarder, `nativeOnly` refusal, `publicManifestEntries` import | its phase 05 ports the `plan-lint` arm (2358-2359, 2399) | different hunks; rebase |
| `test/architecture.test.mjs` | phase 01 adds the `doors` check; phase 09 drops `src/cli/deprecation.mjs` from `ARM_STATIC_IMPORTS` (1757) | its phase 06 adds a guard | different hunks; rebase |
| `docs/architecture-manifest.json` | `doors` mechanism (01) and rows (00, 08, 09); drop the `src/cli/deprecation.mjs` file row (09) | its phase 01 adds file rows and retiers `src/runner/operation-capability.mjs`; its phase 07 adds four `doors` rows in F0's shape | additive rows; whoever lands second rebases and re-runs the check; its rows wait for F0 phase 01's shape |
| `doors` debt entries naming its files | `src/runner/execution/seat-policy.mjs` (canonical JSON debt), `src/setup/registrations.mjs` (global directory debt) | it rewrites both files | if its change removes the leak, the debt entry turns stale and the check fails: whoever lands second removes the entry (the check names it) |
| `docs/reading-map.md` | phase 11 edits line 144 and adds rows for new source paths | its phase 06 edits line 158 | different rows; rebase |
| `src/runner/hook.mjs`, `src/runner/worktree.mjs`, `src/runner/paths.mjs` | one constant; the admission and root functions become adapters | not in its file set (none reads `runner.capabilities`) | none needed |
| `src/cli/command-registry.mjs` | `nativeOnly` -> `native`, predicates -> data, `HELP_SELECTORS` out, `publicManifest()` in | not in its file set; but descriptions at 1377, 2585, 2687 name `runner.capabilities` | if it later edits those strings, regenerate `command-manifest.json` |
| `packages/git/contracts/mutation-census.v1.json` | regenerated | regenerated by any product change | regenerate after the second landing |

## F0 exit criteria (measurable)

1. `fgos --help`, `fgos -h`, `fgos --help <verb> [<sub>]`, `fgos <verb> [<sub>] --help|-h [--json]`
   are answered by the host for all 80 selectors: a PATH `node` wrapper records zero Node starts over
   every help form (phase 02 test); output bytes equal the pre-F0 Node output for every case of the help
   table (phase 08 report); median wall time of `fgos --help --json` within 5 ms of `fgos config show --json`.
2. `bin/fgos.mjs` has no help renderer; a direct `node bin/fgos.mjs ... --help` is forwarded to the
   host found by `resolveHostBin`, or exits 4 with a pointer when there is none.
3. `command-routes.json` has no `native_kinds`, no `--help`/`-h` entries; the registry `native` field is
   the only source of "served natively" (no `nativeOnly`, no `NATIVE_HOOK_KINDS`).
4. Invocation root, store admission and the Event Store maintain policy and config each have one Rust
   owner that Node calls through the addon and the host calls in process. The argument parser and the
   invocation-fault writer are twins (one per language while both CLIs run), each proven equal by one
   shared vector file read by both languages, both retired at S7.
5. `run()` of the CLI test harness follows the route table; the help case table ran node-vs-host green
   before Node help was deleted.
6. One one-door mechanism besides the Git scan: the three old guards are retired and their rules are rows. `doors`
   rows exist for every F0 job and the first-tier census jobs and pass on the integration head; the check's own unit
   cases show that a match outside `allowed`/`debt`, a stale entry, a debt entry without a reason, a comment-only match and a
   `#[cfg(test)]`-only match each behave as specified. No ratchet row is cited as proof of one path.
7. Gates green on the integration head: `npm test`, `cargo test --workspace`, clippy `-D warnings`,
   `cargo fmt --all --check`, msvc and darwin checks, doc-health, decision-citation drift; the Git
   one-door scan count is not above phase 00's baseline.
8. No selector changed `route_kind` other than the two help selectors leaving the table.

## Risks (program level)

| Risk | L x I | Mitigation |
|---|---|---|
| Help bytes drift between Rust and Node renderers | M x H | exact-bytes help table node-vs-host before Node deletion (07, 08) |
| Two lanes judging one invocation differently during the window | M x H | one Rust owner for root and admission; shared vectors for the parser and the store declarations |
| Parallel phases colliding on generated files | H x L | generated files are regenerated, never hand-merged (table above) |
| Doors wired in the host with no native consumer until S2 | M x M | module-level Rust proofs in 08; S2's first store verb adds the binary wiring proof |
| One door regressing after F0 | M x H | `doors` rows in `test/architecture.test.mjs`, extended by every step; stale debt fails, new debt needs a reason and shows in review |
| F0 slips the rc.9 cut | M x M | rc.9 waits for both plans; F0 lands as one series |

Rollback: F0 lands as one series; revert the series. No data format changes: the fault log, Event
Store and `.fgos/` layouts are unchanged, so an older release reads everything F0 wrote.

## Red Team Review

### Session — 2026-11-14
**Findings:** 35 raw from 4 reviewers (Failure Mode, Assumption Destroyer, Scope and Complexity,
Security), merged to 15 (13 accepted, 2 rejected). **Severity:** 2 Critical, 10 High, 3 Medium.

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| 1 | Host root walk is not Node's `resolveInvocationRoot` (policies, Git ceiling, `found`); no root door | Critical | Accept: the root decision moves into `fgos-git` beside admission | 04, 08 |
| 2 | Predicate shapes and help words depend on `parseArgs`; Rust has no equal parser; boolean `=== true` vs present | Critical | Accept: Rust parser twin + shared vectors; boolean/valued shape rule; `declared` tolerates missing flags | 10, 03, 02, 08 |
| 3 | Fault route incompatible with `invokeHost`; Node would lose the record of a host failure (`friction-client.mjs:36-50`) | High | Accept: no route; Node keeps its writer (it must record the host's absence), Rust writer for the host, one shared vector file; the old phase 10 replaced | 05, 08 |
| 4 | `spawn_detached` is unix-only; the Event Store runs on Linux only | High | Accept: triggers run only where the Event Store runs; no Windows spawn | 08 |
| 5 | Host-spawned sync child inherits `FGOS_RUST_HOST_RECURSION_GUARD` and dies silently | High | Accept: strip it from the child env, Rust test | 08 |
| 6 | `maintain` lacks the store-construction inputs; the Event Store config refusal rule would be copied | High | Accept: constructor and config reader move to their crates | 06, 08 |
| 7 | Existing host sync-due rule in the mailbox hook (third copy) | High | Accept: phase 00 finds it, phase 06 decides one owner or records why the jobs differ | 00, 06 |
| 8 | `isSessionWorktree` imported by `test/runner/session.test.mjs` | High | Accept: cases move to the Rust owner; file added | 04 |
| 9 | `fgos-manifest.test.mjs` drift guard anchors on `publicManifestEntries`; `ARM_STATIC_IMPORTS` lists `deprecation.mjs` | High | Accept | 01, 09 |
| 10 | Merged hook refusal changes exit 1 to 4 (`dispatch-retired-doors.test.mjs:157`) | High | Accept: two refusals behind one registry lookup | 03 |
| 11 | Node door order traced wrong; the fault-log target depends on it | High | Accept: corrected order and a parity vector | 08 |
| 12 | "No Node for help" unobservable (the shim has no `node`) | High | Accept: PATH `node` wrapper proof; `node` added to the shim | 02, 07 |
| 13 | Refusing help on the Node channel breaks shell tiers 1-3 and the doctor probe; `cliCost` would time the refusal | Medium | Accept: Node forwards help to the host; `cliCost` measures the host | 09 |
| 14 | Forged `.fgos` symlink diverts the fault log | Medium | Reject: every store write follows `.fgos` by design (session worktrees are symlinks, `worktree.mjs:519-530`); the log adds no reach. The caller-supplied path concern left with the removed route | - |
| 15 | Defer host door wiring to S2 (no native consumer in F0) | Medium | Reject: owner-approved F0 item (d) "done once"; S2 and S3 run in parallel and would both edit `main.rs`. Kept small: no route, twins named | - |

Also accepted without a row: lazy Git facts and enumerated symlink cases (04), unknown-flag message
redaction in the Rust record (05; the same leak in Node `flag-check.mjs:45-52` is listed below as a
separate item), direct help spawners listed by phase 00, docs consumers of removed names (11).

### Whole-Plan Consistency Sweep
- Files reread: plan.md, phase-00 to phase-11 (phase-10 is now the argument parser).
- Decision deltas checked: 9 (root door, parser twin, fault twin without route, Linux-only triggers,
  recursion guard, config owner, sync-due owner, help forwarder, `doors` guard).
- Reconciled stale references: the `invocation-fault` internal route, the `invokeHost` client and the
  old phase 10 removed everywhere; `spawn_detached` Windows text replaced; Node door order corrected.
- Unresolved contradictions: 0.

### Session — 2026-12-13 (close)
**Scope:** the close edit (status, re-pointed rows S1/S6b/S7, acceptance, F0 re-verification, hand-offs).
**Findings:** 15 raw from 2 reviewers (Assumption Destroyer with Scope Auditor; Failure Mode Analyst with Flow Tracer
and Security Adversary), merged to 13; every one carried `file:line` evidence. **Severity:** 1 Critical, 4 High, 8 Medium.

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| 1 | Criterion "nothing left without an owner" contradicted by the hand-off list; a queue event is not an owner | Critical | Accept: backlog rows `p-kmjpeyui2e`, `p-w7s7slljx6` | Program close |
| 2 | Hand-off target `261124-1026` is an unadmitted draft | High | Reject keeping this plan `running` (D18 names one owner; two running owners contradict it); `p-kmjpeyui2e` keeps the hand-off visible if that plan is reshaped | - |
| 3 | "Delivered by" overstates D18, whose T7 may keep, shrink or delete Work | High | Accept: "re-owned by" | Non-goals, Outcome |
| 4 | F0 criteria 1, 5, 8 cannot be re-measured as worded; 7 is absolute, D-ADR0086 is baseline-relative | High | Accept: lasting vs historical split; gates judged against the base | F0 exit table |
| 5 | First argv token stored verbatim by both fault writers (vector pins it) | High | Accept as named debt: row `p-w7s7slljx6`; the index-0 rule is the observe owner's choice (advisor: a bare-word rule still leaks lowercase keys) | Named debt |
| 6 | `source` entries of the wrong kind; a cited settled discussion counts as planned | Medium | Accept: only the research report this program answers | frontmatter |
| 7 | `capped-jsonl-log` readers have no owning phase; S6a partly landed | Medium | Accept: row `p-kmjpeyui2e`; S6a's partial deletion and its remainder stated | Acceptance, Named debt |
| 8 | Proof cited as a fixture, not the owning tests | Medium | Accept | Named debt |
| 9 | Specs still say S7; the mapping lives only in a done plan | Medium | Accept: decision-history line in `docs/platform/host-invocation-routing/spec.md` | spec |
| 10 | Commit ancestry cannot fail as landing proof | Medium | Accept: each step's close report | Acceptance |
| 11 | Orphaned atomic-writer debt from F0 phase 01 | Medium | Accept: row `p-jrp477tz4r` (round 2: closed `wontfix`, not debt) | Named debt |
| 12 | D-ADR0076 cited as a ban; dead `origin/research/...` refs | Medium | Accept | header, Amendment |
| 13 | Land machinery reaction to `done` + `plan-v1` | Medium | Traced, nothing harmful; the full test run then found the portfolio reader needs a v1 phase table: fixed | F0 phases table |

### Whole-Plan Consistency Sweep (2026-12-13)
- Files reread: plan.md, the twelve phase files (status only), the routing spec entry.
- Decision deltas checked: 13; stale references reconciled: placeholders, "delivered by", dead refs, the `source`
  wording, one count and one line range (final independent sweep).
- Unresolved contradictions: 0.

### Session — 2026-12-13 (close, round 2, `ak-plan red-team`)
**Scope:** the closed plan and its branch. **Findings:** 31 raw from 4 reviewers (Security Adversary with Fact Checker,
Failure Mode Analyst with Flow Tracer, Assumption Destroyer with Scope Auditor, Scope & Complexity Critic with Contract
Verifier), merged to 16. **Severity:** 5 High, 11 Medium. Every finding carried `file:line` evidence.

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| 1 | The branch fixed trunk clippy red in files of running plan `261125-2137`, against D-ADR0086 rule 3 | High | Accept: both code commits dropped (the branch is docs only); reported as event `e4d0511230ced70a` | branch, row 7 |
| 2 | Row 7 "green" while 28 files were cleared by running them alone, not against the base | High | Accept: row 7 restated per gate; a docs-only branch cannot add code red; trunk measured with `TMPDIR` on disk | row 7 |
| 3 | F0 criterion 7's msvc, darwin and scan clauses not reported; scan grew 303 to 311 at F0 | High | Accept: stated as historical with the F0 numbers | row 7 |
| 4 | "Row shape and rules unchanged" is false (named debt list, exact counts, severity, no ratchet) | High | Accept | Where this lives now |
| 5 | Some of the 22 `S7` rows are lasting doors; a grep-to-zero in `261124-1026` would delete them | High | Accept: named, and handed to its phase 0 step 5 through `p-kmjpeyui2e` | Named debt |
| 6 | "S6b/S7 mean T6/T7" contradicts phase 0, which can assign T9 | Medium | Accept | header, Named debt, spec |
| 7 | `p-jrp477tz4r` is wrong: one writer already uses the durable door, the other is the accepted shape | Medium | Accept: row closed `wontfix` | Named debt |
| 8 | The index-0 leak reaches transcripts through `fgos metrics faults` | Medium | Accept: wording | Named debt |
| 9 | Trunk red (environment) has no owner row | Medium | Accept: event `a2a3f3933dba8c10` | row 7 |
| 10 | F0 close concerns (help-routes boundary reason, identity-dependent fault test) unplaced | Medium | Accept: row `p-zxcx57q2fz` | Acceptance |
| 11 | Stale "Items for the big lead" and Q1 text; wrong `src/util/` path | Medium | Accept | those sections |
| 12 | "Close review" duplicated the session table | Medium | Accept: deleted | Program close |
| 13 | Land keeps main's bytes on a `.rs` conflict | Medium | Accept as a separate row `p-2sckfs43kh` (land door, outside this plan) | Named debt |
| 14 | Worktree cleanup unnamed | Medium | Accept | Named debt |
| 15 | Hand-off rows not on main; they reach it with fg-server's next portfolio land | Medium | Accept as stated: the rows are events on the remote (`fgos backlog show` answers on any machine); their files ride fg-server's pending store | - |
| 16 | Criterion 6 is checked through the activated release, and an empty list would pass | Medium | Accept as wording in row 6; the empty-list guard is the component-authority owner's (`261124-1026` phase 0 recounts the rows) | row 6 |

Rejected: "the hand-off rows are empty" (each has Why, Done when and Notes, kept in its pending file); "clippy must be
guarded at land" is a new gate, recorded as an idea for the owner, not added here (RUL104).

## Amendment — big lead review of `3509d10f3` (2026-11-14)

Source: `plans/reports/research-261114-2201-one-door-census-existing-doors.md` (on `main`; the `origin/research/one-door-census` ref is gone) (sections 3, 4.4, 6, 7).

| # | Decision | Applied to |
|---|---|---|
| 1 | Row shape gains `debt` (stale-checked, reason required; no comparison with another revision and no Git call in the check, per the follow-up review of `f7c5aa506`), Rust `#[cfg(test)] mod` blocks skipped, `scripts/` entries carry a reason, globs in `allowed`, comment lines ignored, `kind: "ratchet"` never cited as proof | phase 01 |
| 2 | The three existing guards become rows in the one table; their old checks retired in the same change, each naming its owner | phase 00 part B |
| 3 | Census leak rank 4: the work-state root walk joins the root door (phase 04); the global directory goes to phase 06, the owner of the Config crate and the addon `config` file (in 04 it would put two wave-B phases on that file); two choosers stay as debt with reasons (`registrations.mjs` is edited by the capability plan; `uninstall.rs` needs a crate edge and moves with S4) | phases 04, 06, 08 |
| 4 | Phase 00 lands the first-tier rows (kernel lock primitive, process control, process facts `/proc`, canonical JSON bytes) with debt lists after phase 01's mechanism exists: phase 00 becomes part A (wave A) and part B (wave B) | phase 00, wave map |

Consistency sweep after the amendment: plan.md, phases 00, 01, 04, 06, 08 reread; deltas checked 4; stale references
reconciled (effort, waves, hot files, file set, collision table, exit criterion 6); unresolved contradictions 0.

Follow-up review of `f7c5aa506`: the "debt may only shrink against the merge base" rule is dropped (a result that
depends on a remote ref fails offline, in shallow CI and in worktrees with stale refs). The check is local: (a) a match
outside `allowed` and `debt` fails; (b) a stale `debt` entry fails; (c) new debt is a reviewed manifest diff with a
required reason. The file list comes from a filesystem walk, not `git ls-files`.

## Amendment — phase 08 hand-off (2026-11-15)

- `packages/distribution/rust/src/uninstall.rs` no longer carries its own home lookup into F0: the one-door-debt plan's phase 04 moved it (it now calls holder-lock's `home_for_state_root()`). The "global fgOS directory" row of the `doors` table therefore has no entry for it, and nothing in F0 or S4 owns that item.
- The two home rules (the state root's, HOME first on every platform; Config's `machine::global_dir`, USERPROFILE on Windows) are an open question outside F0, filed as backlog row `p-n22bigucgp`; the row keeps the state root's rule as visible debt.

## Amendment — S2/S3 owner answers (2026-11-15)

Decision log, owner via HARDEN, 2026-11-15 08:41: S23-Q1 = (b) `worktree` moves to S6a and `agents` to S5 (S2/S3 now 3 verbs each); S23-Q2 = (a) `--flag=value` and `--dir=<path>` go away everywhere, phase 13 of the S2/S3 plan; S23-Q3 = (b) `lock fence` without `--yes` lists and refuses (`lock-fence-not-confirmed`, exit 2). S23-Q4 waits on fact F11. Detail: `plans/261115-0759-rust-verb-migration-s2-s3/plan.md`.

## Validation Log

### Verification Results
- Tier: Full (12 phases). Claims checked: 64 (reviewers 24 + 40 planner spot checks).
- Verified: 58 | Failed: 6, all fixed (`recordInvocationFault` at :89, `STORE_MISSING` at :531,
  `isMainWorktree` at :508, two test files that do not exist, the addon `resolveRepo` arm returns no
  `worktreeRoot`) | Unverified: none untagged (U1-U8 in phase 00).
- No owner interview: per the common rules the planner decides what evidence settles and batches the
  rest below. Decided here: Node help forwards instead of refusing; parser and fault writer are twins
  with shared vectors; the guard is a `doors` table in the architecture test.

### Session — 2026-12-13 (close)
- Tier: Full. Claims checked: about 60 (F0 exit criteria against `46698287b9` by an independent fact checker, every
  claim the close added, a final sweep of 24 citations). Verified: all but 3; failed 3, all fixed (an order sentence
  putting T6 after T9, Q1 claimed as owned by D12, a count). Unverified: none.
- No owner interview: the scope question (port S1/S6b/S7 here, or close and re-point) was settled by the owner's own
  decisions D12, D18 and D-ADR0076 and confirmed by an independent advisor; the fault-log index-0 question went to an
  advisor and then to the observe owner as a row. Both are decisions inside the approved goal, reported, not asked.
- Contract check: `node scripts/plan-contract-check.mjs --plan plans/261114-2051-rust-verb-migration-program` ok.
- Owner answer, 2026-12-13 08:0x (decision question, option (a) of four): keep this plan `done`; S1, S6b and S7 follow
  `261124-1026-harden-next-round` as D18 says; no port in this plan.

### Session — 2026-12-13 (close, round 2, `ak-plan validate`)
- Tier: Full, verification only (the Red Team Review already carries evidence). Claims checked: 58 (every claim the
  round-2 edits added or changed). Verified: 53; failed 3, all fixed (a line range, "verbatim" for a reworded
  hand-off, and the drop of `p-jrp477tz4r` not yet recorded; it is now closed `wontfix`); unverified 2 (row
  `p-24xw2cwdvo` is no longer served by `fgos backlog show`, its plan `261122-2108` is `done`; the source pointer of
  `p-kmjpeyui2e` is in its pending file on fg-server).
- No owner interview: every round-2 finding was settled by a standing rule (D-ADR0086 rule 3 for trunk red, RUL104 for
  new mechanisms, the door model's own rules) or by evidence. One idea for the owner, not applied: a clippy land gate
  (put to the owner).
- Interview (Step 4), owner answers 2026-12-13: (1) clippy trunk red: (a) report only, `261125-2137` fixes it; the
  branch stays docs only. (2) clippy land gate: (a) track as backlog row `p-cjwu5qtesl`, no config change now.

## Owner questions (batch)

None blocks F0. Each is asked when its step starts, in the decision-question template. Closed 2026-12-13: Q1 was
never asked, because S1 never started here; it moved to backlog row `p-kmjpeyui2e`. Q2 and Q3 were settled by S4.

### Q1 (asked at S1 entry): native Rust hooks — supersede decision 76(b)?

- **What is happening:** the delete guard (`hook main-checkout-delete-guard`) and `hook decision-question`
  run in Node through the host: about 116-133 ms per call. The guard fires on about 30 % of agent Bash
  calls (9,210 of 31,000 in 22 sessions, about 17 minutes of agent wait).
- **Cause:** HARDEN decision 76(b) (2026-11-09) says "no native Rust hook unless a CLI cannot carry it".
  It predates this program. The verdicts are pure (`src/state/decision-question.mjs` 160 lines,
  `src/git/main-checkout-delete-guard.mjs` 505 lines) and the native hook lane already exists (`hook mailbox`).
- **Options:**
  - (a) Supersede 76(b) for this program: S1 ports both verdicts, about 5 lead-days; the guard's judge gets one shared vector file. Gain about 110 ms on each guarded call in every project.
  - (b) Keep 76(b): hooks stay in Node; cost stays per call; the in-process fix lowers it to about 55-70 ms at best.
- **Recommendation:** (a). Pure verdicts, existing lane, largest measured per-call saving.
- **Scope of the answer:** the two hook kinds now; `dispatch-decide` follows when S5 lands. Not other hooks.

### Q2 (asked at S4 entry): how far does "Windows without Node" go?

- **What is happening:** after F0+S4 a Node-free install, diagnose and hook set is reachable. A
  Node-free product needs S6 (runner and workflow), because skills and users call `run`, `workflow`, `dispatch`.
- **Cause:** the runner (about 43k Node lines) sits under `run`, `workflow` and most of `dispatch`; the
  release manifest's `requires.node` makes `fgctl init` refuse without Node today
  (`packages/distribution/rust/src/init.rs`, `check_node_requirement`).
- **Options:**
  - (a) Node-free install/diagnose/hooks only: make `requires.node` per route (contract 4), host refuses a legacy route by name when Node is absent, plus a doctor row. About 2 days; projects still need Node to run tasks.
  - (b) Keep Node required everywhere until S6. No cost now; no Windows benefit before S6.
  - (c) Commit S6 now as Node-free product scope: 60-120 lead-days after S5.
- **Recommendation:** (b) now; decide (c) with S5's measured port pace. (a) alone ships an install that cannot run a task.
- **Scope of the answer:** program scope and the `requires.node` packaging contract. The order is unchanged.

### Q3 (asked at S4 entry): hybrid native `init`/`doctor` with one Node sub-step?

- **What is happening:** `init` (Work store rebuild) and `doctor` (rows that judge Node-owned
  components) cannot be fully native until S7, but they sit on the install path.
- **Cause:** host spec §5 forbids routing legacy work through the native kernel; the only named bridge
  (migration doc §7.4) is for the gateway.
- **Options:**
  - (a) One "Node semantic bridge" contract (structured output, never parsed `fgos.v1`), deleted with its last user. About 2 days inside S4; two paths live during the window.
  - (b) No bridge: `init`/`doctor` stay legacy until their components move (after S7).
- **Recommendation:** (a) only if Q2 is (a) or (c); with Q2 = (b) take (b).
- **Scope of the answer:** `init` and `doctor` only; no other verb gets a bridge before S6.

## Items for the big lead (outside F0 scope)

*Superseded 2026-12-13 by "Program close › Named debt and hand-offs", which states where each item went.*

- Node `src/cli/flag-check.mjs:45-52` puts a `--flag=value` token, value included, into the unknown-flag
  message, which `recordInvocationFault` stores; a secret passed that way reaches the fault log. Separate item.
- `src/observe/capped-jsonl-log.mjs` (then under `src/util/`) keeps two non-F0 readers (`src/observe/approve-fault-log.mjs`,
  `src/runner/dispatch/provider-capacity.mjs`); they move with S7 and S6a.

## Program close (2026-12-13)

Validated against `main` at `46698287b9` (2026-12-12), then red-teamed twice and checked by an independent advisor;
findings and dispositions are in "Red Team Review", sessions of 2026-12-13.

### Acceptance criteria

- [core] Each delivered step reached `main`, evidenced by its closing report: F0
  `reports/phase-261115-0117-f0-p11-docs.md`; S2 `plans/261115-0759-rust-verb-migration-s2-s3/reports/phase-261115-1332-s2-p11-close.md`;
  S3 `.../phase-261115-1350-s3-p12-close.md`; S4 `plans/261115-1501-rust-verb-migration-s4/reports/phase-261117-0859-s4-p12-close.md`;
  S5 `plans/261115-2328-execution-read-door/reports/erd-p12-close.md`; S6a `plans/261118-1341-s6a-execution-tier-rust/reports/close.md`.
  S6a deleted tier-5 Node only partly (owner decision B); the dead closure was removed by `261122-2108` (row
  `p-24xw2cwdvo`, both done); the tier-5 Node still live (`src/runner/dispatch/**`) falls under the acceptance of
  `261124-1026` that no Node logic and no `legacy-node` payload remain.
- [core] The F0 exit criteria that describe a lasting state hold on `46698287b9`; the ones that describe the F0 landing
  itself are history, evidenced by the F0 close report. The table below says which is which.
- [core] Every item the program hands over has a named owner: a phase of `261124-1026` (D12, D18, N3, D21) or a backlog
  row (`p-kmjpeyui2e` for what that plan's phase files do not yet name, `p-w7s7slljx6` for the fault-log index-0 leak,
  `p-zxcx57q2fz` for the F0 close report's two test leftovers). Trunk red seen at close has an owner through a
  coordination event (D-ADR0086 rule 3): clippy `e4d0511230ced70a`, the environment red `a2a3f3933dba8c10`, the `native-addon` file timeout `1ae5e02dfe735dac` (correcting `dc8d3912348bab06`).

### F0 exit criteria on `46698287b9`

| # | Kind | Verdict on `46698287b9` | Evidence |
|---|---|---|---|
| 1 | lasting (host answers help); bytes and timing historical | holds | `apps/fgos/src/help.rs`, wired at `apps/fgos/src/main.rs:13`, `:374`, `:389`; byte equality and the 5 ms timing were measured at the F0 landing (`reports/phase-261115-0117-f0-p11-docs.md`, "Measurements") |
| 2 | lasting | holds | no Node help renderer; `bin/fgos.mjs:3399-3416` forwards `--help`/`-h` through `resolveHostBin` (`src/native/host-bin.mjs:16`, the plan's `src/util/host-bin.mjs` moved) and exits 4 with a pointer when no host is found; `main()` sends every help token there (`:3500`); door row `retired-node-help-renderer` |
| 3 | lasting | holds | `command-routes.json` has no `native_kinds` and no `--help`/`-h` selector; the registry `native` field is the one declaration (`src/cli/command-registry.mjs:51-53`); `nativeOnly`, `native_kinds`, `NATIVE_HOOK_KINDS`, `HELP_SELECTORS` appear only as banned patterns of door row `retired-native-declarations` |
| 4 | lasting | holds | one Rust owner each: `packages/git/rust/src/invocation_root.rs` and `store_admission.rs` (Node through `worktreeDoor`, `src/runner/paths.mjs:103-106`, `src/runner/worktree.mjs:238-242`), `packages/event-store/rust/src/lifecycle.rs`, `packages/config/rust/src/event_store.rs` (Node through `src/config/facade.mjs:126`); the twins share vector files read by both languages: `parse-args-vectors.json` (`cli_args.rs:173`, `test/cli/parse-args-vectors.test.mjs:13`) and `invocation-fault-vectors.json` (`invocation_fault.rs:394`, `test/observe/invocation-fault-log.test.mjs:230`); both still `retiredBy: S7`, owned by `261124-1026` |
| 5 | lasting (harness follows routes); the node-vs-host table historical | holds | `test/helpers/cli-entry.mjs:9`, `:17`; the help parity table ran green before phase 09 deleted it (F0 close report) |
| 6 | lasting, mechanism moved | holds | rows are 85 YAML files under `packages/component-authority/model/doors/`, checked by `checkDoors` in `test/architecture.test.mjs` (`:1398`, run at `:1545`) through `fgos authority model --json` (`:38-39`, served by the activated release, not the branch's reader); the unit cases for stale debt, debt without reason, comment and `#[cfg(test)]` skips and a match outside `allowed` are at `:1552`, `:1891`, `:1902`, `:1913`; the three old guards are gone (`test/process/one-door.test.mjs` deleted; YAML guard now row `yaml-parser-loads`; holder-lock scan now row `take-a-holder-lock-from-node`); a door row exists for every F0 job (help, lane, root, global directory, admission, fault record, argument parser, Event Store maintain, config, kernel lock, holder-lock take, process control, `/proc` facts, canonical JSON, YAML loads) |
| 7 | gates, judged against the branch-point baseline (D-ADR0086) | no new red from this branch; trunk red named with owners; two F0 clauses historical | **This branch:** it changes only this plan's directory and one paragraph of `docs/platform/host-invocation-routing/spec.md` (`git diff --name-only origin/main`), so it cannot add red to a code gate; its own gates pass: plan contract check ok, doc-health 0 findings (as on the base), citation drift no new finding. **Trunk at `46698287b9`**, measured 2026-12-13 in plain full-tree checkouts (an `fgos worktree create` checkout hides the tracked `.fgos/` files and gave false red; corrected in coordination event `4ca5294483562a35`): `cargo fmt --all --check` green; `cargo test --workspace` 5,851 passed, 0 failed; `cargo clippy --locked --workspace --all-targets -- -D warnings` red in six places (lines landed by running plan `261125-2137-domain-agnostic-item-component`; reported to it as event `e4d0511230ced70a`, not fixed here, because those files are outside this plan's footprint); `npm test` full run with `TMPDIR` on disk, during an I/O stall (load about 44): 6,224 tests, 6,112 passed, 90 failed in 21 files, 1 cancelled; those 21 files rerun on a clean checkout of `46698287b9` at low load: 5 pass, and the other 16 are each killed at the runner's 600 s per-file limit (SIGKILL) with no failed assertion, among them `native-addon` and `mailbox-live-confined` (event `dc8d3912348bab06` names the 16 and asks for an owner row); then each of the 16 alone on the same base, `TMPDIR` on disk, low load: all pass. 14 pass at default limits with 0 failures (493 tests). `native-addon` passes 11/11 with `FGOS_TEST_FILE_TIMEOUT_MS=1800000` (about 1,075 s, because it compiles the addon cold into its own temp cargo directory, over the 600 s default on this machine; trunk red, event `1ae5e02dfe735dac`). `test/terminal-control/client-route.test.mjs` passes 4/4 in 6 s with a short `TMPDIR`; with a long one its `before` hook gets `listen EINVAL` (socket path over the Unix limit) and waits until the watchdog, recorded as friction. Event `1ae5e02dfe735dac` corrects `dc8d3912348bab06`: the other 15 are not trunk red. **Final tip** (this branch, rebased on `origin/main` 2026-12-13 evening), full `npm test` with `TMPDIR` on disk and `FGOS_TEST_FILE_TIMEOUT_MS=1800000` at load 30-50: 6,429 tests, 6,351 passed, 55 failed, all in 4 files killed at the 30-minute limit, plus one lock-timeout case of `test/cli/fgos-iron-law-gate.test.mjs`; each of those 5 files then passes alone on the same tip (93, 10, 19, 11 and 12 tests, 0 failures); `native-addon` and `mailbox-live-confined` fail with `EDQUOT` (errno -122) in this machine's `/tmp` tmpfs, and with `TMPDIR` on disk `mailbox-live-confined` passes 19/19 while `native-addon` reaches the runner's 600 s file limit building the addon (event `a2a3f3933dba8c10` asks for an owner row). **F0's own clauses:** the msvc and `aarch64-apple-darwin` `cargo check` and the Git one-door scan were measured at the F0 landing and not re-run (no Rust changes here): both checks exited 0; the scan went from 303 to 311 sites with 0 undeclared, recorded as concern (5) of the F0 close report, so "count not above the baseline" held only as "no undeclared site" |
| 8 | historical | held at the F0 landing | no selector changed `route_kind` in F0 except the two help selectors (F0 close report); S2 to S6a flipped selectors on purpose since, so today's table (55 `legacy-cli`, 33 `native`) is not F0's |

### Named debt and hand-offs

- Re-owned by `261124-1026` (D21), not debt of this plan: zero `legacy-cli` routes, the `legacy-node` payload removed,
  every door row whose `retiredBy` names S6b or S7 settled. On `46698287b9`: 55 `legacy-cli` and 33 `native` routes;
  22 door rows name S6b (1) or S7 (21) in `retiredBy`. Not all 22 are twins to delete: some are lasting doors whose
  `retiredBy` text says they stay (`decide-the-lane-of-an-invocation.yaml:13`, `render-cli-help-from-the-manifest.yaml:13`,
  `classify-a-failed-event-store-child.yaml:10`, `capability-rows-hold-jobs-and-tool-abilities.yaml:11`); phase 0 step 5
  of `261124-1026` must sort them into "re-label, keep" and "retire in T6, T7 or T9", and its footprint must cover the
  22 files (`p-kmjpeyui2e` points to this section as its source); the S4 items carried in rows S6a-S7 (bridged doctor rows,
  `init`'s Work-store step, `src/setup/doctor-bridge.mjs`) are carried, reworded, in its phase 3 and phase 5 files (the parity-runner item through `p-kmjpeyui2e`).
- `p-kmjpeyui2e` (P2, host-surface): what `261124-1026` does not name yet: `scripts/main-checkout-delete-guard-hook.mjs`
  (phase 1), Q1 (supersede decision 76(b) for native hooks; never asked, because S1 never started), the two S1
  verdicts `src/state/decision-question.mjs` and `src/runner/hook.mjs` (phase 5, N3), S7's "restore the parity runner"
  item, and the two readers of `src/observe/capped-jsonl-log.mjs` (`src/runner/dispatch/provider-capacity.mjs`,
  `src/observe/approve-fault-log.mjs`), which the program said move with S6a and S7. The same request went to the
  supervisor as coordination event `fc3865e9520e2a35`.
- Not debt, row `p-jrp477tz4r` closed `wontfix`: of the two "private atomic writers" handed down by F0 phase 01,
  `writeFileAtomic` (`src/runner/dispatch/provider-credential-renewal.mjs:130`) already calls the durable-file door
  (`replaceDurably`, `src/native/door.mjs:114`), and a module-local write-then-rename such as
  `scripts/export-command-selectors.mjs:373` is the shape the door row `temp-file-name-of-a-node-write-then-rename`
  accepts ("there is no shared write helper (each module keeps its own)").
- Items for the big lead: (1) the `--flag=value` leak is closed: the unknown-flag message still quotes the token, but
  every fault writer stores it redacted (`redactMessage`, `src/observe/invocation-fault-log.mjs:69`, used at `:137`;
  `redact_message`, `packages/observe/rust/src/invocation_fault.rs:105`), owned by the tests
  `test/observe/invocation-fault-log.test.mjs` (the `messageRedaction` vectors) and `message_redaction_follows_the_shared_vectors`.
  It leaves one exception, found by the close red team: both writers keep argv index 0 verbatim, so a secret typed as
  the verb is stored raw in the git-ignored local log, and `fgos metrics faults` prints the records whole
  (`packages/observe/rust/src/metrics_cli/faults.rs:56`), so a triage run copies the secret into an agent's transcript;
  the index-0 rule is the observe owner's choice, row
  `p-w7s7slljx6` (P2, observe). (2) The `capped-jsonl-log` readers: row `p-kmjpeyui2e` above.
- Step names stay a glossary until `261124-1026` rewrites them: `retiredBy: S6b|S7` in door rows,
  `bridge:S6b`/`bridge:S7` doctor-registry labels and the regexes in `test/architecture.test.mjs` are owned by that plan,
  whose phase 0 step 5 assigns each row to T6, T7 or T9. The host-invocation-routing spec's decision history records
  this for its own items; door rows and doctor labels are read through this paragraph.
- Found by the close red team, outside this plan: a land that conflicts on a hand-written Rust file keeps main's whole
  file without refusing (`packages/supervision/rust/src/land.rs:2479-2499`), row `p-2sckfs43kh` (P1, supervision).
- Cleanup after the land (fg-server): the worktree `forgent-worktrees/rvmp-close` (branch
  `plan/rust-verb-migration-program`) goes through `fgos worktree remove --delivered-to origin/main`; the measuring
  checkouts were removed at close.
