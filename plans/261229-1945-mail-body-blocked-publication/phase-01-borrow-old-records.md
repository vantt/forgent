# Borrow old records and never block on a transfer

## Inputs

- `plans/backlog/p-xetrmaxtj4-*.md`, `docs/platform/git/spec.md` (Repository identity, ref families)
- `packages/git/rust/src/publication.rs`, `ref_drain.rs`, `remote.rs`, `wal.rs`

## Footprint

The files of the plan's footprint.

## Steps

1. Add the failing proofs to `packages/git/rust/tests/ref_families.rs`.
2. Judge a record's binding under the repository name it carries, when the journal accepts that name.
3. Let a local swap of a remote family's ref pass a transfer record it cannot borrow.
4. Name the finishing command in the remaining refusal.

## Verify

`cargo test -p fgos-git` and `cargo clippy -p fgos-git --all-targets -- -D warnings`, both green.

## Rollback

Revert the commit.
