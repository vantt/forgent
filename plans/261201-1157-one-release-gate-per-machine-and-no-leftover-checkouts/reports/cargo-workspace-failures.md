# Cargo Workspace Test Diagnosis

## Commands Run

1. `cargo build -p fgos --bin fgos` -> exit `0`
2. `cargo build -p fgos-run-supervisor --example internal_harness` -> exit `0`
3. `env -u FGOS_STATE_ROOT cargo test --workspace --no-fail-fast > target/cargo-ws.log 2>&1` -> exit `101`

## Totals

- **Compile errors**: `0`
- **Top-level test/doctest targets**: `412` (`7` failing targets, `405` passing)
- **Aggregate test counts** (top-level target `test result:` summaries): `4927 passed; 22 failed; 14 ignored; 0 measured; 0 filtered out`

---

## Failing Test Binaries

### 1. Crate `fgos` — binary `fgos` (`src/main.rs`)

- **Target**: `-p fgos --bin fgos` (`target/debug/deps/fgos-d5ffd99fcb46828f`)
- **Result**: `FAILED. 613 passed; 8 failed; 1 ignored; 0 measured; 0 filtered out; finished in 5.43s`

#### 1.1 `wiring::doctor::confinement::tests::a_home_owned_by_a_dead_process_is_named_by_the_row_and_removed_only_by_the_fix`

```text
thread 'wiring::doctor::confinement::tests::a_home_owned_by_a_dead_process_is_named_by_the_row_and_removed_only_by_the_fix' (56118) panicked at apps/fgos/src/wiring/doctor/confinement.rs:1874:9:
no orphaned confinement resources found under /tmp/fgos-doctor-confinement-orphans-dead-55837-6c44435b
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

#### 1.2 `wiring::doctor::confinement::tests::copies::a_staging_in_a_stranded_store_is_reported_once_for_hand_recovery_and_the_fix_leaves_it`

```text
thread 'wiring::doctor::confinement::tests::copies::a_staging_in_a_stranded_store_is_reported_once_for_hand_recovery_and_the_fix_leaves_it' (56135) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2499:13:
no login copy is being retained past its dispatch
```

#### 1.3 `wiring::doctor::confinement::tests::copies::an_interrupted_staging_is_reported_and_the_fix_removes_only_one_provably_not_needed`

```text
thread 'wiring::doctor::confinement::tests::copies::an_interrupted_staging_is_reported_and_the_fix_removes_only_one_provably_not_needed' (56140) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2476:13:
no login copy is being retained past its dispatch
```

#### 1.4 `wiring::doctor::confinement::tests::copies::an_interrupted_staging_row_offers_no_source_judgement_without_an_inventory`

```text
thread 'wiring::doctor::confinement::tests::copies::an_interrupted_staging_row_offers_no_source_judgement_without_an_inventory' (56141) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2578:13:
no login copy is being retained past its dispatch
```

#### 1.5 `wiring::doctor::confinement::tests::copies::the_fix_judges_a_staging_against_the_source_login_of_its_store_through_the_inventory`

```text
thread 'wiring::doctor::confinement::tests::copies::the_fix_judges_a_staging_against_the_source_login_of_its_store_through_the_inventory' (56145) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2546:13:
no held private home to settle
```

#### 1.6 `wiring::doctor::confinement::tests::copies::the_fix_never_sweeps_a_stores_constructor_staging_the_row_calls_stranded`

```text
thread 'wiring::doctor::confinement::tests::copies::the_fix_never_sweeps_a_stores_constructor_staging_the_row_calls_stranded' (56148) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2566:13:
assertion failed: run_inv(&w, &inv, now_ms()).1.contains("that no dispatch applies")
```

#### 1.7 `wiring::doctor::confinement::tests::copies::the_orphan_count_skips_a_held_home_of_a_dead_process_but_counts_one_only_being_retried`

```text
thread 'wiring::doctor::confinement::tests::copies::the_orphan_count_skips_a_held_home_of_a_dead_process_but_counts_one_only_being_retried' (56154) panicked at apps/fgos/src/wiring/doctor/confinement.rs:2222:13:
no orphaned confinement resources found under /tmp/fgos-doctor-confinement-orphan-held-55837-3d455ba5/fgos-confinement
```

#### 1.8 `wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context`

```text
thread 'wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context' (58674) panicked at apps/fgos/src/wiring/session_rotation_hook.rs:1405:64:
called `Result::unwrap()` on an `Err` value: "the project has no name"
```

---

### 2. Crate `fgos` — test binary `internal_lock_routes` (`tests/internal_lock_routes.rs`)

- **Target**: `-p fgos --test internal_lock_routes` (`target/debug/deps/internal_lock_routes-c38a26b68cbc96fc`)
- **Result**: `FAILED. 6 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s`

#### 2.1 `quiesce_scan_counts_a_process_by_its_own_workspace_and_its_typed_execution_root`

```text
thread 'quiesce_scan_counts_a_process_by_its_own_workspace_and_its_typed_execution_root' (78056) panicked at apps/fgos/tests/internal_lock_routes.rs:561:5:
assertion `left == right` failed: {"v":1,"protocol":1,"result":"unavailable","processes":[],"unreadable":0,"detail":"the scan runs inside a PID namespace that hides the host's processes; run it from the host"}
  left: 0
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

