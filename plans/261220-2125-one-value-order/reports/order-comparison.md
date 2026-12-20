# Order comparison on the real backlog (criterion 12)

Measured 2026-12-21 on the release activated at 2026-12-20T17:35Z (digest 83bdeb78ff8e, main 36f474d32f), the real store.

## What was compared

- New: `fgos backlog query order --json` (owner lens): 530 open rows.
- Old: the row order of `plans/backlog.md` before phase 05 (commit b1d8f8a5ea^, priority then created): 474 open rows. 469 rows are in both.

## Result

- Only 1 of the new top 20 was in the old top 20. The order moved because the old one ranked by P1-P3 and age, and the new one ranks flow blockers and goal-less slot first.
- Biggest moves up: p-y6kt3hpykj (old 439, new 5), p-stne6udwdg (473 to 65), p-3y4wu5fmbw (467 to 61). Biggest moves down: p-xq3shspjlt (74 to 526), p-uwktdgeseo (73 to 522).
- Buckets of the 530 rows: 2 flow-blocker, 1 goal-less-slot, 527 tail.

## Share of open rows each criterion reaches

| Criterion | Rows with it | Share |
|---|---|---|
| goal | 0 | 0% |
| mission | 0 | 0% |
| tier | 0 | 0% |
| Done-when facet | 0 | 0% |
| effort / risk | 0 | 0% |
| unblocks | 5 | 1% |
| open questions | 30 | 6% |
| friction | 62 | 12% |

## Finding

The order is correct but thin: on today's data it is decided by flow blockers, unblocks, questions, friction and age, because no row carries a mission, tier, effort, risk or Done-when facet and no row has a goal. The owner lens only becomes the owner's value order after the classification pass of phase 07 (criterion 8, row p-ufct7fpugf) writes those facts. Until then every reason line reads `mission off (0%) · tier off (0%) · effort-risk off (0%)`, which tells the reader so.
