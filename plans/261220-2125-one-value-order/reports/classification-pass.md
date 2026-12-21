# Classification pass on the real open rows (phase 07, criterion 8)

## What ran

`fgos backlog classify --backfill` ran on this machine from 13:41 to 15:40 on 2026-12-21, as the secretary persona, against the activated release. It asked the decide component once per row and kind (`row-mission`, `row-tier`, `row-effort-risk`) and wrote each sure answer through `backlog set` with source `decide`. The pass stopped at 15:40 because many calls ended in `lock-busy` on `work-item-record` (10 s wait) while other sessions wrote to the record. It was not re-run (owner answer A, 2026-12-21).

## Measured share of open rows (about 532 open rows)

| Fact | Rows with the fact | Share | Threshold 80% |
|---|---|---|---|
| mission | 439 | about 82% | reached |
| tier | 245 | about 46% | not reached |
| effort | 13 | about 2% | not reached |
| risk | 13 | about 2% | not reached |

The verb's own `coverage` answer divides by all 1598 rows of the record, closed rows included, so its `of` is not the open-row denominator. The shares above divide the held counts by the open-row count read at 15:45. A dry run at 16:40 still lists 519 open rows lacking at least one fact.

## What this means for the order

A judged criterion under 80% is switched off in the order (plan decision (c)), so only mission is on. Tier, effort and risk stay unknown for most rows and the order treats them as unknown, not as zero. Nothing is lowered: the threshold is unchanged.

## Not measured

The quality sample (a hand check of a sample of written answers against the row text) was not done. The mission answers are therefore counted but not audited.

## Named debt

One backlog row carries the remainder: finish the pass for tier and effort/risk, avoiding `lock-busy` (retry or hold no lock across the model call), then re-measure against the threshold and sample answers for quality.
