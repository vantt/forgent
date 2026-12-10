# Closing report: release-land-no-false-fail

Branch `release-land-no-false-fail` landed on main as `dc89a3fa04` (land ticket c-45801-1796796814751, 2026-12-09), after a green full gate on tip `90a5babc80` (release check c-34492-1796792594803: npm test, cargo test --workspace and authority check all exit 0). The land removed the worktree.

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

## Close, 2026-12-09 (lead head:lead-forgent-261208-1813-releas-b7367)

- Criterion 1 is now met. Plan 261208-1033 proved the cause and fixed it on main (`71bb95bc75`, `671344a489`, `packages/process/rust/src/platform/linux.rs`). After syncing main, `cargo test -p fgos-holder-lock --test multiprocess` passed 21 of 21 under load (`reports/holder-lock-round-13.md`), and the lead passed 3 more spot-check runs. Row p-7pkr6ojufv is closed.
- Full gates on the integrated tree:
  - c-58692: red on two transient failures, neither in this plan's code.
  - c-8960: red on one transient failure (`mailbox_body`), which passed 5 of 5 alone and in two whole-crate reruns.
  - c-34492: green.
  - The two transient failures in c-58692 and c-8960 (`instruction-projections`, `mailbox_body`) are the same git spawn ENOENT under load, now row p-gh6ihriifc.
  - The `Text file busy` doctor identity failure is row p-5hfbb6fdwk (opened by the supervisor).
- Land:
  - c-35693: refused `land-test-unrunnable`. My error: I passed a Rust test to `--test`.
  - c-36068: refused `wal-record-too-large` (row p-emk3d4batf). Cleared by running the close step (census regenerated, `d6a29c667b`), with the footprint widened for the census under criterion 6 (c-44238).
  - c-45801: landed.
- Code review of `git diff origin/main...HEAD` found nothing blocking. Dispositions:
  1. Scratch-root guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR: accepted as valid, deferred as named debt of the debt-ok criterion 5, row p-wpobsx44rc.
  2. A timer installed before the guard, for a project that still exists, is not removed: deferred, same row; the older state-root skip behaves the same.
  3. No test of the default scratch-root list, and a TMPDIR of `/` is accepted: deferred, same row.
- Final row dispositions:
  - p-em5ihsb2mq: done.
  - p-mkhfs6wwbx: done, with the debt above.
  - p-7pkr6ojufv: done.
  - p-7ww4jlg745: open with the measured numbers (criterion 2, debt-ok).
- rc: not requested by this plan; its host step is only the full gate.
