---
id: p-2pv5c5o25g
title: The gate reaper leaves some dead release tickets running and reaps only under the main checkout
status: done
priority: P2
area: run-supervisor
created: 2026-12-01
createdBy: supervisor:fgos-q7p5@fg-server2
---

# Why

The recheck review of plan 261201-1157 phase 3 (a56e540114..ce3cebf30b) found four non-blocking gaps: two tickets matching one checkout with a dead runner are never settled, only reported ambiguous (packages/run-supervisor/rust/src head_request.rs near 2451); a running release ticket with no runner field or an unknown verdict is skipped without being named in the reap result; fgos git recover reaps only under the main checkout, so tickets and checkouts of a head whose cwd is a linked worktree are cleaned only by that head's next gate start; recover takes no gate seat and can race a gate-start reaper (the loser logs a reap error, nothing is lost). Evidence: the plan's closing report, section Review findings carried as follow-ups.

# Done when

Every running release ticket whose runner is dead is either settled or named in the reap result, fgos git recover also reaps under linked worktrees of the project, and recover and a gate-start reaper no longer race over one checkout; each case has its owning proof.

# Notes

Follow-up of plan 261201-1157. Also an idea the owner may choose: fgos release check could name the failing tests in its ticket result instead of only argv and exit (two red gates of that plan cost a rerun because the lead had to know to read the sibling .log).
2026-12-02: fixed by plan 261202-1740, commit 85a58bc608; unsettled, ambiguous, unreadable and skipped tickets are named in the reap result and recover reaps under linked worktrees. Set done when the plan closes.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.
