# Phase 1 result: config root without Git; one edit distance

## What changed per step

1. **Crate root without Git.** Nothing to move. On this base `packages/config/rust/src/lib.rs` already has no `fgos_git` use; the only use in the crate is `provider.rs:16`. The provider module (feature `host-provider`) **still calls Git** (`GitDriver`, `OperationError`), so phase 8 must give that module its own named exception.
2. **Facade.** `src/config/facade.mjs` is already door calls plus marshalling. The one rule left is `sessionClass()` (reads `FGOS_CONFINED`); phase 7 retires it in favour of the identity OS fact, so I left it. `HOME_KEYS` env gathering is marshalling (the crate picks the home). No change made, no change needed in `node-addon/src/config.rs`.
3. **One edit distance.** Added `pub fn edit_distance` to `packages/host-runtime/rust/src/cli_args.rs`. Deleted `distance` in `distribution/src/suggest.rs` and `edit_distance` in `observe/src/friction.rs`, which now import it. `config/src/schema.rs` `distance` is deleted; its one call lowercases both names (it was case-insensitive) and calls the host-runtime function. `fgos-host-runtime` is now a non-optional dependency of `fgos-config` (Cargo.toml; the `host-provider` feature no longer lists it). host-runtime depends on no config crate, so there is no cycle. The brief said the command line already suggests in host-runtime, but it did not: the suggester was in distribution, which stays there and calls the function.
4. **Windows test gate.** `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc` already builds with default features, so no cfg-gating was needed. With `--features host-provider` it fails in `fgos-git` (missing `libc` on Windows), which is outside this phase.

## Verify

- `cargo test -p fgos-config -p fgos-host-runtime -p fgos-distribution -p fgos-observe`: pass, no failures.
- `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc`: pass.
- `rg -n 'fn (distance|edit_distance)\b' --glob '*.rs' packages apps`: one hit, `cli_args.rs:13`.
- `node --test test/architecture.test.mjs`: **not verified.** It needs `FGOS_HOST_BIN`; without it the test dies with `host-unavailable` (same on the untouched base). I built `target/debug/fgos`, but setting the variable for the run was refused by the sandbox permission prompt. `node --test test/config/` was not run for the same reason.

## Notes for phase 8

- Config crate root has no Git edge; the `provider` module does.
