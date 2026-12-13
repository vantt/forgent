---
id: p-xrnu3b2xj7
title: Chạy migration apply thật cho knowledge registry (bước 9-10 của…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Chạy migration apply thật cho knowledge registry (bước 9-10 của docs/architect/knowledge-registry-redesign.md §11 "Correct Implementation Order"), dùng scripts/knowledge-migration.mjs vừa được hardening kỹ ở tsk-3uc (partial-apply rollback, conservation check đầy đủ, path-traversal guard, topic-liveness check, không còn shell-interpolated git mv/add). Hiện trạng thật (verify trực tiếp): registry đã bootstrap 332/332 topic + doc active, nhưng 330/332 doc vẫn có currentPath trỏ về layout quadrant cũ (docs/how-to/..., docs/explanation/...), chưa hề move sang layout phẳng docs/<purposeSlug>/<role>.md -- tsk-28x-11 "delivered" chỉ có nghĩa là migration SCRIPT đã xây xong, không phải đã chạy --apply thật trên corpus. Việc cần làm: (1) chạy dry-run trước, review report (conservation errors, planned moves) cho người xem trước khi apply thật; (2) chạy --apply thật để move/fold 330 tài liệu; (3) verify B3 (Track B của DISCUSSION.md gốc): doc-sources và docs-index vẫn resolve đúng qua alias/resolver sau khi path đã đổi thật -- đây là phần harness chỉ có ý nghĩa kiểm chứng SAU migration thật nên gộp làm chính verify/acceptance criteria của item này, không tách riêng. Rủi ro cao (di chuyển 330 file thật trên corpus sống), nên PHẢI chạy sau khi docRegistry.enforce đã bật (design doc's own safety property: "enforcement is enabled before files are moved into the new layout") -- item này blocked-by item bật enforce.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5mh
old status: blocked
kind: feature
deps: tsk-1uj, tsk-ozk, tsk-43q
refs: none
