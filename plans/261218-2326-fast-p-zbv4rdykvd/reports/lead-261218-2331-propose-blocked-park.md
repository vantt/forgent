# Phase 1 parked: the workflow case cannot be opened

Lead report, 2026-12-18 23:31 (Asia/Saigon).

## What happened

Phase 1 is parked before any code was written. A lead's writing run needs a workflow case (otherwise it is refused
`lead-run-outside-case`), and opening that case fails: `fgos workflow propose --slices
plans/261218-2326-fast-p-zbv4rdykvd/slices.json --plan plans/261218-2326-fast-p-zbv4rdykvd/plan.md --worktree
<plan worktree> --branch 261218-2326-fast-p-zbv4rdykvd/plan` answers `host-output-unreadable` (exit 1), with `data.ok`
false. The relayed JSON is cut at about 1 KB inside `slices[0]`, so the refusal codes cannot be read. Minimal probes
(one slice writing an existing plan-directory file with verify `true`, with and without `--worktree`/`--branch`) are
refused the same way, so the cause is plan- or guide-level, not the write paths. `fgos coding plan check` passes.
This is open row `p-a3pwwllx27` (P1), friction class `workflow-propose-output-truncated`.

## Done so far

- Footprint widened once (ticket `c-21584-1797611362717`, pending until the next checkpoint):
  `test/cli/dispatch-operability.test.mjs`, `test/event-store/canonical-vectors.test.mjs`,
  `test/rust-host/verb-parity.test.mjs`, `test/suite-baseline.json`, `test/event-store/index.js`.
- Plan worktree created: `/home/vantt/projects/forgent-worktrees/261218-2326-fast-p-zbv4rdykvd-plan` on
  `261218-2326-fast-p-zbv4rdykvd/plan`, no commits yet.
- Slice list written: `plans/261218-2326-fast-p-zbv4rdykvd/slices.json`.

## Side-by-side read (the row's precondition), all three deletable

| Node file | Asserts | Rust owner | Not asserted by Rust |
|---|---|---|---|
| `test/cli/dispatch-operability.test.mjs` | the `dispatch` manifest entry has `touchesState: true` and `externalEffect: true` | `apps/fgos/src/help.rs` `the_whole_list_names_every_live_verb_with_its_effect_label` (dispatch line ends `[write+external]`) together with `effect_labels_cover_the_four_cases` (only `(true, true)` maps to `write+external`) | nothing |
| `test/event-store/canonical-vectors.test.mjs` | every vector in `packages/canonical-json/contracts/vectors/canonical.v1.json` (with the `rawInput` rule) canonicalises to its expected text | `packages/canonical-json/rust/src/lib.rs` `tests::shared_vectors` (same file, same `rawInput` rule, also checks `canonical_line`) | the call through the JavaScript addon `scripts/lib/native-door.mjs` (addon wiring, out of scope per the row) |
| `test/rust-host/verb-parity.test.mjs` | nothing: `test/rust-host/parity-cases/` does not exist, so it registers no test | behaviour gone | nothing; the loader in `test/rust-host/harness.mjs` stays, `harness.test.mjs` owns it |

The change beyond the three deletions: drop `import './canonical-vectors.test.mjs';` from `test/event-store/index.js` and
the three rows from `test/suite-baseline.json`. No other file names the three tests.

## What lifts it

The propose relay passes the refusal (row `p-a3pwwllx27`), or the supervisor opens the case or runs the one-unit change
as its urgent chore. Then the slice in `slices.json` runs as written, followed by review, `fgos coding verify --base
main`, and `fgos land 261218-2326-fast-p-zbv4rdykvd/plan`.
