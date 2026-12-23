# Baseline: git-timeout on worktree create and land (row p-szbeke5db4)

Superseded in part: land timeouts did occur after this was written, and their cause is named in `lead-261222-1905-git-timeout-closing.md`.

Measured on host `fg-server`, 24 cores, on 2026-12-22, before any code change of this plan.

## Worktree create

`time fgos worktree create <path> --branch 261222-1329-fast-p-szbeke5db4/plan --base 7d6ad803f0` (provisioned, no other
`fgos land` process running): 3.6 s wall. Load average before and after: 3.95, 6.18, 5.58. The Git deadline it used to
pass is 30 s for one Git command. The checkout is this plan's own worktree, so it was not removed after the measurement.

## Git journal

`fgos git status` (4.2 s wall, load 4.4): 22,272 ledger entries, 1,188 retained chains, 7,914,155 retained bytes, two
pending operations left by other writers. The "~124k entries" figure of the row is not what the journal holds now.

## Land, from the records of this machine

Source: the `fgos.land.attempt` and `fgos.land.refusal` records under `.fgos/observe/records`, split at the commit time of
8cbcd567ea (2026-12-18 12:21 UTC). The split is the commit time, not the time a release carrying it was activated.

| Period | Attempts | Landed | Ended `git-timeout` |
|---|---|---|---|
| up to 8cbcd567ea | 171 | 64 | 9 |
| after it, to 2026-12-22 06:29 UTC | 103 | 80 | 0 |

- Landed attempts after the split: shortest 6.4 s, median 34.7 s, 90th percentile 634 s, longest 2,132 s. These are whole
  attempts; the records do not split out the sync, so they do not prove the sync time.
- The records carry no load figure, so they do not show whether any attempt ran at load 50 or more.
- No `git-timeout` friction is recorded on this machine after 2026-12-18 05:47 UTC.

## Causes

- Worktree create: the walk of the whole ignored tree during provisioning, fixed by 8483a13386.
- Land: no `git-timeout` has occurred since 8cbcd567ea, so the timed-out command of the old failures was never named by
  the new record. The likely cause is the number of Git processes the catch-up started per linked worktree, cut by plan
  `261218-1529-land-git-timeout-traced-and-named`; that is an inference, not a proof.
- The row's "journal-scan" is a real step: `free_retained_candidates` in `packages/land/rust/src/land.rs` times it through
  `free_retained_land_chains`. It runs after the land has settled, so it can lengthen a land but cannot cause the
  "fast-forward main: git-timeout" the row quotes.

## Still open

- Item 3 of the row (a timeout refusal says what state it left): no code written yet.
- The time of the sync in a real land: read from the next land's ticket.
