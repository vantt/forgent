# Phase 11: Integrate, gate, close the rows

Capability: `code:test`. Wave 4, after phases 1-10.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-12; the 17 source rows under `plans/backlog/`.

## Files it may write

`plans/261203-0930-tier-3-event-store-observe-session-host-protocol/reports/**` and the row files in this phase's
footprint (status and closing commit).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the plan's host step).
3. Walk criteria 1-12 and record the command run and its result for each. Criterion 7's live proofs are named debt
   where the machine did not offer them, with what blocked each.
4. Set each source row `done` with its commit, or leave it open with a named reason. `p-lbjm77jek7` stays open for
   its launcher-ring part, pointing to `p-kkkgpg6dzc`; `p-s3wbwcczts` closes only with its live pass.
5. Write the closing report: what each row became; the items handed on (p-3sy6timboa's design gap to the secretary;
   the owner picks p-7voq66pfrn, p-ufv3u65p3s, p-6ock5utzfd, p-a6uqmeqbvs, p-opi2umm5iy, p-wyxefmikmt,
   p-mqxnwwhnf4 with reason and benefit; p-hmgeirtvfb waiting on a banner capture); and the tier checked against the
   discussion's §6 "stable and done" list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass
condition: criterion 12.

## Rollback

Revert the integration merges in reverse wave order; row status edits revert with them.
