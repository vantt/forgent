# Phase 4: The contract check reads acked questions and catches done sources

Scope change (owner q-jtbidjexpx A, relayed by the supervisor 2026-12-04): step 1 (`p-hzs2roh4y3`, the acked-question read) is landed by the tier-9 lead (`261204-0915`); skip it here. Steps 2-4 stay.

Capability: `code:implement`. Wave 1. Rows: `p-hzs2roh4y3`, `p-tr2u3bdlce` (part 2); checks `p-pijh7txeft` and
`p-qvgaqip4tj` for a close as stale.

## Inputs

- `plan.md` Outcome 4, criterion 5; the rows (Done when).
- `scripts/plan-contract-check.mjs` near 262-290 (the `--acked` read the host does not accept; the failure is
  swallowed), near 511-516 (the overlap warning), the `source` reader.
- The host question read: `fgos questions` verbs (`apps/fgos/src/routing.rs` near 1869 has no `--acked`); the row
  allows `--all` filtered by state.
- Test: `test/scripts/plan-contract-check.test.mjs`.

## Files it may write

`scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`, and its report.

## Steps

1. Read answered and acked questions through a call the host accepts (`--all`, filtered by state); report a failed
   read instead of swallowing it. Test: an acked question counts as answered; a failed read is reported.
2. Flag, by name, a `ready` plan whose `source` cites a backlog row that is `done`. Test it.
3. Check whether p-pijh7txeft and p-qvgaqip4tj still give a wrong warning; record "stale, closed" or fix the warning in
   the same function if it is one line.
4. Add no new host flag and no new file.

## Verify

`node --test test/scripts/plan-contract-check.test.mjs`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
