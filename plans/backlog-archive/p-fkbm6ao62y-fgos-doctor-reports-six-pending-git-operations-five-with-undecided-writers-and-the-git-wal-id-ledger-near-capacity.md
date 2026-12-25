---
id: p-fkbm6ao62y
title: fgos doctor reports six pending Git operations, five with undecided writers, and the Git WAL id ledger near capacity
status: done
statusC: done
priority: P2
area: git
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-o7kh@fg-server2
---

# Why

A periodic review on 2026-12-09 read fgos doctor --json (git-operation-journal, git-incidents): 6 pending Git operations, 5 with undecided writers, and the WAL id ledger at 116,989 entries (37,534 KiB, about 233 days left). Pending operations with undecided writers mean some Git writes were never settled; the ledger only grows despite p-yx3a7mmhz6.

# Done when

The git component's own verb reports and settles the pending operations (none undecided), and the ledger has a bound or archive path that keeps it under capacity.

Also, as `docs/platform/git/spec.md` states that `fgos git compact` compacts finished remote-transfer chains: finished transfer chains do not accumulate in the journal, proven by the owning git test.

# Notes

Supervision event 438d6cfc0f821659. Related: p-yx3a7mmhz6 (done), p-7y75kf54rh.

Measured 2026-12-24 00:14-00:20 on fg-server2: the first two points already hold (0 pending operations; 3,609 ledger entries, 278 days left; `git compact` and the supervision sweep archive them). What remains is the retained chains: 2,864 finished chains (17 MB), oldest 1 day, growing about 2 a minute; `fgos git compact` drained only 4. 17 of the 20 newest listed are RemoteFetch `finished transfer, pin not released`. Likely cause, not yet proven: `drains_by_housekeeping` (packages/git/rust/src/wal.rs) drains a transfer whose resource is under refs/fgos/ only at PinReleased, which these never seem to reach. Find why that condition exists (commit 4775f40977) before changing it.

Planner input, 2026-12-24: discovery judged this row clear three times (case wf-run-1798053831530-0c1d7f8b), but the results were not recorded because of a check on the value-facts line. The fast plan 261224-0020-fast-p-fkbm6ao62y was withdrawn only because its writing runs were spent. Reuse its work: branch `261224-0020-fast-p-fkbm6ao62y/plan`, tip `292f77d547`, worktree `/home/vantt/projects/forgent-worktrees/261224-0020-fast-p-fkbm6ao62y-plan` on fg-server2 (do not remove it). What is left (merge main, regenerate the mutation census, verify, land) is in `plans/261224-0020-fast-p-fkbm6ao62y/reports/lead-261224-0153-fast-lane-escalated.md`. Plan 261224-0022 has since landed changes to `docs/platform/git/spec.md`, so that file needs merging too.
