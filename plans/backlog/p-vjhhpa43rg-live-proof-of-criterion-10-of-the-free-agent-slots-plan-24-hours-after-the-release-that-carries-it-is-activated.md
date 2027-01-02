---
id: p-vjhhpa43rg
title: Live proof of criterion 10 of the free agent slots plan, 24 hours after the release that carries it is activated
status: proposed
area: supervision
workType: task
notBefore: 2027-01-05T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-24
createdBy: supervisor:fgos-gpcz@fg-server
---

# Why

Plan 261222-1321-free-agent-slots-per-machine landed on main as b43b69343e on 2026-12-24. Its criterion 10 can only be proved on an activated release, so the plan closes with this one named follow-up, owner supervisor (plans/261222-1321-free-agent-slots-per-machine/reports/closing-report.md).

# Done when

On the activated release: (1) `fgos slots --json` shows a level that changed at least once from real disk pressure; (2) a claim hinted to a machine that publishes 0 free leads was taken by the other machine, read with `fgos backlog show`; (3) a confined worker's test run appears in <stateRoot>/capacity/runs.jsonl. The three observations are written in the plan's reports directory.

# Notes

Due 24 hours after activation. Activate on fg-server and fg-server2 close together: a machine on the old release publishes no free number and is passed over. Check (2) is also the live half of p-ylxxt3ehx3.

Order (2027-01-02): measure only after plan 261226-1826-allocator-ledger-and-board has landed and its release is activated on both machines, because it replaces the hint rule that check (2) reads. The `notBefore` of 2027-01-05 is a provisional check-in, not the due instant: on that day, if the release is active, set it to 24 hours after activation; if not, move it on. Write the observations in the reports directory of plan 261222-1321-free-agent-slots-per-machine. No lead is needed.

Leftover worktrees of that plan, read on 2027-01-02 on fg-server: `-plan` has 843 staged paths, and each of their 805 distinct added or changed blobs is already in the history of origin/main, with nothing unstaged. This does not check its 9 staged deletions or any ignored files. The one file of branch `free-agent-slots-per-machine/p08` is identical on main. The heads of `-p06`, `-p09` and `-p09b` are on main, but the uncommitted paths there (1, 43 and 26) were counted, not compared. The keeper keeps all five worktrees (four dirty, `-p08` unreachable); nothing was deleted.
