# Phase 06 report: fgctl fixtures (blocked, no test edited)

## What ran

All commands from the phase worktree, default umask (the shell tool refuses `sh -c 'umask 002; ...'` and a bare `umask 002 &&` prefix, so no umask 002 run was possible here).

- `node scripts/run-tests.mjs test/rust-host/fgctl-init-download-sources.test.mjs test/rust-host/fgctl-upgrade.test.mjs test/runner/dispatch.test.mjs`: 30 tests, 7 pass, 22 fail, 1 skipped.
- `node scripts/run-tests.mjs test/runner/dispatch.test.mjs`: 7 pass, 0 fail. No case named "codex's cli-bypass invocation consumes model placeholder" exists in the file now (the file only holds committed-config cases), so the dispatch step has nothing to fix.
- `fgctl-init-download-sources` and `fgctl-init`: fail at the shared-workspace `fgctl init`.

## Cause (proved)

Every failure is the same one: `git-predecessor-writer-live: process scan unavailable or incomplete: the scan runs inside a PID namespace that hides the host's processes; run it from the host`. It comes from `packages/holder-lock/rust/src/route.rs:1011`: the quiesce scan refuses (`unavailable`) whenever `fgos_process::facts::pid_ns().is_initial` is false, unless a `--process-table` file is named. This worker runs inside a confined (non-initial) PID namespace, so the failure is environmental and not the unreadable-argv failure the row describes.

## Why step 1 cannot be done as written

The phase says to run the fgctl process under test inside a test-owned PID namespace (`bwrap --unshare-pid` / `unshare --pid`). By the code above, a test-owned namespace is a non-initial namespace, so the scan would refuse there exactly as it does here. The premise "its quiesce scan sees only the test's own processes" does not hold: the production scan answers `unavailable`, never "sees only its own". Making it work needs a production change (honour `--process-table` from the git gate, or accept a test-owned namespace), which the owner answer q-hpop5mji6y rules out. I did not edit production code or weaken the check.

## Not done

- Step 1 (gc case in own PID namespace): not attempted; see above. Criterion stays named debt (`debt-ok`) unless the owner allows a production hook.
- Step 2 (umask 002 re-measure and fixture modes): could not run under umask 002 or 022 on a host process table here; nothing proved, so no fixture changed.
- Step 3 (one run each under 002 and 022): not recorded; the only run is the default-umask run above.
- Verify section: not met. The gc case was not run with an unreadable-argv process.

## Needed next

Re-run this phase from a head that runs on the host (initial PID namespace), where the 002/022 runs and the real failure can be measured. Open question for the owner: the gc case needs either a `--process-table` pass-through in the git gate or to stay skipped as debt.

## Host runs (supervisor, initial PID namespace, 2026-12-08 23:15)

Run on the real host, env stripped, `CARGO_TARGET_DIR` set, files: fgctl-init-download-sources, fgctl-upgrade, dispatch, fgctl-init.

- umask 0002 (load 9): 39 tests, 38 pass, 0 fail, 1 skipped.
- umask 0022 (load 20): 39 tests, 38 pass, 0 fail, 1 skipped.

So the container failures above were the confined PID namespace only; on the host the fixtures pass under both umasks with no edit. The single skip is the pre-existing skipped case, not a new one. Remaining question: whether to keep that one case skipped as named debt (owner q-hpop5mji6y rules out a production hook).
