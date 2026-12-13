# Phase 4d report: cli and direct slow files

Worker report for phase 4d of plan 261020-1757, branch `plan/test-gov-p4d` (from `plan/test-gov-p4` at 4dd11510fe).

## Before

The branch-point line from p4a: `suite: 505 files, 6127 test() calls, 6130 Rust tests, 417 s wall, 5340 s CPU (baseline 502 / 6090 / 4896 Rust / 603 s / 4756 s CPU at 1f90a0b66)`.

`node scripts/test-affected.mjs plan --base main --json` on the untouched branch: `full: false`, mapSha e9340eeb96, 500 untouched, selected and run `test/scripts/check-decision-citation-drift`, `test/scripts/doc-health`, `test/scripts/test-deps`, `test/setup/outside-labels` (unmapped) and `test/workflow/propose-validate`, all from the plan's own files; no crate, "no Rust source changed".

## How the numbers were measured

Every run is one file alone through `node scripts/run-tests.mjs <file>` under `/usr/bin/time -v`. GNU time is not usable as the file's cost on this machine: each run first runs a cargo dev build of `fgos` in the cargo target that the parallel phase worktrees share, and almost every run recompiled four crates (10-30 s, once a 3 minute wait on the build lock; direct/fgos-merge once took 3:41 elapsed for a 39 s file). The numbers below are therefore the runner's own per-file CPU (`test-file-cpu.jsonl`, kept with `FGOS_TEST_KEEP_TMP=1` and a private `TMPDIR`) and the TAP `duration_ms` wall of the file. The 1-minute load average at the start of each run is given; it was 5-11 throughout because the other phases ran at the same time, so single runs vary by about 15%.

## Per file

CPU is the file's own CPU seconds, wall the TAP duration; "before" is run b2 on the untouched branch, "after" are three runs in a row alone.

| File | Tests | Before CPU / wall (load) | After CPU / wall, three runs (load) |
|---|---|---|---|
| test/cli/fgos-return.test.mjs | 57 -> 53 | 89.5 / 100.0 (7.9) | 58.7 / 58.1 (8.2); 60.5 / 85.3 (7.1); 55.0 / 72.0 (7.1) |
| test/direct/fgos-merge.test.mjs | 46 -> 49 | 39.6 / 39.0 (8.0) | 46.0 / 44.6 (6.6); 39.4 / 38.6 (8.2); 35.4 / 35.2 (7.4) |
| test/architecture.test.mjs | 86 -> 86 | 39.5 / 39.5 (9.2) | 12.4 / 14.2 (5.0); 13.0 / 16.6 (6.8); 12.1 / 12.5 (7.7) |
| test/cli/fgos-claim.test.mjs | 29 -> 28 | 34.2 / 34.4 (6.7) | 23.4 / 22.9 (11.0); 22.1 / 21.7 (9.3); 24.6 / 23.9 (7.7) |
| test/cli/fgos-post-merge.test.mjs | 17 -> 14 | 31.0 / 30.4 (6.1) | 13.6 / 13.3 (8.7); 11.6 / 11.7 (7.3); 11.6 / 12.4 (7.4) |
| test/intake/plan.test.mjs (unchanged) | 93 | 33.3 / 32.5 (6.9) | 36.9 / 36.4 (6.8); 30.2 / 29.6 (8.1) |
| test/direct/fgos-edit.test.mjs (one case extended) | 37 | not measured | 12.4 / 12.2 (7.2); 19.0 / 19.1 (6.3); 10.9 / 12.1 (7.2) |

direct/fgos-merge gained three cases and its cost stayed level; two interleaved before/after pairs at equal load confirm it (before 45.6 then 38.5 CPU, after 39.4 then 36.6 CPU, 46 and 49 tests passing). The return wall stays above its CPU because one case waits on product npm provisioning (below).

### test/cli/fgos-return.test.mjs

`return` has no use-case function: `case 'return'` at bin/fgos.mjs:2734 does the work inline, so no seam was added and every `fgos return` call stays a real CLI child. What moved is the fixture around it:

