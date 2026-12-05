# Phase 6 report: a unit resumed over inherited edits commits them or names them

Status: done (integration release check not run here).

## Change
- `settlement/pipeline.rs` `pre_existing_dirt_of`: when the baseline recorded no before-state, inherited files inside the
  declared writes are no longer dropped (and so silently excluded from the commit beside the unit's own work). They are
  judged as unrecorded and refused by name (`pre-existing-dirt-unrecorded`), which the run record carries. A run with no
  claim and no changed files still judges nothing (lost-path warning unchanged); files outside the writes stay unlisted
  in that case, so the settled evidence shape for them is unchanged. The `inherited_is_only_work` flag is replaced by
  `round_did_nothing`.
- `tests/unit_run.rs`: helper `settle_inherited_round` (own files, optional before-state); two new tests:
  inherited plus own file commit together; inherited edits with no recorded before-state refuse by name, commit nothing.

## Verify
- `cargo test -p fgos-execution-engine --test unit_run --test settlement`: 66 and 36 passed.
- Other engine binaries fail in this sandbox (`assignment_runner` lock/fd lending, `confinement_cleanup`, `planning`
  attempt directory); none touch the changed code. Not re-run on a clean base.
- Release check on a release carrying `51da293ce3`: not run (host step).
