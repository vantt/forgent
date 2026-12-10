---
contract: plan-v1
title: "Release check, release build and land stop failing or dirtying main for non-code reasons"
status: done
lead: head:lead-forgent-261208-1813-releas-b7367
priority: P1
blockedBy: []
base: 19e8d184775ad6b1e7bcdac4d28949d61d11ddcb
footprint:
  - plans/261208-1813-release-land-no-false-fail/**
  - packages/git/rust/src/inspect.rs
  - packages/git/rust/tests/inspect.rs
  - packages/distribution/rust/src/source_payload.rs
  - scripts/build-rust-distribution.mjs
  - test/rust-host/release-tree.test.mjs
  - docs/platform/git/spec.md
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - docs/platform/supervision/spec.md
  - packages/distribution/rust/src/timer.rs
  - docs/platform/packaging-distribution/spec.md
  - plans/backlog/p-7pkr6ojufv-*.md
  - plans/backlog/p-7ww4jlg745-*.md
  - plans/backlog/p-em5ihsb2mq-*.md
  - plans/backlog/p-mkhfs6wwbx-*.md
  - changelog.d/261208-1813-release-land-no-false-fail-*.md
  - apps/fgos/src/wiring/uninstall.rs
  - test/distribution/native-addon.test.mjs
  - apps/fgos/src/wiring/doctor/mailbox.rs
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-7pkr6ojufv
  - p-7ww4jlg745
  - p-em5ihsb2mq
  - p-mkhfs6wwbx
created: 2026-12-08
---

# Release check, release build and land stop failing or dirtying main for non-code reasons

> **HANDOFF, read first (owner order 2026-12-08):** this plan is already implemented on fg-server. Do NOT re-plan or redo any phase. The work is on `origin/release-land-no-false-fail` (tip 7011a25e6b, 7 commits); its `plans/261208-1813-release-land-no-false-fail/reports/closing.md` lists each criterion. Your job is only to finish: create a worktree from that branch, merge `origin/main` (never rebase; expect conflicts in `packages/supervision/rust/src/land.rs`, its test, the supervision and git specs; regenerate `packages/git/contracts/mutation-census.v1.json`, run `cargo fmt --all`), run `fgos release check --worktree <path>`, land the branch, set this plan `done` at the closing land, remove the worktree with `fgos worktree remove --delivered-to origin/main`. Keep rows p-7pkr6ojufv and p-7ww4jlg745 open on purpose; p-em5ihsb2mq and p-mkhfs6wwbx are done on the branch. A red gate named holder-lock round 13 or git-timeout is a regression of the plan: report it, do not retry blindly; `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` already fails on main. Free at least 20 GiB of disk before the gate or the land is held.

One rc closes four backlog rows whose common symptom is a gate, a build or a land that fails or leaves main dirty
although no code is wrong: a holder-lock round that reads "acquired while the gate was still alive", a git read that
times out under host load, a `land --paths` that commits files nobody named, and a bench project whose real systemd
timer keeps failing after its release is gone. Each phase proves its cause first and fixes at that cause; none adds a
mechanism (RUL104: better, not bigger).

## Outcome

- **Holder-lock round 13 (p-7pkr6ojufv).** Owned by the running plan `261208-1033-full-gate-green-under-load`
  phase 2 (its criterion 3: 20 consecutive runs under load; cause proven and fixed in
  `packages/holder-lock/rust/src` or in the test's own race). This plan does not touch holder-lock code (one door):
  phase 1 only verifies, once that phase is on main, that the case passes repeatedly under parallel load and records
  the cause that phase wrote; then the row closes.
- **Git read under load (p-7ww4jlg745).** A `git-timeout` already names the step and per-step times (prepare, spawn,
  run; commit `365e704852`), and a failed `buildRustDistribution` already removes what it staged. What is open is the
  measured cause of the 2026-11-23 timeouts of the source-set read (`fgos internal source-payload` -> `inspect.rs`,
  fixed 30 s deadline). The cause is measured under load and fixed (not a blind retry, not a longer deadline); the
  staging cleanup gets its one owning proof if none exists.
- **`land --paths` commits only what it names (p-em5ihsb2mq).** The extra files came from the door itself: when a
  `--paths` land turns a plan `done`, `leftover_reports` (`packages/supervision/rust/src/land.rs`, added by
  `740e5e206d`) also stages every untracked file under that plan's `reports/`. That behaviour is retired; a directory
  or glob lands only when the caller names it. A test shows an untracked sibling stays untracked.
- **No real timer from a scratch project (p-mkhfs6wwbx).** The existing guard in `timer.rs` skips only when the
  project's state root differs from the unit's default, which a project under `/var/tmp` with the default state root
  passes. The cause is reproduced and the fix lands in that one door, so such a project cannot install a timer into
  the real systemd user manager (or its timer is removed with its release), with one proof.

## Acceptance criteria

1. [core] After `261208-1033` phase 2 is on main, `cargo test -p fgos-holder-lock --test multiprocess` passes 20
   consecutive runs while the host is under parallel load, and `reports/holder-lock-round-13.md` quotes the cause
   that phase proved (phase 1). If that phase is not on main, phase 1 parks, lifting on that plan.
2. [debt-ok] `reports/git-timeout-cause.md` shows the measured step breakdown of the source-set read under load (prepare,
   spawn, run, lock wait if any) and names the cause; the fix addresses that cause, and a test in
   `packages/git/rust/tests/inspect.rs` reproduces the slow step and shows the read either finishes or refuses
   `git-timeout` naming the step (phase 2).
3. [core] A failed release build leaves no staging directory the next attempt refuses: one test in
   `test/rust-host/release-tree.test.mjs` fails a stage after the output directory was created, asserts the
   directory is virgin again, and a second stage into it succeeds (phase 2).
4. [core] A test in `packages/supervision/rust/tests/land.rs` lands a plan-done `--paths` set with an untracked
   sibling under `plans/<dir>/reports/`, and the sibling is still untracked after the land; a named directory or glob
   still lands everything it matches (phase 3).
5. [debt-ok] A project under a scratch or bench root (`/tmp`, `/var/tmp`, `$TMPDIR`) plans no systemd or launchd timer
   install, or its timer is removed when its release or project is cleaned up: one test in
   `packages/distribution/rust/src/timer.rs`, with the cause reproduced first (phase 4).
6. [core] The four rows close citing the fixing commits; `npm test` and `cargo test --workspace` are green and
   `fgos release check --worktree <path>` passes on the integrated tree (phase 5).

## Non-goals

No retry loop, no longer git deadline, no new config key, no new verb or door, no change to holder-lock code (plan
`261208-1033` owns it), no change to the lock order of `land --paths`, no new `--include-reports` flag. The other
2026-12-08 plans keep their own rows.

## Prior art

- **Reused.** git-timeout step timing (`StepTimes`, `driver.rs`, `365e704852`); the staging cleanup in
  `buildRustDistribution`; the state-root guard in `timer.rs` (`Plan::Skip`); the holder-lock predecessor rule and
  `1033` phase 2's repeat-under-load proof; `write-scope` matching for named paths.
- **Missing.** A measured cause for the source-set `git-timeout`; a proof that a failed stage leaves a virgin directory;
  a proof that an unnamed sibling is not landed; a scratch-root rule for timers.
- **Removed on purpose.** `leftover_reports` (`740e5e206d`, "land untracked plan reports files with the plan-done
  commit") is retired with its test, because it contradicts the verb's own help ("commits exactly the named paths")
  and landed `reports/merge-resolutions/**` on main (`068a7c1b80`). A lead that wants reports in the plan-done land
  names `plans/<dir>/reports/**`.
- **Overlaps found.** `packages/supervision/rust/src/land.rs`, `tests/land.rs` and
  `docs/platform/supervision/spec.md` are also written by `261208-1033` phase 5, and the two files by
  `261208-1153-land-gate-blockers-group1` phase 12 (other functions: test-path check, gate environment); advice only,
  met at land. The umbrella `261207-1719` phase 8 edits `packages/git/rust/src/land.rs`, a different file from the one
  phase 3 edits, and that phase is `done`: no collision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| source-set git read finishes or refuses by step under load | git | correction of the existing inspect call. at: packages/git/rust/src/inspect.rs |
| `land --paths` stages only named paths | supervision | retires `leftover_reports`. survivor: supervision; retired: packages/supervision/rust/src/land.rs `leftover_reports`. at: packages/supervision/rust/src/land.rs |
| no timer install for a scratch-root project | packaging-distribution | widens the existing `Plan::Skip` guard. at: packages/distribution/rust/src/timer.rs |
| failed release stage leaves a virgin output directory | packaging-distribution | proof only on the existing `buildRustDistribution` cleanup |
| holder-lock round 13 | holder-lock | verified here, fixed by `261208-1033` phase 2; no edit in this plan |

No `declare:` row: nothing new is created.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Verify holder-lock round 13 under load](phase-01-holder-lock-verify.md) | - | plans/261208-1813-release-land-no-false-fail/reports/holder-lock-round-13.md | 1 | done |
| 2 | [Source-set git read cause and virgin staging](phase-02-git-read-and-staging.md) | - | packages/git/rust/src/inspect.rs, packages/git/rust/tests/inspect.rs, packages/distribution/rust/src/source_payload.rs, scripts/build-rust-distribution.mjs, test/rust-host/release-tree.test.mjs, docs/platform/git/spec.md, plans/261208-1813-release-land-no-false-fail/reports/git-timeout-cause.md, changelog.d/261208-1813-release-land-no-false-fail-git-read.md, `test/distribution/native-addon.test.mjs` | 1 | done |
| 3 | [land --paths commits only named paths](phase-03-land-paths-named-only.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, docs/platform/supervision/spec.md, changelog.d/261208-1813-release-land-no-false-fail-land-paths.md | 1 | done |
| 4 | [No real watcher timer from a scratch project](phase-04-scratch-project-timer.md) | - | packages/distribution/rust/src/timer.rs, docs/platform/packaging-distribution/spec.md, changelog.d/261208-1813-release-land-no-false-fail-scratch-timer.md, `apps/fgos/src/wiring/uninstall.rs`, `apps/fgos/src/wiring/doctor/mailbox.rs` | 1 | done |
| 5 | [Integrate, full gate and row closes](phase-05-integrate-close.md) | 1, 2, 3, 4 | plans/261208-1813-release-land-no-false-fail/reports/closing.md, plans/backlog/p-7pkr6ojufv-*.md, plans/backlog/p-7ww4jlg745-*.md, plans/backlog/p-em5ihsb2mq-*.md, plans/backlog/p-mkhfs6wwbx-*.md, `packages/git/contracts/mutation-census.v1.json` | 2 | done |

Hot files: none shared between phases of this plan. Phase 3 is the only phase on files other active plans also write
(see Overlaps); it lands after `261208-1033` phase 5 if that has landed, else the conflict is met at land.

Plan-contract reading: required keys and sections present; every phase sits in a later wave than its dependencies;
the four wave-1 footprints are disjoint (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`).

**Capabilities.** Phases 2-4 are `code:implement`; phases 1 and 5 are `code:test`. No executor, provider or model is named.

**Impact analysis.** Phases 2-4 run `fgos dispatch decide --for impact-analysis --json` and, when GitNexus is full,
`impact` upstream on each symbol they change (`inspect_command`, `leftover_reports`, the plan function holding
`Plan::Skip` in `timer.rs`), with an `rg` cross-check of callers; supervision's `land.rs` is large, so the cross-check
is required.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 5) | fgos release check --worktree <integration worktree> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Four parallel phases with disjoint footprints and one integration phase: each fix is small and independent, and the
reverse path of every phase is `git revert` of its commit, touching no state outside the worktree before land.

## Owner questions

None. Decided inside the approved frame and reported: (a) retire `leftover_reports` rather than narrow it, because the
row's own "Done when" says only named paths and a narrowed rule still lands unnamed files; (b) leave holder-lock code
to `261208-1033` phase 2 so two plans never write one fix.

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| Retiring `leftover_reports` makes a plan-done land leave reports behind | medium | phase 3 states the replacement (`plans/<dir>/reports/**` on the land argv) in the supervision spec and the changelog fragment; this plan's own closing land names its reports that way |
| The source-set timeout is not reproducible under load | medium | phase 2 records the measurement and stops at the diagnosis; the row stays open with the numbers and criterion 2 is raised as one batched question |
| Scratch-root rule blocks a legitimate project under a temp dir | low | the rule reads the root, not a name; a project with the default state root under `$HOME` is unchanged and asserted |
| `261208-1033` phase 2 not landed when phase 1 runs | low | phase 1 parks with `lifts:` that plan |

Rollback: `git revert` the phase commit; each phase is one commit and touches no outside state.
