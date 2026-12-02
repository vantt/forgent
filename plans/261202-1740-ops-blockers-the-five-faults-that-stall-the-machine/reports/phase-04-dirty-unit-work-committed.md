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

## Post-land fixes
1. Pin read twice: `scoped_commit_pinned` (new; `scoped_commit` delegates with no pins) checks each pinned path's staged blob (`ls-files --stage` + `cat-file --filters`) against `afterHash` right after `git add`, refusing `pre-existing-dirt-changed-after-settle` before the commit is written; the rollback restores the producer bytes. `releasing` became `released` (pure) plus `check_pinned`. Test: `git_backed::a_write_between_release_and_staging_is_refused_before_any_commit_is_written` (and the positive case).
2. `git_port.rs` runs the early pin check only for a fresh commit (`resume` is None); a resumed applied commit is recovered by the WAL before any pin is read. Test: `git_backed::a_resumed_commit_already_applied_is_recovered_without_reading_the_pin` (driver level; the run-loop resume harness replays with no run result, so no pins to carry).
3. `run_passed` and its branch removed from `classify_pre_existing_dirt`; `Held` is set only by settlement. A non-pass round holds every `commit` file, and a by-name refusal keeps only its own refused file. Tests: `a_round_refused_by_name_leaves_no_inherited_file_marked_for_commit` (settlement.rs); the old `a_failing_run_commits_no_pre_existing_dirt` was retired, `a_failing_run_holds_pre_existing_dirt_and_commits_nothing` owns it.
4. `evidence.rs`: a blocked claim wins over a `pre-existing-dirt-*` refusal (other refusal codes still win). Test: `a_blocked_claim_settles_blocked_even_when_in_scope_dirt_cannot_be_judged`.
5. `None` snapshots on an inherited-only round refuse `pre-existing-dirt-unrecorded`, and a deleted file is no longer filtered out. Test: `a_baseline_with_no_dirty_snapshots_refuses_inherited_work_unrecorded_even_for_a_deleted_file`. Deviation: with no agent claim the old lost-path behaviour stays, because the Node-recorded scenario `lost-uncommitted-path` (`packages/execution/contracts/settlement/settle.json`, outside the write scope) expects evidence without `preExistingDirt`.
6. `unit_run.rs`: the stub's result no longer lists `b.txt` in `changedFiles`, only `preExistingDirt`; the settlement pass test already asserts outcome category `ok`.
7. Symlink: settlement refuses an inherited symlink in `writes` by name `pre-existing-dirt-symlink` (settle hash follows the link, the pin hash does not). Stated in `unit-run-result.md`. Test: `an_inherited_symbolic_link_inside_writes_is_refused_by_name_not_committed`.

Verify: `cargo fmt`; `fgos-git --lib` 121 passed; `settlement` 32 passed; `unit_run` 51 passed; `run_result` 19 passed.
Known limit: the staged-blob check reads back through filters, so a lossy clean filter would refuse by name instead of committing.
