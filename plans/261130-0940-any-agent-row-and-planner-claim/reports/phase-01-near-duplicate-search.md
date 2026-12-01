# Phase 1 report: near-duplicate search over backlog rows

## Which index

The rule index cannot see `plans/backlog/`: its profile (`packages/agent-context-engine/pkm/profile.yaml`) includes only
the three rule roots, and search scope is `SearchScope::Profile`. So the rows get their own store, opened through the same
`RuleIndex::open`, with its own folder (`RowSearchPaths.dir`; the row door should pass `.fgos/runtime/context-engine/rows/`).
The profile and a small `backlog.yaml` pack are generated into that folder by `nearest_rows`, so no shipped file was added
(that would be outside the phase's write scope). The generated profile copies `audit.implicit.min` from the rule profile.

## What changed

- `store.rs`: `RuleIndex::nearest` takes a `(id, tree path)` corpus instead of `RuleFile`s; the rule check passes its rule
  corpus through it. New `nearest_rows(paths, candidate_path, open_rows)` (asks by note, best first, closed rows are never
  listed so never returned), `row_thresholds` (refuse = profile `audit.implicit.min`, advise = `ADVISORY_MIN`), `RowSearchPaths`.
- `check.rs`: unchanged; `NearestHit` and `SearchUnavailable` are reused.
- `apps/fgos/src/wiring/context_engine.rs`: unchanged (it goes through `check_repository`).
- Tests in `tests/store.rs`: near open row first above threshold, done/dropped never returned, unavailable search carries its reason.

## Caller contract for the row door

Filter rows with status not `done`/`dropped` into `(id, "plans/backlog/<file>.md")`, write the candidate at its final
path, call `nearest_rows`, refuse at `>= refuse`, advise the top 3 at `>= advise`.

## Verify

- `cargo test -p fgos-agent-context-engine --features store`: all pass (store: 27 passed, 2 new).
- `cargo test -p fgos --test context_engine`: 5 passed.

## Review fixes

- `RuleIndex::nearest` takes a `limit`. The rule path passes `NEAREST_LIMIT` (unchanged); `nearest_rows` passes `NO_LIMIT`, because closed rows are indexed under `plans/backlog/**` and pkm cuts to the limit before the corpus filter, so closed near rows could hide an open one. One search function, no copy.
- Test `closed_rows_nearer_than_an_open_row_never_hide_it_however_many_there_are`: 20 closed rows identical to the candidate plus one open near row; the open row is returned.
- Test rows now carry the real backlog frontmatter (id, title, status, priority, area, created); the search tests prove they are indexed and found.
- `write_row_profile` writes through `write_replacing` (temp file beside the target, then rename). No atomic-write helper exists in a crate this one may depend on (`observe` and `execution` keep private ones), so a small local one was added.
- Dropped the redundant sort after `nearest`; wrapped the `nearest` doc comment.
- Verify: `cargo test -p fgos-agent-context-engine --features store` all pass (store: 28); `cargo test -p fgos --test context_engine` 5 passed (a first run overlapping a cold build showed 2 failures; the rerun passed with no change).
