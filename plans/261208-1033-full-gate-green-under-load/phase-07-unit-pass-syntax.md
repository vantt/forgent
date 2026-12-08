# Phase 7: a writer unit cannot pass with unparsable source

Row: p-ancvomg2vt.

## Inputs

- Row p-ancvomg2vt: ticket c-157260-1796516893846 settled `pass` and the runner committed 7d84ddadf3 with a
  `SyntaxError` in `src/session-host/head-start.mjs`.
- `packages/execution/engine/src/unit_run/run.rs` (settle and commit of the Unit's `writes`),
  `packages/execution/engine/src/unit_run/git_port.rs`, `packages/execution/engine/tests/unit_run.rs`.

## Footprint

`packages/execution/engine/src/unit_run/**`, `packages/execution/engine/tests/unit_run.rs`.

## Steps

1. Find the point after a passing round and before the runner commits the Unit's writes.
2. Run `node --check` on every `.mjs`/`.js`/`.cjs` file among the writes about to be committed. A failure turns the
   round's outcome from `pass` to a named non-pass (for example `writes-unparsable`) carrying the file and the
   first error line in the summary; nothing is committed. Use the engine's existing process spawn door, not a new
   one. If `node` is not on the worker's PATH, say so in the summary and do not settle pass silently.
3. One test in `packages/execution/engine/tests/unit_run.rs`: a writer Unit whose worker writes an unparsable
   `.mjs` does not settle pass and commits nothing.

## Verify

`cargo test -p fgos-execution-engine --test unit_run` exits 0.

## Rollback

Revert the phase's commits.