- Every fixture `fgos take` and `fgos pick` (about 50 children) is now the same claim made in this process through `claimWork`, with the arguments `case 'take'` (bin/fgos.mjs:2564) and `case 'pick'` (bin/fgos.mjs:2665) pass, through the harness helpers `takeOk` and the new `pickOk`. Settling a claim checks the writer that acquired it, so the in-process claim runs under the session id the later `fgos return` child runs as (`claimAs` in the harness sets `FGOS_SESSION_ID` for that one call and restores it). Take and pick themselves stay proven by test/cli/fgos-claim.test.mjs.
- Every fixture `fgos add ... --footprint` is now `addOk(..., { footprint, workflowStep: 'discovery' })`; `addOk` gained a `docsRef` option for the tsk-67o case. `discovery` keeps the item exactly as `fgos add` without `--step` makes it.
- The three subdirectory cases ran `fgos init` from the subdirectory, which exits 4 and does nothing (the store is already at the git top level); the dead call is gone and the claim is made on the top level, which is where the CLI `take` resolved it.
- The three `--timeout` refusal cases (a non-numeric value; `--timeout` with `--no-timeout`; a bare `--timeout` and its error text) are one case on one claimed item with every assertion kept. Two of them were born in fix 9b0dda4cc6 (tsk-3vo); their assertions stay in this file, which owns the flag.
- `reject` has a use case (`rejectUseCase`, src/verbs/merge/reject.mjs, `case 'reject'` at bin/fgos.mjs:3182). Its three business cases moved to test/direct/fgos-merge.test.mjs, and the file keeps two CLI wiring cases for the verb: the missing `--reason` refusal and a new envelope case ("fgos reject prints the fgos.v1 envelope of the awaiting-approval -> todo move, exit 0") planted in-process.

What stays expensive, and why it is not cut: each remaining case costs about 1.1-1.4 s, almost all of it the `fgos return` child, which is the subject of the test and has no seam. "return provisions npm dependencies ..." (tsk-2vd fix witness) alone costs 18-24 s of wall in the product's npm provisioning; it is the regression witness of that fix and stays.

### test/direct/fgos-merge.test.mjs

Gained the three reject cases (nonexistent id refused as validation; an item not awaiting approval refused as precondition, status unchanged; the awaiting-approval -> todo move with reason, role `human`, HEAD unchanged and the committed file still present). Nothing honest to cut otherwise: the slow cases (sync-root, promote-to-component, merge next, 1-2.6 s each) each mutate their own git fixture (merge, branch, abort), and the review cases that only read build small, different fixtures (0.3-1.4 s), so a shared read-only fixture per file would save little and couple cases that assert different shapes. The file profits from the faster `tmpCwdFast` below.

### test/architecture.test.mjs

