# Phase 9: Stale component-authority views no longer block a release check

Parked: the land test and every door fix are on main (32dd5f445c); the one `land.regenerate` change in `.fgos/config.yaml` (append `&& fgos authority render` to `run`, add the seven rendered views to `files`) cannot be made by a unit, because a provisioned worktree marks the file skip-worktree and leaves it absent (p-z5swnbvzm2), so it is a hand step in the main checkout; lifts: supervisor (the change landed with `fgos land --paths .fgos/config.yaml`)

Capability: `code:implement`. Row: `p-5bqyx2ukp7`. Depends on phase 1 (a `.fgos/config.yaml` edit lands only after it)
and phase 8 (both may write the permission table). Owner answer to q-vzneisaq66 (2026-12-05 09:51): **A**. Shape A is built; B is kept below only as the rejected
option:

- **A (at the cause, recommended):** `land.regenerate` in `.fgos/config.yaml` also runs `fgos authority render` when a landed path is
  under `packages/component-authority/model/`, so a model change never lands without its views and no one renders by
  hand.
- **B (the row as written):** the supervisor persona gets an `authority render` row in
  `packages/session-host/contracts/head-permissions.v1.json`, routed through the request socket, and renders the views
  when a release check finds them stale.

## Facts

The release check fails when the views lag the model (2026-12-04 19:58 and 21:33); `fgos authority render` has no row in
the permission table, so from the supervisor's socket it is an unmatched argv (`ask`), and lead:SUPERVISOR renders by
hand. The land door already regenerates derived files after a land through `land.regenerate`
(`packages/supervision/rust/src/land.rs:455`, the rules file and the AGENTS.md block today).

## Steps

1. Add the one `land.regenerate` entry of shape A, and nothing else in `land` or the permission table.
2. Test: A, a land that changes a model file lands its rendered views in the same commit
   (`packages/supervision/rust/tests/land.rs`); B, a supervisor `authority render` through the socket is allowed and a
   lead's is refused (`packages/session-host/rust/tests/permissions.rs`).

## Verify

The changed crates' tests pass; `fgos authority render --check` is clean after the next model land, recorded in the
closing report.
