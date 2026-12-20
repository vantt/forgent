# Phase 02: The watcher names every error and paces a failed review

Rows: p-mxd3twqmkt (error rows carry no problem), p-pyzphtk4ru (review retried every tick), p-7km3tedgez (a refused
wake counted as woke-supervisor). Capability: `code:implement`.

## Inputs

- `packages/supervision/rust/src/watcher.rs`: the 24 `errors +=` sites and 10 `problems.push` sites (`rg -n
  "errors \+=|problems.push"`), `Outcome`, `run_action` (`Action::StartReview`, `in_flight`), the duplicate
  `review-due` branch, `Wake` / `WakeOutcome::Refused`, `State.review_started`, `Review::settled`.
- `apps/fgos/src/wiring/supervision.rs` (read only): `HostReview::in_flight_bound_sec`, `settled` (a blocked or
  failed claim is `Failed`), `tick_json` (`problems` reach `fgos.watcher.problem`).
- Row evidence: 290 error rows with empty `fgos.watcher.problem` (2026-12-09 to 12-11); 8 review starts in 9
  minutes on 2026-12-11.

## Footprint

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`,
`changelog.d/261220-1401-watcher-errors-named.md`.

## Steps

1. Every site that increments `errors` also pushes one problem `<source>: <code or error text>` (source: fetch,
   definitions, raise, wake, notify, stuck, review, ...). Prefer one small helper over 24 hand-written pushes.
2. A tick whose wake answered `Refused` is reported apart from `woke-supervisor` (an outcome or a problem
   `wake: refused`, whichever the tick's registered vocabulary admits; do not add an Observe attr).
3. A review that settled `Failed` records when it failed (in `State`); a duplicate `review-due` row starts a new
   review only once the review cadence has passed since that failure. Take the cadence from the `review-due`
   definition's own window or the existing in-flight bound, never a new config key.
4. Tests in `tests/watcher.rs`: (a) each failing port (fetch, definitions, raise, wake, notify) gives a problem with
   its source; (b) a refused wake is not counted as `woke-supervisor`; (c) a review that failed is not restarted on
   the next tick and is restarted after the cadence; (d) the existing in-flight test still passes.
5. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos-supervision --test watcher` pass; `fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
