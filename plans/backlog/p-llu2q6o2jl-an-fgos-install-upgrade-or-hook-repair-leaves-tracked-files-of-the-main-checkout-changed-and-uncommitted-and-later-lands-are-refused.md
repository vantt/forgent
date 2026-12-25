---
id: p-llu2q6o2jl
title: An fgOS install, upgrade or hook repair leaves tracked files of the main checkout changed and uncommitted, and later lands are refused
status: proposed
area: packaging-distribution
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-zsls@fg-server2
---

# Why

On 2026-12-25 fgos supervisor fast-lane and fgos land --catch-up were refused main-checkout-dirty-overlap on fg-server2: .claude/settings.json had carried an uncommitted owner-reaction hook since 2026-12-23 23:00:09, and main then received the same bytes (83a81face7). .fgos/distribution.json was written within the same millisecond, so one command wrote both. That command is not proven by a log; the hook wiring (packages/distribution/rust/src/agent_hooks.rs) and the release pin (packages/distribution/rust/src/init.rs) are the known writers of these two files. The same two files were already named dirty on 2026-11-29 (p-yd5xulzrqm), so cleaning by hand does not last.

# Done when

1) Every fgOS command that writes a tracked file of a project is listed, with the file and the reason. 2) After fgctl init, fgctl upgrade, fgctl repair and doctor --fix in a clean main checkout, git status shows no changed tracked file: what belongs to one machine goes to a file git ignores, and what the project shares is landed by the same command or named in its answer with the exact next step. 3) A project without fgOS's land door still gets its hooks wired. 4) One owning test proves point 2.

# Notes

Chosen by the owner on 2026-12-25 (answer A in chat) as part 1 of two; part 2 is the land check itself, p-gfclyktgb4 with p-zud52bjkug. Related: p-sm6c5ex5nu (captured outside text, the same class for .fgos/instructions/outside) and p-yd5xulzrqm (one-time cleanup by hand). Open for planning: whether hook wiring can move to .claude/settings.local.json for every agent CLI, since the tracked file also serves linked worktrees.
