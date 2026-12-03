# Phase 1: Git reads never create or spawn

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-35qnlm4om2`, `p-io2gcpqudb`, `p-wzpwaigt6j`.

## Inputs

- `plan.md` Outcome 1, criterion 1; the three rows under `plans/backlog/` (Done when).
- `packages/git/rust/src/driver.rs`: `Self::new` creates an absent root (272-277); `new_if_root_exists` (283);
  `open_at` (358) and `trusted_root_at` (369) call `Self::new`; `topology_at` (375-380) is disk-only; `resolve_repo`
  calls `require_floor()` before `resolve_topology` (387-389), with the same order at about 619 and 959.
- `packages/git/rust/src/incidents.rs:326` (`open`), `packages/identity/rust/src/project.rs:184`,
  `packages/config/rust/src/provider.rs:246,266`: further callers through `Self::new`.
- `packages/distribution/rust/src/lib.rs:213-214` (`open_at` + `resolve_commit_ref` for `fgos version`), owning test
  at about 440.

## Files it may write

`packages/git/rust/src/driver.rs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`,
`packages/identity/rust/src/project.rs`, `packages/identity/rust/tests/**`, `packages/config/rust/src/provider.rs`,
`packages/config/rust/tests/**`, `packages/distribution/rust/src/lib.rs`, and its report under `reports/`.

## Steps

1. Reorder `resolve_repo` (and its twins) so topology is read first and a non-repository path refuses before any
   spawn. Keep the refusal text and fault class. Add one owning test in `driver.rs`'s test module.
2. Switch the read paths (`open_at`, `trusted_root_at`, `incidents::open`, identity `project.rs`, config
   `provider.rs` reads) to `new_if_root_exists`, or to the disk-only topology where they need only topology. Writers
   keep `Self::new`. Add one test per caller that removes the root first and checks it stays absent.
3. Add a disk-only HEAD read beside `topology_at` and use it in `distribution/src/lib.rs` for the version; extend the
   owning test so `version` spawns nothing.

## Verify

`cargo test -p fgos-git -p fgos-identity -p fgos-config -p fgos-distribution`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
