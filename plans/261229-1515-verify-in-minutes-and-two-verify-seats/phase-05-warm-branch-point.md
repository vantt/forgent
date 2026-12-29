# Phase 5: Warm branch-point build

Capability: `code:implement`. Criterion 4.

## Steps

1. `verify.branchPoint.cacheEnv` (`[array, "null"]`, standard null). Null: the `Toolchain` adapter's new `cache_env()`
   (Rust `["CARGO_TARGET_DIR"]`, Node none); `[]`: off; a list: these names.
2. Before the checkout is made, take a non-blocking exclusive lock on the project's cache. Held: the checkout is at the
   fixed path `<project>-worktrees/verify-base` (remove a stale one first) and each env name points to its declared
   directory. Busy: today's `verify-base-<pid>` with a directory inside it. Keep the lock until the checkout is removed.
3. Remove the hardcoded `CARGO_TARGET_DIR` (`verify.rs:215`). Evidence `branchPoint.warm`.

The checkout made under the lock is newer than every artifact and its fixed path keeps crate identities, so cargo
rebuilds the workspace crates and keeps the dependencies.

## Tests

`domains/coding/rust/tests/verify.rs`: the cases of criterion 4. The real-cargo case uses a two-crate fixture with no
external dependency; see it fail without the change. Non-Cargo fixture: a shell check that writes into `$TOOL_CACHE`.

## Verify

`cargo test -p fgos-coding`
