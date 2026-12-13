---
id: p-fppl6fqdic
title: "Spike: concrete consumer for AgentMessage and DispatchAssignment"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Spike: concrete consumer for AgentMessage and DispatchAssignment

## 7. Spike cho AgentMessage / DispatchAssignment consumer

Description:
Không implement mailbox/artifact store ngay. Spike này phải tìm hoặc bác bỏ consumer thật cho AgentMessage, DispatchAssignment, mailbox, artifact refs: Herdr async
handoff, dashboard replay, compliance report, hoặc external provider. Kết quả là decision: defer tiếp, hay tạo implementation item hẹp với producer+consumer cụ thể.

Scope: docs/history research only.

Acceptance:
- Có bảng consumer candidate, evidence, required fields, and non-goals.
- Không tạo schema/code nếu chưa có consumer.
- Nếu có consumer, sinh tiếp item implementation riêng.

Verify:
Research report có file/line evidence; no code tests required.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3rn
old status: blocked
kind: docs
deps: tsk-5x7
refs: none
