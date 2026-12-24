---
id: p-djw435fsb4
title: The Git journal ledger grows without a cleanup pass, so fgos git status and every whole-journal read take over 40 minutes
status: done
statusC: done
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

Planner input, 2026-12-24: discovery judged this row clear twice (case wf-run-1798072853064-fa5e7f1f, unit runs unit-run-1798072855065-84b8c90f and unit-run-1798073221165-63719e19 on fg-server2), but neither result was recorded, because the value-facts line said risk=medium while the rigor was high (row p-vyyysk5zw4). What both runs found, to be checked by the planner:

- The first reading of the cause holds in the code: `compact_git_journal_when_crowded` (packages/git/rust/src/incidents.rs:767) makes a pass due only when the retained operation directory holds more than 256 entries, and `retained_entry_count` (wal.rs:3928) never looks at the ledger. A large or over-age ledger must make a pass due by itself.
- Reuse `compact_git_journal`, `archive_old_ledger` and `ledger_archive_age`; add no second cleanup mechanism, and never run a pass inside a land.
- The sweep step now runs from the keeper run, a scheduler job switched by `watcher.enabled`, so it needs no supervisor session.
- Not measured yet: the ledger's entry count and age spread on fg-server, and whether the sweep ran there since 2026-12-14 08:19. That is the plan's first step, and it must run on fg-server.
- Check that the shared 20 s pass budget, spent first on chain compaction, cannot starve ledger archiving.
- "Answers in seconds under load on fg-server" can only be proven on the activated release.

Overlap: draft plan 261224-0717-git-journal-drains-finished-transfers (row p-fkbm6ao62y, waiting for the owner on q-irwx5pquiw) also changes wal.rs, tests/incidents.rs and docs/platform/git/spec.md. Related: p-5tprbf4be4 (`fgos git status` under 10 s after compaction).
