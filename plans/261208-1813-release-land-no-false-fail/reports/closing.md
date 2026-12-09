# Closing report: release-land-no-false-fail

Branch `release-land-no-false-fail`, not landed. Land, `fgos release check` and the rc are left to fg-server2.

## Criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | Met | `reports/holder-lock-round-13.md` (2026-12-09): cause proven and fixed on main (`71bb95bc75`, `671344a489`, `packages/process/rust/src/platform/linux.rs` `classify_stat_error` reads ESRCH on a reaped pid as `Absent`); `cargo test -p fgos-holder-lock --test multiprocess` passed 21/21 (1 warm-up + 20 consecutive runs) under host load (1m 9.16–10.18, 5m 38.68–40.87, 15m 38.20–38.87). |
| 2 | core -> debt-ok (owner agreed 2026-12-08) | Debt | `reports/git-timeout-cause.md`: not reproducible at host load 30-110 (0.15-2.6 s over 10 runs); a refusal already names its step. Row stays open for the next real occurrence. |
| 3 | core | Met | `test/distribution/native-addon.test.mjs` already owned the virgin-directory proof; one retry assertion added (second stage into the emptied directory). Placed there, not in `release-tree.test.mjs`, to keep one owning proof. |
| 4 | core | Met | commit `67ea5177e6`: `leftover_reports` retired; test `a_plan_land_that_turns_done_commits_only_the_named_paths_and_leaves_untracked_report_siblings_untracked` (retired: `a_plan_land_that_turns_done_lands_and_names_the_untracked_files_under_its_reports_only`). |
| 5 | debt-ok | Met | commit `6eb2986d1c`: scratch-root guard in `timer.rs`; the cause was a guard gap only. macOS `/private/tmp` forms are not covered (named debt). |
| 6 | core | Partly | Rows closed or annotated (below). Full gate for fg-server2; local results below. |

## Row dispositions

- `p-em5ihsb2mq`: done (`67ea5177e6`).
- `p-mkhfs6wwbx`: done (`6eb2986d1c`).
- `p-7ww4jlg745`: open, diagnosis and numbers recorded (`8b7a435363`).
- `p-7pkr6ojufv`: done (`71bb95bc75`, `671344a489`; verified 21/21 in `reports/holder-lock-round-13.md`).

Commit hashes are branch hashes and may change at land.

## Local test results (integrated tree, this machine)

See the "Local results" section appended below.

## For fg-server2

1. `fgos release check --worktree <path of this branch>`.
2. `fgos land --paths` naming `plans/261208-1813-release-land-no-false-fail/**` plus the four rows and `changelog.d/261208-1813-release-land-no-false-fail-*.md` (the new rule: reports land only because the directory glob is named).
3. rc build through the plan's host step.
4. Expected overlaps at land: `packages/supervision/rust/src/land.rs`, its test and the supervision spec (plans 1033 phase 5 and 1153 phase 12).
5. `packages/git/contracts/mutation-census.v1.json` was regenerated for the changed sources; re-regenerate it if the land rebases onto changed files.

## Unresolved

- A shared cargo target dir between the main checkout and a worktree let a build in main hide this branch's `Host.scratch_roots` field until sources were touched; worth a row if it recurs.

## Local results

The worktree is not an activated workspace and its git-ignored `.fgos` state is mostly absent, and the host was under load 18-55 from parallel builds. The full gate (`fgos release check`) was not run here; fg-server2 owns it.

- `cargo test --workspace --no-fail-fast`: the failures that remained were not caused by this branch.
  - `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` fails the same way on main.
  - `deadline`, the three mailbox tests and the doctor identity test pass on rerun (and the first two groups on main): load flakes.
  - `authority` (8/8) and `owners` pass once the worktree has `.fgos/project.json` and config.
  - `session_rotation_hook::..a_session_opened_by_hand..` still fails here ("rule-set-malformed", an empty ignored file) and passes on main: missing ignored state, not this branch.
- `npm test`: 6570 tests, 98 failed under load. Every failing file (9 files: native-addon, e2e runner-loop, runner loop*, operation-choice, closing-block, fgos-mirror) passes when rerun alone (250 of 250), including `native-addon.test.mjs` (11/11), which this branch edited.
- Per-phase proofs: supervision `land` 147 passed; distribution timer 27 passed and the full crate green; `fgos-git` all green; `release-tree` 4 passed; holder-lock `multiprocess` 20/20 with one earlier failing warm-up run (see criterion 1).
