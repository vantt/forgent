# Phase 12: Integrate

Parked: npm test red on main b049745eb0 (gate c-510487-1796211638524, cargo green): 3 failures from tier-0 commits (scoped-commit compaction git-wal-corrupt; mailbox-live-confined fixture artifactDigest), fixed by its phase 9 fix unit; the 4th is known backlog p-3rynn6ad5a. None in this plan's files. Rerun the gate after that fix lands; lifts: plans/261202-0538-tier-0-process-and-shared-leaves-one-door

Capability: `code:test`. Wave 3, after phases 10 and 8.

## Inputs

- The two phase branches; `plan.md` criteria 1-4.

## Files it may write

`plans/261201-1206-component-authority-decision-kinds-and-rendered-prose/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. Record each criterion with its command and result in a closing report.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
