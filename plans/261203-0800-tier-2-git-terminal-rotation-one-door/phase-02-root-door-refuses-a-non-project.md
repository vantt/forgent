# Phase 2: The root door refuses a non-project

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-xkkoaq6eoh`, `p-svch6wlwn3`, `p-yp3akvwsvx`
(the `invocation_root.rs` fixture part; the `driver.rs` fixture is phase 11's).

## Inputs

- `plan.md` Outcome 2, criterion 2; the three rows (Done when).
- `packages/git/rust/src/invocation_root.rs`: under `CallerTree` the door answers `found:false` with no refusal
  (186-197); `scratch()` uses bare `std::env::temp_dir()` (338-343); test
  `a_root_read_never_creates_the_state_root_a_removed_owner_tore_down` (464).
- `test/rust-host/fixtures/invocation-root-table.json` (the door's table cases).
- `CallerTree` callers: `apps/fgos/src/invocation_doors.rs:444`, `apps/fgos/src/wiring/authority.rs:250`,
  `apps/fgos/src/wiring/lock_status.rs:66`, `packages/work-state/rust/src/lib.rs:128` (also the `gate-bypass show`
  provider, 157-176).
- `apps/fgos/tests/cli_tests.rs:514,550` (existing CLI proofs near the store-less verbs).
- Door row `packages/component-authority/model/doors/resolve-invocation-root.yaml`.

## Files it may write

`packages/git/rust/src/invocation_root.rs`, `test/rust-host/fixtures/invocation-root-table.json`,
`apps/fgos/src/invocation_doors.rs`, `apps/fgos/src/wiring/authority.rs`, `apps/fgos/src/wiring/lock_status.rs`,
`packages/work-state/rust/src/lib.rs`, `apps/fgos/tests/cli_tests.rs`,
`packages/component-authority/model/doors/resolve-invocation-root.yaml`, `docs/platform/git/spec.md`,
`changelog.d/261203-0800-no-project-here.md`, and its report.

## Steps

1. Give the root door one refusal for a caller that would create or lock state when no project is found (a named code
   such as `no-project-here`), chosen by the caller's declared intent (create/lock vs. read), never by each verb.
   Read-only callers keep `found:false` and create nothing. Add table rows for both.
2. Move each `CallerTree` caller to state its intent; delete any per-verb handling that duplicated the decision.
3. Add the two `cli_tests.rs` proofs: a store-less native verb outside a repository spawns nothing, and `gate-bypass
   show` creates nothing.
4. Root `scratch()` under a guarded directory (or the pinned root) so an ancestor of `TMPDIR` cannot change results.
5. Name the refusal in the git spec's root-door section, update the door row, and write the changelog fragment
   (a locking verb outside a project now refuses).

## Verify

`cargo test -p fgos-git -p fgos -p fgos-work-state`; `node --test test/rust-host/`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.
