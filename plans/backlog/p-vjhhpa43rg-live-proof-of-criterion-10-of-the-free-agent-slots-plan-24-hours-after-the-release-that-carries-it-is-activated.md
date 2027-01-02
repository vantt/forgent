---
id: p-vjhhpa43rg
title: Live proof of criterion 10 of the free agent slots plan, 24 hours after the release that carries it is activated
status: proposed
area: supervision
workType: task
notBefore: 2027-01-03T07:14:00Z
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

Owner answer A (2027-01-02), supervisor on fg-server, 2027-01-02 18:15 +07. Measure the three observations no earlier than 2027-01-03 14:13:52 +07 (24 hours after the fg-server activation at 2027-01-02T07:13:52Z). First confirm the release active on fg-server2 and its activation time; this was not confirmed from fg-server, so move not-before on if fg-server2 activated later. This replaces the 2027-01-05 check-in.

Leftover worktrees compared with the history of origin/main 196a78c12b: none removed, nothing deleted. -p06, -p09 and -p09b hold start-context observe records (2, 6 and 5 files) that are absent from the main checkout; -p06 and -p09 also hold a mutation-census.v1.json whose content is not on main (-p09's has conflict markers). -p08 is clean and its one file equals main, but its first commit holds an older version of that script and the door refuses it: worktree-delivery-unproven. -plan holds no staged content missing from main's history and its staged deletions are all absent on main too, but the door refuses it: worktree-dirty-preserved. In -p08 and -plan some ignored skill copies differ from the main checkout and the .omp and .pi copies were not fully compared.

Owner answer A on the leftover worktrees (2027-01-02), tried by the supervisor on fg-server at about 19:20 +07: nothing was removed. `fgos worktree remove <path> --delivered-to main` refused -p06, -p09 and -p09b with worktree-dirty-preserved (1, 43 and 26 uncommitted paths; -p09 and -p09b each have an unresolved conflict in mutation-census.v1.json). The door has no flag that discards uncommitted tracked changes, and the order forbids deleting by hand, so all five worktrees and their branches stand. Removing the three needs the owner to allow discarding those uncommitted changes first; the door would then need --discard-ignored as well.