#### 2.2 `quiesce_scan_lists_a_process_working_in_the_workspace`

```text
thread 'quiesce_scan_lists_a_process_working_in_the_workspace' (78057) panicked at apps/fgos/tests/internal_lock_routes.rs:435:5:
assertion `left == right` failed
  left: Some(12)
 right: Some(10)
```

---

### 3. Crate `fgos-execution-engine` — test binary `assignment_runner` (`tests/assignment_runner.rs`)

- **Target**: `-p fgos-execution-engine --test assignment_runner` (`target/debug/deps/assignment_runner-7becfb98cfca6f85`)
- **Result**: `FAILED. 23 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s`

#### 3.1 `end_to_end::a_direct_assignment_is_admitted_launched_under_a_supervisor_and_settles`

```text
thread 'end_to_end::a_direct_assignment_is_admitted_launched_under_a_supervisor_and_settles' (208575) panicked at packages/execution/engine/tests/assignment_runner.rs:1693:33:
the run is refused: executeAssignment: Run "run_a1_01" supervisor did not bind the attempt (exited, exit 1) -- the launch is unknown; see supervisor.log in the run directory
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

#### 3.2 `end_to_end::a_resumed_run_returns_the_answer_it_already_settled_and_launches_no_second_worker`

```text
thread 'end_to_end::a_resumed_run_returns_the_answer_it_already_settled_and_launches_no_second_worker' (208577) panicked at packages/execution/engine/tests/assignment_runner.rs:1759:14:
first run: Config(RunnerConfigError { message: "executeAssignment: Run \"run_a1_01\" supervisor did not bind the attempt (exited, exit 1) -- the launch is unknown; see supervisor.log in the run directory", code: Some("launch-unknown"), phase: Some("post-admission"), facts: {"launchState": String("exited")} })
```

#### 3.3 `end_to_end::a_terminal_assignment_prepares_its_pane_before_the_handover_and_names_it_in_the_envelope`

```text
thread 'end_to_end::a_terminal_assignment_prepares_its_pane_before_the_handover_and_names_it_in_the_envelope' (208578) panicked at packages/execution/engine/tests/assignment_runner.rs:1818:29:
the run is refused: executeAssignment: Run "run_a1_01" supervisor did not bind the attempt (exited, exit 1) -- the launch is unknown; see supervisor.log in the run directory
```

#### 3.4 `end_to_end::an_assignment_that_writes_lends_the_supervisor_its_attempt_lock_and_cwd_lease_as_descriptors_3_and_4`

```text
thread 'end_to_end::an_assignment_that_writes_lends_the_supervisor_its_attempt_lock_and_cwd_lease_as_descriptors_3_and_4' (208579) panicked at packages/execution/engine/tests/assignment_runner.rs:1659:17:
the run is refused: executeAssignment: Run "run_a1_01" supervisor did not bind the attempt (exited, exit 1) -- the launch is unknown; see supervisor.log in the run directory
Failed to connect to user scope bus via local transport: No data available
Traceback (most recent call last):
  File "/tmp/fgos-assignment-runner-e2e-writes-208561-19/host.py", line 3, in <module>
    envelope = json.load(open(sys.argv[4]))
                         ~~~~^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '--protocol'
```

#### 3.5 `the_attempt_lock_is_lent_to_the_supervisor_and_the_controller_closes_its_copy_at_the_binding`

```text
thread 'the_attempt_lock_is_lent_to_the_supervisor_and_the_controller_closes_its_copy_at_the_binding' (208584) panicked at packages/execution/engine/tests/assignment_runner.rs:1012:5:
assertion `left == right` failed
  left: Exited { exit: Some(1), signal: None }
 right: Bound
```

---

### 4. Crate `fgos-execution-engine` — test binary `confinement_cleanup` (`tests/confinement_cleanup.rs`)

- **Target**: `-p fgos-execution-engine --test confinement_cleanup` (`target/debug/deps/confinement_cleanup-7384c2879431a2e2`)
- **Result**: `FAILED. 11 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s`

#### 4.1 `a_home_of_a_live_dispatcher_is_never_removed_by_the_orphan_sweep`

```text
thread 'a_home_of_a_live_dispatcher_is_never_removed_by_the_orphan_sweep' (208655) panicked at packages/execution/engine/tests/confinement_cleanup.rs:427:5:
assertion `left == right` failed
  left: []
 right: [("/tmp/fgos-cc-live-208652/t/dead/home", "dead")]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

