# Phase 2: The engine is proved with sample workflows

Capability: code:implement

## Inputs

- `packages/workflow/rust/tests/definition.rs`, from "each_short_coding_workflow_is_a_guide" to the route table tests, and
  `packages/workflow/rust/tests/projection.rs` around line 517, which runs on the shipped coding table.
- `packages/workflow/rust/src/propose/mod.rs`: `DEFAULT_GUIDE`, `activity_roles_of`, the `find_inherit` filter.
- `apps/fgos/src/wiring/workflow.rs` (`propose`) and `coding_routes` in `apps/fgos/src/wiring/supervision.rs`.

Plan `261222-1720` is changing five of these files on its own branch, and `261222-1351` and `261223-0703` some of them.
When `261222-1720` is about to land, start this phase after it.

## Files it may write

`packages/workflow/rust/src/propose/**`, `packages/workflow/rust/tests/**`, `packages/workflow/contracts/propose/**`,
`apps/fgos/src/wiring/workflow.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/workflow_verbs.rs`,
`docs/platform/workflow/spec.md`.

## Steps

1. For each test that asserts shipped coding content, name the engine behaviour it proves. Move that proof to a sample
   workflow and table under `packages/workflow/rust/tests/fixtures/`. A test that proves no engine behaviour is retired, and
   the commit names it with the reason. Keep the checks that hold for any shipped file: every shipped workflow loads and
   normalizes, and every route table loads.
2. Do the same in `projection.rs`, `propose.rs` and `proposer.rs` where they depend on shipped coding ids. An id used as a
   plain label may stay.
3. Remove `DEFAULT_GUIDE`. `propose --slices` with no `--guide` takes the `should` route of `plan:ready` from the domain's
   route table. The domain is the `domain` fact of the plan's source row; without one, the only domain whose table has that
   row. More than one, or none, is refused by name and the message names `--guide`. `propose --request` uses the same domain.
   Reuse the loader of `coding_routes`, taking the domain as an argument; write no second loader.
4. In the inherit filter, replace the two milestone names with the milestones that the read-only activities propose launches
   produce in that guide. Behaviour for today's `deliver.yaml` stays the same.
5. Update the spec paragraph on `propose` and add one sentence: the content of a shipped workflow is checked when it loads
   and read by a reviewer, never copied into a Rust test. In the same spec, point the lines that name `_shared/coordination-driver.md`
   to `core/skills/fgos-workflow/`.

## Verify

`cargo test -p fgos-workflow`, `cargo test -p fgos --test all workflow_verbs`, then `fgos coding test run --base <branch point>`.
Then change one `reason` in `domains/coding/registry.yaml` and one activity id in `domains/coding/workflows/retro.yaml`, run
`npm run build:domains` and the first command again: still green. Undo that trial before the commit.

## Rollback

Revert the phase commit.
