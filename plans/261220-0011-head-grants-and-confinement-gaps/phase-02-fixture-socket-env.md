# Phase 02: Test fixtures never reach a live head socket

Row: p-truxvrpyto. Capability: `code:implement`.

## Inputs

- `apps/fgos/tests/git_recover_confirm_dead.rs` (`as_own_writer`, removes `FGOS_CONFINED` only).
- Every file under `apps/fgos/tests` that spawns the `fgos` binary as a non-head caller:
  `rg -l 'env_remove\("FGOS_CONFINED"\)' apps/fgos/tests` and `rg -l 'cargo_bin|CARGO_BIN_EXE' apps/fgos/tests`.
- `packages/run-supervisor/contracts/head-request.v1.json` key `client` (the client reads `FGOS_HEAD_REQUEST_SOCKET`).

## Footprint

`apps/fgos/tests/**`.

## Steps

1. In each fixture that builds a non-head caller's environment, remove `FGOS_HEAD_REQUEST_SOCKET` next to
   `FGOS_CONFINED`. Reuse one helper per file where the file already has one; add no shared module unless two or
   more files already copy the same list (then put it in the existing `apps/fgos/tests/fixtures`).
2. Fixtures that test a head caller on purpose (`head_relay.rs`, `head_session.rs`, `questions_head.rs`) keep
   pointing the variable at their own test socket; check that none of them inherits the outer one.
3. Extend the owning test in `git_recover_confirm_dead.rs`: with `FGOS_HEAD_REQUEST_SOCKET` set in the test
   process to a path no server listens on, every call still answers from the fixture's own state.

## Verify

`FGOS_HEAD_REQUEST_SOCKET=/nonexistent/sock cargo test -p fgos --test git_recover_confirm_dead` passes, and
`fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
