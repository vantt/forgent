# Phase 16: The release build compiles the addon it ships

Capability: `code:implement`. Row: `p-zuw4pmzwxq`. Runs first by the owner's order of 2026-12-06 07:27
(release-addon).

## Facts

- `scripts/build-rust-distribution.mjs` (about :275) checks only that `libfgos_node_addon.so` exists under
  `releaseOutputDir`, then packages it. A release built with only `-p fgos -p fgctl` compiled ships a stale addon and
  fails late with `git-addon-unavailable` (ABI mismatch). This was seen at 22:45 on 2026-12-05 after `32dd5f445c` and
  cost one release cycle.
- Related rows: p-5dp7ira76a (digest mismatch during a release check) and p-lw2ozhscp5 (done).
- This is the repository's own release script, not a host door, primitive or hot path, so the owner's Node-to-Rust
  addendum does not move it.

## Files

`scripts/build-rust-distribution.mjs`, `test/rust-host/fgctl-stage.test.mjs`.

## Steps

1. Before packaging, the build runs `cargo build --locked --release -p fgos-node-addon` into the same target as the
   binaries, so the addon it ships always comes from the tree it builds. Cargo's own freshness check makes this a no-op
   when nothing changed.
2. If that build fails, or the addon is older than the `fgos` binary it ships with, the script stops before packaging
   with an error that names the addon path.

## Verify

`node --test test/rust-host/fgctl-stage.test.mjs` passes, with one case where a stale addon (older than the binary)
is refused before any file is staged.

## Rollback

Revert the phase commit.
