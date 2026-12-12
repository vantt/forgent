# Phase 4a: fresh profile and the top-20 list

Profiled commit `588307f99b` (origin/main `d942ddd3f5` plus this plan's revision; no code change against the branch point). Machine fg-server, 24 CPUs, Node v24.21.0. Linked worktree `plan/test-gov-p4`.

## Runs

| Run | Command | Load at start (1/5/15) | Load during | Wall | CPU | Result |
|---|---|---|---|---|---|---|
| A, profile | `node scripts/test-timing.mjs profile` | 1.29 / 1.05 / 1.08 | 1-min average up to ~18 (the suite itself) | 612 s inside the run, 727 s with the release host build | 6510 s (process tree, GNU time) | exit 1, 80 failures; per-file CPU not recorded (the reporter arguments make it a filtered run, `scripts/run-tests.mjs:1201`) |
| B, plain full run | `node scripts/run-tests.mjs` | 2.92 / 7.50 / 9.79 (run A had just ended) | 1-min average median 23.6, max 30.3, sampled every 30 s | 417 s | 5340 s | exit 1, 6548 tests, 78 fail, 22 skipped; recorded in `.fgos/runtime/test-suite-last-run.json` |

No other suite ran on the machine; the load during both runs is the suite's own (24 CPUs saturated).

`suite:` line of run B (the branch-point line for 4e): `suite: 505 files, 6127 test() calls, 6130 Rust tests, 417 s wall, 5340 s CPU (baseline 502 / 6090 / 4896 Rust / 603 s / 4756 s CPU at 1f90a0b66)`.

### Worktree environment red (not trunk)

In run A, 29 tests of `test/architecture.test.mjs` failed: the linked worktree has the 34 tracked `.fgos` files marked skip-worktree and absent on disk, so the suite's host answers `authority model --json` with `{"authority":"inactive"}` and every door row lookup fails. The same file passes 86/0 in the main checkout. After writing each skip-worktree `.fgos` file from HEAD into the worktree (`git show HEAD:<path>`), it passes 86/0 there too. Run B ran with those files present. Recorded as friction `linked-worktree-missing-tracked-fgos-config`. Every phase worktree of this plan does the same before measuring.

### Failures at the branch point

Run B's 78 failures are spread over about 27 files (run A's junit lists them: e2e, rust-host `fgctl-init*` and `closing-block`, git land, runner loop files, setup projections, and others), plus three run-tests ERRORs (a killed file's temp dir, `test/scripts/ort-static.test.mjs` declared 4 reported 1, leftover bwrap git processes). The 12-11/12 triage (`plans/reports/triage-261212-0244-npm-red-triage.md`) found that 61 of 62 such failures pass alone and depend on full-run load; this plan treats them as the baseline and does not inherit or add to them. 4e compares against this set.

## Top 20 by CPU (run B, per-file CPU incl. waited children)

Wall is the sum of the file's case times in run A's junit, under load; concurrent subtests can make it larger than the file's real span. Use it to rank, not as a measurement.

| # | File | CPU s | Wall~ s | Cases | Phase |
|---|---|---:|---:|---:|---|
| 1 | test/cli/fgos-return.test.mjs | 146.4 | 163.8 | 57 | 4d (no seam: `return`) |
| 2 | test/rust-host/fgctl-init.test.mjs | 122.7 | 165.4 | 10 | 4b |
| 3 | test/e2e/runner-loop.test.mjs | 107.5 | 165.3 | 13 | 4c |
| 4 | test/rust-host/closing-block.test.mjs | 94.6 | 0.8 | 8 | 4b |
| 5 | test/rust-host/fgctl-init-preflight-tail.test.mjs | 77.7 | 87.0 | 6 | 4b |
| 6 | test/direct/fgos-merge.test.mjs | 74.4 | 100.5 | 46 | 4d |
| 7 | test/architecture.test.mjs | 72.0 | 8.0 | 86 | 4d |
| 8 | test/workflow/playbook-observable-order.test.mjs | 67.2 | 272.9 | 3 | 4c |
| 9 | test/rust-host/fgctl-init-activation.test.mjs | 65.6 | 2.9 | 6 | 4b |
| 10 | test/runner/loop-rununit.test.mjs | 64.5 | 157.3 | 12 | 4c |
| 11 | test/runner/loop.test.mjs | 64.2 | 130.9 | 14 | 4c |
| 12 | test/runner/fanout-batch-runner-commit.test.mjs | 63.4 | 96.2 | 10 | 4c |
| 13 | test/runner/spawn-worker.test.mjs | 60.4 | 212.1 | 18 | 4c |
| 14 | test/cli/fgos-claim.test.mjs | 59.9 | 77.1 | 29 | 4d (no seam: `take`) |
| 15 | test/rust-host/fgctl-init-download.test.mjs | 59.8 | 135.3 | 7 | 4b |
| 16 | test/cli/fgos-post-merge.test.mjs | 58.2 | 60.1 | 17 | 4d |
| 17 | test/workflow/advisory-m-contracts.test.mjs | 57.8 | 299.3 | 5 | 4c |
| 18 | test/runner/operation-choice.test.mjs | 57.7 | 105.2 | 149 | 4c |
| 19 | test/rust-host/release-tree.test.mjs | 57.0 | 9.9 | 4 | 4b |
| 20 | test/runner/loop/loop-verify-retry-breaker.test.mjs | 56.6 | 246.9 | 13 | 4c |

Next five (not assigned; the outcome names 20): `runner/worktree-admin-multiprocess` 55.5, `runner/loop/loop-discovery-capture-watch` 54.5, `cli/fgos-post-merge-4` 53.9, `e2e/pr-gate` 52.6, `intake/plan` 52.1.

Split: 4b six files, 4c nine files, 4d five files. Not assigned: none of the top 20 lies outside the footprints.

Changes against the starting list of the plan (12-10 run): `closing-block` fell from 254 s to 95 s CPU in this run (run A's suite warning reported 379 s, so its cost swings with load, as backlog `p-5ltd7wkj7v` describes); `fgctl-init`, `fgctl-init-preflight-tail`, `fgctl-init-activation` and `fgctl-init-download` entered; `fgctl-init-download-sources` (92 → below 50) and `dev-host` left. Run A's suite warning also showed `test/scripts/run-tests.test.mjs` at 409.5 s CPU (11 s in the baseline), against 50 s in run B: it is outside every footprint of this plan and goes to 4e's report.

## F14c, S-5 and H2

- **F14c.** `test/intake/plan.test.mjs`: 52.1 s CPU (11-26: 49 s), above the 30 s line, so F14c goes to 4d.
- **S-5.** Activated release (`fgos` on PATH), 10 runs each, median pair after the suite (load 6-15 falling): `fgos --help` 11-13 ms (served by the host), `fgos list` 1596-1614 ms. `list` reaches the Node payload and the store; the spawn cost belongs to backlog `p-eiwz6yypdg`.
- **H2.** No one file holds the tail alone: the longest file spans (junit sums under load) are the workflow files `advisory-m-contracts` (~299 s), `playbook-observable-order` (~273 s) and `units-runner` (~261 s) and the runner file `loop-verify-retry-breaker` (~247 s), against a 417 s suite wall. Several files of similar length close the run, so the H2 trigger (one file holding the tail) is not met.

## Data

Run A: junit, stdout and stderr kept in the session scratchpad of this run (`p4a/junit.xml`, `p4a/stderr.log`); run B: `p4a/base-npm.log`, `p4a/base-last-run.json`, `p4a/base-load.txt`. The per-file CPU of run B is the worktree's `.fgos/runtime/test-suite-last-run.json` at `588307f99b`.
