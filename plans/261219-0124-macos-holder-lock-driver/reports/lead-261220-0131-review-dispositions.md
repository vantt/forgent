# Review dispositions: plan branch at b13957abea

Sources: a code review of `git diff main...macos-holder-lock-driver/plan`, and the case's validate pass
(case `wf-run-1797704514737-c0a5782b`, unit `unit-run-1797704555846-2fc1a4da`, outcome `findings`). The lead checked
each accepted finding in the code before accepting it.

| # | finding | disposition | evidence or reason |
|---|---|---|---|
| 1 | `all_pids` in `packages/process/rust/src/platform/macos.rs` reads `proc_listallpids`'s answer as bytes; it is a pid count (Apple `libproc.c` returns `numpids/sizeof(int)`), so only about the newest 1/16 of processes is scanned. A second copy of the existing `list_all_pids`. | accepted, blocking | Both reviewers name it; the file's own `list_all_pids` treats the answer as a count. Fix: delete `all_pids`, call `list_all_pids`. |
| 2 | macOS leftover kill in `driver/flock.rs` spares only a protected root's pid, not the processes of its borrow domain; Linux spares the domain. | accepted | `flock.rs` filter checks `protected_roots.contains(&t.pid.0)` only. Fix: spare a holder whose ancestry reaches a protected root, as Linux does. |
| 3 | macOS release proof is only a shared try-lock probe, so a contended exclusive release stalls `DEFAULT_KILL_WAIT_MS` and reports `Stuck`. | accepted | No macOS test covers a contended release. Fix: record the holders listed before close (they share our exclusive description) and report Released once none is listed. |
| 4 | Git quarantine fallback misses macOS `ENOTSUP` (45), distinct from `EOPNOTSUPP` (102) there; `exchange_paths` doc claims the same codes. | accepted | `native_lock.rs` matches `ENOSYS | EINVAL | EOPNOTSUPP` only. Fix: add `ENOTSUP`; correct the doc. |
| 5 | Criteria 2, 3 and 5 rest on tests that never compile on macOS: `holder-lock/rust/tests/borrow_git.rs` is `cfg(target_os = "linux")`; most `fgos-git` tests are Linux-only. | accepted for holder-lock; for `fgos-git` handled at close | `borrow_git.rs` line 6. Fix: run `borrow_git.rs` on unix where its subject is not `/proc`. Criterion 5 allows listing Git tests that stay Linux-only by cause; the closing report lists them, since the Git test files outside `publication.rs` are outside this plan's footprint. |
| 6 | `measure_flock_flags_in_libproc` runs on every macOS test run, leaves a forked `sleep 600` child and needs perl. | accepted | Fix: end the forked child's group at the end of the test. |
| 7 | macOS kills a holder whose parent cannot be read; Linux treats an unknown parent as no authority to kill. | accepted | `relation_of(..).is_none_or(..)` in `flock.rs`. Fix: an unreadable parent is skipped, as on Linux. |
| 8 | Microsecond pid-reuse window between the fd scan and the identity read in `macos.rs`. | deferred | Low; the identity is read through the existing signal-by-identity door. Not a criterion of this plan; noted for the closing report. |
| 9 | Two lock-flag states are not measured (a blocked `LOCK_EX` waiter, an interrupted upgrade). | deferred | The plan's Facts name four questions, all measured. The two extra states go to the closing report as a follow-up. |
| 10 | The macOS wait and leftover loops are separate, not a twin of the Linux drain loop (phase 2 step 1). | deferred | Shape only; RUL104 cleanup with no behaviour gap once 2, 3 and 7 are fixed. Closing report names it. |
| v1 | `slices.json`'s writes omit `fgos-git` and the regenerate chain. | rejected | The reply cap (60 KB) forced a narrow slice; Git is reached by the fix run's own writes, and the seat runs the regenerate chain itself. |
| v2 | Phase 1's park line about the node-suite plan is stale. | accepted | Removed from the phase file in the plan-directory land. |

Every accepted finding is rechecked after the fix run: by the reviewer on the fix commit, and on macOS by the
`lock-driver` job of `holder-lock-cross-platform.yml`.

## Second validate pass (unit `unit-run-1797705142777-89537855`)

| # | finding | disposition | answer |
|---|---|---|---|
| v3 | The slice writes do not cover `macos.rs`, `native_lock.rs` and the process test. | accepted | `slices.json` now has three slices: `refresh-and-process` (findings 1, 6), `holder-lock-fixes` (2, 3, 5, 7) and `exchange-enotsup` (4), each with its own writes and verify. |
| v4 | Criterion 6's literal `rg renameat2 packages` also matches `SYS_renameat2` in two Git test fixtures. | answered | Those two hits are syscall numbers used by fixtures to fail the call on purpose, not copies of it. The closing report proves criterion 6 with `rg 'renameat2\(' packages --glob '!**/tests/**'`, which finds only `fgos-durable-file`, and names the two fixture hits. |
| v5 | The branch must be refreshed onto main. | accepted | The first slice runs with `--sync main`. |
| v6 | Criterion 5's grep can pass vacuously because most `fgos-git` tests are Linux-gated. | answered by the criterion | Criterion 5 asks that the step fails on either text and that tests not failing for that cause pass or are listed by cause and row. The closing report lists every `fgos-git` test file still Linux-gated with its cause (most read `/proc` or use Linux-only fixtures); widening Git's tests beyond `publication.rs` is outside the approved footprint, so it goes there as a named follow-up row, not silently. |
| v7 | Finding 3's fix has no macOS test. | accepted | The `holder-lock-fixes` slice adds the contended-release test under `cfg(unix)`; the `lock-driver (macos-latest)` job's Holder-lock tests step runs it. |
