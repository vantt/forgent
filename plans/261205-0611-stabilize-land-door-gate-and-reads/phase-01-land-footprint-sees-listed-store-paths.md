# Phase 1: A footprint-listed `.fgos/` file lands through the normal land door

Capability: `code:implement`. Row: `p-v5ee3ud76g`.

## Facts

The land door's footprint check (`packages/supervision/rust/src/land.rs` near 1639) calls `matches_any` (:1315), which
uses `fgos_write_scope::matches`; that matcher never matches a `.fgos/` path, so branch `tiers-0-8-late-rows/p14`
(one owner-approved `land.gates` entry in `.fgos/config.yaml`, listed in its plan's footprint) was refused
`land-outside-footprint` (ticket c-23710-1796402665358, owner land by hand, q-kvn3wc5dbv). The same door already uses
`fgos_write_scope::matches_including_store` for regenerated files (:1668, :1992), which matches a `.fgos/` path only
against a literal `.fgos/...` entry (no wildcard), proven in `packages/write-scope/src/lib.rs:837`. The row says the
confined run door has the same gap; `scoped_commit.rs:1479` judges declared writes with plain `matches`.

## Steps

1. Footprint check: judge with `matches_including_store`, so a literally listed tracked `.fgos/` file passes and an
   unlisted `.fgos/` path (or one only a wildcard covers) is still refused.
2. Find the confined run door's check the row means (start at `packages/git/rust/src/scoped_commit.rs:1479`) and make it
   judge declared writes the same way, if it does refuse a literally declared `.fgos/` file. If the gap lies in a file
   outside this phase's footprint, the lead asks the supervisor for the planner to widen it.
3. Tests: `packages/supervision/rust/tests/land.rs`, a branch editing a footprint-listed `.fgos/config.yaml` lands and an
   unlisted `.fgos/` edit is refused `land-outside-footprint`; a matching case in
   `packages/git/rust/tests/scoped_commit_sync.rs` if step 2 changed the run door.

## Verify

`cargo test -p fgos-supervision --test land` and `cargo test -p fgos-git --test scoped_commit_sync` pass.
