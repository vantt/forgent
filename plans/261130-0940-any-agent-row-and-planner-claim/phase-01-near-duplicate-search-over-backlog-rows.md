# Phase 1: Near-duplicate search over backlog rows

Parked: owner standing order 2026-11-30 11:20 runs this plan after 261117-0833 and 261129-0719; the reviewed branch waits only for a cargo fmt fix and its land (reports/lead-261130-1126-paused-state.md); lifts: plans/261129-0719-stop-wake-never-fire

Decision: D5. Capability: `code:implement`. Wave 1, no dependencies.

## Inputs

- The discussion, `plans/discussions/ds-ftk574w4tc-any-agent-row-and-planner-claim/DISCUSSION.md`, §3 C5 and §4 D5.
- `packages/agent-context-engine/rust/src/check.rs` lines 137-275: `NearestHit`, `SearchUnavailable`, the
  `NearestRules` port, `check_nearest` (refuse at the pack profile's `audit.implicit.min`, advise the top 3 at 0.84 or
  more, refuse `search-unavailable` when the search cannot run).
- `packages/agent-context-engine/rust/src/store.rs`: `RuleIndex::open` (line ~247), `RuleIndex::nearest` (line
  ~323, asks by note, maps pkm tree paths to ids through a `RuleFile` corpus), `read_corpus` and `scan`.
- `apps/fgos/src/wiring/context_engine.rs` and `apps/fgos/src/wiring/context_engine/**`: how the rule writer opens
  the index and implements the port.
- Owning tests: `packages/agent-context-engine/rust/tests/check.rs`, `tests/store.rs`.

## Files it may write

`packages/agent-context-engine/rust/src/store.rs`, `packages/agent-context-engine/rust/src/check.rs`,
`packages/agent-context-engine/rust/tests/**`, `apps/fgos/src/wiring/context_engine.rs`,
`apps/fgos/src/wiring/context_engine/**`.

## Steps

1. Read how the index names its corpus. Generalise `nearest` so the corpus is a list of `(id, tree path)` pairs, not
   only `RuleFile`; the rule writer passes its rule corpus through the same function (one door, no copy).
2. Find out whether the pkm index the rule writer opens can see `plans/backlog/`. If it can, use it. If it cannot,
   open the store over the backlog root through the same `open` with its own index directory under `.fgos/`, and
   write which one was chosen, and why, in `plans/261130-0940-any-agent-row-and-planner-claim/reports/`.
3. Expose one use case the row door calls: `nearest_rows(candidate_path, open_rows) ->
   Result<Vec<NearestHit>, SearchUnavailable>`, where `open_rows` are the rows whose status is not `done` or
   `dropped` (the portfolio vocabulary's closing statuses; D5 says "withdrawn", which this vocabulary spells
   `dropped`). It asks by note (the candidate is written at its final path before the call), never by text: a text
   query is rescored and the threshold would not mean the same thing.
4. Return the refusal threshold and the advise threshold from the same profile values the rule check reads; no new
   config key.
5. Extend the owning tests: a near row above the threshold is returned first; a `done` or `dropped` row is never
   returned; the search being unavailable returns `SearchUnavailable` with its reason; the rule check still passes
   its existing cases unchanged.

## Verify

`cargo test -p fgos-agent-context-engine` and `cargo test -p fgos --test context_engine` (or the owning test the
rule writer already has in `apps/fgos/tests/`) pass.

## Rollback

Revert the merge commit; the rule writer returns to its rule-only corpus.
