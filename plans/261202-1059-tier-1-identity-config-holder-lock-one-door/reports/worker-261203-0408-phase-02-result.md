# Phase 2 result: identity reads never write; test targets build per feature set

## Per step

1. **Git inside the directory feature.** `lib.rs` already had no `fgos_git` use. The remaining uses are `src/project.rs:13`
   and `src/mint.rs` (`sequence` module, line 121), both behind `cfg(feature = "directory")`. So the directory
   feature **still calls Git**; phase 8 must name an exception for those two modules (project id, sequence claims).
   No code change.
2. **`directory-store.mjs` rule into the crate: NOT DONE.** The rule half (empty-`fgosDir` refusal and the cache path
   `cache/identity-directory.json`) would move behind a new `sessionIdentity` native function. A new function needs the
   addon contract version bumped (`packages/git/node-addon/src/lib.rs:76`, `"sessionIdentity": 3`) and the matching gate
   in `src/native/door.mjs:36`; both sit outside this phase's write scope, and without the bump an older addon fails
   at call time. Needs writes: `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`.
3. **Reads never write.** New `shared::read_view` (`src/shared.rs`) folds the log with the cache and writes nothing.
   `provider.rs`: `remote_view` (read path) calls `read_view`; the old `refresh` became `refresh_cache`, the one named
   cache write path, called only by `publish` after a write. Test
   `reading_the_shared_view_under_a_read_only_clone_succeeds_and_writes_nothing` (`tests/shared.rs`): read-only
   clone dir, read succeeds, no file appears.
4. **`directory.rs`.** New `directory::entry_path(state_root, handle)` picks the entry file by name. The dead-holder
   replacement test uses it, and the fixed 300 ms sleep is replaced by waiting for the newcomer thread to start,
   then a bounded watch that fails the moment the newcomer finishes or the holder file changes. The
   `read_dir().next()` pick in the old-format test also uses `entry_path`. Two other sleeps in this file (a 5 ms
   ordering gap and a 400 ms ambiguity wait in a different test) are untouched.
5. **cfg-gated test targets.** `Cargo.toml` `[[test]]` `required-features`: `directory` for directory, mint, project,
   register_current, shared, signing; `provider` for golden, session. `lib.rs` re-exports `refusal` items under
   `directory` alone (was `provider`+`directory`), so the directory-only set builds. `ci.yml` Rust job now runs
   `cargo check --locked -p fgos-identity --no-default-features --tests` and the same with `--features directory`
   (the three shipped sets: none, directory, default).

## Verify

| command | result |
|---|---|
| `cargo test -p fgos-identity` | pass (all targets, directory 36/36) |
| `cargo check -p fgos-identity --no-default-features --tests` | pass |
| `cargo check -p fgos-identity --no-default-features --features directory --tests` | pass |
| `cargo fmt -p fgos-identity -- --check` | pass |
| `cargo check -p fgos-identity --tests --target x86_64-pc-windows-msvc` | **fails in `fgos-git`** (`packages/git/rust/src/driver.rs:1620` uses `libc` on a non-unix build); outside scope and untouched by this phase; no identity error reached |
| `node --test test/architecture.test.mjs` | **could not run**: needs a Rust host binary (`host-unavailable`); the sandbox refused setting `FGOS_HOST_BIN` |
| `cargo clippy -p fgos-identity --all-targets -- -D warnings` | fails on a pre-existing lint in `packages/git/rust/src/publication.rs:346` (outside scope) |

## Open

- Step 2 (needs out-of-scope files above).
- Windows check blocked by `fgos-git`'s `libc` use; architecture test not run here.

## Fix round

Step 2 done: the directory store rule lives in the crate.

- `packages/identity/rust/src/shared.rs`: new `shared::drop_cache(fgos_dir)` owns the cache path
  (`cache/identity-directory.json`), refuses an empty `fgos_dir` with `empty-fgos-dir`, and treats an absent cache as fine.
  Test `dropping_the_cache_removes_only_that_file_refuses_an_empty_fgos_dir_and_tolerates_an_absent_cache` in `tests/shared.rs`.
- `packages/git/node-addon/src/session_identity.rs`: `sessionIdentity.dropDirectoryCache(fgosDir)`.
- `packages/git/node-addon/src/lib.rs`: `sessionIdentity` 3 -> 4 (no other namespace touched).
- `src/native/door.mjs`: abiClauses `sessionIdentity` `x >= 4`; doc comment says 4 adds `dropDirectoryCache`.
- `src/identity/directory-store.mjs`: only calls the door and returns `{ entries: [], dropped: [] }`; same export and result.
  A missing `fgosDir` now fails with the crate's `empty-fgos-dir` message instead of the old `identity-directory: ...` text.

| command | result |
|---|---|
| `cargo test -p fgos-identity` | pass (all targets, incl. the new test) |
| `cargo test --locked -p fgos-node-addon` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo check -p fgos-identity --no-default-features --tests` | pass |
| Node test covering directory-store | **not run**: the sandbox refused setting `FGOS_HOST_BIN`. No Node test names `directory-store` directly (`test/event-store/verbs.test.mjs` uses a stub rebuild module) |

Needs a write outside scope: `test/git/native-load.test.mjs:25` asserts `versions()` with `sessionIdentity: 3`; it must become 4.
