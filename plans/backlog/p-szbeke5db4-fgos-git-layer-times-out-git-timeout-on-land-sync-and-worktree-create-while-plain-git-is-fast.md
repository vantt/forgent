---
id: p-szbeke5db4
title: fgos git layer times out (git-timeout) on land sync and worktree create while plain git is fast
status: todo
statusC: in-flight
priority: P1
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-demf@fg-server
---

# Why

fgos land and fgos worktree create answer git-timeout repeatedly (9 friction records of class git-timeout since 2026-12-13). On 2026-12-15 fgos land of a one-commit branch ran 8 min and failed at "fast-forward main: git-timeout" (sync 54484 ms) while plain git status in the same checkout took 0.1 s; a retry passed sync. fgos worktree create --branch answered "git-timeout: the worktree operation was refused; no checkout state changed" although the worktree and branch had been created. An earlier friction ties it to the git journal scan (~124k entries, land tail journal-scan ~43 s). Every land waits or fails on it, so fixes cannot reach main.

# Done when

1. Worktree create and land sync are measured on this machine, each with `uptime` before and after and the git journal size noted (the journal is the file WAL under `.git/fgos/git`; the "~124k entries" figure in this row is unverified), and each finishes well inside its timeout. Worktree create: `time fgos worktree create --branch <scratch> ...` then `fgos worktree remove --delivered-to main`, only while nothing else lands. Land: time the next real land.
2. The cause is named. Worktree create: the ignored-tree walk, fixed by 8483a13386. Land: confirm from the first `git-timeout` friction record after 8cbcd567ea (it now names the land step and the Git command), or state that none has occurred; the row's "journal-scan" claim is tied to a code path (rg finds it only in packages/land/rust/src/land.rs) or dropped.
3. A `git-timeout` refusal states whether state changed. Worktree create with a known path is already truthful (8483a13386, refusal_of in apps/fgos/src/wiring/worktree.rs). Add: a land timeout refusal says whether main or a candidate changed and whether a chain is pending, and a test covers a timeout after the create that carries no path.
4. If the measurements are good but no post-fix `git-timeout` has been seen under load 50 or more, close the row and record one named follow-up (owner supervisor, due instant recorded) in the closing report instead of waiting.

# Notes

Evidence: fgos friction rank, class git-timeout (13 records, 2026-12-13 to 2026-12-18, none after 8cbcd567ea landed); friction records from session run:land-fix-row-search-foreign-vault and run:worktree-create on 2026-12-15.
Already done before this fast lane: 8483a13386 (worktree create uses check-ignore on skill dirs, 30-54 s down to 0.1 s for that step); sibling row p-6zzm6c3fxc, plan 261218-1529-land-git-timeout-traced-and-named (catch-up spawns cut, paths land with 28 worktrees 224 spawns and 144.5 s down to 81 and 3.2 s, taken at different loads so direction only). Reports: plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md and implementer-261218-1944-closing.md.
