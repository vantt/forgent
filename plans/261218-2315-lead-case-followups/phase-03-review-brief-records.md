# Phase 3: Review brief reads the records port

Row `p-nn3g6o2jiq`. Wave 1.

## Inputs
- `core/watcher/briefs/periodic-review.md` (reads keeper decisions from `fgos events`, plus `supervisor plans/queue` and `workflow records`).
- `apps/fgos/src/wiring/supervision.rs` `run_records` (each record with the keeper's newest decision, each source `read` or `source-unavailable`); `docs/platform/supervision/spec.md` (Scheduling records).
- `packages/supervision/rust/src/watcher.rs` (`REVIEW_BRIEF`, `review_run_args`: the Unit runs with `--capability review`, no write grant) and its tests.
- Prior art: `plans/261122-0056-orchestration-skeleton/phase-09-periodic-review.md`.

## Footprint
`core/watcher/briefs/periodic-review.md`

## Steps
1. Facts: the brief already names `fgos supervisor plans --json` and `fgos supervisor queue --json`, so the review Unit can read supervisor verbs. Confirm `supervisor records` is in the same read set (command route `supervisor.read`); if not, stop: criterion 5 applies (named debt, brief unchanged).
2. Replace the sentence that tells the reviewer to read `supervision.keeper-*` events through `fgos events` with `fgos supervisor records --json` (open records with the keeper's newest decision). Keep the "unreadable source is not an empty one" rule: records report `source-unavailable`.
3. Keep `fgos events` only where the brief needs a stream the records port does not carry (watcher tick lag, refused starts); say which, in one line.

## Verify
`rg "keeper-start" core/watcher/briefs/periodic-review.md` finds nothing; `cargo test -p fgos-supervision --test watcher`, `--test definitions`, plus `fgos coding test run --base <branch point>`.

## Rollback
Revert the commit.
