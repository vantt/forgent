---
id: p-frcherv2zy
title: "Document Herdr runtime boundary and orchestrator terminology: Herdr có PaneOrchestrator hợp lệ ở…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Document Herdr runtime boundary and orchestrator terminology: Herdr có PaneOrchestrator hợp lệ ở Rust/UI (pane lifecycle), trong khi fgOS dispatch dùng launcher/driver/orchestrator theo nghĩa kiến trúc khác (task authority qua event log/state transition). Viết glossary/boundary note để tránh nhầm Herdr pane lifecycle với fgOS task truth. Scope: docs only -- có thể chạm docs/architect/dispatch-control-plane-redesign.md, Herdr history/docs. Acceptance: (1) nêu rõ Herdr = runtime/visibility/process control; (2) nêu rõ fgOS event log/state transition = task authority; (3) PaneOrchestrator được allowlist như Rust port term, không bị đổi mù. Verify: rg -n "orchestrator|PaneOrchestrator|Herdr" docs herdr-plugin src và mọi hit đều có nghĩa rõ/allowlisted.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-10n
old status: blocked
kind: docs
deps: none
refs: none