The cost was not host calls or tree scans but one loop: "every door row holds" (36.8 s of the file's ~40 s) ran `String.matchAll` on every line of every scanned file for each of the 373 door patterns, and a CPU profile put 68% of self time in that per-line `collect`. `checkDoors` now splits each file into lines once instead of once per row, and `collect` answers the common no-match line with `re.test` before building the matchAll iterator. Same regexes, same lines, same spans, so the check is exact; the case dropped from 36.8 s to 9.4 s alone. A whole-file prefilter was rejected because some patterns use lookarounds (`(?![^)]*\.claude)`) that could match across lines and so change the answer. No test retired.

### test/cli/fgos-claim.test.mjs

`take` has no use-case function (`case 'take'` at bin/fgos.mjs:2564); every `fgos take`/`fgos pick` under test stays a CLI child. Fixture-only children moved in-process: the first take or pick of the double-take, double-pick, reattach and branch-reuse cases (`takeOk`/`pickOk` under the CLI session id), the `--deps` add (`addWork` with `deps`), the two `fgos submit` fixtures, now discovery-stage adds (`addOk`; that `submit` tags an item `discovery` stays owned by test/cli/fgos-intake-5.test.mjs: "submit tags the new item with workflowStep: 'discovery', visible via list"), the `fgos ready` sanity read (`readyWork`) and the blocked move (`moveOk`). One case retired, a regression witness whose case already lives in its owner (table below).

### test/cli/fgos-post-merge.test.mjs

Fixture `tmpCwd()` (a CLI `fgos init` child) became `tmpCwdFast()` and fixture `fgos move` children became `moveOk`, now asserted. Three cases retired whose behaviour other named tests own (table below).

### test/intake/plan.test.mjs (F14c)

Nothing honest to cut without editing test/helpers/. Measured: `initializeWorkRepository` costs about 20 ms a case (1.3 s of the file); the cost is the product store doing the work under test, 69 `addWork` and 87 `resolvePlan` calls at 50-120 ms each. One repository per file is not possible because the cases reuse ids (`item-x`) and the view would grow across cases; a template copy would save about 1 s. A batch plant helper would need test/helpers/ (named below) and is expected to save little.

### test/cli/helpers/fgos-cli-harness.mjs and its other consumers

- `tmpCwdFast()` now copies one store this process initialized once (`tmpCwdFromTemplate`, which already existed) instead of initializing a store per call: 7-18 ms instead of 108-173 ms. I checked the produced tree against a freshly initialized one, both ways, file list, sizes and contents with the root path normalized: identical. `initGitCwdFast`, `initGitCwdMainFast`, `initGitCwdInSubdir` and `tmpLinkedWorktree` build on it (the last two used the CLI `tmpCwd()` before).
- New `pickOk`, a `session` option on `takeOk`, a `docsRef` option on `addOk`, and `CLI_SESSION_ID` exported.

The harness is used by 29 files; every one that calls a changed helper (24 besides the assigned ones) passed three runs alone. Their CPU before (one run on the untouched branch) and after (three runs), in seconds, with pass/fail/exit of each after run; load was 5-11 throughout:

| File | Before | After, three runs | pass/fail/exit |
|---|---|---|---|
| test/cli/fgos-approve.test.mjs | 12.8 | 10.3 / 12.5 / 11.9 | 8/0/0 each |
| test/cli/fgos-claim-2.test.mjs | 7.7 | 7.2 / 8.3 / 7.4 | 10/0/0 each |
| test/cli/fgos-edit.test.mjs | 5.6 | 5.6 / 5.5 / 6.4 | 4/0/0 each |
| test/cli/fgos-iron-law-gate.test.mjs | 26.1 | 19.1 / 21.3 / 21.1 | 12/0/0 each |
| test/cli/fgos-lock-fence.test.mjs | 1.9 | 2.4 / 1.9 / 2.2 | 1/0/0 each |
| test/cli/fgos-merge.test.mjs | 17.3 | 18.4 / 16.4 / 16.1 | 14/0/0 each |
| test/cli/fgos-move.test.mjs | 7.8 | 7.7 / 7.5 / 7.4 | 4/0/0 each |
| test/cli/fgos-post-merge-4.test.mjs | 32.4 | 30.3 / 29.1 / 28.5 | 10/0/0 each |
| test/cli/fgos-read-5.test.mjs | 12.2 | 10.9 / 11.4 / 10.9 | 8/0/0 each |
| test/cli/fgos-read.test.mjs | 5.7 | 3.6 / 3.5 / 3.7 | 6/0/0 each |
| test/cli/fgos-return-quoted-paths.test.mjs | 3.5 | 3.3 / 3.3 / 3.4 | 2/0/0 each |
| test/cli/fgos-review-pr-precedence.test.mjs | 4.1 | 4.5 / 4.4 / 4.3 | 3/0/0 each |
| test/cli/fgos-setup.test.mjs | 19.4 | 18.7 / 18.3 / 18.8 | 13/0/0 each |
| test/direct/fgos-move.test.mjs | 6.0 | 4.6 / 8.6 / 4.8 | 7/0/0 each |
| test/direct/fgos-read.test.mjs | 10.3 | 11.7 / 10.5 / 9.6 | 33/0/0 each |
| test/direct/fgos-resolve-park-reason.test.mjs | 6.7 | 5.5 / 4.8 / 6.7 | 5/0/0 each |
| test/direct/fgos-step.test.mjs | 9.6 | 9.6 / 9.3 / 9.3 | 23/0/0 each |
| test/observe/invocation-fault-log.test.mjs | 11.1 | 12.3 / 10.9 / 12.0 | 19/0/0 each |
| test/parity/edit-parity.test.mjs | 1.4 | 1.3 / 1.3 / 1.4 | 1/0/0 each |
| test/parity/read-parity.test.mjs | 5.2 | 6.0 / 4.9 / 5.9 | 5/0/0 each |
| test/parity/step-parity.test.mjs | 13.8 | 14.3 / 13.3 / 13.0 | 5/0/0 each |
| test/verbs/merge/approve-leaf-and-worktree.test.mjs | 13.2 | 14.6 / 12.2 / 12.3 | 8/0/0 each |
| test/verbs/merge/approve.test.mjs | 28.2 | 24.7 / 24.1 / 31.8 | 27/0/0 each |
| test/verbs/merge/catchup.test.mjs | 16.1 | 16.7 / 14.2 / 15.5 | 9/0/0 each |

Summed, 277.9 s before and 261.7 s after (the mean of the three runs), about 16 s or 6%; per file the gain is mostly inside run-to-run noise, the clearest ones being fgos-iron-law-gate (26.1 -> about 20.5) and fgos-read (5.7 -> 3.6), which build their stores through `initGitCwdFast` (12 calls) and `tmpLinkedWorktree` (3 calls) respectively. test/scripts/test-proof-inventory.test.mjs names a helper only in fixture text and was not run.

## Retired tests

| Retired test (file: title) | Born in | Now owned by |
|---|---|---|
| test/cli/fgos-return.test.mjs: return --timeout and --no-timeout together are rejected as validation, exit 4 | fix 9b0dda4cc6 (tsk-3vo) | test/cli/fgos-return.test.mjs: return --timeout refusals: a non-numeric value, --timeout together with --no-timeout, and a bare --timeout are each validation, exit 4, and leave the item doing (merged, every assertion kept) |
| test/cli/fgos-return.test.mjs: return --timeout error text no longer claims omitting --timeout means no timeout | fix 9b0dda4cc6 (tsk-3vo) | the same merged test |
| test/cli/fgos-return.test.mjs: reject on a nonexistent id is rejected as validation, exit 4 | feat 2ece0c2135 | test/direct/fgos-merge.test.mjs: reject on a nonexistent id is refused as validation; validation -> exit 4 through `fgos reject` stays proven by test/cli/fgos-return.test.mjs: reject without --reason ... exit 4 |
| test/cli/fgos-return.test.mjs: reject on a non-proposed item is rejected as precondition, exit 2 | feat 2ece0c2135, renamed cac4f63d6a | test/direct/fgos-merge.test.mjs: reject on an item not awaiting approval is refused as precondition; precondition -> exit 2 is owned by test/cli/fgos-move.test.mjs: fgos move maps a refused edge to exit 2, a CAS mismatch to exit 3 and an unknown id to exit 4; ... |
| test/cli/fgos-return.test.mjs: reject moves awaiting-approval -> todo with the reason recorded, role human, and runs no git command at all — never a revert | feat 2ece0c2135 | test/direct/fgos-merge.test.mjs: reject moves awaiting-approval -> todo with the reason recorded, role human, and runs no git command at all — never a revert; CLI wiring by test/cli/fgos-return.test.mjs: fgos reject prints the fgos.v1 envelope of the awaiting-approval -> todo move, exit 0 |
| test/cli/fgos-claim.test.mjs: pick surfaces a real createWorktree failure and reverts the claim it already made, instead of orphaning the item in doing (tsk-4m0 D1) | feat 96a49a24b8, tsk-4m0 D1 regression witness | test/runner/claim-port.test.mjs: claimWork reverts the todo->doing claim back to todo when createClaimWorktree fails, instead of orphaning the item in doing (tsk-4m0 D1) (asserts status todo after the worktree failure); the CLI error surface of `pick` stays proven by the leaf-dep refusal case in the same file |
| test/cli/fgos-post-merge.test.mjs: two sequential edits both land — the second patch does not undo the first | feat f786aa53d8 | test/direct/fgos-edit.test.mjs: edit use case changes only the targeted field, every other field unchanged, and a second edit does not undo the first (extended with the second edit) |
| test/cli/fgos-post-merge.test.mjs: a pre-existing event log with no work.edit events replays byte-identical | feat f786aa53d8 | test/cli/fgos-setup.test.mjs: rebuild reconstructs state.json from the log alone after the view file is deleted, and test/e2e/rebuild-determinism.test.mjs |
| test/cli/fgos-post-merge.test.mjs: done is terminal via the real CLI: moving out of done is refused as precondition, exit 2, no event written | test a05d71a36a (review gap) | test/state/fsm.test.mjs: done is terminal single-door: no transition out of done, no matter the target; exit 2 for a refused edge by test/cli/fgos-move.test.mjs (same title as above) |

Nine retired, of which two merged in place and three moved; four added (three direct reject cases, one CLI reject envelope case), one extended. No test was skipped.

## Mutation checks

Each mutation broke one product line, ran the owning test, and was restored with `git checkout -- <path>`; `git status` afterwards showed only the intended test changes.

| Mutation | Test that failed |
|---|---|
| src/verbs/merge/reject.mjs: role `human` -> `system` | direct/fgos-merge: reject moves awaiting-approval -> todo ... role human ... |
| src/verbs/merge/reject.mjs: precondition refusal -> validation | direct/fgos-merge: reject on an item not awaiting approval is refused as precondition |
| src/state/replay.mjs: a `verify` edit drops `risk` | direct/fgos-edit: edit use case changes only the targeted field ... a second edit does not undo the first |
| bin/fgos.mjs: return no longer clears the own beacon | cli/fgos-return: return (verify passes, main-source): the commit-activity beacon ... (in-process take under a named session) |
| bin/fgos.mjs: return no longer exempts `.fgos/*` from footprintDiffHits | cli/fgos-return: a .fgos/logs/invocation-faults.jsonl change ... is exempt (the tsk-x5r events.jsonl case passed the same mutation on the untouched branch too, so this is not a change of mine) |
| src/state/replay.mjs: plants a `/proc/<pid>/stat` read | architecture: every door row holds ... (`process facts: read /proc] src/state/replay.mjs:2`) |
| src/runner/claim-port.mjs: no releaseClaim on worktree failure | runner/claim-port: both tsk-4m0 D1 revert cases |
| src/state/status-fsm.mjs: allows done -> doing | state/fsm: done is terminal single-door |
| bin/fgos.mjs: take skips the deps frontier check | cli/fgos-claim: take --id on a todo item outside the frontier ... is rejected as validation |
| bin/fgos.mjs: pick refuses a discovery item | cli/fgos-claim: pick --id claims a status:todo item at stage discovery |
| bin/fgos.mjs: cleanup to blocked no longer clears the beacon | cli/fgos-post-merge: cleanup (to blocked branch) clears the commit-activity beacon ... (tsk-5zv) |

## Verbs with no use-case function (no seam added)

Lines in bin/fgos.mjs at this branch: `case 'add'` 829, `case 'submit'` 948, `case 'cleanup'` 1167, `case 'take'` 2564, `case 'return'` 2734 (the plan's numbers still hold). `case 'pick'` at 2665 is inline as well but delegates the claim to `claimWork`. As instructed, I raised no backlog request; the lead does.

## Overlap with plan 261125-2137-domain-agnostic-item-component

`git log --oneline d942ddd3f5..origin/main` on every file I changed shows no commit, both before editing and before committing. No local or remote branch matches `*domain-agnostic*` or `*work-pull*`. Its phase 10 (done) touched test/cli/** and test/direct/fgos-merge.test.mjs before d942ddd3f5; its claim-verb phase 8b is parked with a Rust-only footprint. No conflict found.

## test-affected after the change

`node scripts/test-affected.mjs plan --base origin/main --json` on the commit: `full: false`, mapSha e9340eeb96, "no Rust source changed". The changed paths are only test files (the seven above) and plan files; no source file changed, so no source file can lose its test. It selects 44 files: every changed test file, every harness importer the map ties to `test/cli/helpers/fgos-cli-harness.mjs`, and the plan-file readers; `test/setup/outside-labels.test.mjs` is unmapped as before. I ran all 44 alone. The 21 not in the tables above passed once each; `test/scripts/run-tests.test.mjs` failed 5 cases (killing a hung file, cleanup of run directories) only under my measuring wrapper, which sets `FGOS_TEST_KEEP_TMP=1` and a private `TMPDIR`, and passed 80/80 when run plainly.

## Helper changes wanted (not made)

- test/helpers/work-event-fixture.mjs: a batch plant (`appendWorkEvents(dir, events[])`, one lock and one view refresh) would let test/intake/plan.test.mjs and similar files plant fixtures in one write; expected value is low (about 1-3 s on that file).
- The test runner: a per-worktree cargo target, or a way to skip the dev build when the host is fresh, would make single-file timing usable with GNU time again.

## Frictions recorded

- `shared-cargo-target-rebuild-per-worktree` (instability, environment): parallel phase worktrees share one cargo target, so each `run-tests` recompiles and poisons timing.
- `run-tests-no-cpu-profile-of-test-file` (missing, tool): `NODE_OPTIONS=--cpu-prof` through `run-tests` profiles only the wrapper processes, never the test file process.
