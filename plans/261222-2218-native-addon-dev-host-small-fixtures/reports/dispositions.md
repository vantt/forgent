# Dispositions of the findings on this plan

## validate-plan, round one (`unit-run-1797954879473-90cfbac1`, case `wf-run-1797954795772-0f2cb31e`)

| Finding | Disposition | Reason or change |
|---|---|---|
| The concurrent dev host case loses its real-host proof | rejected | The launcher copies and hashes the host as opaque bytes. The case still compares the run directory's host and manifest digest with what cargo produced, for two live runs. `plan.md` now says so. |
| `test/architecture.test.mjs` does not prove the manifest check through the launcher | rejected | The plan claims the staged host, not the launcher: `scripts/run-tests.mjs` sets `FGOS_HOST_BIN` and `FGOS_ACTIVE_MANIFEST_PATH` to its stage, and `resolveHostBin` reads `FGOS_HOST_BIN` first. The wording in `plan.md` is now explicit. |
| The Verify block does not run the two files at the same time three times | accepted | The phase file now carries the exact concurrent script. |
| The comparison with `built.hostBin` in the Cargo environment test must use the stub (producer note) | accepted | Named in step 2. |
| Three Cargo layout titles would claim an exit code and stderr they no longer check (producer note) | accepted | Step 6 now limits each title to what its case asserts. |

## validate-plan, round two (`unit-run-1797956328056-1a202b19`)

The producer answered READY; both reviewer rounds answered NOT READY. The case marked `plan-validated` achieved all the
same, so the milestone is not used as acceptance: these dispositions and their independent recheck are.

| Finding | Disposition | Reason or change |
|---|---|---|
| `fixture()` still stages the real host through `ensureGitAddon()` | rejected | The helper's `ensureGitAddon` is the reuse-or-build door (`scripts/git-addon.mjs`), and `scripts/run-tests.mjs` stages the checkout first (`stageDoorManifest`), so the call reuses that stage. No case copies the host. `plan.md` now says so. |
| The stub removes the only real-host proof of `hook dispatch-decide` and of an unknown hook kind | rejected | The reviewer searched `test/` only. The Rust tests own both: `apps/fgos/tests/cli_tests.rs`, `apps/fgos/tests/mailbox_routes.rs`, `apps/fgos/src/routing.rs`. `plan.md` now names them. |
| `--base <branch point>` is a placeholder | accepted | The phase file now computes the merge base. |
| The byte limits are printed, not checked | accepted | The script now fails a round at or over the limit. |
| The impact-analysis posture is missing | accepted | `plan.md` records `full` and the reason no symbol is queried. |

## Independent recheck of both rounds (read-only reviewer, 2026-12-22 23:31)

Every accepted finding is fixed and every rejection holds. It raised three points of its own:

| Finding | Disposition | Reason or change |
|---|---|---|
| Step 6 drops the call without `INIT_CWD` in the `relative` layout, the only proof that a relative target resolves against the checkout | accepted | Step 6 keeps that call in `default` and `relative`. The code review of the phase rechecks it on the diff. |
| The rejection about `fixture()` named the wrong mechanism | accepted | `plan.md` and the row above now name the reuse door. |
| The `settledEntries` comment will not describe the stub | accepted | Added to step 5. |

## implement-item (`unit-run-1797959222227-e473afcd`, commit `3d8f85af6b`)

The unit settled `execution-failure`: producer round 2 changed no file and was stopped at its 35-minute seat limit while it
repeated the verification under heavy IO. Round 1's change is the commit. The run is not used as acceptance.

| Finding | Disposition | Reason or change |
|---|---|---|
| The worker committed against "do not commit" (reviewer) | rejected | The producer's `evidence.json` shows the same HEAD before and after its run, with the two files dirty; the commit is dated 8 seconds after that run settled. The runner commits a passing round, as the run door says. |
| `test/rust-host/help-routes.test.mjs` did not pass (reviewer, red team) | accepted | Round 1 had no release binary. Round 2 built it and the file still exited 1, with no cause recorded. The next run must find the cause. |
| The raw logs of the three concurrent rounds cannot be read (reviewer, red team) | accepted | The rounds are run again with the logs kept in the run's outbox. |

## Code review of `3d8f85af6b` (read-only reviewer, 2026-12-23)

No blocking finding on Linux; steps 1 to 7 are met and no assertion became vacuous. The reviewer ran no test.

