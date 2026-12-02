# Phase 4 report: dirty unit work can be committed

Status: DONE_WITH_CONCERNS

## Done (inside the write scope)
- `attribution.rs`: `classify_pre_existing_dirt` and `PreExistingDirt` / `DirtDisposition` (`commit`, `held`, `outside-writes`, `refused(code)`). The policy refuses with `pre-existing-dirt-unrecorded` or `pre-existing-dirt-vanished` and warns `pre-existing-dirt-outside-writes`.
- `settlement/pipeline.rs`: classifies each pre-launch dirty file at settle, records `preExistingDirt` (with the before-hash) in `evidence.json` only when non-empty (existing fixtures unchanged), feeds the refusal into the policy, and counts `commit` paths as the round's work so a pass over only inherited files is no longer `verdict-inconclusive`.
- Tests: three in `rust/tests/run_result.rs`, three in `engine/tests/settlement.rs` (commit inside writes + outside named, failing run holds, unjudgeable refused by name).
- `unit-run-result.md`: section "Files dirty before the run".

## Verify
- `cargo test -p fgos-execution --test run_result`: 20 passed.
- `cargo test -p fgos-execution-engine --test settlement`: 28 passed.

## Concern: the commit itself is outside the write scope
Settlement now marks the paths and no longer judges them inconclusive, but the unit's commit step still excludes them: `unit_run/run.rs` (`pre_existing` recorded at about line 1463 and passed as `exclude` to `commit_round`, about 2053) and `unit_run/git_port.rs` (`exclude_paths`, line 372; `preflight` `pre_existing_in_scope`, line 243). To finish criterion 5 end to end, the commit must stop excluding in-scope pre-existing paths when the round's `preExistingDirt` says `commit`. Those files are not in this phase's scope; listed in `needsWrites`. `execute.rs` needed no change (snapshots were already passed to settlement).

## Review fixes
- `afterHash` (sha256 at settle) is recorded on each `PreExistingDirt` and in evidence `preExistingDirt`. One helper, `current_content_hash` in `settlement/evidence.rs`, serves both `find_mutated_dirty_before_files` and the at-settle map.
- The commit now takes the file. `unit_run/run.rs` `commit_pins` reads only settlement's `commit` entries; `exclude` is the recorded pre-existing paths minus those; the work-missing filter uses the same reduced list. `git_port.rs` `commit_unit_work_pinned` (`commit_unit_work` delegates with no pins) calls `CommitBaseline::releasing` in `scoped_commit.rs`, which refuses `pre-existing-dirt-changed-after-settle` when a pinned file's bytes are not `afterHash`, then drops only the pinned paths from the baseline's dirty list. Chosen over a new request field because `CommitRequest` / `CommitArgs` literals live in files outside this scope; the released baseline is what the intent digest binds.
- Disposition follows the classified outcome: judged as for a pass, then every `commit` / `refused` file is held and the round re-judged unless the outcome is a pass or a by-name refusal (`pipeline.rs`; no `run_passed` predicate).
- No `dirtyBeforeSnapshots` and the round's only work is inherited in-scope files still on disk: refused `pre-existing-dirt-unrecorded`. A file already gone is a lost path, as before.
- A pre-dirty file the unit deleted keeps `pre-existing-dirt-vanished`; stated in `unit-run-result.md`.
- `settlement.rs`: the passing case asserts outcome category `ok` and the recorded `afterHash`.
- Tests: `pinned_content_tests` in `scoped_commit.rs` (a file changed after settle is not pinned); settlement tests above. Not done (outside scope, in needsWrites): real-git end-to-end tests that a passing unit run commits the inherited file and a failing run commits nothing (`packages/execution/engine/tests/unit_run.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`).
- Verify: `run_result` 20 passed; engine `settlement` 28 passed; fgos-git pinned test passed. `assignment_runner` has 5 failures (supervisor child exits 1 here: `Exited { exit: Some(1) }` where `Bound` is expected), in a path this change does not touch; not checked against the base commit.

## Review fixes 2
- End-to-end proofs added in `packages/execution/engine/tests/unit_run.rs` (module `run_loop`, real git repo plus linked worktree, the existing stub host): (a) a passing run commits the file that was dirty inside `writes`, `HEAD:b.txt` holds the content the run ended with and the tree is clean; (b) the file changed between settlement and commit (hook in the port's `recheck_effect`, which runs right before the commit) is refused `pre-existing-dirt-changed-after-settle` by name, HEAD unmoved, the file left as changed; (c) a failing run commits nothing and leaves `b.txt` untracked-dirty.
- Harness limit, stated plainly: the stub host's `dispatch_seat` returns a canned run result and runs no settlement. The agent in (a) and (b) therefore supplies `evidence.preExistingDirt` (`commit` disposition, `afterHash` from `settlement::evidence::current_content_hash`, the helper settlement uses). These tests prove the run.rs / git_port.rs / scoped_commit.rs commit wiring; settlement's own classification stays proven by `settlement.rs` and `run_result.rs`.
- Verify: `unit_run` 48 passed, `settlement` 28 passed.
- `assignment_runner`: 23 passed, 5 failed, the same five as before (`the_attempt_lock_is_lent_to_the_supervisor...`, and four `end_to_end::` tests). The first asserts `Binding::Bound` at `assignment_runner.rs:1012` after `start_and_bind` against a Python stub supervisor (`host.py`, `#!/usr/bin/env python3`, `fcntl`, `/proc/self/fd/3`) and gets `Exited { exit: Some(1) }`; the end-to-end ones start the same supervisor child. That path is `assignment_runner/` process handover and descriptor lending. This branch's diff touches only `settlement/`, `unit_run/run.rs`, `unit_run/git_port.rs`, `scoped_commit.rs`, `run_result/attribution.rs` and docs, none of which `start_and_bind` or the stub calls. So the failure is not caused by this change; most likely the environment (the Python stub or process handover in the sandbox). I did not run the stub by hand, so the exact cause is unconfirmed, and I did not run the base commit (stash not allowed).
