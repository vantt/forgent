# Phase 8: Integrate, gate, close the rows

Capability: `code:test`. Wave 2, after phases 1-7.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-10; the 11 source rows under `plans/backlog/`.

## Files it may write

`plans/261203-1922-tiers-0-3-late-rows/reports/**` and the row files in this phase's footprint (status and closing
commit).

## Steps

1. Merge the phase branches into one integration worktree.
2. The lead runs `fgos release check --worktree <integration worktree>` (the plan's host step).
3. Walk criteria 1-10 and record the command run and its result for each. Criterion 4 is read from the first
   GitHub runs after land (`gh run list --workflow process-containment.yml` and `holder-lock-cross-platform.yml`);
   a new cause becomes a row.
4. Set each source row `done` with its commit, or leave it open with a named reason. p-ban7xykmtf and p-ychq22hffn
   stay open as owner items.
5. Write the closing report: what each row became, and the two owner items for the secretary (the forge probe with
   the owner's credentials; the platform scope of §23.2, or narrowing the spec).

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass
condition: criterion 10.

## Rollback

Revert the integration merges; row status edits revert with them.
