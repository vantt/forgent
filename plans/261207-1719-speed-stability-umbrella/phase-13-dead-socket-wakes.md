# Phase 13: Dead-socket wakes close or are replaced

Row: p-3rqqbow2zp part 2. Discussion §3 row 21. Capability: `code:implement`.

## Inputs
- `packages/supervision/rust/src/wake.rs` :62-65 (`Activity`), :357, :397-440 (stops only `Idle`), :693.
- Evidence `plans/reports/supervisor-261206-0722-wake-socket-lost.md`.
- `packages/supervision/rust/tests/wake.rs`.

## Footprint
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`changelog.d/261207-1719-umbrella-dead-socket-wakes.md`.

## Steps
1. When the host confirms a head's request socket is dead (or its host scope gone) and its pane is idle, the wake
   closes it or replaces the head through the existing stop/start path.
2. A busy pane or an unknown activity is never stopped (unchanged rule).
3. Owning proof in `tests/wake.rs`: dead socket and idle pane replaced; dead socket and busy pane left.
4. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-supervision --test wake` green.

## Rollback
`git revert` the phase commit.
