# Phase 4: Session read returns one pane

Row p-jeiiqpugwc. Criterion 4. Depends on phase 1 (same `apps/fgos/src/wiring/supervision.rs` and
`supervision_verbs.rs`).

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `read_session`, `session_of`, `pane_of`, `head_target`, `tail_of`.
- `apps/fgos/tests/supervision_verbs.rs` test `session_read_resolves_its_target_through_identity_before_it_reaches_the_terminal`
  (one scene, no terminal host: it proves no pane contents).
- `packages/terminal-control` (`read_recent`, the pane key) and `docs/platform/seat-binding/spec.md`,
  `docs/platform/terminal-control/` (where a seat's pane is allocated and how a key maps to a pane).
- Evidence: `plans/reports/supervisor-261208-0150-wake-drain.md` (line 7) and the backlog row's three sightings.
- `fgos identity resolve` on the lead role the row names (read-only) to see the key it maps to.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`changelog.d/261208-1813-no-waiting-session-read.md`. If the cause is seat placement, the seat code the finding names
is added with a widen before it is edited.

## Steps

1. Impact analysis on `read_session` and its callers (rotation executor, `session read` verb); `rg` cross-check.
2. Reproduce with two panes: a test that starts two panes under the terminal driver the test suite already uses
   (reuse an existing fake or real-driver harness; do not add one), writes distinct text to each, and reads one role.
   Expected: only that pane's text. Record the result.
3. If the read returns the other pane's text: fix the resolution (key to pane) in the one place it is wrong. If it
   returns only its own pane, the mixed screen came from a seat writing into another pane: find the writer (the seat
   placement that gave two roles one pane key, or a wake report written to the wrong pane) with a test that starts
   two seats and asserts the pane each writes to, fix its placement, and keep the two-pane read test as the proof.
4. Add the proof to `supervision_verbs.rs` (one behaviour: a role's read shows its own pane and not another's, named in
   plain words), skipping under the OS gate like its neighbours.
5. Changelog fragment.

## Verify

`cargo test -p fgos --test supervision_verbs session_read`. Pass: the two-pane test is green, and it fails when
the read is pointed at the other pane's key (checked once by hand).

## Rollback

`git revert` the commit; reads behave as before. Overlap on `supervision.rs` with `261208-1033` and
`261208-1153-land-gate-blockers-group1` is met at land.