#### 4.2 `every_recorded_cleanup_vector_gives_the_same_answer_and_leaves_the_same_tree`

```text
thread 'every_recorded_cleanup_vector_gives_the_same_answer_and_leaves_the_same_tree' (208660) panicked at packages/execution/engine/tests/confinement_cleanup.rs:372:5:
7 of 104 vectors differ:
judge-dead-owner: out {"ok":{"deadOwned":[],"emptyShells":[],"loose":[]}} != {"ok":{"deadOwned":[{"dir":"<root>/t/d1/home","dispatchId":"d1"}],"emptyShells":[],"loose":[]}}
judge-live-and-dead-together: out {"ok":{"deadOwned":[],"emptyShells":[],"loose":[]}} != {"ok":{"deadOwned":[{"dir":"<root>/t/dead/home","dispatchId":"dead"}],"emptyShells":[],"loose":[]}}
judge-kept-below-limit-is-an-orphan: out {"ok":{"deadOwned":[],"emptyShells":[],"loose":[]}} != {"ok":{"deadOwned":[{"dir":"<root>/t/d1/home","dispatchId":"d1"}],"emptyShells":[],"loose":[]}}
judge-marker-in-dispatch-dir-itself: out {"ok":{"deadOwned":[],"emptyShells":[],"loose":[]}} != {"ok":{"deadOwned":[{"dir":"<root>/t/d1","dispatchId":"d1"}],"emptyShells":[],"loose":[]}}
judge-two-roots: out {"ok":{"deadOwned":[],"emptyShells":[],"loose":["<root>/b"]}} != {"ok":{"deadOwned":[{"dir":"<root>/a/d1/home","dispatchId":"d1"},{"dir":"<root>/b/d2/home","dispatchId":"d2"}],"emptyShells":[],"loose":["<root>/b"]}}
remove-orphans-dead-owner-gone-live-owner-stays: out {"ok":{"tightened":0,"removedHomes":0,"removedShells":0}} != {"ok":{"tightened":0,"removedHomes":1,"removedShells":0}}
remove-orphans-tightens-and-sweeps-shell: out {"ok":{"tightened":1,"removedHomes":0,"removedShells":1}} != {"ok":{"tightened":1,"removedHomes":1,"removedShells":1}}
```

#### 4.3 `the_live_seat_homes_of_a_store_are_found_from_host_records_alone`

```text
thread 'the_live_seat_homes_of_a_store_are_found_from_host_records_alone' (208663) panicked at packages/execution/engine/tests/confinement_cleanup.rs:935:5:
assertion `left == right` failed
  left: ["/tmp/fgos-cc-live-seats-208652/t/dead/home", "/tmp/fgos-cc-live-seats-208652/t/live/home"]
 right: ["/tmp/fgos-cc-live-seats-208652/t/live/home"]
```

---

### 5. Crate `fgos-execution-engine` — test binary `planning` (`tests/planning.rs`)

- **Target**: `-p fgos-execution-engine --test planning` (`target/debug/deps/planning-8b00a438ffad203d`)
- **Result**: `FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`

#### 5.1 `run_admission_fences_retries_and_materializes_the_attempt_directory_atomically`

```text
thread 'run_admission_fences_retries_and_materializes_the_attempt_directory_atomically' (208844) panicked at packages/execution/engine/tests/planning.rs:45:9:
"abandoned staging of a dead process is removed when its retry and digest match" / step 1 tree: differs at byte 365
 got: ...holder>"},"asg/runs/":null,"asg/runs/.staging-01-2147483000-aaaa/":null,"asg/runs/.staging-01-2147483000-aaaa/run.json":{"retryId":"rs","payloadDigest":"aaa"},"asg/runs/.staging-01-2147483000-bbbb/":null,"asg/runs/.stagi
want: ...holder>"},"asg/runs/":null,"asg/runs/.staging-01-2147483000-bbbb/":null,"asg/runs/.staging-01-2147483000-bbbb/run.json":{"retryId":"other","payloadDigest":"aaa"},"asg/runs/.staging-02-x/":null,"asg/runs/.staging-02-x/run
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

---

### 6. Crate `fgos-execution-engine` — test binary `transport_round` (`tests/transport_round.rs`)

- **Target**: `-p fgos-execution-engine --test transport_round` (`target/debug/deps/transport_round-16df988f491a6025`)
- **Result**: `FAILED. 41 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s`

#### 6.1 `a_prepared_attempt_is_handed_over_with_its_lock_and_a_stub_agent_settles_on_the_brief`

```text
thread 'a_prepared_attempt_is_handed_over_with_its_lock_and_a_stub_agent_settles_on_the_brief' (209076) panicked at packages/execution/engine/tests/transport_round.rs:1833:5:
assertion `left == right` failed
  left: Exited { exit: Some(1), signal: None }
 right: Bound
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

