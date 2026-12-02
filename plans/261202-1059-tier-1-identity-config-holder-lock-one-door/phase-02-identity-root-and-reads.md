# Phase 2: Identity root without Git; reads never write

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-4vrkzdsrop`, `p-rckt2abpqe`, `p-2bs36vzzlc`,
`p-dygylbfj5r`.

## Inputs

- `plan.md` Outcome 2, criterion 2.
- The four rows under `plans/backlog/`.
- `components.yaml` identity row: the `T2-workspace` exception on `packages/identity/rust/src/lib.rs` (about 377) and
  the held `src/identity/directory-store.mjs` (about 380). Read only; phase 8 removes them.
- `packages/identity/rust/Cargo.toml` features (`default = ["provider"]`, `directory` pulls `dep:fgos-git`);
  `src/lib.rs`, `src/directory.rs`, `src/project.rs:13`, `src/mint.rs:121`.
- `src/provider.rs` `refresh()` and its `shared::write_cache` call (about 393-414).
- `tests/directory.rs` (the dead-holder replacement test with its 300 ms sleep and `read_dir().next()`, about
  1820).
- `src/identity/directory-store.mjs` (16 lines) and `packages/git/node-addon/src/session_identity.rs`
  (`sharedDirectory`).
- `.github/workflows/ci.yml` (`rust-workspace` job).

## Files it may write

`packages/identity/rust/src/**`, `packages/identity/rust/tests/**`, `packages/identity/rust/Cargo.toml`,
`src/identity/directory-store.mjs`, `packages/git/node-addon/src/session_identity.rs`, `.github/workflows/ci.yml`,
and its report.

## Steps

1. Keep every `fgos_git` use inside the `directory` module, never in `lib.rs`. Record in the report whether the
   module still calls Git; if it does, phase 8 names that module's exception.
2. Move the rule part of `directory-store.mjs` into the crate (behind `sessionIdentity`), leaving only file
   adaptation in Node.
3. Make an identity read never write: `refresh()` on a read path returns the view without writing the cache, and
   the cache is written only by a named write path. Add one test that reads under a read-only directory.
4. `directory.rs`: pick the holder's entry file by name or content, and wait on a condition, not a fixed sleep.
5. cfg-gate the test targets so `cargo check -p fgos-identity --no-default-features --tests` builds, and add that
   command to `ci.yml`'s Rust job.

## Verify

`cargo test -p fgos-identity`; `cargo check -p fgos-identity --no-default-features --tests`; `cargo check -p
fgos-identity --tests --target x86_64-pc-windows-msvc`; `node --test test/architecture.test.mjs`. Pass condition:
criterion 2.

## Rollback

Revert the phase's merge commit.
