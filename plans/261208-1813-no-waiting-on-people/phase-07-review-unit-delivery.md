# Phase 7: Review unit delivers findings; read-only verbs under read-only confinement

Row p-k264v7n6an. Criterion 5. Depends on phases 5 (M1 released) and 6 (the refusal report).

## Inputs

- `reports/review-unit-refusals.md` (phase 6): causes, chosen route, widen list. Build only the chosen route.
- Files named in phase 6's inputs; `core/instructions/untrusted-input.md` (finding text is untrusted data).

## Footprint

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`, `apps/fgos/src/routing.rs`,
`apps/fgos/src/wiring/supervision.rs`, `packages/event-store/rust/src/layout.rs`, `packages/event-store/rust/tests/**`,
`core/watcher/briefs/periodic-review.md`, `docs/platform/event-store/spec.md`,
`changelog.d/261208-1813-no-waiting-review-unit.md`. Anything else phase 6 lists is widened first with
`fgos supervisor widen 261208-1813-no-waiting-on-people --phase 7 --path <path> --criterion 5`.

## Steps

1. Impact analysis on `worker_door`, the review port and the read path of the event store; `rg` cross-check.
2. Tests first:
   - a review claim that lists findings gets each raised once on the supervision queue (deduplicated by id, capped,
     text carried as data into the `reason`, never run); an undeliverable finding settles the unit `blocked` and the
     watcher records it (watcher test);
   - `events status` and `events export` run when the event store sits on a read-only mount (no append lock taken for
     a read), and a concurrent append during a read leaves a consistent read (event-store test);
   - a confined unit's `supervisor plans` and `supervisor queue` answer through the read route chosen in phase 6.
3. Implement the chosen route in the one place: if the watcher raises, extend the review claim handling in
   `watcher.rs` (the unit still holds no write grant); if a unit socket row, add the read-only rows to the existing
   table through a phase-3-style edit and say so in the report. If phase 6 found the claude trust gap unowned, fix it
   in the code that composes the home, with its own test, and say where.
4. Rewrite the brief to match: the unit lists findings in its claim, or raises with the route that exists; the rest of
   its text stays.
5. Changelog fragment.

## Verify

`cargo test -p fgos-supervision --test watcher`, `cargo test -p fgos-event-store`, `cargo test -p fgos --test
supervision_verbs`. Pass: the three tests of step 2 pass; the read-only-mount test fails against the old lock path.

## Rollback

`git revert`; the review stays blind as today. Overlap on `supervision.rs` is met at land.
