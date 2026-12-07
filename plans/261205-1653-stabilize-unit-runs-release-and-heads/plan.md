---
contract: plan-v1
title: "Stabilize unit runs, the release run and two head doors: repeated flags reach the worker, a retry keeps its files, a release applies the tree it checked, a planner can finish a draft plan"
description: "Plan A1 of the owner's order of 2026-12-05 16:39: sections 1 and 2 of the open-backlog sweep plus four section-3 rows. Every row was checked open on main at 36ef70b11e; rows already fixed are closed with evidence, rows only a live window can prove are recorded, rows with no repository fix are named and left out."
status: running
priority: P1
blockedBy:
  - 261205-0611-stabilize-land-door-gate-and-reads
base: 1faf68a144d14c26c070b2a4d08d8992b527f1a5
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/reports/supervisor-261205-1545-open-backlog-sweep.md
  - p-45ttz25w25
  - p-pkznweczr4
  - p-2bkxg66zki
  - p-wqmjucpx44
  - p-i2nsdjgwuz
  - p-d3vxsgz6to
  - p-z5swnbvzm2
  - p-ate7pcs23w
  - p-lqjyc7umub
  - p-h2bwtllngz
  - p-oimxdmixfn
  - p-fgi5l7xhzn
  - p-xfydaawll4
  - p-dkkodseo63
  - p-or42hivv6m
  - p-qejablaj6w
  - p-xagoeec2i4
  - p-yfpixqfmdq
  - p-sh2geqn5zz
  - p-zqhl44dv3e
  - p-yzt2tjdtfi
  - p-ufv3u65p3s
  - p-vxklimatrs
  - p-l342hyqutt
  - p-avjhx3gxas
  - p-c3a41d07
  - p-ufhofv22m3
  - p-a5m3ezs4v4
  - p-ogziciqtrb
  - p-rruuyqwz3o
  - p-d2dc4f2e
  - p-4bkfiw7d3j
  - p-47dtc3qfi5
  - p-atqxw6gly4
