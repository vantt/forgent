# Phase 10: Integrate, gate, close the rows

Capability: `code:test`. Wave 5, after phases 1-9.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-11; the 11 source rows under `plans/backlog/`.

## Files it may write

`plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/reports/**` and the row files in this phase's footprint
(status and closing commit).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the plan's host step).
3. Walk criteria 1-11 and record the command run and its result for each. Criterion 7's live proof is named debt
   where the machine did not offer a pi or omp head, with what blocked it.
4. Set each source row `done` with its commit, or leave it open with a named reason.
5. Write the closing report: what each row became; the items handed on (p-gfdhojihyf to the secretary as an owner
   pick, with the exact `land` gate, its reason and benefit; p-whvn2fgyep's measurement to `261117-0831`); and the
   tier checked against the discussion's §6 "stable and done" list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass
condition: criterion 11.

## Rollback

Revert the integration merges in reverse wave order; row status edits revert with them.
