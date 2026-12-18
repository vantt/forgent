---
contract: plan-v1
title: "Land gate failures: 25 records grouped by cause; the load-flake causes that moved into verify are fixed at their root"
status: draft
priority: P1
blockedBy: []
base: f6e4ea18314350459bfdd3961609d34698c3dbc6
footprint:
  - plans/261218-1525-land-gate-failure-causes/**
  - apps/fgos/src/**
  - apps/fgos/tests/**
  - apps/fgctl/tests/**
  - apps/fgctl/Cargo.toml
  - apps/fgos-gateway/**
  - packages/*/rust/**
  - packages/execution/engine/**
  - domains/coding/rust/**
  - Cargo.lock
  - scripts/lib/git-addon-stage.mjs
  - scripts/lib/native-door.mjs
  - scripts/run-rust-dev-host.mjs
  - docs/platform/git/spec.md
  - packages/git/contracts/mutation-census.v1.json
  - scripts/run-tests.mjs
  - test/distribution/native-addon.test.mjs
  - test/scripts/run-tests.test.mjs
source:
  - p-ein2j3mkf7
  - p-egzfva5zkx
  - p-v3lldourz3
created: 2026-12-18
---

# Land gate failures: grouped by cause, and the avoidable causes still alive fixed at their root

Answers backlog row `p-ein2j3mkf7`. The row asked to read the 25 `land-gate-failed` friction records of 2026-12-13 to
2026-12-15, group them by cause, name each group's owner, and fix the avoidable groups.

The measure is done and lives in `reports/planner-261218-1525-land-gate-failed-causes.md`. Its main finding changes the
row's premise: since 2026-12-16 the land door runs no gate (plan `261215-1220-land-trunk-transaction-only`), so the
class is retired and its count is already zero. The checks moved to the coding domain's pre-land verification
(`fgos coding verify`), and some causes moved with them. The 25 records split as follows:

| Group | Count | Today |
|---|---|---|
| A. Machine load from concurrent heavy gates | 7 | Removed by the land split and by `443f93c6f9`; the remainder (the pre-commit plan check's 5 s authority read) went with plan `261217-2109`, landed `9b9bd75fe5` |
| B. Tests that fail under load and pass alone | 7 | Five were fixed test by test after the records. The ETXTBSY class is still open, and two new load failures appear in verify: **this plan** (the addon digest race is row `p-v3lldourz3`, which this plan closes). The `fgos-observe` `store_lock_multiprocess` flake is row `p-754tnyv3e3`, a lock-timing cause, kept there |
| C. Red the branch did not cause | 7 | The pending-row path is retired; trunk red belongs to `p-ch3ylgdvwj`, `p-4k7nx6y7yu` and plan `261218-1502` |
| D. A real defect in the branch, caught as designed | 4 | Not avoidable; the unformatted-Rust case cannot recur (regenerate runs `cargo fmt`) |

This plan therefore fixes group B's surviving causes.

Refreshed on `f6e4ea1831` (2026-12-18): no file the phases name changed since `a4d1318c55`, and every fact line below
still reads the same (`controller_launch.rs:648,752`, `native-door.mjs:103`, `git-addon-stage.mjs:216-222`,
`mailbox_body.rs:750-751`, the nine crates without `fgos-process`). Two rows opened today join or bound the scope:
`p-v3lldourz3` (the addon digest changes during a full Node verify run) is phase 3's own problem and becomes a source
row; `p-754tnyv3e3` (`store_lock_multiprocess` under load) is cited, not taken. Since 2026-12-16, 5 of the 8 `fgos coding verify` runs on this
machine were red at `tests`, and the recorded cases pass alone.

## Outcome

No Rust test in the workspace writes an executable and runs it outside `fgos_process::test_support`, so no test fails
"text file busy" under a parallel run. The crates whose layering forbids the dependency are listed by name. The
`mailbox_body` test owns a directory no other run can remove. A staged native addon is never moved away while another
process loads it, so the Node suite does not fail `digest mismatch` under load. Each of these is shown by a stress
run under load with zero failures. The closing report names, for each of the four groups, the row or plan that now
owns it, and the follow-up re-measure is opened as a row.

## Acceptance criteria

1. [core] App crates (`apps/fgos`, `apps/fgctl`): every test site that runs a file it wrote goes through
   `install_script`/`install_executable`, the `mailbox_body` test uses a run-private directory, and 20 runs of each
   touched test under a parallel `cargo test -p fgos` fail 0 times: `fgos coding test run --base <branch point>`
   green and `reports/phase-01-stress.md`. Phase 1.
2. [core] Package and domain crates, and `apps/fgos-gateway`: the same, with
   `packages/run-supervisor/rust/tests/controller_launch.rs` (record #2) among the fixed sites. A crate that
   `fgos coding authority check` refuses the `fgos-process` dev-dependency for is listed with the refusal in
   `reports/phase-02-left.md` and gets no copy of the helper. `fgos coding authority check --diff <branch point>`
   shows no new violation, and the stress counts are in `reports/phase-02-stress.md`. Phase 2.
3. [core] The cause of `git-addon-unavailable: digest mismatch` under a parallel suite is reproduced and written
   down (`reports/phase-03-cause.md`) and fixed inside the stage and load doors. One new test in
   `test/distribution/native-addon.test.mjs` proves it, and 5 reruns of the reproduction show no mismatch:
   `node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/scripts/run-tests.test.mjs`. Two
   consecutive full Node runs of `fgos coding verify` on the phase worktree show no `git-addon-unavailable: digest
   mismatch` (row `p-v3lldourz3`'s done-when), counted in `reports/phase-03-cause.md`. Phase 3.
4. [core] On the combined tree, the stress proofs of phases 1 to 3, run at the same time, fail 0 times, and the
   closing gate shows no new red against the branch point: `fgos release check --worktree <path>`. Phase 4.
5. [core] The closing report gives each of the four groups the owner this plan names (fixed here, a named row or plan,
   or retired by the land split), and `p-egzfva5zkx` and `p-v3lldourz3` close with this plan:
   `reports/lead-*-closing-report.md`.
   Phase 4.
6. [debt-ok] Live re-measure: seven days after the land, the count of red `fgos coding verify` records whose failing
   tests pass alone, and of the friction classes `test-flake-under-load` and `verify-addon-digest-race`, falls
   below the baseline in the measure report, or the report says what is left. The lead records it as one named
   follow-up and asks the secretary for its row. Phase 4.

## Non-goals

- No retry of a failed test file, no "rerun alone" step in verify, no sleep and no skip. Each flake is fixed at its
  cause (row `p-ein2j3mkf7`: no new gate, flag or retry loop; L10, RUL104). The friction suggestion to retry a red
  file alone in verify is declined for that reason.
- Group A's remainder (the pre-commit plan check reading with a 5 s timeout, and the script's forced addon build):
  plan `261217-2109-plan-contract-node-check-retired` deleted the script and moved the hook to the native verb
  (landed `9b9bd75fe5`).
- `p-754tnyv3e3` (`store_lock_multiprocess` in `fgos-observe` fails in full crate runs under load): its test spawns
  the test binary itself (`current_exe`), so it is not a write-then-run site; its cause is lock timing. It stays on its
  own row. Phase 2's stress runs do not count it, and the closing report names it under group B.
- Group C (trunk red): `p-ch3ylgdvwj`, `p-4k7nx6y7yu` and plan `261218-1502-review-findings-and-red-origin`.
- A guard that keeps future Rust tests on `install_script`, and a free-disk floor for `fgos coding verify`. Both are
  ideas for the owner, with evidence and cost, in the measure report. Neither is built here (RUL104).
- `p-3ycelhhfa5` and `p-cjwu5qtesl`: no record showed their causes; they stay as they are.

## Prior art (reused and missing)

- **Reused:** `fgos_process::test_support::install_script` and `install_executable` (feature `test-support`), the door
  that `443f93c6f9` and `ca923530ac` already moved 15 files to. `publishAddonDirectory` and `loadNativeAddon` keep
  their rules: a published directory is never written into, and a process loads exactly one addon file.
  `CARGO_TARGET_TMPDIR` is a run-private test directory, as `41f82483a9` used it.
- **Missing:** the move of the remaining write-then-run sites, the `mailbox_body` directory fix, and the addon publish
  fix.
- **History checked:** `git log --since=2026-12-13` on the failing test files shows the five per-test fixes listed
  in the measure report. The land gate's removal is recorded in `docs/platform/land/spec.md` §6, 2026-12-16.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Test sites move to the test-script install door | process | survivor: `install_script` in `packages/process/rust/src/test_support.rs`; nothing new is declared |
| The staged addon is moved aside only when proven broken | git | survivor: `publishAddonDirectory` in `scripts/lib/git-addon-stage.mjs` and `loadNativeAddon` in `scripts/lib/native-door.mjs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [App tests install executables through one door; mailbox body test isolation](phase-01-apps-executables-and-mailbox-body.md) | - | apps/fgos/src/**, apps/fgos/tests/**, apps/fgctl/tests/** | 1 | draft |
| 2 | [Package tests install executables through one door](phase-02-package-executables.md) | - | packages/*/rust/**, packages/execution/engine/**, domains/coding/rust/**, apps/fgos-gateway/**, Cargo.lock | 1 | draft |
| 3 | [A staged addon is never moved away under a loading process](phase-03-addon-replaced-under-a-running-suite.md) | - | scripts/lib/git-addon-stage.mjs, scripts/lib/native-door.mjs, scripts/run-rust-dev-host.mjs, scripts/run-tests.mjs, docs/platform/git/spec.md, test/distribution/native-addon.test.mjs, test/scripts/run-tests.test.mjs | 1 | draft |
| 4 | [Integrate, re-measure, closing gate](phase-04-integrate-and-remeasure.md) | 1, 2, 3 | plans/261218-1525-land-gate-failure-causes/reports/**, apps/fgctl/Cargo.toml, apps/fgctl/tests/uninstall_surface.rs, apps/fgctl/tests/git_wal_activation_gate.rs | 2 | draft |

- **Wave 1:** phases 1, 2 and 3 run in parallel, each in its own worktree. Their footprints are disjoint:
  `apps/fgos/` and `apps/fgctl/` for phase 1, packages and domains plus `apps/fgos-gateway/` for phase 2, Node scripts
  and tests for phase 3.
- **Wave 2:** phase 4 on the plan branch.
- **Phase 4 also takes phase 1's two fgctl sites.** Phase 1 left `apps/fgctl/tests/uninstall_surface.rs` and
  `apps/fgctl/tests/git_wal_activation_gate.rs` unconverted because fgctl's dev-dependency on `fgos-process` lacked
  the `test-support` feature and `apps/fgctl/Cargo.toml` was outside every phase footprint. The lead assigned the one
  manifest line and the two swaps to phase 4, so `apps/fgctl/Cargo.toml` joins the footprint (no `Cargo.lock` change).

Hot files: `Cargo.lock` belongs to phase 2 alone. `packages/git/contracts/mutation-census.v1.json` is generated (it pins
the digests of the scripts and sources it scans): a phase that changes a pinned file regenerates it on its branch, and
phase 4 regenerates it on the combined tree instead of merging it by hand. It stays out of the phase table, so the
wave-1 footprints stay disjoint. Phase 1 adds no dependency; its two crates already depend on
`fgos-process`, and any crate that turns out to need the feature goes to phase 2.

### Overlap with other plans (refreshed on `f6e4ea1831`)

This plan's globs (`apps/fgos/src/**`, `apps/fgos/tests/**`, `packages/*/rust/**`, `packages/execution/engine/**`)
cover the footprint of nearly every active Rust plan, so `fgos resource-check --portfolio` reports overlap with all of
them. The files where a write-then-run site and another plan's edit actually meet, from the phase 1/2 inventory run
on `f6e4ea1831`:

| File | Also written by |
|---|---|
| `packages/land/rust/tests/land.rs` | `261218-1529-land-git-timeout-traced-and-named` (phase 1), `261218-1217-iron-law-refusal-from-facts` (in flight) |
| `apps/fgos/tests/supervision_verbs.rs` | `261218-1217-iron-law-refusal-from-facts`, `261218-1049-merge-consent-plan-footprint` (both in flight) |
| `apps/fgos/tests/cli_tests.rs`, `apps/fgos/tests/human_gate_verb.rs` | `261218-1217-iron-law-refusal-from-facts` (in flight) |
| `apps/fgos/tests/driving_definitions.rs` | `261218-1500-phase-time-from-work-item-phase-facts` (phase 1) |

Each meeting is a text merge in a test file (this plan swaps a write and a mode change for `install_script`), so no
`blockedBy` is set. Phase 3 (the Node addon stage) meets no other plan. Order advice: run phase 3 now; land phases 1
and 2 after the two in-flight plans, so their sweep also covers any write-then-run site those plans add.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Three parallel pieces with disjoint footprints (app tests, package tests, Node addon stage) and one integration
phase, all landing in a single step. The changes are test code and one stage door, so the reverse path is a revert of
the plan's merge commit. A staged release would buy nothing here.

## Owner questions

None. The measure settles the grouping. Re-pointing the row from "remove land gate failures" to "fix their surviving
causes in verify" stays inside the row's own frame ("each group naming the existing row that owns it"), and the two
ideas that would add a mechanism are left to the owner in the measure report, not built.

## Risks and rollback

- **A crate is below `process` in the layering** and cannot take the dev-dependency. Phase 2 lists it and moves on,
  never copying the helper. The ETXTBSY risk stays in that crate, named in the closing report.
- **The stress run is noisy on a loaded machine** (other heads running). The proof is "0 failures in 20 runs under a
  parallel build". A failure that also happens on the branch point is trunk behavior, and it goes to the closing
  report, not into a retry.
- **Phase 3's cause is not the one the plan suspects.** Step 1 reproduces it before any change, and the fix follows
  the reproduction. If it cannot be reproduced in five tries, the phase writes that down with the commands it ran,
  and criterion 3 becomes named debt through the run-time ask rule (it is `core`).
- **Rollback:** revert the plan's merge commit on main. The changes are tests plus the addon stage door, and the
  addon directories are a rebuildable cache.
