---
id: p-smtnwcvbkg
title: dispatch.mjs execute has no CLI-level way to build the correct, template-consistent prompt for a…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch.mjs execute has no CLI-level way to build the correct, template-consistent prompt for a work item id -- only --prompt (raw string) and --prompt-file (raw file), no --work <id> flag that resolves the item and calls buildPrompt (src/runner/dispatch/prepare.mjs) the way fanoutBatchExecutorCli already does internally (src/runner/dispatch/cli.mjs). This matters because fgos-coding-implement's own documented driver fallback (references/implement-and-collaboration.md's out-of-process branch) tells a driver session to run dispatch.mjs execute <executorId> --prompt "..." directly when it needs to dispatch manually -- but gives no safe way to build that prompt. Confirmed live (tsk-vuj, 2026-08-20): the driver had to write a throwaway Node script importing internal modules directly (executeExecutorCli, buildPrompt, listWork, fgosDirFromRoot with hardcoded absolute paths) just to get a prompt that matched the real template buildPrompt renders -- fragile (breaks under a non-dev-checkout install shape like global npm or npx, unlike every other CLI call in this repo which resolves its own import path against its own file location), and risks drifting from the real template if a driver instead hand-writes prose. Suggested fix: add a --work <id> flag to the execute (and optionally decide) CLI subcommand that resolves the work item via listWork and calls buildPrompt internally, mirroring fanoutBatchExecutorCli's existing prompt: buildPrompt(workItem) call exactly. Related: tsk-2ux (buildPrompt's own content gap -- docsRef/plan.md never surfaced in the rendered prompt) touches the same code path but is a different problem (this item is about the CLI having no way to invoke buildPrompt at all for a manual dispatch, not about what buildPrompt renders once invoked).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-fli
old status: todo
kind: bug
deps: none
refs: docs/history/dispatch-plan-protocol-redesign/DISCUSSION.md#task-execute-work
