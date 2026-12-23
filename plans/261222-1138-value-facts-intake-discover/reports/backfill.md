# Phase 6: one-time backfill of mission and tier

Run by the secretary on fg-server, 2026-12-23, with the installed `fgos` (`choose`, `backlog set --fact-source decide`). Finished about 15:00 (+07).

## Counts

Rows listed: 572. Rows that lacked mission or tier and were asked: 386. The other 186 rows in the list lacked only effort or risk, or already held both.

| Fact | Asked | Written | Unsure | Refused |
| --- | --- | --- | --- | --- |
| mission | 176 | 147 | 29 | 0 |
| tier | 348 | 144 | 204 | 0 |

Other failures: none left unrecovered. Effort and risk were not asked.

## Coverage

As reported by `fgos backlog classify --dry-run --json` (`coverage`).

| Fact | Before | After |
| --- | --- | --- |
| mission | 440 of 1682 (26.2%) | 587 of 1712 (34.3%) |
| tier | 247 of 1682 (14.7%) | 391 of 1712 (22.8%) |

The total grew by 30 rows during the run.

## Where this differs from the phase file

- The script, progress file and id list are in the secretary session's scratchpad, not `.fgos/runtime/tmp/`, which that session cannot write.
- One `choose` call per fact: a call with two `--kind` flags answered only the last one.
- Rows were run one at a time with pauses, not in batches of 50, because the store answered `busy` to other readers.
- The verify line "lists only rows whose mission and tier the model left unsure" cannot be checked with the old verb: it still lists 573 rows, because it also counts missing effort and risk.

## Shares of the open rows (added by the lead)

The coverage above counts every item of the record, closed rows too (the verb counted them that way), so it says little about criterion 9, which is about open rows. The 572 listed rows were open and lacked at least one of the four facts. Counted on them:

| Fact | Before | After |
| --- | --- | --- |
| mission | 396 of 572 (69%) | 543 of 572 (95%) |
| tier | 224 of 572 (39%) | 368 of 572 (64%) |

Derived, not measured again: before is 572 minus the rows asked for that fact, after is 572 minus the rows left unsure. Open rows that already held all four facts were not listed, so the true shares are somewhat higher. Tier would reach 80% only if there were about 450 such rows; their number was not counted. Rows opened during the run are not in these figures.
