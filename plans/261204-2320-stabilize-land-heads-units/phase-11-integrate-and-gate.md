# Phase 11: Integrate, gate, close the rows

Capability: `code:test`. After phases 1-10.

## Files it may write

`plans/261204-2320-stabilize-land-heads-units/reports/**`, `changelog.d/**`, and the backlog row files in the plan's
footprint.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
2. One `changelog.d/` fragment: a land leaves the main checkout clean or says what it left; a session write that cannot
   publish leaves no modified file; dead land candidates are freed or named with the next verb; the land target has a
   size budget; macOS and Windows CI legs run after Linux without blocking.
3. Close each `source` row with its commit. p-owuhoifa2p: done when criterion 7's live part is recorded, else a Notes
   line naming the wait. p-jiiyn2oteu stays open on the owner's promotion rule, with its legs' failure rows named.
   p-siwamt2owf: done only if phase 10 took step 1. Correct p-vnqtytfaes's and p-6haw7lnd3t's Why where the scout found
   them stale.
4. Closing report: the debt-ok criteria recorded or named as waits; the owner list with reason and benefit (RUL104).

## Verify

The release check is green; `node scripts/plan-contract-check.mjs --plan plans/261204-2320-stabilize-land-heads-units`
passes.
