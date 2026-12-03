# Phase 5: Integrate, gate, close the rows

Capability: `code:test`. Wave 3, after phases 1-4.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-6; the 3 source rows under `plans/backlog/`.

## Files it may write

`plans/261204-0149-tier-6-workflow/reports/**` and the row files in this phase's footprint (status and closing
commit).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the plan's host step), and records the prune
   case's result from it (criterion 4).
3. Walk criteria 1-6 and record the command run and its result for each.
4. Set each source row `done` with its commit, or leave it open with a named reason (p-tgzw6xmsru names the remaining
   full-suite count as debt if any).
5. Write the closing report: what each row became; the owner list of `plan.md`'s Owner questions with reason and
   benefit; the cleanup items for the supervisor; and the tier checked against the discussion's §6 "stable and done"
   list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass
condition: criterion 6.

## Rollback

Revert the integration merges in reverse wave order; row status edits revert with them.
