# Phase 6: Each gate seat builds in its own directory

Capability: `code:implement`. Criterion 6. After phase 4 and plan 261229-1159, whose phase 3 makes the caller of
`recipe_command` choose the directory.

## Steps

1. `GateSeat` keeps the seat number of its lane (`lanes.rs`). Release checks, release run steps and stage build in the
   directory of their seat; seat 0 is today's `release` directory. Confirm first that a release run holds one seat from
   its first check to its stage; if not, make it so.
2. `release.gate.buildDirEnv` (standard `[CARGO_TARGET_DIR]`, schema) replaces the hardcoded name in `recipe_command`;
   the same names apply to the verify's `gate-<worktree>` directory.
3. A ticketed verify takes a non-blocking lock on its `gate-<worktree>` directory; held: refused `verify-worktree-busy`,
   naming the running ticket.

## Tests

Extend the gate scenes of `head_request.rs` and `head_ticket_verb.rs` with the shell host and no Cargo: ceiling 2, two
commits, two directories; the same worktree twice, refusal. One real-cargo case only if 261229-1159 left none to extend.

## Verify

`cargo test -p fgos-run-supervisor`

## Corrections from the reality check (binding, override the steps above)

- Take environment names from the same source as phase 5.
