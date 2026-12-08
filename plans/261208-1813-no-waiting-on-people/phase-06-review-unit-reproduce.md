# Phase 6: Review unit: reproduce the real refusals

Row p-k264v7n6an (first step). Criterion 5. Read-only: the only file written is the report.

## Inputs

- `core/watcher/briefs/periodic-review.md`, `core/watcher/definitions/review-due.query.json`,
  `packages/supervision/rust/src/watcher.rs` (`StartReview`, the review port, the claim publish step),
  `apps/fgos/src/wiring/supervision.rs` (review start adapter), `apps/fgos/src/routing.rs` (`worker_door`),
  `packages/run-supervisor/rust/src/head_client.rs`, `packages/event-store/rust/src/layout.rs`,
  `docs/platform/supervision/spec.md` (section 1.2, "Periodic review"), `docs/platform/agent-confinement/spec.md`.
- The backlog row's three notes (the socket, the claude "requires approval" refusals, the missing trust entry),
  plan `261205-1653-stabilize-unit-runs-release-and-heads` (done) and backlog p-ate7pcs23w, p-vxklimatrs: what they
  delivered for the composed home.
- Run records of the review runs named in the row (`fgos request result`/`workflow records --json`, read only).

## Footprint

`plans/261208-1813-no-waiting-on-people/reports/review-unit-refusals.md` only.

## Steps

1. For each executor in the review pool (gemini-class, deepseek-class, claude fallback) read its last run's stderr and
   settled claim (read-only) and list the exact refusal of each of: `supervisor plans`, `supervisor queue`,
   `supervisor raise`, `events status`, `events export`. Reproduce the no-socket and read-only-mount cases in a unit
   test harness where the repository has one (confined run under `apps/fgos/tests` or the event-store tests); do not
   start a live review.
2. Separate causes: (a) no request socket for a unit (`worker_door` routes to a window frame that needs one);
   (b) `event-append.lock` opened writable by read verbs; (c) the claude home has no `hasTrustDialogAccepted` entry
   so every fgos read verb is "requires approval" (name the code that composes the home and whether another plan owns
   it); (d) anything else.
3. Measure the two candidate delivery routes of plan.md ("Decisions taken in planning"): the watcher raises findings
   from the claim, versus a read-only table row on a unit socket. Record the cost of each (files touched, new
   surface, test count) and pick one; the default is the watcher.
4. List the files phase 7 needs beyond its footprint (for a widen).

## Verify

The report holds a refusal table (verb x executor), the cause list, the chosen route and the widen list.

## Rollback

Delete the report.
