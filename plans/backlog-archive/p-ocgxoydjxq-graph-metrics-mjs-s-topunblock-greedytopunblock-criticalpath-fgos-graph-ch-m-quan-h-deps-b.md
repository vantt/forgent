---
id: p-ocgxoydjxq
title: graph-metrics.mjs's topUnblock/greedyTopUnblock/criticalPath (fgos graph) chỉ đếm quan hệ deps, bỏ
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

graph-metrics.mjs's topUnblock/greedyTopUnblock/criticalPath (fgos graph) chỉ đếm quan hệ deps, bỏ sót parent-child -- CÙNG lỗi vừa sửa trong tsk-veg's rankImpact (fgos triage), CHƯA sửa ở đây. Xác nhận qua code (src/state/graph-metrics.mjs): chỉ connectedComponents gọi buildUnifiedEdges (dep-graph.mjs, đồ thị hợp nhất deps+parent) -- greedyTopUnblock/topUnblock/criticalPath/whatIf đều dùng knownDeps (helper riêng, deps-only), dù comment đầu file tự nhận 'every metric is folded mechanically from the view's unified typed-edge graph' -- claim đó SAI cho 4/5 hàm, chỉ đúng cho connectedComponents. Hệ quả: 1 gốc (root) có con (child) dang dở nhưng KHÔNG deps trực tiếp nào trỏ tới nó vẫn bị topUnblock/criticalPath tính impact=0/không nằm trên critical path, dù về logic root đó đang bị con mình chặn không xong được (frontier.mjs's hasOpenDescendant). Việc: (1) xác nhận lại bằng test case cụ thể (root+child qua parent, không qua deps) chạy fgos graph, xem topUnblock/criticalPath có bỏ sót root như mô tả không; (2) nếu đúng, sửa topUnblock/greedyTopUnblock/criticalPath/whatIf dùng buildUnifiedEdges thay knownDeps -- đối chiếu cách tsk-veg đã sửa rankImpact (src/state/impact.mjs) làm mẫu; (3) sửa lại comment đầu file graph-metrics.mjs cho đúng thực tế (không tự nhận 'mọi metric đều dùng đồ thị hợp nhất' khi chỉ 1/5 hàm làm vậy) hoặc tự đúng sau khi sửa (2).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-352
old status: doing
kind: bug
deps: none
refs: none
