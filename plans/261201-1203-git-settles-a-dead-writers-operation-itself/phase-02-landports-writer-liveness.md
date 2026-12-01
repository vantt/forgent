# Phase 2: Writer liveness is a LandPorts field

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-guquezcx6b`.

## Inputs

- `plan.md` Outcome 4 and criteria 3-4.
- `packages/supervision/rust/src/land.rs`: `CommandRunner` with its defaulted `writer_is_dead` (189-199), `LandPorts`
  (273-298), the uses at about 398 (`free_retained_candidates`) and 890 (catch-up).
- Construction sites: `apps/fgos/src/wiring/supervision.rs` about 3468 (`IdentityProvenRunner`, its
  `writer_is_dead` about 3415); `apps/fgos/src/wiring/session_write_publish.rs` about 430 and 516 (`&ShellRunner`);
  `packages/supervision/rust/tests/land.rs` about 203, with runner impls about 955 and 3087.
- The Identity proof wiring: `writer_is_dead` in `apps/fgos/src/wiring/git_incidents.rs` (about 179-187), read only.

## Files it may write

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/session_write_publish.rs`,
`apps/fgos/tests/session_write_publish.rs`.

## Steps

1. Add a `writer_is_dead: &'a dyn Fn(&str) -> bool` field to `LandPorts`, and use it at the two use sites.
2. Delete `CommandRunner::writer_is_dead` and `IdentityProvenRunner`'s override; `CommandRunner` keeps only `run`
   (L10: every caller moves in this change).
3. Pass the Identity proof (the `git_incidents.rs` function) at every construction site, including both in
   `session_write_publish.rs`.
4. Tests: the land tests build `LandPorts` with the field. Add a killed-writer fixture: a land whose writer is killed
   mid-land leaves a pending chain, and a retry by another writer settles it and lands with no privileged verb. The
   session-write publish test shows a dead writer's pending chain settled by a publish land.

## Verify

`cargo test -p fgos-supervision --test land` and `cargo test -p fgos --test session_write_publish` pass, and
`rg -n "fn writer_is_dead" packages/supervision` prints nothing. Pass condition: criteria 3-4.

## Rollback

Revert the phase's merge commit.
