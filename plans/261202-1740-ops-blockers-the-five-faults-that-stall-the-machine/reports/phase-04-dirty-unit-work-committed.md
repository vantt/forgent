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
