---
id: p-l2cgqcxkzh
title: Add a sandboxed-cli-spawn EXECUTOR_ADAPTERS entry (dispatch.mjs) restricting a capacity's spawned
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Add a sandboxed-cli-spawn EXECUTOR_ADAPTERS entry (dispatch.mjs) restricting a capacity's spawned process to write only within a declared scratch path at the OS level, as defense-in-depth on top of allowedTools. Context/design doc: plans/reports/agent-executor-design-260731-1758-capacity-backend-dispatch-proposal-report.md (section 9.1). Depends on tsk-62v (EXECUTOR_ADAPTERS/capacities schema this slots into).

Scope:
1. FIRST verify (not assume): which OS-level sandboxing primitive is actually available/reliable on real machines running forgent -- Linux (bubblewrap/firejail/seccomp) and macOS (sandbox-exec) -- and what startup overhead it adds for a short-lived judge-style call. Do not commit to an implementation before this verification.
2. Add a new adapter (e.g. sandboxed-cli-spawn) to EXECUTOR_ADAPTERS, wrapping the resolved command/args so filesystem writes are restricted to a capacity-declared scratch path (e.g. docs/history/<docsRef>/), everything else read-only or invisible.
3. Selected via capacities.<id>.adapter: sandboxed-cli-spawn -- no new top-level config field, reuses the adapter-registry extension point already designed for exactly this.
4. Explicitly complementary to, not a replacement for, tsk-g18's Cách B (judge stays read-only) -- sandbox the existing read-only Bash(rg:*) call too as additional defense-in-depth, not only a future Write grant.

Acceptance: the verification in point 1 is documented with a concrete answer (which primitive, on which OS, measured overhead) before any adapter code is written; the new adapter demonstrably blocks a write attempt outside its declared scratch path in a real test; existing cli-spawn adapter and all its consumers are completely unaffected (opt-in only).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-49o
old status: todo
kind: feature
deps: tsk-62v
refs: plans/reports/agent-executor-design-260731-1758-capacity-backend-dispatch-proposal-report.md, plans/reports/agent-executor-design-260801-1159-synthesis-goal-constraints-gaps-report.md
