---
id: p-djw435fsb4
title: The Git journal ledger grows without a cleanup pass, so fgos git status and every whole-journal read take over 40 minutes
status: proposed
priority: P2
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-wzjz@fg-server
---

# Why

Measured on fg-server, 2026-12-15 22:07 to 22:47 (+07): a read-only `fgos git status` ran 2,419 s without finishing and was stopped; it had made 753,933 read calls, one compacted ledger entry at a time (process in disk sleep, open file always a `remote-*` entry of the compacted ledger), while plain `git status` on the same checkout took 0.04 s. The last housekeeping pass stamp (`.fgos/runtime/git-housekeeping.stamp`) was 2026-12-14 08:19, about 38 hours earlier. The 2026-12-13 decision archives `remote-*` receipts after 6 hours, but only inside the sweep's pass, and that pass is triggered by one figure alone: more than 256 operation directories (`compact_git_journal_when_crowded`, `HOUSEKEEPING_ABOVE_CHAINS`). The spec records 4,158 to 5,672 new receipts a day. Reading of the cause, not yet proven: when retained chains stay at or below 256, or no supervision sweep runs on the machine, no pass runs and the ledger is never archived, however large it is. The entry count itself was not read (the read was stopped before it answered). This is separate from the land `git-timeout` of row p-szbeke5db4: admission reads retained chains only, never the ledger, so it does not explain that timeout.

# Done when

On a machine that fetches and pushes all day, the scanned ledger stays bounded without anyone running `fgos git compact`: old `remote-*` receipts leave it within a stated time of passing their 6 hour age, whether or not the operation directory is crowded and whether or not a supervisor session is alive. `fgos git status` on fg-server answers in seconds under load. The cause is measured first: the ledger entry count and age spread on fg-server, whether the sweep ran since 2026-12-14 08:19 and what it found, and which of the two readings (trigger blind to the ledger, or no sweep running) holds. A proof owns the rule that a large ledger alone makes a pass due.

# Notes

Prior art to reuse, not replace: `compact_git_journal` and `archive_old_ledger` (packages/git/rust/src/incidents.rs, wal.rs), the sweep step `sweep_journal` (apps/fgos/src/wiring/git_housekeeping.rs), the two-row age rule `ledger_archive_age`, and doctor's `git-operation-journal` row with its 100,000 entry capacity warning. Spec: docs/platform/git/spec.md section 10 (Compaction bullet) and the decision entries of 2026-12-11 and 2026-12-13. Whole-journal readers that open every ledger entry: `Wal::scan` behind `fgos git status`, recovery `list_pending`, the worktree prune, and `compacted_commits_of_checkout` (reads each entry twice) on the land path when local main is ahead of origin. Immediate relief by hand: `fgos git compact`, reversible with `--restore-archive`; not run in the session that opened this row. Also seen in that session and outside this row: 41 orphaned `bwrap git` children (parent 1, 3 to 104 hours old) were left on fg-server by Git callers that died; they were killed by hand.
