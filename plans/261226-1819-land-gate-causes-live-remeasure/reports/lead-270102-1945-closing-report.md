# Closing report: the live re-measure of the land-gate failure causes

The second measurement is written: `plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md`. It was taken
on fg-server on 2027-01-02 and covers 92 verify records since the fixes landed. No product code changed.

| Condition of row p-ro7m75gfcx | Baseline | Now | Answer |
|---|---|---|---|
| red at tests | 5 of 8 (62%) | 46 of 92 (50%) | not below (the share is lower, the count is not) |
| `test-flake-under-load` | 2 | 4, or 10 with load-related frictions under other names | not below |
| `verify-addon-digest-race` | 1 | 0 | below the baseline |

The row closes on the second half of its Done when: the report names what is left and why.

## Criteria

1. Met: the whole output of both machines is in the report, byte for byte, beside the baseline.
2. Met: all 46 red records have a class: 39 fail alone too, 7 cannot be classified. 2 verifies were green only because
   the failing tests passed alone.
3. Met: none of the three fixed causes was seen in the 22 logs kept.
4. Met: the three conditions are answered, and what is left is named with its backlog row. Where no row exists, the
   report says that one was asked of the secretary.

## What is not proven

- Only 6 of the 46 red records kept a log, so the other 40 could not be searched. The zero counts do not prove that the
  fixes hold everywhere.
- The two periods differ in length (about 15 days now), so the friction counts do not show a worse rate.

## What is left

- `test/git/e2e-consumer-noncoding.test.mjs` was red in 24 of the 46 records, more than any other test. Row
  `p-bmpwpehwtl` owns a failure of that file; it is open.
- Groups with no backlog row were mailed to `head:secretary-miu` on 2027-01-02. The plan does not wait for the answer.

## How it ran

- One worker wrote the report and one reviewer read it: pass, with one P2 finding (a target red in two records was
  missing). The lead fixed it in the report and sent that fix to a separate review.
- `fgos workflow gate` refused the phase's case (`entry-milestone-unmet`, `child-verified`): a lead's run cannot carry
  `--verify`, so the case holds no receipt for the phase. The proof before the land is `fgos coding verify`.
- No debt and no live-proof criterion. Split: one land, as planned.
