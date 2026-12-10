# Phase 4: Rules and rows on spaces rules and rows; rows own threshold

Decisions honored: SS-D4, SS-D8, SS-D9; L10.

## Inputs

- Phase 2's crate; phase 3's `WorkerLauncher` (thread spaces do not use it).
- `packages/agent-context-engine/rust/src/store.rs` (lines 20-31, 250-275, 485, 611, 665-680: options, waits,
  `refuse_threshold(&paths.rule_profile)`, `nearest_rows`), `packages/agent-context-engine/rust/src/check.rs`,
  `packages/agent-context-engine/rust/tests/store.rs`, `tests/check.rs`, `contracts/refusals.v1.json`.
- `apps/fgos/src/wiring/context_engine.rs` (lines 62-63, 244-280), `apps/fgos/src/wiring/portfolio.rs` (lines 1394,
  1526, 1720-1745), `apps/fgos/tests/context_engine.rs`.
- `docs/platform/agent-context-engine/spec.md` (line 46 dependency rule, line 131 pin rule).

## Footprint

As in the plan's phase table row 4.

## Steps

1. Make the `store` feature enable `fgos-semantic-search/index` instead of `pkm-core`; remove every `pkm-*`
   dependency and dev-dependency from ACE and from `apps/fgos/Cargo.toml` (use `fgos-semantic-search/test-embedder`).
2. Rules check: index and query through space `rules`; delete the local options, `BUILD_WAIT`/`SEARCH_WAIT` and error
   mapping in favour of semantic-search's. Keep the refusal codes in `refusals.v1.json` stable; rename only if a code
   names a removed thing.
3. Rows: `nearest_rows` queries space `rows` and takes its threshold from the rows declaration (0.93 provisional);
   it no longer reads the rules profile. Add the test "rows apply their own threshold, not the rules one" in
   `tests/store.rs` (the owning proof of `nearest_rows`) using a rows threshold that differs from the rules one.
4. Update `docs/platform/agent-context-engine/spec.md`: allowed dependencies are layers 3 and below plus
   `semantic-search` (not pkm); index paths under `.fgos/runtime/search-spaces/`.
5. Empty and delete the architecture test's allow-list (phase 2 step 6).

## Verify

`cargo test -p fgos-agent-context-engine --features store -p fgos`, `cargo test --workspace`, `npm test`,
`node --test test/architecture.test.mjs`, and `rg -n 'SearchOptions|SessionConfig|wait_ready|BUILD_WAIT|SEARCH_WAIT' packages/documentation packages/agent-context-engine apps/fgos/src`
empty. Pass: all green, the search empty.

## Rollback

`git revert` the land commit (phase 3 stays); ACE indexes rebuild at their old paths.
