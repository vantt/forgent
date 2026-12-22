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
