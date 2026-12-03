# Phase 9: Integrate, gate, close the rows

Capability: `code:test`. Wave 4, after phases 1-8.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-9; the 21 source rows under `plans/backlog/`.

## Files it may write

`plans/261204-0028-tier-5-execution-seat-binding-executor-model/reports/**` and the row files in this phase's
footprint (status and closing commit).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the plan's host step).
3. Walk criteria 1-9 and record the command run and its result for each.
4. Set each source row `done` with its commit, or leave it open with a named reason. p-kqs6fjalvh and p-gwjjyeb32l
   close with the evidence in `plan.md`'s Scope; p-mxscp3uijh closes with its re-scope; p-vub24ygqlv closes on the
   named-limit branch of its Done when, with the agy meter noted as needing an agy run record.
5. Write the closing report: what each row became; the owner list of `plan.md`'s Owner questions with reason and
   benefit; the live items for the supervisor (p-ate7pcs23w, p-1837c4c7, p-ufgicxjfij, p-v2x355vbgr, p-fgi5l7xhzn,
   p-4bkfiw7d3j, p-d2dc4f2e); p-z5swnbvzm2 for the next late-rows plan; the agent-confinement rows for plan
   `261124-1853`; and the tier checked against the discussion's §6 "stable and done" list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass
condition: criterion 9.

## Rollback

Revert the integration merges in reverse wave order; row status edits revert with them.
