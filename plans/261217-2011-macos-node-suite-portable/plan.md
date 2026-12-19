---
contract: plan-v1
title: "macOS: the Node test suite runs on macOS, portable tests pass and every platform gap is named"
status: running
priority: P3
blockedBy: []
lead: head:lead-forgent-261217-2011-macos-9b0ef
host: fg-server2-jdp2bv
base: 9035753703f0709dcc1d4d7a9c3b806873a5c0f5
footprint:
  - plans/261217-2011-macos-node-suite-portable/**
  - .github/workflows/ci.yml
  - packages/execution/node-addon/src/single_load.rs
  - scripts/lib/release-artifact.mjs
  - test/distribution/native-addon.test.mjs
  - docs/platform/packaging-distribution/spec.md
  - packages/process/rust/src/platform/macos.rs
  - packages/process/rust/tests/all.rs
  - packages/process/rust/tests/macos_scan.rs
  - scripts/run-rust-dev-host.mjs
  - docs/platform/process/spec.md
  - docs/platform/holder-lock/spec.md
  - changelog.d/261217-2011-macos-process-scan.md
  - test/helpers/tar-rename.mjs
  - test/git/inspect.test.mjs
  - test/install/install-ps1.test.mjs
  - test/install/install-sh.test.mjs
  - test/scripts/fgos-shell-integration.test.mjs
  - test/scripts/test-dep-recorder.test.mjs
  - test/helpers/macos-gaps.mjs
  - test/helpers/macos-gaps.test.mjs
  - test/cli/execution-outcome-exit-codes.test.mjs
  - test/cli/fgos-lock-fence.test.mjs
  - test/cli/fgos-setup.test.mjs
  - test/cli/fgos-workflow-propose.test.mjs
  - test/cli/run-verb.test.mjs
  - test/event-store/door-fixtures.test.mjs
  - test/event-store/facade.test.mjs
  - test/event-store/triggers.test.mjs
  - test/event-store/verbs.test.mjs
  - test/git/e2e-consumer-noncoding.test.mjs
  - test/git/land-recovery.test.mjs
  - test/git/land.test.mjs
  - test/git/native-load.test.mjs
  - test/git/recovery.test.mjs
  - test/git/refs.test.mjs
  - test/git/remote.test.mjs
  - test/git/repository-config.test.mjs
  - test/git/safe-restore.test.mjs
  - test/git/scoped-commit.test.mjs
  - test/git/sync.test.mjs
  - test/git/worktree-recovery.test.mjs
  - test/git/worktree.test.mjs
  - test/runner/worktree-ports.test.mjs
  - test/run-supervisor/terminal-crash-matrix.test.mjs
  - test/run-supervisor/terminal-cutover.test.mjs
  - test/rust-host/closing-block.test.mjs
  - test/rust-host/fgctl-upgrade.test.mjs
  - test/rust-host/harness.test.mjs
  - test/rust-host/release-tree.test.mjs
  - test/scripts/full-suite-queue.test.mjs
  - test/scripts/install-git-hooks.test.mjs
  - test/skills/fgos-coding-knowledge.test.mjs
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-6xr2muqc7f
created: 2026-12-17
---

# The Node test suite on macOS

## What the facts say

The source is the macOS job of CI run 49996400556 (147 failures of 1609). Every failure is listed by cause in
[the baseline](reports/planner-261217-2011-macos-failure-baseline.md). Three findings change the row's picture:

1. **The pane tests are explained.** No pane is ever started. `fgos run` refuses the seat first with
   `policy-refusal` / `posture-unavailable`, because `packages/execution/rust/src/executor_model.rs` grants the
   posture only to a `bwrap` backend, and macOS has no bwrap. Some of these tests print that refusal; the others wait
   60 s for a brief that cannot come. The count is 15 tests, not 9: `run-verb`, `execution-outcome-exit-codes` and
   `e2e-consumer-noncoding` stop at the same place. No backlog row owned this gap, so p-gl243nld2h was opened.
2. **The stray-process and seal-child tests are a missing driver, not a Linux-only idea.** The macOS process driver
   answers `Scan::Unsupported` (`packages/process/rust/src/platform/macos.rs`). macOS can answer the same question.
   The product needs it too: with no scan, `fgos worktree remove` ends in `worktree-cwd-unknown`
   (`packages/git/rust/src/worktree.rs`), even after the Git WAL is ported.
3. **On today's `main` the macOS leg never reaches `npm test`.** Its `cargo test` step fails first (run 50014301144:
   `fgos-coding`, `fgos-workflow`), and staging the native addon then refuses a host that has no published release.
   The cited run passed those points only because it ran on the unlanded branch `feat/macos-release-target`.

| cause | failures | handled by |
|---|---|---|
| Git WAL not ported | 95 | named gap, row p-l3hszu75mw |
| Event Store refuses | 14 | named gap, row p-udfc3pk6f2 |
| both, seen through doctor | 3 | named gap, both rows |
| lock driver and holder listing | 5 | named gap, row p-ciwn2xwl4i |
| no confinement backend | 15 | named gap, row p-gl243nld2h |
| no process scan | 9 | fixed, phase 2 |
| fixture assumes Linux | 6 | fixed, phases 3 and 4 |

## Outcome

The macOS CI leg runs the whole Node suite on `main`. Tests that only assumed Linux pass there. A test that needs a
part of fgOS that macOS does not have yet is skipped on macOS alone, with a reason that names the missing part and the
backlog row that brings it. When such a row lands, deleting one line of one table brings its tests back.

## Acceptance criteria

1. [core] The macOS leg can reach `npm test`: in `.github/workflows/ci.yml` the `cross-os-macos` job excludes
   `fgos-workflow` and `fgos-coding` from `cargo test`, sets step time limits and sets `FGOS_FULL_SUITE_QUEUE: 'off'`
   for `npm test`; `node scripts/run-tests.mjs test/distribution/native-addon.test.mjs
   test/repo/ci-workflow-advisory-legs.test.mjs` passes, including a case that an unpublished host still gets an addon
   component named for its own platform and architecture.
2. [core] The macOS process scan works on a real Mac: in the `crates (macos-latest)` job of the
   `holder-lock-cross-platform` workflow, which runs on the push of the plan branch, every `macos_scan` test of
   `fgos-process` passes. The job as a whole may stay red for other crates; the report quotes the test lines.
3. [core] `cargo check -p fgos-process --tests --target aarch64-apple-darwin` and `cargo test -p fgos-process` pass
   on the Linux machine.
4. [core] The six fixture tests pass on Linux through `node scripts/run-tests.mjs <the files of phase 3>
   test/rust-host/release-tree.test.mjs`, and `grep -rn -e '--transform' test/install` finds nothing.
5. [core] Every test the baseline lists under a gap carries `macosGap(...)` with that gap, and no other test does.
   `reports/gap-tags.md` pairs each baseline line with its tag. On Linux the number of skipped tests in the touched
   files is the same before and after.
6. [core] `fgos release check --worktree <plan worktree>` shows no new red against the branch point.
7. [core][live-proof: lead of this plan] On the first CI run of `main` that carries this plan, `cross-os
   (macos-latest)` runs its `npm test` step to the end, and the step is green or each remaining failure is listed in
   `reports/macos-leg-after.md` with its cause and the backlog row that owns it.

## Non-goals

- Porting the Git WAL, the Event Store identity or the lock driver. Their own rows do that.
- A confinement backend for macOS. It is a new trust boundary and needs the owner's decision (p-gl243nld2h).
- Publishing a macOS release. The branch `feat/macos-release-target` carries that, and the owner decided that Windows
  goes first. This plan takes only the parts of it that let the test leg run.
- Making the macOS leg required. The spec leaves that to the owner once the leg is green.
- The macOS `cargo test` exclusions of other crates, and Windows.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| process scan of the macOS driver (existing `ProcessPlatform::scan` and `view_of`) | process | fills an `Unsupported` answer of an existing port; no new port, at: packages/process/rust/src/platform/macos.rs |
| addon component for a host with no published release | packaging-distribution | removes a refusal in `scripts/lib/release-artifact.mjs`; the release packager keeps its own check |

The two new test helpers (`test/helpers/macos-gaps.mjs`, `test/helpers/tar-rename.mjs`) are test support only. They
define no product decision, so no model row owns them; `fgos coding authority locate` returned none that fits.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The macOS leg reaches the Node suite](phase-01-leg-reaches-node-suite.md) | - | .github/workflows/ci.yml, packages/execution/node-addon/src/single_load.rs, scripts/lib/release-artifact.mjs, test/distribution/native-addon.test.mjs, docs/platform/packaging-distribution/spec.md | 1 | done |
| 2 | [The process driver scans on macOS](phase-02-macos-process-scan.md) | - | packages/process/rust/src/platform/macos.rs, packages/process/rust/tests/all.rs, packages/process/rust/tests/macos_scan.rs, scripts/run-rust-dev-host.mjs, docs/platform/process/spec.md, docs/platform/holder-lock/spec.md, changelog.d/261217-2011-macos-process-scan.md | 1 | done |
| 3 | [Fixtures that assumed Linux](phase-03-portable-fixtures.md) | - | test/helpers/tar-rename.mjs, test/git/inspect.test.mjs, test/install/install-ps1.test.mjs, test/install/install-sh.test.mjs, test/scripts/fgos-shell-integration.test.mjs, test/scripts/test-dep-recorder.test.mjs | 1 | done |
| 4 | [Name every platform gap](phase-04-named-gaps.md) | - | test/helpers/macos-gaps.mjs, test/helpers/macos-gaps.test.mjs, test/cli/execution-outcome-exit-codes.test.mjs, test/cli/fgos-lock-fence.test.mjs, test/cli/fgos-setup.test.mjs, test/cli/fgos-workflow-propose.test.mjs, test/cli/run-verb.test.mjs, test/event-store/door-fixtures.test.mjs, test/event-store/facade.test.mjs, test/event-store/triggers.test.mjs, test/event-store/verbs.test.mjs, test/git/e2e-consumer-noncoding.test.mjs, test/git/land-recovery.test.mjs, test/git/land.test.mjs, test/git/native-load.test.mjs, test/git/recovery.test.mjs, test/git/refs.test.mjs, test/git/remote.test.mjs, test/git/repository-config.test.mjs, test/git/safe-restore.test.mjs, test/git/scoped-commit.test.mjs, test/git/sync.test.mjs, test/git/worktree-recovery.test.mjs, test/git/worktree.test.mjs, test/runner/worktree-ports.test.mjs, test/run-supervisor/terminal-crash-matrix.test.mjs, test/run-supervisor/terminal-cutover.test.mjs, test/rust-host/closing-block.test.mjs, test/rust-host/fgctl-upgrade.test.mjs, test/rust-host/harness.test.mjs, test/rust-host/release-tree.test.mjs, test/scripts/full-suite-queue.test.mjs, test/scripts/install-git-hooks.test.mjs, test/skills/fgos-coding-knowledge.test.mjs, plans/261217-2011-macos-node-suite-portable/reports/gap-tags.md | 1 | done |
| 5 | [Integrate, read the macOS runs, close](phase-05-integrate-and-close.md) | 1, 2, 3, 4 | plans/261217-2011-macos-node-suite-portable/reports/integration.md, plans/261217-2011-macos-node-suite-portable/reports/macos-leg-after.md, plans/261217-2011-macos-node-suite-portable/reports/closing.md, `packages/git/contracts/mutation-census.v1.json`, `.github/workflows/ci.yml`, `docs/platform/packaging-distribution/spec.md`, `docs/platform/process/spec.md`, `scripts/run-rust-dev-host.mjs`, `test/distribution/native-addon.test.mjs`, `test/helpers/macos-gaps.mjs`, `test/helpers/macos-gaps.test.mjs` | 2 | parked |

If a sibling row (WAL, Event Store, lock driver) lands before phase 4 merges, phase 4 leaves that gap out of the table
and does not tag its tests.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the integrated tree | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land macos-node-suite-portable/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Smallest parallel pieces: the four code phases share no file and run in one wave, then one phase joins them. No staged
release: nothing here writes state outside the worktree, and a revert of the land undoes it.

## Owner questions

None. Whether macOS gets a confinement backend is asked when p-gl243nld2h is planned; this plan does not wait for it.

## Risks and rollback

| Risk | Answer |
|---|---|
| A skip hides a real macOS fault behind a known gap | Only tests that failed with that gap's own refusal are tagged, each is listed in `reports/gap-tags.md`, and the tag does nothing off macOS |
| A gap row lands and nobody lifts its tag | The closing report asks the secretary to add "delete the gap's line in `test/helpers/macos-gaps.mjs`" to each gap row still open at close |
| On a Mac the scan sees another user's process only in part | The view stays in the list with the failed read named, as on Linux; a test checks pid 1 |
| The scan makes macOS act where it used to do nothing (stray cleanup, worktree removal, `quiesce-scan`) | That is the port's contract on Linux; signals still go through the identity check. Phase 2 reads each caller |
| `feat/macos-release-target` lands first and carries the same CI lines | Phase 1 takes them unchanged, so the overlap is identical text; a refused land is met by rebasing |
| With no macOS release target on `main`, tests that passed on the branch may fail there | Criterion 7 lists each with its cause; the missing release target is a named cause |

Rollback: `git revert` of the land. Each phase is its own commit on the plan branch, so one can be reverted alone.
