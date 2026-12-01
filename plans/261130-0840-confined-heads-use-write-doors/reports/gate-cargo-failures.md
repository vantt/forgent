# Cargo gate failures (worktree p08, tip 2695d15713)

Run: `cargo test --workspace --no-fail-fast`, exit 101. The tool sandbox refused every command carrying an env prefix, `CARGO_BUILD_JOBS=2` or `TMPDIR=/tmp/r`, so I ran plain cargo. I could not check whether `FGOS_HEAD_REQUEST_SOCKET` was set.

## Failing suites and tests

| Suite | Failed | Panic (short) |
|---|---|---|
| `fgos --bin` (wiring) | 8: 7 in `wiring::doctor::confinement::tests` (`a_home_owned_by_a_dead_process_...`, 6 in `copies::`), plus `session_rotation_hook::...a_session_opened_by_hand_gets_the_rules_scoped...` | confinement: "no orphaned confinement resources found", "no login copy is being retained past its dispatch", "no held private home to settle". Hook test: `Err("the project has no name")` at session_rotation_hook.rs:1405 |
| `fgos --test git_recover_confirm_dead` | 1: `a_caller_under_an_agent_cli_cannot_confirm_a_writer_dead` | `Os 26 ExecutableFileBusy "Text file busy"` at :141 |
| `fgos --test internal_lock_routes` | 2: `quiesce_scan_counts_a_process_by_its_own_workspace...`, `quiesce_scan_lists_a_process_working_in_the_workspace` | scan result `"unavailable"`, detail "the scan runs inside a PID namespace that hides the host's processes; run it from the host" |
| `fgos-execution-engine --test assignment_runner` | 5: four `end_to_end::` tests, plus `the_attempt_lock_is_lent_to_the_supervisor...` | "supervisor did not bind the attempt (exited, exit 1)". The log shows `Failed to connect to user scope bus via local transport` and a Python traceback |
| `--test confinement_cleanup` | 3: `a_home_of_a_live_dispatcher_is_never_removed...`, `the_live_seat_homes_of_a_store_are_found_from_host_records_alone`, `every_recorded_cleanup_vector_...` (7 of 104 vectors differ) | Dead-owner homes are not judged dead (`deadOwned: []` where one was expected) |
| `--test planning` | 1: `run_admission_fences_retries_and_materializes_the_attempt_directory_atomically` | The staging tree differs: "abandoned staging of a dead process is removed when its retry and digest match" |
| `--test transport_round` | 1: `a_prepared_attempt_is_handed_over_with_its_lock_and_a_stub_agent_settles_on_the_brief` | supervisor `Exited{1}`, expected `Bound` |
| `fgos-holder-lock --lib` | 1: `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` | status.rs:1176, expected 1 problem, got 0 |

## Flake or real

- `git_recover_confirm_dead`: a flake. It failed once with "Text file busy" and passed on rerun (3 passed).
- Everything else failed again on rerun: `holder-lock` (1 run), `planning` (1 run), the `fgos` wiring tests (8 of 8 again), `internal_lock_routes` (2 of 2 again), `assignment_runner` (5 of 5 again). I reran each only once, not three times, because the results were identical. `confinement_cleanup` and `transport_round` were in the same rerun command as `assignment_runner`. Cargo stopped at `assignment_runner`, so they were not re-run in isolation.
- Cause, by the panic messages: these are environmental, not logic bugs. They fit a sandbox that cannot see host processes (PID namespace hidden, no user systemd bus). Anything that judges "owner process is dead/alive", scans processes, or spawns a supervisor under systemd fails. `internal_lock_routes` states this outright.
- Not proven: I did not run in the gate's real environment, so I did not confirm the gate hits the same cause. The `session_rotation_hook` "project has no name" failure may be a separate, environment-dependent cause (git remote or project config). I did not investigate it.

## Involvement of the commits since 3e5b418e6e

`git log --format=%h 3e5b418e6e..HEAD -- <paths>` lists 20 commits touching those paths: 5de5ae808d 52b758c99b 4d8ff0813e ea52214f1a ecf3d87f74 6d7dfa40f8 5b82b2b5b8 e262fe2942 77fb0fe12c ae356062db 9576d9431d 192603ab1e c8715d7202 2e8e8d6a77 93bf711645 efd03f84f8 67488ad005 db31566826 f0c2086e81 22d256bf51.

- The failing suites do live in the touched areas: `apps/fgos/src/wiring` and `apps/fgos/tests`. The execution-engine and holder-lock tests are outside the listed paths.
- I did not compare against `3e5b418e6e`, so I cannot say whether these tests failed before these commits. A baseline run there under the same sandbox would settle it. If it fails identically, the commits are not at fault.
