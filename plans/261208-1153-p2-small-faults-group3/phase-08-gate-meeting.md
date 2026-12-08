# Phase 8: Two release gates meeting: measured

Parked: waits for p-oltzcvhioi (release run and lead check share one gate seat) to land and its release to be activated on the machine; lifts: lead:SUPERVISOR

Row: p-gjurdvd6a7. Capability: `code:review` (measurement only). Criterion 8 (debt-ok). Owning proof: the report.

## Inputs
- `plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/reports/lead-261201-1509-closing-report.md`
  "Named debt" (the old-host figures: gate `npm test` 753 s and 780 s, cold per-checkout build about 2 m 20 s, root disk
  85 % to 77 % to 88 %).
- Commit `67539ec413` (gate lane, shared Cargo build directory, reaper; an ancestor of main) and the commit that lands
  p-oltzcvhioi (read its row, `plans/backlog/p-oltzcvhioi-*.md`, to name it).
- The cold figure of 1435 s in p-ibbgkehpsx.
- `fgos release check --help` (the verb and its `gate-lane-busy` refusal).

## Footprint
`plans/261208-1153-p2-small-faults-group3/reports/gate-meeting.md`.

## Steps
1. Precondition check, read only: `git merge-base --is-ancestor <p-oltzcvhioi landing commit> origin/main`, and the
   activated release's digest was built from a tree that contains both it and `67539ec413`
   (`fgos doctor` check `active-release-matches-checkout`, or the release manifest). If either fails, stop, leave the
   phase parked, and say so. The lead withdraws this phase at close if it is still parked (phase 9).
2. Ask the supervisor to start two `fgos release check --worktree <path>` runs together on one machine on two clean
   worktrees of the same tip (host step: coordination-help; this is a supervisor-held, machine-wide act, never two
   workers racing). Record start times, which one waited or refused `gate-lane-busy`, and the wait.
3. Record that both runs built into the same shared Cargo build directory (its path and size before and after) and
   that no check checkout is left after both exit (`git worktree list`, `ls` of the check root).
4. Record the warm `npm test` time of the gate that ran, next to the cold 1435 s, with root disk before and after.
5. Write the report with the figures and the load context. No fix is proposed unless a figure breaks the row's
   statement, and then only as a follow-up row.

## Verify
The report states the four observations of the row's "Done when" with a figure or an observed fact each. Pass: each is
present, or the phase is withdrawn with the precondition named.

## Rollback
Delete the report; remove the two measurement worktrees through `fgos worktree remove`.
