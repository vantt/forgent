---
id: p-n3cvko4z4m
title: Cho phép mọi loại agent (mọi persona) tạo backlog row qua cửa fgos backlog add
status: proposed
priority: P2
area: supervision
mergedInto: p-4kok5xzswe
created: 2026-12-09
createdBy: secretary:fgos-h42q@fg-server2
---

# Why

Hiện chỉ một số persona (secretary) có quyền mở backlog row; các agent khác (shaper, lead, planner, supervisor, worker...) phát hiện việc cần làm nhưng không tự ghi được, phải nhờ secretary chuyển tiếp hoặc để mất. Cho mọi agent tự mở row sẽ giảm chờ đợi và không để việc phát hiện bị rơi.

# Done when

Mọi persona/loại agent chạy trong sandbox của nó đều gọi được `fgos backlog add --input -` và row được tạo với createdBy đúng handle của chính nó; P0 vẫn chỉ của secretary (priority-owner-only); cửa vẫn chặn trùng (near-duplicate) và vẫn là cửa duy nhất tạo row; có một proof sở hữu hành vi ở đúng tầng, và spec supervision cùng bảng GRANTS được cập nhật.

# Notes

Owner yêu cầu 2026-12-09. Mở rộng QUA cửa hiện có (L10), không thêm đường mới: mở grant `backlog add` cho các persona trong src/session-host/head-grants.mjs và các sandbox/worker tương ứng. Cần cân nhắc chống spam/trùng (cap theo persona hoặc theo run) và việc agent tự đặt priority; chưa quyết, để shaper/planner làm rõ. Tham chiếu: docs/platform/supervision/spec.md §4.3, RUL45 (worker-discovered work reports).