| Finding | Disposition | Reason or change |
|---|---|---|
| M1: with a `sh` stub only the `FGOS_HOST_BIN` variable marks a live run directory as in use, and macOS may hide it for a system binary, so the concurrent case may prune a live run there | accepted | The mechanism is confirmed in `processesInside` and `releaseRunDir`; the macOS behaviour is untested. Fix: the stub changes to its own directory before it reads stdin. |
| M2: the commit message does not name the owner of the exit code and stderr behaviour for the narrowed titles | accepted | The behaviour is still asserted in the `default` case; the next commit's message names it. |
| M3: the `settledEntries` comment credits a releasing child with the clean-up the launcher does | accepted | Corrected with M1. |

## Verification of steps 1 to 7 (`unit-run-1797962841386-894d264b`, tree `5ba5c880ba`)

The unit settled `verdict-inconclusive`. The lead read the raw logs in its outbox; they, not the worker's claim, are the
evidence: three concurrent rounds with 12 of 12 and 9 of 9 passing (native 11 to 25 s and at most 796352 blocks; dev host 47 to
57 s and at most 3130680 blocks; IO pressure `some avg10` 35 to 46 %), `architecture.test.mjs` 82 of 82,
`help-routes.test.mjs` 8 of 8 once the release binaries exist, affected tests 191 of 191. The cause of the earlier
`help-routes` exit 1 in round 2 was not recorded, and the failure did not come back. Step 8 changes the tree, so the dev host file and the affected
tests run again after it.

## validate-plan of step 8 (`unit-run-1797979102827-696a7453`, case `wf-run-1797978568600-4d3d1632`)

The producer answered READY; both reviewer rounds answered findings. All of them are about the validation report, none
about step 8. The milestone is not used as acceptance: these dispositions and their independent recheck are.

| Finding | Disposition | Reason or change |
|---|---|---|
| The report says the branch's stub already changes directory (round 1) | accepted | Round 2's report corrects it: the branch still runs `cat >/dev/null` alone, so step 8 is still needed. |
| The claim's verdict field has the wrong shape (rounds 1 and 2) | accepted | A defect of the claim only. The claim is not used as evidence. |
| The authority map row was not checked (round 2) | accepted | The lead ran `fgos coding authority locate` on both test files. The index was still building: it returned `packaging-distribution` for the native addon file and no owner for the dev host file. The recheck read the model and holds the row by judgment. |
| The two host steps were not resolved with `fgos can-i` (round 2) | accepted | The lead ran both on the real worktree and branch: `release check --worktree` and `land` answer `allow`. |

Independent recheck (read-only reviewer, 2026-12-23): all four dispositions hold and step 8 may be implemented. It noted a
small race that predates step 8: `liveRuns` waits for `manifest.json`, not for the stub to start. Disposition: deferred; step
8 neither causes nor fully closes it, and the three concurrent rounds did not show it.

## Step 8 (`unit-run-1797980137341-58b0f9ba`, commit `7e41e867cb`)

The unit settled `execution-failure` with `held-low-disk` (19 GiB free, floor 20 GiB) in round 2, after the commit. The
dev host file passed 9 of 9 in the kept log (`producer/2/runs/01/worker-output/outbox/dev-host-test.log`, 129 s under heavy IO).
The unit is not used as acceptance; the phase's Verify section still has to run on this tree.

| Finding | Disposition | Reason or change |
|---|---|---|
| The commit body does not name the owner of the exit code and stderr behaviour (reviewer, red team, code review) | accepted | The runner keeps only the subject line. The land door ignored `--message` for the branch, so landing commit `20911ceeaa` does not carry it either. The `default` case still asserts the behaviour (criterion 2), and the commit that lands the closing report names it. |
| No readable log of the passing run (reviewer, round 1) | accepted | Round 2 kept the full log; the lead read it. |
| The concurrent case waits for `manifest.json`, not for the stub to start (code review, minor) | deferred | The base has the same gap; the first run must finish before it can matter. |

The code review (read-only, 2026-12-23) found no blocking issue: criteria 1 and 2 are met, M1 and M3 are closed by reading, the
stub was run alone and holds its directory. macOS stays untested.

## Final verification (`unit-run-1797982178305-40dd920b`, commit `2f0067aca8`)

| Finding | Disposition | Reason or change |
|---|---|---|
| The concurrent dev host case failed in round 2 of the first set on `7e41e867cb`: `readDevAddon` returned null | accepted | The launcher writes `manifest.json` before `native-addon.json` and the case waited for the first only; `base` has the same gap. The case now waits for both. A separate read-only review approved the fix, and the three rounds passed on it. |
| Both files present does not prove that the second host has started, so a prune with no age floor could still remove its directory (review, not blocking) | deferred | Read from the code, never reproduced, and older than this plan. Named in the closing report. |
