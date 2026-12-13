---
id: p-jkmgclq2pg
title: "Title: Reconcile D0026 LLM-judgment gap with current DispatchPlan caller-context contract"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Title: Reconcile D0026 LLM-judgment gap with current DispatchPlan caller-context contract

Description:
D0026/Native-First Dispatch Doctrine ghi rõ còn thiếu một lớp quyết định tự động áp rule 1-4, đặc biệt phát hiện "caller đang là soul sống cùng provider hay không" trước khi chọn native vs cli/spawn. Các quyết định sau đó (0033, 0034, DispatchPlan redesign) đã thu hẹp/canonical hóa dispatch nhưng chưa nói rõ gap này được giải quyết, supersede, hay deferred.

Hiện code thực tế dùng một contract khác: caller truyền --has-live-task-access; compileDispatchPlan và decideExecutorDispatchMechanism chỉ áp logic cơ học từ input đó, không tự LLM-judge context. Cần reconcile doctrine với implementation hiện tại để không còn một gap kiến trúc treo ngầm.

Evidence:
- D0026 gap: forgentX/docs/specs/runner.md:1787 nói chưa có lớp tự động áp rule 1-4.
- Current contract: forgentX/docs/how-to/wire-a-skill-through-the-native-vs-cli-spawn-dispatch-decision.md:33 nói --has-live-task-access là self-declaration, không env probe.
- Current mechanism code: forgentX/src/runner/dispatch/mechanism.mjs:14 nhận hasLiveTaskAccess như input.
- DispatchPlan redesign thiếu explicit reconciliation: forgentX/docs/architect/dispatch-control-plane-redesign.md:143.

Scope:
Docs/decision reconciliation first. Touch likely:
- docs/specs/runner.md
- docs/architect/dispatch-control-plane-redesign.md
- docs/how-to/wire-a-skill-through-the-native-vs-cli-spawn-dispatch-decision.md
- optional new docs/history/<task>/CONTEXT.md decision record

Required Decision:
Chọn một trong hai hướng và ghi rõ:
1. Supersede/clarify: D0026's "LLM judgment layer" is now implemented as caller-side judgment plus explicit --has-live-task-access; dispatch core must stay deterministic.
2. Deferred target: The LLM judgment layer is still open, with named future consumer and exact boundary; current --has-live-task-access remains interim.

Acceptance Criteria:
- dispatch-control-plane-redesign.md explicitly mentions the D0026 gap and its current status.
- Docs distinguish caller judgment from dispatch-core mechanism selection.
- No doc implies DispatchPlan auto-detects live soul/provider if it does not.
- No new LLM/subprocess judge is added without a concrete consumer and tests.

Verify:
rg -n "CHƯA có lớp quyết định|has-live-task-access|live Task access|soul sống|Native-First" docs src/runner/dispatch
All hits should consistently state whether this is superseded, current caller contract, or deferred.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1dd
old status: blocked
kind: bug
deps: none
refs: none
