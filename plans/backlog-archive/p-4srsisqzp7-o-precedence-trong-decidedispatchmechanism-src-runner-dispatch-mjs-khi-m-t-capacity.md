---
id: p-4srsisqzp7
title: "Đảo precedence trong decideDispatchMechanism (src/runner/dispatch.mjs): khi một capacity…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Đảo precedence trong decideDispatchMechanism (src/runner/dispatch.mjs): khi một capacity kind:agent đã được cấu hình rõ cho job đó (configured:true), capacity đó phải thắng và dispatch out-of-process, kể cả khi caller là một soul sống có hasLiveTaskAccess:true — không còn tự động ưu tiên 'tự làm' (in-process) chỉ vì caller có Task tool. Đây là quyết định người dùng trực tiếp (2026-08-16), đảo ngược rule 2 của Native-First Dispatch Doctrine đã khoá (docs/decisions/0026) cho trường hợp có capacity cấu hình — 0026 vẫn đúng khi KHÔNG có capacity nào cấu hình (native vẫn là default hợp lý ở đó). Phạm vi: mọi capacity kind:agent đã cấu hình, không riêng fgos-coding-implement/agy. Cần một quyết định mới supersede 0026's rule 2 cho case này, cập nhật docs/decisions/, và các skill đang trích dẫn 'Native-First Dispatch Doctrine rule 2' làm lý do không delegate (fgos-coding-exploring, fgos-coding-planning, fgos-coding-validating, fgos-coding-implement, fgos-fanout, _shared/capacity-dispatch-fallback.md) cần soát lại xem có còn khớp không. Chokepoint HIGH risk theo GitNexus (decideDispatchMechanism/decideCapacityDispatchMechanism, gọi bởi decideCapacityCli). test/runner/dispatch.test.mjs có test khẳng định hành vi cũ (hasLiveTaskAccess:true + capacity kind:agent configured -> in-process) sẽ cần sửa theo hành vi mới.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-pdg
old status: blocked
kind: bug
deps: none
refs: none
