---
contract: plan-v1
title: "Stabilize speed, resources and flaky tests: capped reads and runs, one busy-retry helper, a spawn that cannot lose its error, a measured capacity gate, CI that catches races, and the measurements the owner needs"
description: "Plan A2 of the owner's order of 2026-12-05 16:39: sections 4 and 5 of the open-backlog sweep, plus p-sejldapfcy moved from A1. Every row was checked open on main at 36ef70b11e; rows already fixed are closed with evidence; rows only a measurement can settle get one read-only report."
status: draft
priority: P1
blockedBy:
  - 261205-1653-stabilize-unit-runs-release-and-heads
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/reports/supervisor-261205-1545-open-backlog-sweep.md
  - p-vev2ruylen
  - p-qkrdwo5xj6
  - p-6ewcirmom5
  - p-xzc4voe4zh
  - p-3cqqsdefmb
  - p-mepuhdcxuy
  - p-gzi4phphm5
  - p-k4tf5aerpc
  - p-lkankv25yz
  - p-2ti4sg4kph
  - p-wwegrs5c6e
  - p-kvqp2ih4mf
  - p-qetjbjkmwr
  - p-q7rjys3wgu
  - p-sejldapfcy
  - p-tslryr3buq
  - p-vyzy7isj3z
  - p-mqxnwwhnf4
  - p-eiwz6yypdg
  - p-7kxvzimrbp
  - p-gjurdvd6a7
  - p-tgzw6xmsru
  - p-x2ta6ba5aj
  - p-5d2e1c9a
  - p-uagjwlfowo
  - p-2jadgugfkp
