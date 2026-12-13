---
id: p-ab7ryt7qah
title: Add production reader for dispatch result confidence before telemetry write
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Add production reader for dispatch result confidence before telemetry write

Thiết kế và thêm một reader nhỏ cho chất lượng kết quả dispatch, ví dụ fgos dispatch-report hoặc mở rộng fgos show/dashboard read surface, đọc executor.dispatch + worker result evidence để phân loại reported | legacy-signal | inferred. Chỉ sau khi reader tồn tại mới thêm field telemetry nếu vẫn cần.

Scope: read surface trước, write telemetry sau hoặc cùng item nếu proof rõ.

Acceptance:
- Có một CLI/read surface production đọc được confidence/result quality.
- Không chỉ ghi field rồi bỏ đó.
- Reader phân biệt missing/legacy/inferred rõ ràng.

Verify:
Test mới cho reader + node --test test/runner/dispatch.test.mjs.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1g6
old status: blocked
kind: feature
deps: tsk-2tr
refs: none
