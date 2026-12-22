# Phase 3: The keeper starts it within the limit

Capability: code:implement

## Inputs

- `plan.md`, Decisions 3, 4 and 5.
- `apps/fgos/src/wiring/supervision.rs`: `capability_run_args`, `KeeperPlayers` (`start_hold`, `claim_planner_slot`,
  `start`), `keeper_workflow_cases`, `keeper_form`, `seam_items`, `config_count`.
- `packages/supervision/rust/src/sources.rs`: `capability_actor`; `keeper.rs`: `wait_holds`. Neither needs an edit.

## Files

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/supervisor.yaml`,
`core/config-schema/supervisor.schema.yaml`, `docs/platform/supervision/spec.md`,
`changelog.d/261222-1720-keeper-opens-the-discover-case.md`.

## Steps

1. Add `supervisor.discoverAhead` (integer, minimum 0, default 3) to the standard and the schema, with a doc line that says
   what it counts and that 0 starts no discovery. Read it with `config_count`; no default anywhere else.
2. The start of a capability need on a seam item is `workflow start <step> --item <item>`; on a case it stays
   `run --case ... --activity ...`. Decide by whether the record came from the seam's items, not by the text of the id.
3. In `keeper_form`, give a seam item whose discover case is open and whose process lives
   `waitingOn: { kind: actor, ref: <case id> }`, so it is not started twice. Find the case by its `work:<id>` reference.
4. Add a slot claim beside `claim_planner_slot`. Occupied places are the distinct items with a discovery in flight (step 3,
   or a keeper start inside the start window), plus the open and settled discussions and the `ready` plans among
   `seam_items`. At the limit, hold with `discover-ahead-cap`. The claim is per snapshot, so one pass cannot overfill it.
   An open discussion with an open owner question (its own `ref` in the question store) takes no place; read it through the
   store's door, and hold with the source's own error when the store cannot be read. An item that is both in flight and in a discussion counts once.
5. Tests whose names start with `discover_ahead`: five items and limit 3; a discussion and a `ready` plan each take a
   place; an open discussion waiting on an owner question takes none and takes one again once answered; limit 0; a running case past the start window is not started again; a case step keeps its `run --case` argv.
6. Update the Preparation pull paragraph of the supervision spec, add a decision-history entry, and add the changelog
   fragment: it names the key, the default and how to turn the start off.

## Verify

`cargo test -p fgos discover_ahead` and `cargo test -p fgos --test all supervision_verbs` pass, `fgos config check`
reports no error, then `fgos coding test run --base <the commit before this phase>` shows no new red.

## Rollback

`git revert` of the phase commit.
