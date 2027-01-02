---
id: p-mit2b2oqbn
title: A closing gate ends check-checkout-failed when creating its checkout times out under load, so no check runs
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-t6qc@fg-server
---

# Why

On 2026-12-25 on fg-server, fgos release check for plan 261224-0737 failed twice before any check ran: tickets c-8979-1798184612629 (after about 37 minutes of waiting and preparation) and c-10643-1798186893453 (after 85 s). Both answered check-checkout-failed: fgos worktree create: the host timed out. Finished code waits for a retry by hand and the lead has to ask for help.

# Done when

On a loaded machine a gate whose checkout is slow to create still gets to its checks, or answers a cause and a time to retry that the lead can act on without help.

# Notes

The cause of the slow create is not proven. Seen at the time: load 8 to 17, and fgos git status took 13 to 18 s with 351 to 362 retained chains. Automatic journal compaction was working: 13 complete passes since 14:00, 292 chains and 174 ledger entries moved, so a missing compaction does not explain it. Related but different: p-lexwvbfons.
2027-01-01, fg-server: the same refusal ended 5 keeper release runs, each about 60 to 95 s after its start and before any check ran: keeper-release-1798697397740, -1798715492338, -1798719188618 and -1798723628837 (2026-12-31) and -1798769916169 (2027-01-01, commit c2f13e30a8). Load after the last one was about 20 to 28. The last successful keeper release run is keeper-release-1798603185901, ended 2026-12-30T05:53Z, so this also keeps landed changes out of the activated release.

2027-01-02, fg-server, plan 270101-1406-fast-p-mit2b2oqbn (fast lane, withdrawn, nothing of it landed).
Main cause already fixed on main: commit 3a63fac380 (2026-12-31) bounds the creation of the check checkout at 90 minutes instead of 60 s; the release active since 2027-01-02T07:13Z carries it, and no ticket on fg-server has ended check-checkout-failed since 2027-01-01T02:19Z.
What is left: when fgos worktree create itself exits with an error (git worktree add stops at its own 120 s, or the admin lock stays held), the ticket on main says only "the host ended with exit N", with no cause and no retry time.
Unlanded work: branch fast-p-mit2b2oqbn/plan, commits 1d460cb4aa and 160aaf00fc, in the kept worktree forgent-worktrees/270101-1406-fast-p-mit2b2oqbn-plan. It names the code and the retry advice; 140 head_request tests pass there, fgos coding verify was not run.
Blocking finding left after the one fix round (reviews unit-run-1798892244089-32444520 and unit-run-1798892432553-a054dc72): host_refusal in packages/run-supervisor/rust/src/head_request.rs copies any code read_refusal parses, and a failed setup command's output can pose as one ("... [token]" at the end, or a line "fgos: token: ..."), so a secret could reach the ticket, which stays on disk.
Proposed rest: copy no parsed code except the fixed git-timeout text; keep the lock-timeout branch, which the exit status proves and the reviewer found safe; use the generic sentence for everything else; add both output shapes to the existing test.

2027-01-02, supervisor fg-server: escalated from the fast lane (plan 270101-1406-fast-p-mit2b2oqbn withdrawn), so this row goes the full path as a planner input. Reuse the kept worktree /home/vantt/projects/forgent-worktrees/270101-1406-fast-p-mit2b2oqbn-plan (fg-server, branch fast-p-mit2b2oqbn/plan, not pushed); do not remove it. The scope left is the proposed rest above.
