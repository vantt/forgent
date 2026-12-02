# Phase 5: Integrate, set the cap, close the rows

Parked: criterion 6 waits on the owner answer to q-lmtooxdrgl (fgos config set supervisor.maxLeads 2, run by the supervisor); criterion 7 waits on a green `fgos release check` of main, red only on /tmp/r storage (supervisor event eb4862ed4c68da0a); lifts: q-lmtooxdrgl and supervisor

Capability: `code:test`. Wave 2, after phases 1-4.

## Inputs

- The four phase branches and their reports; `plan.md` criteria 1-7; the source rows, including
  `p-copmhjykio` and `p-sflqb47hog`.

## Files it may write

`plans/261202-1740-ops-blockers-the-five-faults-that-stall-the-machine/reports/**`,
`changelog.d/261202-1740-ops-blockers.md`, and the row files named in the plan's footprint (status only).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. Write the changelog fragment: gates that run out of memory fail alone; leftover test directories and tickets are
   reaped; the cap counts running plans; a run commits pre-existing dirt inside its writes.
3. The lead runs `fgos release check --worktree <integration worktree>`.
4. Ask the supervisor for the host step `fgos config set supervisor.maxLeads 2 --reason "..."` (the plan's Host
   steps), and check criterion 6 with `fgos config show supervisor.maxLeads`.
5. Set each source row to `done` with its commit, or leave it open with a named reason.
6. Walk criteria 1-7 and record the command run and its result for each.

## Verify

The gate passes on the integrated tree; the report lists every criterion and row with its evidence.

## Rollback

Revert the row-status commit if needed; the config value is reversed as in the plan's Split section.