---

### 7. Crate `fgos-git` — test binary `publication` (`tests/publication.rs`)

- **Target**: `-p fgos-git --test publication` (`target/debug/deps/publication-6a776b71824c592b`)
- **Result**: `FAILED. 39 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 5.30s`

#### 7.1 `a_fetch_killed_before_its_attempt_is_left_to_admission_and_does_not_fail_the_sync`

```text
thread 'a_fetch_killed_before_its_attempt_is_left_to_admission_and_does_not_fail_the_sync' (305192) panicked at packages/git/rust/tests/publication.rs:36:5:
["commit-tree", "4b825dc642cb6eb9a060e54bf8d69288fbee4904", "-m", "x"]: Author identity unknown

*** Please tell me who you are.

Run

  git config --global user.email "you@example.com"
  git config --global user.name "Your Name"

to set your account's default identity.
Omit --global to set the identity only in this repository.

fatal: unable to auto-detect email address (got 'vantt@fg-server2.(none)')
```

#### 7.2 `a_fetch_left_at_its_attempt_is_settled_by_an_explicit_recovery_and_the_next_fetch_is_admitted`

```text
thread 'a_fetch_left_at_its_attempt_is_settled_by_an_explicit_recovery_and_the_next_fetch_is_admitted' (305193) panicked at packages/git/rust/tests/publication.rs:36:5:
["commit-tree", "4b825dc642cb6eb9a060e54bf8d69288fbee4904", "-m", "x"]: Author identity unknown

*** Please tell me who you are.

Run

  git config --global user.email "you@example.com"
  git config --global user.name "Your Name"

to set your account's default identity.
Omit --global to set the identity only in this repository.

fatal: unable to auto-detect email address (got 'vantt@fg-server2.(none)')
```

---

## Timing-Dependence Check & 3x Reruns

None of the 22 failures are timing-dependent:
- `fgos` (`confinement::tests::*`), `fgos-execution-engine` (`confinement_cleanup`), and `fgos-execution-engine` (`planning`) fail deterministically because synthetic dead PIDs (`pid_max + 1` / `2147483000`) are not treated as dead inside this confined execution environment.
- `fgos` (`session_rotation_hook`) fails deterministically with `Err("the project has no name")`.
- `fgos` (`internal_lock_routes`) fails deterministically because `quiesce-scan` detects it is running inside a PID namespace (`result: "unavailable"`, exit `12`).
- `fgos-execution-engine` (`assignment_runner`, `transport_round`) fail deterministically because stub `host.py` opens `sys.argv[4]` expecting the envelope path and receives `'--protocol'` (`FileNotFoundError`), exiting `1`.
- `fgos-git` (`publication`) fails deterministically on `git commit-tree` with `Author identity unknown`.

All 8 process-spawning / binding-wait failing tests were each rerun 3 times individually (`env -u FGOS_STATE_ROOT cargo test -p <crate> --test <binary> -- --exact <test>`):

| Crate | Test Binary | Test | Reruns | Result |
| --- | --- | --- | --- | --- |
| `fgos` | `internal_lock_routes` | `quiesce_scan_counts_a_process_by_its_own_workspace_and_its_typed_execution_root` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos` | `internal_lock_routes` | `quiesce_scan_lists_a_process_working_in_the_workspace` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `assignment_runner` | `end_to_end::a_direct_assignment_is_admitted_launched_under_a_supervisor_and_settles` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `assignment_runner` | `end_to_end::a_resumed_run_returns_the_answer_it_already_settled_and_launches_no_second_worker` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `assignment_runner` | `end_to_end::a_terminal_assignment_prepares_its_pane_before_the_handover_and_names_it_in_the_envelope` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `assignment_runner` | `end_to_end::an_assignment_that_writes_lends_the_supervisor_its_attempt_lock_and_cwd_lease_as_descriptors_3_and_4` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `assignment_runner` | `the_attempt_lock_is_lent_to_the_supervisor_and_the_controller_closes_its_copy_at_the_binding` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
| `fgos-execution-engine` | `transport_round` | `a_prepared_attempt_is_handed_over_with_its_lock_and_a_stub_agent_settles_on_the_brief` | 3/3 failed | `FAIL(101), FAIL(101), FAIL(101)` |
