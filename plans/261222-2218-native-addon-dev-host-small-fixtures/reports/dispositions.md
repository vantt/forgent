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