created: 2026-12-05
footprint:
  - plans/261205-1653-stabilize-unit-runs-release-and-heads/**
  - apps/fgos/src/routing.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/src/unit_run/provider_limit.rs
  - packages/execution/engine/src/accounts/rotation.rs
  - packages/execution/engine/src/assignment_runner/legality.rs
  - packages/execution/engine/src/assignment_runner/lease.rs
  - packages/execution/engine/src/accounts/account_probe.rs
  - packages/execution/engine/src/transport_round/round.rs
  - packages/execution/engine/src/confinement/driver/bwrap.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/tests/accounts.rs
  - packages/execution/engine/tests/assignment_runner.rs
  - packages/execution/engine/tests/credentials.rs
  - packages/execution/engine/tests/transport_round.rs
  - packages/execution/engine/tests/confinement_driver.rs
  - packages/run-supervisor/rust/src/controller/trust_store.rs
  - packages/git/rust/src/sync.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - docs/platform/git/spec.md
  - packages/execution/rust/src/hook.rs
  - packages/execution/rust/src/runner_check.rs
  - packages/execution/contracts/executor-model.v1.json
  - packages/execution/rust/tests/golden_executor_model.rs
  - apps/fgos/src/wiring/doctor/execution.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/doors/execution-doctor-judgments.yaml
  - core/config-standard/runner.yaml
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/rust/tests/authoring_equivalence.rs
  - packages/config/rust/tests/golden_migrate.rs
  - packages/distribution/rust/src/init.rs
  - packages/distribution/rust/src/verify.rs
  - packages/distribution/rust/src/release_rows.rs
  - apps/fgctl/src/help.rs
  - apps/fgctl/tests/cli_surface.rs
  - apps/fgctl/tests/git_wal_activation_gate.rs
  - test/install/install-sh.test.mjs
  - test/rust-host/fgctl-init-fixture.mjs
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/supervision.rs
  - docs/platform/packaging-distribution/spec.md
  - src/session-host/head-plan.mjs
  - test/session-host/head-plan.test.mjs
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - changelog.d/**
  - plans/backlog/p-45ttz25w25-*.md
  - plans/backlog/p-pkznweczr4-*.md
  - plans/backlog/p-2bkxg66zki-*.md
  - plans/backlog/p-wqmjucpx44-*.md
  - plans/backlog/p-i2nsdjgwuz-*.md
  - plans/backlog/p-d3vxsgz6to-*.md
  - plans/backlog/p-z5swnbvzm2-*.md
  - plans/backlog/p-ate7pcs23w-*.md
  - plans/backlog/p-lqjyc7umub-*.md
  - plans/backlog/p-h2bwtllngz-*.md
  - plans/backlog/p-oimxdmixfn-*.md
  - plans/backlog/p-fgi5l7xhzn-*.md
  - plans/backlog/p-xfydaawll4-*.md
  - plans/backlog/p-dkkodseo63-*.md
  - plans/backlog/p-or42hivv6m-*.md
  - plans/backlog/p-qejablaj6w-*.md
  - plans/backlog/p-xagoeec2i4-*.md
  - plans/backlog/p-yfpixqfmdq-*.md
  - plans/backlog/p-sh2geqn5zz-*.md
  - plans/backlog/p-zqhl44dv3e-*.md
  - plans/backlog/p-yzt2tjdtfi-*.md
  - plans/backlog/p-ufv3u65p3s-*.md
  - plans/backlog/p-vxklimatrs-*.md
  - plans/backlog/p-l342hyqutt-*.md
  - plans/backlog/p-avjhx3gxas-*.md
  - plans/backlog/p-c3a41d07-*.md
  - plans/backlog/p-ufhofv22m3-*.md
  - plans/backlog/p-a5m3ezs4v4-*.md
  - plans/backlog/p-ogziciqtrb-*.md
  - plans/backlog/p-rruuyqwz3o-*.md
  - plans/backlog/p-d2dc4f2e-*.md
  - plans/backlog/p-4bkfiw7d3j-*.md
  - plans/backlog/p-47dtc3qfi5-*.md
  - plans/backlog/p-atqxw6gly4-*.md
  - packages/execution/contracts/decide.v1.json
  - packages/execution/contracts/core-runner-config/core-runner-config.v1.json
  - apps/fgos/src/wiring/doctor/mod.rs
  - packages/execution/engine/src/assignment_runner/terminal_args.rs
  - packages/execution/rust/src/runner_config/mod.rs
  - scripts/lib/git-one-door-declarations.v1.json
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - test/setup/registrations.test.mjs
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - apps/fgos/tests/cli_tests.rs
  - test/runner/loop-worker-fixture.helper.mjs
  - packages/run-supervisor/contracts/head-request.v1.json
  - docs/platform/supervision/spec.md
  - packages/run-supervisor/rust/Cargo.toml
  - Cargo.lock
  - apps/fgos/src/wiring/dispatch_subs/probes.rs
  - apps/fgos/src/wiring/dispatch_subs/tests.rs
  - core/config-standard/release.yaml
  - core/config-schema/release.schema.yaml
  - scripts/build-rust-distribution.mjs
  - test/rust-host/release-tree.test.mjs
  - apps/fgctl/src/main.rs
  - packages/distribution/rust/src/fetch.rs
  - apps/fgos/src/wiring/dispatch_decide.rs
lead: head:lead-forgent-261205-1653-stabil-262cf
host: fg-server2-jdp2bv
---

# Stabilize unit runs, the release run and two head doors

The owner's order of 2026-12-05 16:39, relayed by the secretary (queue event 8c8478e1178ea196): after plan
`261205-0611`, three small stability and speed plans from ds-mqxkeqf44j. This is **A1**: sections 1 and 2 of
`plans/reports/supervisor-261205-1545-open-backlog-sweep.md`, plus p-vxklimatrs, p-ogziciqtrb, p-rruuyqwz3o and
p-ufv3u65p3s from section 3. A2 (sections 4 and 5) and A3 (section 6) are separate plans. The owner's addendum
(queue event 2a2c2ec23ec948df) applies: a fix that touches Node code fitting a move to Rust is planned as that move.

Every row was read on main at 36ef70b11e with its earlier plan's disposition, the code and its owning test (read-only
scouting 2026-12-05 16:45). What that check found decides each row's place:

| Rows | Where they go | Why |
|---|---|---|
| 23 rows | phases 1-11 | open, with a fix in this repository |
| p-l342hyqutt, p-avjhx3gxas, p-c3a41d07 | closed in phase 12 | already done on main or superseded, evidence below |
| p-ufhofv22m3, p-a5m3ezs4v4, p-ogziciqtrb, p-rruuyqwz3o, p-d2dc4f2e, p-4bkfiw7d3j, p-47dtc3qfi5, p-atqxw6gly4 | recorded in phase 12 | the code is on main; only a live window or count proves the row |
| p-7bpw76lws4 | none | already dropped as a duplicate of p-qejablaj6w |
| p-sejldapfcy | moved to A2 | adding `cargo test` to the land gates changes the protected `land` key; its owner question would hold every A1 phase, while A2 waits on A1 anyway |
| p-h4iivn52op, p-xd3yfovkgm, p-hmgeirtvfb, p-cf1280a6, p-zyxiffe2kh | left open, not in this plan | no repository fix exists today (named under Non-goals) |

Evidence for the three closures: p-l342hyqutt, `check_prefer_targets` (`packages/execution/rust/src/runner_check.rs`) refuses
a prefer of an undeclared invocation on every load, proved by the vector "validate: a prefer that pins an undeclared
invocation is refused" (`packages/execution/contracts/executor-model.v1.json`, `046ee5547d`), replayed by
`golden_executor_model.rs`. p-avjhx3gxas, land regenerates the census (`77536ba638`, `.fgos/config.yaml`
`land.regenerate`), proved by `a_conflicting_census_lands_regenerated` in `packages/supervision/rust/tests/land.rs`.
p-c3a41d07, the attempt-owned v2 marker and `056dac6639` removed the pane binding the row asks to move; only adopt
removes attempt homes now (`packages/execution/engine/src/confinement/cleanup/orphans.rs`).

**Decided here, inside the approved frame, and reported** (owner-communication: decide when the analysis picks
clearly):

- p-xagoeec2i4 (fgctl exit 2 means both "usage" and "activated but not ready"): usage moves to exit 4, as
  `packages/host-runtime/contracts/exit-codes.v1.json` already says. The contract settles it; the ambiguity now breaks
  the release rollback (p-qejablaj6w).
- p-yfpixqfmdq (activation of a release older than the `git-wal-v1` addon): option (a) of the row, the refusal keeps
  refusing and names the next step. It is the only option that adds no mechanism (RUL104).
- p-qejablaj6w: the release run hands the apply step the tree it checked, in code; the `release` recipe is not
  changed. If the fix cannot be made without changing the recipe, phase 9 stops and asks.
- p-lqjyc7umub: a runner-config refusal with no code gets one default code, so the dispatch hook blocks it
  (fail-closed is the safe direction).
- p-h2bwtllngz and p-oimxdmixfn: warnings only (a runner-check warning, a read-only doctor row); nothing is refused.
- p-i2nsdjgwuz: a launch waits for a login renewal only when the current token cannot cover the launch; otherwise it
  renews in the background.
- p-ufv3u65p3s: a planner head whose name matches no discussion binds to a `draft` plan of that name. No grant changes:
  the planner persona already writes `plans`, and the supervisor already holds `session start`.
- p-vxklimatrs: the periodic review does not start while no executor in its pool can bind, and raises one event per
  cause; executors and the review's schedule are not changed.

**Node to Rust (the owner's addendum).** Phases 1-10 change Rust only. Phase 11's planner binding lives in
`src/session-host/head-plan.mjs`, which only the Node head-start and head-request doors call
(`src/session-host/head-start.mjs`, `head-request.mjs`). Moving the binding alone would need a new Node-to-Rust bridge
for one function, and moving head start is a door migration, far past a stability fix. So the fix stays in that Node
file, adds no Node file, and the closing report names head start's move to Rust as an addition for the owner
(RUL104).

**Order.** `blockedBy: 261205-0611`. That plan writes `apps/fgos/src/routing.rs`,
`packages/run-supervisor/rust/src/head_request.rs` and `packages/git/rust/tests/scoped_commit_sync.rs`, which phases
1, 9, 10 and 4 here also write. `261205-0611` itself waits on `261204-2320`, which writes
`packages/execution/engine/src/unit_run/run.rs` (phase 2). So no phase here needs a Hold line.

## Outcome

1. **A head's `fgos run` with several `--writes` hands the worker every path,** and so do `land --paths` and `--test`
   (p-45ttz25w25).
2. **A unit retry loses no file:** a retried commit with no settled result refuses instead of dropping inherited files
   (p-pkznweczr4); a lease conflict after a rotation keeps that candidate's healthy accounts (p-2bkxg66zki); bind,
   decide and execute read the same runner config (p-wqmjucpx44).
3. **A launch waits for a login renewal only when it must,** and every failing probe leg says why (p-i2nsdjgwuz,
   p-d3vxsgz6to).
4. **A `--sync` merge keeps the trunk's change to a tracked `.fgos/` file** (p-z5swnbvzm2).
5. **A confined claude seat is trusted in its repository and starts without a prompt** (p-ate7pcs23w).
6. **Runner config that cannot work is caught before a run:** a code on every config refusal, a warning for a claude
   invocation whose outbox grant does nothing, a doctor row naming model ids their CLI does not serve
   (p-lqjyc7umub, p-h2bwtllngz, p-oimxdmixfn).
7. **The shipped gemini tiers name models agy serves** (p-fgi5l7xhzn, p-xfydaawll4).
8. **A confined seat can run the Node tests,** or the closing report holds the owner question that allows it
   (p-dkkodseo63, p-or42hivv6m).
9. **A release run applies the tree it checked,** its rollback is read right, fgctl's exit codes have one meaning
   each, and an old-release refusal names the next step (p-qejablaj6w, p-xagoeec2i4, p-yfpixqfmdq).
10. **A release run is not killed when its head's wake ends, a red check names its failing tests, and a check checkout
   is removed after its run** (p-sh2geqn5zz, p-zqhl44dv3e, p-yzt2tjdtfi).
11. **The supervisor can start a planner on an existing draft plan, and the periodic review stops flooding the queue
   when nothing can run it** (p-ufv3u65p3s, p-vxklimatrs).
12. **Every row named in `source` shows its new status on main,** with a commit, a test or a recorded live count.

## Acceptance criteria

1. [core] `apps/fgos/src/routing.rs` tests show `run --writes a --writes b`, `land --paths a --paths b` and
   `--test x --test y` forwarded whole through the request socket; `cargo test -p fgos` passes.
2. [core] `packages/execution/engine/tests/unit_run.rs` shows a retried commit with inherited in-scope files and no
   settled result refused `PRE_EXISTING_DIRT_UNRECORDED` naming the paths; a lease conflict after a same-candidate
   rotation rebinding to that candidate's remaining healthy account, and a resume replaying the same walk; a bind
   with a legacy `runner.executor` using the default executor that decide uses. `cargo test -p fgos-execution-engine` passes.
3. [core] `packages/execution/engine/tests/credentials.rs` shows a launch with a token valid past the launch window
   starting without waiting and one near expiry waiting; `tests/accounts.rs` shows a failing direct probe leg with
   a non-null reason.
4. [core] `packages/git/rust/tests/scoped_commit_sync.rs` shows a trunk-only change to a skip-worktree tracked `.fgos`
   file kept after `--sync`, and a branch change to one still kept on the producer's side; `docs/platform/git/spec.md`
   states the rule. `cargo test -p fgos-git` passes.
5. [core] `packages/execution/engine/tests/transport_round.rs` shows the private home of a confined claude round
   seeded with trust for the repository root and every `--add-dir`; the phase-5 report names the cause found in the
   2026-12-03 run. [debt-ok] part: one live `fgos run --provider claude --writes` round starts with no trust prompt,
   recorded in the closing report.
6. [core] `golden_executor_model.rs` replays new vectors: a runner config error with no code carries
   `config-runner-invalid` and the hook blocks it; a claude `cli-spawn` invocation without `acceptEdits` warns.
   The doctor test in `apps/fgos/src/wiring/doctor/execution.rs` shows an unserved model id named and a served one
   clean; the row is in `doctor-registry.v1.json`.
7. [core] `core/config-standard/runner.yaml` names no `gemini-3.8-flash` id; `cargo test -p fgos-config` passes with
   the repo-differences updated. [debt-ok] part: one gemini unit settles on the new ids after the quota hold lifts
   (2026-12-08), and the machine-wide `~/.fgos/config.yaml` gemini rows are named for the owner, in the closing report.
8. [core] `reports/phase-08-sandbox-node-tests.md` names, with the refusal text, why a confined seat gets
   `git-addon-not-shipped`. [debt-ok] part: `packages/execution/engine/tests/confinement_driver.rs` shows the cage
   able to load the addon, or, when that needs a new sandbox read, the report holds the owner question id instead.
9. [core] `packages/run-supervisor/rust/tests/head_request.rs` shows the release run's apply step given the checked
   tree as its source, and an apply with no source from a release run refused instead of downloading;
   `packages/session-host/rust/tests/release.rs` shows a rollback that activated but answers "not ready" read as
   rolled back; `apps/fgctl/tests/cli_surface.rs` shows usage errors exit 4 and "not ready" exit 2;
   `apps/fgctl/tests/git_wal_activation_gate.rs` shows the old-release refusal naming its next step.
10. [core] `head_request.rs` tests show `supervisor done` refused while the head's own release ticket runs, a red
    check's result carrying its log path and failing test names, and a check checkout with a regenerated census
    removed after its run.
11. [core] `test/session-host/head-plan.test.mjs` shows a planner name matching a draft plan bound to that plan, and
    one matching neither refused as before; `packages/supervision/rust/tests/watcher.rs` shows no review started
    while its pool cannot bind, with one event per cause.
12. [core] Each `source` row shows its new status on main: the phase rows `done` with their commit; p-l342hyqutt,
    p-avjhx3gxas and p-c3a41d07 closed with the evidence above; p-or42hivv6m merged into p-dkkodseo63; `npm test`
    and `cargo test --workspace` green on the merged tree (`fgos release check --worktree <integration worktree>`).
13. [debt-ok] The live rows are recorded in the closing report with counts read after the 2026-12-05 07:47Z
    activation: p-ufhofv22m3 (`fgos metrics runs`), p-a5m3ezs4v4 (widen commits on main), p-ogziciqtrb (the
    `core/watcher/README.md` query over 24 h), p-rruuyqwz3o (a `session type` into a lead), p-d2dc4f2e and
    p-4bkfiw7d3j (this plan's own herdr launches), p-atqxw6gly4 (its done-when's reorder clause); each is closed when
    its count meets the done-when, else left open with the count. p-47dtc3qfi5 is checked at the first real release
    after this plan.

## Non-goals

- p-sejldapfcy (moved to A2, see above).
- p-h4iivn52op (pi has no launch flag for the token cap; the account's `models.json` is the owner's file),
  p-xd3yfovkgm (no source in the repository; the fix is a model choice), p-hmgeirtvfb (needs a capture of the codex
  update banner), p-cf1280a6 (acts only on a recurrence), p-zyxiffe2kh (contradicts the recorded rule that a stranded
  login copy may hold the only good login, `apps/fgos/src/wiring/doctor/confinement.rs`). They stay open.
- A give-up rule for a stalled seat (p-atqxw6gly4's remaining idea): a new mechanism, an addition for the owner.
- Any change to a `protectedConfigPaths` key (`release`, `land`, `runner.executors`, `runner.confinement`, ...), a grant,
  or `~/.fgos/config.yaml`. A phase whose fix needs one stops and asks.
- Moving head start to Rust (named for the owner; see "Node to Rust").
- New Node files (`test/node-files-baseline.txt` only shrinks).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Repeated flags forwarded through the request socket | run-supervisor/head-request.v1 | survivor: `parse_args_repeating`, already used for `supervisor widen --path`; retired: the last-flag-wins read of `--writes`, `--paths`, `--test` |
| Retry refusal and same-candidate rebind | execution-core | survivor: `finish_pending_commit`, `tried_bindings_of`; nothing new |
| Bind reads the mounted runner config | executor-model | survivor: `with_default_executor`; retired: the raw snapshot at bind |
| Background login renewal before launch | execution-core | survivor: `renew_leased_login`; nothing new |
| Sync keeps trunk-only store-path changes | git | survivor: `start_sync_inner`; nothing new |
| Workspace trust seeded for confined claude rounds | execution-core | survivor: `seed_workspace_trust`, `seed_claude_config_trust` |
| Default code on runner config refusals | config | survivor: `RunnerCheckError::config`; added: one code `config-runner-invalid` |
| Model-id served check | execution-doctor-judgments | survivor: the doctor's execution rows; added: one read-only row |
| Release apply from the checked tree | packaging-distribution | survivor: `upgrade_workspace_resolving` with a source; retired: the download fallback inside a release run |
| fgctl exit codes | host-runtime | survivor: `exit-codes.v1.json`; retired: `EXIT_USAGE = 2` |
| Supervisor done refused while its release runs | supervision | survivor: `supervisor done`; nothing new |
| Failing test names in a red check | session-host | survivor: `CheckReport`; nothing new |
| Planner bound to a draft plan | session-host | survivor: `taskOfHead`, `planOfHead`; nothing new |
| Review start held while its pool cannot bind | supervision | survivor: the watcher's `Review` start; nothing new |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Every repeated flag reaches the worker through the request socket](phase-01-socket-forwards-repeated-flags.md) | - | apps/fgos/src/routing.rs | 1 | done |
| 2 | [A unit retry keeps its files, its candidate's accounts and one runner config](phase-02-unit-retry-keeps-files-and-accounts.md) | - | packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/src/unit_run/provider_limit.rs, packages/execution/engine/src/accounts/rotation.rs, packages/execution/engine/src/assignment_runner/legality.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/tests/accounts.rs, `test/runner/loop-worker-fixture.helper.mjs` | 1 | done |
| 3 | [A launch waits for a login renewal only when it must; probe legs say why](phase-03-launch-renewal-and-probe-reasons.md) | 2 | packages/execution/engine/src/assignment_runner/lease.rs, packages/execution/engine/src/accounts/account_probe.rs, packages/execution/engine/tests/assignment_runner.rs, packages/execution/engine/tests/credentials.rs, packages/execution/engine/tests/accounts.rs, `apps/fgos/src/wiring/dispatch_subs/probes.rs`, `apps/fgos/src/wiring/dispatch_subs/tests.rs` | 2 | done |
| 4 | [A --sync merge keeps the trunk's change to a tracked .fgos file](phase-04-sync-keeps-trunk-store-changes.md) | - | packages/git/rust/src/sync.rs, packages/git/rust/tests/scoped_commit_sync.rs, docs/platform/git/spec.md | 1 | done |
| 5 | [A confined claude round is trusted in its repository](phase-05-claude-round-trusted.md) | - | packages/execution/engine/src/transport_round/round.rs, packages/run-supervisor/rust/src/controller/trust_store.rs, packages/execution/engine/tests/transport_round.rs, `packages/execution/engine/src/confinement/driver/bwrap.rs`, `packages/execution/engine/tests/confinement_driver.rs`, `packages/execution/engine/src/assignment_runner/terminal_args.rs` | 1 | done |
| 6 | [Runner config that cannot work is caught before a run](phase-06-runner-config-checks.md) | - | packages/execution/rust/src/hook.rs, packages/execution/rust/src/runner_check.rs, packages/execution/contracts/executor-model.v1.json, packages/execution/rust/tests/golden_executor_model.rs, apps/fgos/src/wiring/doctor/execution.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/doors/execution-doctor-judgments.yaml, `packages/execution/contracts/decide.v1.json`, `packages/execution/contracts/core-runner-config/core-runner-config.v1.json`, `apps/fgos/src/wiring/doctor/mod.rs`, `packages/execution/rust/src/runner_config/mod.rs`, `scripts/lib/git-one-door-declarations.v1.json`, `packages/git/contracts/mutation-census.v1.json`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `test/setup/registrations.test.mjs`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `apps/fgos/tests/cli_tests.rs` | 1 | done |
| 7 | [The shipped gemini tiers name models agy serves](phase-07-gemini-tiers-served-ids.md) | - | core/config-standard/runner.yaml, packages/config/contracts/fixtures/repo-differences.v1.json, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/rust/tests/authoring_equivalence.rs, packages/config/rust/tests/golden_migrate.rs | 1 | done |
| 8 | [A confined seat can run the Node tests](phase-08-sandbox-node-tests.md) | - | packages/execution/engine/src/confinement/driver/bwrap.rs, packages/execution/engine/tests/confinement_driver.rs, plans/261205-1653-stabilize-unit-runs-release-and-heads/reports/phase-08-sandbox-node-tests.md | 1 | done |
| 9 | [A release run applies the tree it checked; fgctl exit codes mean one thing](phase-09-release-applies-checked-tree.md) | - | packages/distribution/rust/src/init.rs, packages/distribution/rust/src/verify.rs, packages/distribution/rust/src/release_rows.rs, apps/fgctl/src/help.rs, apps/fgctl/tests/cli_surface.rs, apps/fgctl/tests/git_wal_activation_gate.rs, test/install/install-sh.test.mjs, test/rust-host/fgctl-init-fixture.mjs, packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/release.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, docs/platform/packaging-distribution/spec.md, `core/config-standard/release.yaml`, `core/config-schema/release.schema.yaml`, `scripts/build-rust-distribution.mjs`, `test/rust-host/release-tree.test.mjs`, `apps/fgctl/src/main.rs`, `packages/distribution/rust/src/fetch.rs` | 1 | done |
| 10 | [A release run outlives its head's wake and a red check names its tests](phase-10-release-run-lifecycle-and-report.md) | 9 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/release.rs, apps/fgos/src/wiring/supervision.rs, `packages/run-supervisor/contracts/head-request.v1.json`, `docs/platform/supervision/spec.md`, `packages/run-supervisor/rust/Cargo.toml`, `Cargo.lock` | 2 | done |
| 11 | [A planner can finish a draft plan; the review stops flooding the queue](phase-11-planner-on-draft-and-review-hold.md) | - | src/session-host/head-plan.mjs, test/session-host/head-plan.test.mjs, core/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, `apps/fgos/src/wiring/dispatch_decide.rs` | 1 | done |
| 12 | [Integrate, gate, record the live rows, close the rows](phase-12-integrate-and-close.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 | plans/261205-1653-stabilize-unit-runs-release-and-heads/reports/**, changelog.d/**, plans/backlog/** | 3 | parked |

Phases 1, 2, 4, 5, 6, 7, 8, 9 and 11 share no file and may run at once. Phase 3 follows phase 2 (`tests/accounts.rs`);
phase 10 follows phase 9 (`head_request.rs`, `release.rs`). Phase 12's `plans/backlog/**` covers only the row files
named in the frontmatter. Capabilities: phases 1-11 `code:implement`, phase 12 `code:test`.

Prior art reused: `parse_args_repeating` (the `supervisor widen --path` fix); the settlement half of the inherited-files
fix (`261204-2320` phase 6, `pre_existing_dirt_of`); `with_default_executor`; `seed_workspace_trust`; the harness
legs' reason fallback (`1125ee50a7`); `upgrade_workspace_resolving` with a local source (`dd43f091f2`);
`reap_leftovers`; `exit-codes.v1.json`; `planOfHead`. Missing and added: one config code, one doctor row.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| run-reliability window for p-ufhofv22m3 | fgos metrics runs --since 2026-12-05T07:47:00Z --json | lead |

### Cleanup

Standing rule. Phase 5's and phase 8's live probes run in scratch directories under `.fgos/runtime/tmp/`, removed
before the phase reports.

### Beyond the rule

None. Phase 8 stops and asks at run time if its fix needs a new sandbox read (`runner.confinement`); phase 9 stops and
asks if its fix needs the `release` recipe changed. Neither is pre-approved, and every other phase goes on.

### Split

Split by file into eleven parallel phases with one integration phase; no staged releases, because each fix is local to
its door and reverts with one revert of its landed commit.

## Owner questions

None. The decisions taken above are reported, not asked; p-sejldapfcy's question goes with A2.

## Risks and rollback

- **Phase 9 changes fgctl's usage exit code from 2 to 4.** Every caller `rg` finds is in its footprint (install script
  tests, the fgctl fixture); a caller found later goes through the widen door. The release rollback is the reason for
  the change, and its test proves the new reading.
- **Phase 4 changes which side keeps a `.fgos/` file after a sync.** Only trunk-only changes move; a branch change keeps
  the producer's side, so a worker's declared `.fgos/` edit still wins (criterion 4).
- **Phase 6's default config code makes the dispatch hook stricter.** A config that was silently allowed is now
  refused with a named code; that is the fix. The closing report lists any config the gate refuses.
- **Phase 3's background renewal could launch on a token that expires mid-run.** It launches without waiting only when
  the token covers the launch window; the test holds both sides.
- Rollback: revert the plan's landed commits.

## Outstanding questions

None
