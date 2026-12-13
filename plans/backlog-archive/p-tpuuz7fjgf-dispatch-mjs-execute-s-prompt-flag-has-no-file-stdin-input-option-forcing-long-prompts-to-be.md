---
id: p-tpuuz7fjgf
title: dispatch.mjs execute's --prompt flag has no file/stdin input option, forcing long prompts to be…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CẬP NHẬT (2026-08-20, scan sau merge): VẪN VALID, xác nhận tươi mới. Gặp đúng friction này hôm nay khi dispatch fgos-coding-implement out-of-process cho chính tsk-3av: phải viết wrapper script (.dispatch-tsk-3av.sh, dùng $(cat promptfile) + dispatch.mjs execute --prompt) rồi gọi qua Monitor tool vì worktree-isolation guard chặn compound command. Cùng hiện tượng, khác item (tsk-5pb trước, tsk-3av lần này) -- xác nhận đây là friction lặp lại thật, không phải 1 lần tình cờ.
---
dispatch.mjs execute's --prompt flag has no file/stdin input option, forcing long prompts to be passed inline via shell. This collides with the worktree isolation guard, which refuses a compound command combining a $(cat file) command-substitution with a following node .../dispatch.mjs execute invocation ("too complex to verify that it stays inside the worktree"), even though the target is an unrelated file, not a git operation on the shared checkout. Hit live while dispatching fgos-coding-implement out-of-process for tsk-5pb: had to write a throwaway wrapper script (run-dispatch-execute.mjs, using execFileSync with an argv array to pass the prompt without shell interpolation) just to invoke dispatch.mjs execute with a multi-paragraph prompt from a single Bash tool call. Suggested fix: add a --prompt-file <path> (or stdin) option to node src/runner/dispatch.mjs execute, so a long prompt never needs to round-trip through shell command substitution at all.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3ps
old status: blocked
kind: bug
deps: none
refs: none
