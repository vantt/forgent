# Phase 3: The keeper starts it within the limit

Parked: waits for plan 261222-1138-value-facts-intake-discover to be done, because phase 2 reads what it delivers; lifts: 261222-1138-value-facts-intake-discover

Capability: code:implement

## Inputs

- `plan.md`, O2, decisions 5 and 6.
- `apps/fgos/src/wiring/supervision.rs`: `capability_run_args`, `KeeperPlayers` (`start_hold`, `claim_planner_slot`,
  `start`), `keeper_workflow_cases`, `keeper_form`, `seam_items`, `config_count`.
- `packages/supervision/rust/src/sources.rs`: `capability_actor`; `keeper.rs`: `wait_holds`. Neither needs an edit.

## Files

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/supervisor.yaml`,
`core/config-schema/supervisor.schema.yaml`, `docs/platform/supervision/spec.md`,
`changelog.d/261222-1720-keeper-opens-the-discover-case.md`.

## Steps

1. Add `supervisor.maxDiscoveries` (integer, minimum 0, default 2) to the standard and the schema, with a doc line that says
   it counts running discoveries only and that 0 starts none. Read it with `config_count`; no default anywhere else.
2. The start of a capability need on a seam item is `workflow start <step> --item <item>`; on a case it stays
   `run --case ... --activity ...`. Decide by whether the record came from the seam's items, not by the text of the id.
3. In `keeper_form`, give a seam item whose discover case a live process runs
   `waitingOn: { kind: actor, ref: <case id> }`, so it is not started twice. An open case that no process runs is
   startable: that start continues it. Find the case by its `work:<id>` reference.
4. Add a slot claim beside `claim_planner_slot`. Occupied places are the distinct items with a running discovery: step 3, or a
   keeper start inside the start window whose run has not ended. Nothing else counts. At the limit, hold with
   `discover-cap`. The claim is per snapshot, so one pass cannot overfill it.
5. Tests whose names start with `max_discoveries`: five items and limit 2; open and settled discussions and `ready` plans take
   no place; a finished discovery frees its place at once, clear or unclear; limit 0; a running case past the start window is
   not started again; a failed one is startable; a case step keeps its `run --case` argv.
6. Update the Preparation pull paragraph of the supervision spec, add a decision-history entry, and add the changelog
   fragment: it names the key, the default and how to turn the start off.

## Verify

`cargo test -p fgos max_discoveries` and `cargo test -p fgos --test all supervision_verbs` pass, `fgos config check`
reports no error, then `fgos coding test run --base <the commit before this phase>` shows no new red.

## Rollback

`git revert` of the phase commit.
