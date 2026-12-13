---
id: p-o5vapgxgfx
title: "bug: readLockedContext trust-signal (src/intake/decompose.mjs) reads CONTEXT.md/plan.md from"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

bug: readLockedContext trust-signal (src/intake/decompose.mjs) reads CONTEXT.md/plan.md from path.dirname(dir) -- the main checkout's working tree (branch main) -- but fgos-exploring/fgos-planning commit those files to the item's own fgw/<id> branch inside its worktree, never to main. In the standard pick-into-worktree workflow this means the trust-signal skip almost never fires: a plain "fgos discover <id>" (no --verdict) with a committed, approved CONTEXT.md still falls through to the real judgeDiscovery subprocess judge instead of skipping it, silently and with no warning. Reproduced live during tsk-j7y: CONTEXT.md was committed to fgw/tsk-j7y and gate-approved, then "fgos discover tsk-j7y" (no --verdict) from inside that worktree hung for the full 120s timeout and was killed, instead of taking the fast trust-signal path the skill's own docs describe. Fix direction: resolve the content root the same way fgos-exploring/fgos-planning actually commit (the item's own worktree/branch, e.g. via process.cwd() or git worktree list, matching the CONTENT-ROOT RESOLUTION (tsk-1ni D1) comment already in decompose.mjs which tries process.cwd() first for other callers) instead of always using dirname(dir).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-60d
old status: todo
kind: bug
deps: none
refs: none
