# Phase 1 — Table-driven client route

Criterion 1, client side of criterion 2. Decision D1. Capability: `code:implement`.

## Inputs

- `plans/discussions/ds-g4n7ds67a4-confined-heads-use-write-doors/DISCUSSION.md` (F1, F2, D1, design section)
- `apps/fgos/src/routing.rs` — `confined_head_call_with_reader` (the hand-kept `window` and `verb` match arms, about
  lines 610-850) and its tests
- `apps/fgos/src/main.rs:364` — the caller
- `packages/session-host/rust/src/permissions.rs` — `decide`, `allowed_verbs`, the embedded `TABLE`
- `packages/session-host/contracts/head-permissions.v1.json` — rows and the `matching` rule
- `src/session-host/head-request.mjs` — `widenVerb` (about line 333)
- `packages/run-supervisor/contracts/head-request.v1.json` — `verbs["supervisor widen"]`

## Footprint

`apps/fgos/src/routing.rs`, `apps/fgos/src/main.rs`, `packages/session-host/rust/src/permissions.rs`,
`packages/session-host/rust/tests/permissions.rs`, `packages/session-host/contracts/head-permissions.v1.json`,
`packages/run-supervisor/contracts/head-request.v1.json`, `src/session-host/head-request.mjs`,
`test/session-host/head-request.test.mjs`.

## Steps

1. In `permissions.rs`, add one accessor that yields every row of every persona (prefix words and policy), read from
   the table already embedded; reuse its parser, add none.
2. In `routing.rs`, replace the `window` match and the `verb` match by a lookup: with `head_socket` true, the longest
   prefix over all rows decides. `forward` → `window_call(.., FGOS_FRAME, ..)`; `node`/`native` → the frame named
   by the prefix, with its args built by the existing per-frame builder. Without a socket, keep today's worker
   behaviour exactly (land, worktree create, request result, session stop, supervisor done stay as they are for a
   confined worker). Keep `can-i`, `--detail-stdin`, and the refused `land` flags.
3. Add the `supervisor widen` frame builder: args `{ plan, phase, paths, criterion }` from the words and every
   `--path` (repeated or comma-separated, the existing `list` helper).
4. Make the table give one policy per prefix across personas: change the supervisor's `supervisor widen` row to
   `policy: node`. In `widenVerb`, accept the supervisor persona on any plan; a lead keeps `plan-not-own` for another
   plan. Update the contract text of `supervisor widen` in `head-request.v1.json` to say so.
5. Delete the verb list from the doc comment of `confined_head_call`; the comment points at the table.
6. Tests (one owning proof each): in `routing.rs` tests, one table-walk test iterating every row of every persona that
   asserts the client returns `Some` with the frame the row's policy names, and asserts one policy per prefix. Retire
   the per-verb route tests the walk now owns, naming the walk test in the change. In
   `test/session-host/head-request.test.mjs`, extend the widen cases: a supervisor widens another plan; a lead widening
   another plan is refused `plan-not-own`; two paths reach the host argv.
7. Verify which client path serves `session write`, `session start` and `session save` today (F2 says "to verify");
   with the table route they go through the frame of their row. Record the finding in the commit message body.

## Verify

`cargo test -p fgos routing` and `cargo test -p fgos-session-host --test permissions` and
`node --test test/session-host/head-request.test.mjs` all pass; `rg -n '"supervisor", Some\("raise"' apps/fgos/src/routing.rs`
finds nothing.

## Rollback

Revert the phase commit; the hand-kept list returns as it was.
