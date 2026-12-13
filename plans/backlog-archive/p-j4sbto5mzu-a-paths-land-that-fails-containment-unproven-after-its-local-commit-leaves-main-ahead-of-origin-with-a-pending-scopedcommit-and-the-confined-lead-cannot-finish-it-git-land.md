---
id: p-j4sbto5mzu
title: A paths land that fails containment-unproven after its local commit leaves main ahead of origin with a pending ScopedCommit, and the confined lead cannot finish it (git, land)
status: done
priority: P1
area: git
created: 2026-12-01
createdBy: supervisor:fgos-qmkb@fg-server2
---

# Why

On 2026-12-02 00:21 (+07) land ticket c-3049-1796145684873 of the verification-eval-engine lead failed containment-unproven (packages/git/rust/src/driver.rs, a contained git call whose process domain could not be proven empty) after it had already written local main commit aae7f904c4. The commit was not on origin/main, and ScopedCommit land-2376845-1796145695260246691-2 stayed pending. The confined lead has a read-only .git, so it could not push or recover and raised coordination-help 1a51de57bef81a95. The supervisor settled it by hand: fgos git recover recovered the chain (dead writer 2376551), and a later land door call published aae7f904c4 to origin. The stderr carried many worktree-cwd-unreadable warnings for the user's systemd and (sd-pam) pids (packages/git/rust/src/worktree.rs:598). Whether those warnings caused the containment failure is not proven.

# Done when

A land whose contained call fails containment-unproven after its local commit either finishes publication or rolls the local commit back within the same land, so main is never left ahead of origin with a pending chain; the cause of this failure is identified (the cwd-unreadable systemd/sd-pam pids, or something else); and one test in the git or supervision crate owns the behaviour.

# Notes

Evidence: supervisor wake report plans/reports/supervisor-261202-0022-wake-drain.md; event 1a51de57bef81a95; fgos git status pendingOperations at 2026-12-01T17:23Z; recover answer 'recovered by 1327554 for dead writer 2376551'. Related: p-rx55njw5fq (test run wrote a linked-worktree registration into the real repository).

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 10, landed at 75d21af816 (2026-12-03).
