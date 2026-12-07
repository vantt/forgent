# Phase 4: Integration

Status: ready. Capability: code:test. Criteria: 6, and the check of 1-4.

## Inputs
- Phase branches 1, 2, 3; `plan.md` acceptance criteria.

## Footprint
- `plans/261207-1357-branch-land-gates-outside-merge-slot/reports/**`

## Steps
1. Merge the phase branches in wave order into one integration worktree.
2. Run `npm test` and `cargo test --workspace`.
3. Check the spec text of phase 3 against the code of phase 2 (order, fallback, `slotHeldMs`).
4. Walk criteria 1-4 and 6 and name each one's proof (test name or file) in `reports/integration.md`; record
   criterion 5 as named debt with its measuring command (head tickets, verb `land`, branch lands delivered,
   p50 of `result.data.slotHeldMs`) and the earliest date it can be measured.
5. Run `fgos release check --worktree <path>` (host step).

## Verify
Step 2 green, `fgos release check` passes, `reports/integration.md` names a proof for every core criterion.

## Rollback
Nothing lands from this phase but reports; revert a failing phase's commits in reverse wave order.