created: 2026-12-05
footprint:
  - plans/261205-1653-stabilize-speed-resources-and-flaky-tests/**
  - apps/fgos/src/wiring/dispatch_subs/observe.rs
  - apps/fgos/tests/cli_tests.rs
  - .github/workflows/selector-nightly.yml
  - .github/workflows/stress.yml
  - .github/workflows/ci.yml
  - test/scripts/release-packaging.test.mjs
  - packages/process/rust/src/mapped.rs
  - packages/process/rust/src/lib.rs
  - packages/process/rust/src/test_support.rs
  - packages/process/rust/Cargo.toml
  - packages/distribution/rust/Cargo.toml
  - packages/distribution/rust/src/agent_hooks.rs
  - packages/distribution/rust/src/launcher.rs
  - packages/distribution/rust/src/shim.rs
  - apps/fgos/Cargo.toml
  - apps/fgos/src/wiring/wire_agents.rs
  - apps/fgos/tests/git_recover_confirm_dead.rs
  - packages/run-supervisor/rust/Cargo.toml
  - packages/run-supervisor/rust/tests/head_request.rs
  - Cargo.lock
  - packages/distribution/rust/src/git_gate.rs
  - packages/holder-lock/rust/src/route.rs
  - packages/holder-lock/contracts/internal-route.quiesce-scan.v1.json
  - test/rust-host/fgctl-upgrade.test.mjs
  - apps/fgctl/tests/git_wal_activation_gate.rs
  - test/setup/instruction-projections.test.mjs
  - test/scripts/mailbox-live-confined.test.mjs
  - packages/process/rust/src/platform/linux.rs
  - packages/process/rust/src/facts.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/supervision/spec.md
  - packages/run-supervisor/rust/src/head_request.rs
  - scripts/run-tests.mjs
  - test/scripts/run-tests.test.mjs
  - core/config-standard/release.yaml
  - core/config-schema/release.schema.yaml
  - .fgos/config.yaml
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/run-supervisor/rust/src/controller/sweep.rs
  - packages/run-supervisor/rust/tests/controller_sweep.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - changelog.d/**
  - plans/backlog/p-vev2ruylen-*.md
  - plans/backlog/p-qkrdwo5xj6-*.md
  - plans/backlog/p-6ewcirmom5-*.md
  - plans/backlog/p-xzc4voe4zh-*.md
  - plans/backlog/p-3cqqsdefmb-*.md
  - plans/backlog/p-mepuhdcxuy-*.md
  - plans/backlog/p-gzi4phphm5-*.md
  - plans/backlog/p-k4tf5aerpc-*.md
  - plans/backlog/p-lkankv25yz-*.md
  - plans/backlog/p-2ti4sg4kph-*.md
  - plans/backlog/p-wwegrs5c6e-*.md
  - plans/backlog/p-kvqp2ih4mf-*.md
  - plans/backlog/p-qetjbjkmwr-*.md
  - plans/backlog/p-q7rjys3wgu-*.md
  - plans/backlog/p-sejldapfcy-*.md
  - plans/backlog/p-tslryr3buq-*.md
  - plans/backlog/p-vyzy7isj3z-*.md
  - plans/backlog/p-mqxnwwhnf4-*.md
  - plans/backlog/p-eiwz6yypdg-*.md
  - plans/backlog/p-7kxvzimrbp-*.md
  - plans/backlog/p-gjurdvd6a7-*.md
  - plans/backlog/p-tgzw6xmsru-*.md
  - plans/backlog/p-x2ta6ba5aj-*.md
  - plans/backlog/p-5d2e1c9a-*.md
  - plans/backlog/p-uagjwlfowo-*.md
  - plans/backlog/p-2jadgugfkp-*.md
---

# Stabilize speed, resources and flaky tests

The owner's order of 2026-12-05 16:39, relayed by the secretary (queue event 8c8478e1178ea196): **A2** is sections 4
(speed and resources) and 5 (flaky tests) of `plans/reports/supervisor-261205-1545-open-backlog-sweep.md`, blocked by
A1 (`261205-1653-stabilize-unit-runs-release-and-heads`). p-sejldapfcy (land gates skip cargo test) moved here from A1:
its fix changes the protected `land` key, and its owner question has A1's whole run to be answered instead of holding
A1. The owner's addendum (queue event 2a2c2ec23ec948df) applies: a fix touching Node code that fits a move to Rust is
planned as that move.

Every row was read on main at 36ef70b11e (read-only scouting 2026-12-05 16:45). What the check found:

| Rows | Where they go | Why |
|---|---|---|
| 16 rows | phases 1-10 | open, with a fix in this repository |
| p-vyzy7isj3z, p-mqxnwwhnf4, p-eiwz6yypdg, p-7kxvzimrbp, p-gjurdvd6a7, p-tgzw6xmsru, p-x2ta6ba5aj, p-5d2e1c9a | phase 11 report | a measurement or a run count settles them before any code; three of them ask the owner for a design afterwards |
| p-uagjwlfowo, p-2jadgugfkp | closed in phase 12 | already done on main, evidence below |
| p-s7lnni5443 | none | already `done` |
| p-7ww4jlg745 | left open | a watch item: no code until a real timeout is captured; `git-timeout` already names the step and its times (`fa735620e1`) |

Evidence for the closures: p-2jadgugfkp, each gate step runs in its own scope (`gate_step_scope`, `gate_step_argv` in
`packages/run-supervisor/rust/src/head_request.rs`, `f35cb010c2`, `03b1aafaa7`), proved by
`a_gate_step_gets_its_own_uncapped_scope_only_when_a_user_manager_is_reachable` and
`gate_start_reaps_settled_and_dead_checkouts_settles_dead_tickets_and_leaves_live_and_unreadable`. p-uagjwlfowo, a
lead runs the full gate through `fgos release check` (`316509a052`), proved by
`release_check_runs_only_the_checks_in_the_named_worktree_and_a_red_check_is_an_answer` and
`release_check_is_the_leads_alone_and_every_other_head_is_refused_by_the_table`
(`packages/run-supervisor/rust/tests/head_request.rs`); its remaining gap (no disk limit) goes to phase 8.

**Decided here, inside the approved frame, and reported:**

- p-mepuhdcxuy (seven copies of a "retry on text file busy" test runner): one `test-support` feature on
  `fgos-process`, the lowest crate that owns spawning, used as a dev-dependency only; where a test writes the script
  itself it copies with `install` in its own process instead of retrying. p-gzi4phphm5 takes the same route, which is
  the way its done-when names.
- p-k4tf5aerpc (the holder-lock gc test reads the real `/proc`): a process-table port in the scan, filled from `/proc`
  in production and by the test with its own table. The fail-closed refusal is not loosened (an earlier attempt that
  loosened `route.rs` was reverted).
- p-2ti4sg4kph: the projections test reads the staged file from the index (`git show :<path>`), so it cannot pass
  falsely in a linked worktree; the file does not move.
- p-6ewcirmom5: a scheduled, never-required stress workflow that repeats the test shards and reports per-test failure
  counts.
- p-kvqp2ih4mf: admission of a lead and the start of a worker seat are held while measured free memory or free disk is
  under a floor; the floors are `supervisor` config keys with standard defaults. The existing counts
  (`supervisor.maxLeads`, `workerSlots.ceiling`) stay as upper bounds.
- p-wwegrs5c6e: worked here; its draft plan `261117-0831-mail-frame-reword-remeasure` phase 1 names the same flake, and
  the closing report tells the supervisor that phase is done by this plan.

**Node to Rust (the owner's addendum).** The code phases change Rust, CI files and tests. Two Node files are touched:
`scripts/run-tests.mjs` (phase 8, the repository's own test runner, not a host door, primitive or hot path) and
test files. `bin/fgos.mjs` loading every module (p-7kxvzimrbp) is the hot path the addendum means; its fix is moving
the verbs it serves to Rust, which is the Rust verb migration program, not a stability phase. Phase 11 measures it and
the closing report puts the move to the owner as an addition (RUL104).

## Outcome

1. **The run scan never reads an agent-written file whole,** and an over-cap file says so (p-vev2ruylen).
2. **The nightly mutation job reaches its mutation step, a scheduled stress run catches rare races, and a release CI
   run installs its pinned toolchain** (p-qkrdwo5xj6, p-6ewcirmom5, p-xzc4voe4zh).
3. **A mapped spawn of a missing program always reports the exec error** (p-3cqqsdefmb).
4. **One busy-retry test helper serves every Rust test that runs a fresh script** (p-mepuhdcxuy, p-gzi4phphm5).
5. **The holder-lock gc test and the activation gate test do not depend on other processes on the machine**
   (p-k4tf5aerpc, p-lkankv25yz).
6. **The projections test cannot pass falsely in a worktree, and the confined mailbox test has its cause fixed**
   (p-2ti4sg4kph, p-wwegrs5c6e).
7. **Heads and workers start only while the machine has the memory and disk for them** (p-kvqp2ih4mf).
8. **Heavy runs cannot take down systemd and do not run out of /tmp quota** (p-qetjbjkmwr, p-q7rjys3wgu), on the
   owner's answer.
9. **A land that breaks a Rust test is refused** (p-sejldapfcy), on the owner's answer.
10. **Settled run directories are pruned** (p-tslryr3buq), on the owner's answer.
11. **The owner has the numbers** for build reuse, where a plan's time goes, the doctor's spawns, the CLI's module
   load, two gates meeting, and the flake counts.
12. **Every row named in `source` shows its new status on main.**

## Acceptance criteria

1. [core] `apps/fgos/tests/cli_tests.rs` shows `dispatch inspect` reading an over-cap `run.json` as `too-large` (not
   `result_corrupt`) and a large `stdout.log` tail-read; `cargo test -p fgos --test cli_tests dispatch_inspect` passes.
2. [core] `.github/workflows/selector-nightly.yml` sets up the pkm build environment before its cargo step and one
   `workflow_dispatch` run reaches the mutation step (run id in the closing report); `.github/workflows/stress.yml`
   exists, is scheduled and not required; `test/scripts/release-packaging.test.mjs` pins that a release run installs
   the toolchain. [debt-ok] part: the first scheduled stress run's per-test counts in the closing report.
3. [core] A test in `packages/process/rust/src/mapped.rs` closes a slot from another thread between the check and the
   spawn and still gets the exec error; `cargo test -p fgos-process` passes.
4. [core] `rg -n 'RetryOnBusy|BoundedRunner|ExecutableFileBusy' --type rust` finds only the `fgos-process`
   test-support module and its callers; `apps/fgos/tests/git_recover_confirm_dead.rs` copies with `install` and has
   no retry loop; the touched crates' tests pass.
5. [core] `test/rust-host/fgctl-upgrade.test.mjs`'s gc case and `apps/fgctl/tests/git_wal_activation_gate.rs` run
   against a table the test fills; a hidden-argv process in the real table cannot change their result; the fail-closed
   refusal is still proved by its existing test.
6. [core] `test/setup/instruction-projections.test.mjs` reads the index and fails on a stale staged projection in a
   linked worktree; the mailbox test's cause is named in the phase-6 report and fixed, and the test passes 20 runs in a
   row under `node --test`.
7. [core] `packages/supervision/rust/tests/wake.rs` shows a lead admission, and `packages/run-supervisor/rust/tests/controller_launch.rs` a worker start, held while free
   memory or disk is under the floor, and admitted once it is above; the floors are in `core/config-standard/supervisor.yaml`
   and its schema; the supervision spec states the rule.
8. [core] On q-qh7mdv4v6l A: gate steps and run-tests children run under the memory cap, and release checks use a
   disk-backed temp dir; `packages/run-supervisor/rust/tests/head_request.rs` and `test/scripts/run-tests.test.mjs`
   prove it. On B or C: the rows stay open with the answer recorded.
9. [core] On q-4xaqvkcthy A: `packages/supervision/rust/tests/land.rs` shows a land that changes a crate running
   `cargo test -p <crate>` and a red test refusing the land. On B: the row stays open with the answer recorded.
10. [core] On q-x6bzwitzql A: `packages/run-supervisor/rust/tests/controller_sweep.rs` shows a settled, uncited run directory older than the age removed and a
   live, unsettled or cited one kept. On B: the row stays open with today's measurement.
11. [core] `reports/phase-11-measurements.md` gives, with the command used: warm and cold land build time and a
   release download's cost (p-vyzy7isj3z); where the last five plans' time went (p-mqxnwwhnf4); doctor and
   `lock-status` spawn counts and times (p-eiwz6yypdg); `bin/fgos.mjs --help` time and module count (p-7kxvzimrbp); two
   gates meeting and warm `npm test` time (p-gjurdvd6a7); full-suite pass counts for the case-close prune test and the
   holder-lock gate test (p-tgzw6xmsru, p-x2ta6ba5aj); one rust-host run under umask 002 and one under 022
   (p-5d2e1c9a); the canary and run-tests real-run cases of p-lkankv25yz read from their new logs.
12. [core] Each `source` row shows its new status on main (done with commit, closed with the evidence above, or open
   with its measurement); `npm test` and `cargo test --workspace` green on the merged tree
   (`fgos release check --worktree <integration worktree>`).

## Non-goals

- p-7ww4jlg745 (watch item), p-s7lnni5443 (done).
- Building releases once and downloading them, a new wait record, lazy loading in `bin/fgos.mjs`: designs the phase-11
  numbers feed, each an addition for the owner.
- Any `protectedConfigPaths` change beyond the two the owner answers (q-4xaqvkcthy `land`, q-qh7mdv4v6l `release`), any system
  quota or systemd configuration change, any grant.
- New Node files (`test/node-files-baseline.txt` only shrinks).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Capped reads in the run scan | run-result | survivor: the 1 MiB capped read of `run_result/reader.rs`; retired: whole-file `read_json` in `observe.rs` |
| Stress workflow, nightly pkm setup | platform-foundations | survivor: `./.github/actions/pkm-build-env`, `scripts/merge-test-shards.mjs`; added: `stress.yml` |
| Exec-error slot kept in a mapped spawn | process | survivor: `with_command`; nothing new |
| One busy-retry test helper | process | survivor: `fgos-process` (lowest spawn owner); retired: the copies in `agent_hooks.rs`, `wire_agents.rs`, `launcher.rs`, `shim.rs`, `head_request.rs` tests, `git_recover_confirm_dead.rs` |
| Process-table port of the quiesce scan | holder-lock | survivor: the quiesce scan and its contract; nothing loosened |
| Measured capacity floors at admission | supervision | survivor: lead admission in `wake.rs` (`admit_ready`), worker launch in `controller/launch.rs`, `workerSlots`; added: memory and disk floors read through `process` facts |
| Memory cap and disk temp for heavy runs | run-supervisor | survivor: `gate_step_scope`; added: a `release.gate` memory key (on the owner's answer) |
| Cargo test gate per changed crate | supervision | survivor: the land gate renderer's `{tests}`; added: `{crates}` (on the owner's answer) |
| Run directory retention | run-supervisor | survivor: `sweep_attempts`, the one door that cleans attempt directories; added: one age key (on the owner's answer) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The run scan reads agent-written files through a cap](phase-01-run-scan-capped-reads.md) | - | apps/fgos/src/wiring/dispatch_subs/observe.rs, apps/fgos/tests/cli_tests.rs | 1 | ready |
| 2 | [CI reaches the mutation step, repeats the suite, installs its toolchain](phase-02-ci-nightly-stress-toolchain.md) | - | .github/workflows/selector-nightly.yml, .github/workflows/stress.yml, .github/workflows/ci.yml, test/scripts/release-packaging.test.mjs | 1 | ready |
| 3 | [A mapped spawn always reports its exec error](phase-03-mapped-spawn-keeps-exec-error.md) | - | packages/process/rust/src/mapped.rs | 1 | ready |
| 4 | [One busy-retry test helper](phase-04-one-busy-retry-helper.md) | - | packages/process/rust/src/lib.rs, packages/process/rust/src/test_support.rs, packages/process/rust/Cargo.toml, packages/distribution/rust/Cargo.toml, packages/distribution/rust/src/agent_hooks.rs, packages/distribution/rust/src/launcher.rs, packages/distribution/rust/src/shim.rs, apps/fgos/Cargo.toml, apps/fgos/src/wiring/wire_agents.rs, apps/fgos/tests/git_recover_confirm_dead.rs, packages/run-supervisor/rust/Cargo.toml, packages/run-supervisor/rust/tests/head_request.rs, Cargo.lock | 1 | ready |
| 5 | [The quiesce scan reads a process table the test can fill](phase-05-quiesce-scan-process-table-port.md) | - | packages/distribution/rust/src/git_gate.rs, packages/holder-lock/rust/src/route.rs, packages/holder-lock/contracts/internal-route.quiesce-scan.v1.json, test/rust-host/fgctl-upgrade.test.mjs, apps/fgctl/tests/git_wal_activation_gate.rs | 1 | ready |
| 6 | [Two tests that pass falsely or flake get their cause fixed](phase-06-projections-and-mailbox-tests.md) | - | test/setup/instruction-projections.test.mjs, test/scripts/mailbox-live-confined.test.mjs, plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-06-tests.md | 1 | ready |
| 7 | [Heads and workers start only while the machine has room](phase-07-measured-capacity-floors.md) | 3 | packages/process/rust/src/platform/linux.rs, packages/process/rust/src/facts.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/run-supervisor/rust/src/controller/launch.rs, packages/run-supervisor/rust/tests/controller_launch.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, docs/platform/supervision/spec.md | 2 | ready |
| 8 | [Heavy runs get a memory cap and a disk temp dir](phase-08-heavy-run-memory-and-temp.md) | 4 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, scripts/run-tests.mjs, test/scripts/run-tests.test.mjs, core/config-standard/release.yaml, core/config-schema/release.schema.yaml, .fgos/config.yaml | 2 | draft |
| 9 | [A land that breaks a Rust test is refused](phase-09-land-gate-cargo-test.md) | 8 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, .fgos/config.yaml | 3 | draft |
| 10 | [Settled run directories are pruned](phase-10-run-directory-retention.md) | - | packages/run-supervisor/rust/src/controller/sweep.rs, packages/run-supervisor/rust/tests/controller_sweep.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml | 1 | draft |
| 11 | [Measure what the owner decides on](phase-11-measurements.md) | - | plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-11-measurements.md | 1 | ready |
| 12 | [Integrate, gate, close the rows](phase-12-integrate-and-close.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 | plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/**, changelog.d/**, plans/backlog/** | 4 | draft |

Phases 1-6, 10 and 11 share no file and may run at once; phase 7 follows phase 3 (both in `fgos-process`, and phase 3 may
touch the crate's facts); phase 8 follows phase 4 (`head_request.rs` tests); phase 9 follows phase 8 (`.fgos/config.yaml`). Phase 11 measures on the tree before phases 1 and 10 land, and says which tree it measured. Phase 12's `plans/backlog/**` covers only the row files in the frontmatter. Capabilities: phases 1-10
`code:implement`, phase 11 `code:test` (measurement only), phase 12 `code:test`.

Prior art reused: `run_result/reader.rs` capped read; `pkm-build-env` and `merge-test-shards.mjs`; `spawn_named_copy`
(`packages/mailbox/rust/store/tests/verbs.rs`) for the `install` copy; the quiesce-scan contract; `gate_step_scope`;
the land gate's `{tests}` placeholder; `sweep_attempts`. Missing and added: `stress.yml`, the capacity floors,
and the three owner-gated keys.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| two gates meeting, for p-gjurdvd6a7 | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule. Phase 11's measurement runs use scratch copies under `.fgos/runtime/tmp/`, removed before it reports.
Phase 10 removes run directories only through its own door, after its test, and only on q-x6bzwitzql A.

### Beyond the rule

| item | question |
|---|---|
| One `land.gates` entry `cargo test {crates}` (phase 9, protected `land`) | q-4xaqvkcthy |
| A `release.gate` memory cap and the release checks' `TMPDIR` (phase 8, protected `release`) | q-qh7mdv4v6l |
| Reversing the owner's 2026-11-18 "no retention" choice (phase 10) | q-x6bzwitzql |

### Split

Split by file into parallel phases with one integration phase; the three owner-gated phases wait alone and the rest run.
No staged releases: each fix reverts with one revert of its landed commit.

## Owner questions

- q-4xaqvkcthy — May land gates run cargo test on the crates a land changes (protected land key)?
- q-qh7mdv4v6l — May heavy test runs get a memory cap and a disk-backed temp dir (protected release key)?
- q-x6bzwitzql — Reverse the 11-18 "no retention" choice: prune `.fgos/assignments` run dirs now at 17 GB?

Each question's default: if no answer comes before the other phases are done, its phase leaves A2 and its rows stay
open.

## Risks and rollback

- **Phase 7 can hold a lead or a worker that would have run.** The floors have standard defaults set below today's
  normal use, and a hold names the measured value and the floor; the counts stay as upper bounds.
- **Phase 4 moves test helpers across five crates.** Dev-dependency only; no production path changes.
- **Phase 5 adds a port to a fail-closed scan.** Production fills it from `/proc` as today; the existing refusal test
  stays the owning proof.
- **Phase 10 deletes run directories.** Only settled, uncited and older than the age, after its test, and only on the
  owner's A; a deleted directory cannot be restored, which is why it waits on the owner.
- Rollback: revert the plan's landed commits.

## Outstanding questions

q-4xaqvkcthy, q-qh7mdv4v6l, q-x6bzwitzql (see Owner questions).
