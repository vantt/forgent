# Phase 4: Rules and rows on spaces rules and rows; rows own threshold

Decisions honored: SS-D4, SS-D8, SS-D9; L10: every caller moves here and the old code path is deleted here. The
then-unused `pkm-*` manifest lines are deleted by phase 6, in the same single land.

Runs in wave 2 beside phases 3, 5 and 7 and needs nothing from them: both spaces use the `thread` worker. It edits
no `Cargo.toml`, not `Cargo.lock`, not `test/architecture.test.mjs`, not `apps/fgos/src/main.rs` and nothing under
`packages/semantic-search/`. A gap in the crate's API is raised to the lead, never patched here.

## Inputs

- Phase 2's crate (rustdoc and tests): the `mirror` corpus, the graph-only rule calls, ask by note.
- `packages/agent-context-engine/rust/src/store.rs` (lines 10-35 imports, 23 `PROFILE`, 250-286 session and
  in-force, 329-392 nearest, 419 validate, 458-471 `refuse_threshold`, 641-676 `row_thresholds` and
  `write_row_profile`, 694-763 `mirror_rows`, `nearest_rows` and its databases),
  `packages/agent-context-engine/rust/src/check.rs` (line 169 `MODEL_FIX = "doc-locate-model-fetch"`, used at 229),
  `packages/agent-context-engine/rust/tests/store.rs` (line 653), `tests/check.rs` (line 458), `tests/rule_unit.rs`,
  `contracts/refusals.v1.json` (line 63), `packages/agent-context-engine/pkm/{ace.yaml,profile.yaml}` (line 17
  `implicit: {min: 0.93}`).
- `apps/fgos/src/wiring/context_engine.rs` (lines 71-72 paths, 306 model dir), `apps/fgos/src/wiring/portfolio.rs`
  (lines 1374, 1511-1517 `RowSearch`, 1779-1816 `near_duplicate`), `apps/fgos/tests/context_engine.rs` (line 206),
  `apps/fgos/tests/backlog_add.rs` (lines 29, 141-144, 524-527, 562-565).
- `docs/platform/agent-context-engine/spec.md` (line 49 "Allowed dependencies: tier 3 or below, plus pkm"; line 134
  names the model fix).

## Footprint

`packages/agent-context-engine/rust/src/**`, `packages/agent-context-engine/rust/tests/**`,
`packages/agent-context-engine/contracts/refusals.v1.json`, `packages/agent-context-engine/pkm/**`,
`apps/fgos/src/wiring/context_engine.rs`, `apps/fgos/src/wiring/context_engine/**`,
`apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/tests/context_engine.rs`, `apps/fgos/tests/backlog_add.rs`,
`docs/platform/agent-context-engine/spec.md`.

## Steps

1. Rules check: index, validate and query through space `rules`; delete the local options,
   `BUILD_WAIT`/`SEARCH_WAIT` and error mapping in favour of semantic-search's. No source or test file of the crate
   names `pkm_`. Keep the refusal codes in `refusals.v1.json` stable.
2. Rows: `nearest_rows` hands the open rows to space `rows` as a `mirror` corpus (the crate owns the mirror and its
   deletes) and takes its threshold from the rows declaration; it no longer reads the rules profile or writes a
   profile itself. Add the test "rows apply their own threshold, not the rules one" in `tests/store.rs` (the owning
   proof of `nearest_rows`) using a rows threshold that differs from the rules one.
3. One threshold source: remove the literal from `pkm/profile.yaml` line 17; the crate writes the `rules` space's
   value into the profile it hands to pkm, so pkm's own audit and the fgOS check read the same number.
4. Model fix id: `MODEL_FIX` becomes `semantic-search-model-fetch` (phase 3 renames the doctor fix), with its four
   assertion sites and the refusals contract.
5. Host: `context_engine.rs` and `portfolio.rs` open their space through semantic-search and pass no index path.
   `RowSearch` keeps its shape (`payload_root` may go unread; phase 6 removes the field with its literals in
   `main.rs`).
6. Update `docs/platform/agent-context-engine/spec.md`: allowed dependencies are tier 3 or below plus
   `semantic-search` (not pkm); index paths under `.fgos/runtime/search-spaces/`; the fix id; the threshold source.
7. Rows must catch an exact copy (owner, 2026-12-15). On 2026-12-15 `fgos backlog add` given a verbatim copy of open
   row `p-09351985` (title and every section) was not refused `near-duplicate` and opened `p-kfduy25qnm` (dropped
   since). Suspected, not proven: the candidate is mirrored and asked by its note before the worker has embedded it,
   so the search answers no hit. Find the cause, make the `rows` space answer only once the candidate note is indexed,
   and add to `tests/store.rs` the case "a verbatim copy of an open row is refused" through the real wait, not a
   pre-built index. Keep commit 794ae351ed's behaviour too: a view whose `owner.json` names another vault is rebuilt,
   never waited on (its test `a_row_search_view_recorded_for_another_vault_is_rebuilt_not_waited_on` moves with
   `nearest_rows`).

## Verify

`cargo test -p fgos-agent-context-engine --features store`, `cargo test -p fgos`,
`node scripts/test-affected.mjs run --base <branch point>`. Pass: green, and
`rg -n 'pkm_|SearchOptions|SessionConfig|BUILD_WAIT|SEARCH_WAIT|doc-locate-model-fetch' packages/agent-context-engine apps/fgos/src/wiring/context_engine.rs apps/fgos/src/wiring/portfolio.rs apps/fgos/tests/context_engine.rs`
empty.

## Rollback

Before the plan lands: drop this branch from the integration branch (phases 3 and 7 do not build on it). After: the
plan's single land is reverted as one commit.
