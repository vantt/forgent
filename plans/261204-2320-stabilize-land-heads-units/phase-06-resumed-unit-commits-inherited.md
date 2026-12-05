# Phase 6: A unit resumed over inherited edits commits them or names them

Parked: writes packages/execution/engine/src/unit_run/run.rs and tests/unit_run.rs inside plan 261204-1134 phase 17's footprint; phase 17 is parked on the failed release and rollback (q-3xdbtt3qv4); lifts: plans/261204-1134-tiers-0-8-late-rows

Capability: `code:implement`. Row: `p-vnqtytfaes`.

**Hold:** writes `packages/execution/engine/src/unit_run/run.rs` and `packages/execution/engine/tests/unit_run.rs`, inside
plan `261204-1134` phase 17's footprint. Lift once phase 17 has landed.

## Facts

The incident run (`unit-run-1796364671461-74d1eeb2`) settled under a release built before `51da293ce3`, which copies
`preExistingDirt` into the settled result; its evidence lists the four inherited files with disposition `commit`, and
`unit.json` names them as `preExistingInScope`. So the incident is most likely not a regression. Two gaps remain:
when no pins arrive, a passing round still commits and silently excludes inherited files (`commit_round`,
`unit_run/run.rs:2111`, `exclude_paths` :2120-2121; `pre_existing_dirt_of`, `settlement/pipeline.rs:990-1041`, returns
an empty list at :996-998 and :1004-1008); and no test covers inherited files plus a file the unit wrote itself.

## Steps

1. Test first, in `packages/execution/engine/tests/unit_run.rs` (helpers `dirty_b` :1799, `producer_finishes_inherited_b`
   :1806): a unit over inherited edits that also writes its own file commits both after a passing round.
2. Remove the silent exclusion: a passing round with inherited declared-writes edits and no disposition for them
   refuses by name (the paths in the refusal and the run record), never commits around them.

## Verify

`cargo test -p fgos-execution-engine --test unit_run` passes; the integration release check runs a release carrying
`51da293ce3`.
