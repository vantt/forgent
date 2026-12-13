---
id: p-rzvfq25xc5
title: Out-of-process dispatch.mjs execute spawns in the wrong git working directory, letting a worker…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch.mjs execute (executeExecutorCli, src/runner/dispatch/cli.mjs) passes the SAME 'cwd' value used for main-checkout/config resolution straight through as the spawned executor's own process cwd (line ~519: adapterFn({ command, args }, { cwd, ... })). This repo's own documented convention for CLI-level dispatch (AGENTS.md's Dispatch section, executor-dispatch-fallback.md) is to pass --dir/--cwd = the MAIN CHECKOUT root, since executeExecutorCli's config loading needs it (its own doc comment: 'MAIN CHECKOUT root, not resolveRepoRoot's worktree-own root'). Following that exact documented convention while dispatching a worktree-backed coding item's Implement step out-of-process therefore spawns the executor INSIDE THE MAIN CHECKOUT, not the item's own fgw/<id> worktree. Confirmed live on tsk-5dnt (2026-08-20): dispatched via 'node src/runner/dispatch.mjs execute fgos-coding-implement --prompt-file ... --dir /home/vantt/projects/forgentX' (the main checkout) -- the agy/gemini worker did the real, correct fix (matching the plan exactly) but committed it as 47864e01 with parent a60c4ad0 (main's own history), never touching fgw/tsk-5dnt at all. The commit silently bypassed the item's own verify/return/approve pipeline and landed an unreviewed change directly on the shared main branch. Had to be reverted (git revert, commit 4bc0de28) and the fix redone in-process to land it correctly. Root cause confirmed by direct code read: unlike executeExecutorCli, the real runner loop's own spawnWorker(work, cfg, cwd, opts) (src/runner/loop.mjs:807 and :1194) is ALWAYS called with wt.path -- the item's own resolved worktree path -- as a separate third argument, decoupled from wherever config gets loaded from. executeExecutorCli already supports this same decoupling internally via its own optional 'repoRoot' parameter (used exactly this way at line ~383), but the CLI's own 'execute' subcommand (runDispatchCli, dispatch/cli.mjs ~line 869-877) never wires any flag to repoRoot -- it stays permanently undefined for every CLI-level 'execute' call today, so cwd/root are always the same value. Directly related to tsk-fli (dispatch.mjs execute has no --work <id> flag to auto-resolve a work item's own prompt/context) -- the same missing --work resolution is the natural place to also resolve the item's own worktree path as a separate cwd from repoRoot. Suggested fix: when --work <id> resolves a real worktree-backed (coding-domain) item, resolve and pass its own claimed worktree path as 'cwd' for the actual spawn, while passing the main checkout separately as 'repoRoot' for config loading -- mirroring spawnWorker's own already-correct shape. Until fixed, every driver session following the documented --dir convention for a manual out-of-process dispatch of a worktree-backed item risks the same silent wrong-branch commit; this should be treated as higher urgency than tsk-fli's own DX-friction framing, since the failure mode here is silent corruption of the shared main branch, not just an awkward CLI.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-43z
old status: blocked
kind: bug
deps: none
refs: none
