---
id: p-nswc3yoizq
title: Xây B6 metrics harness cho knowledge registry -- theo Track B của…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Xây B6 metrics harness cho knowledge registry -- theo Track B của docs/history/compound-learn-artifact-registry/DISCUSSION.md, đây là phần hoàn toàn chưa có dấu vết gì trong repo (verify trực tiếp: không tìm thấy script/test nào liên quan). Cần đo và báo cáo các chỉ số vận hành của registry theo thời gian: số doc mới/ngày (docs/day), tuổi trung bình/tối đa của doc đang ở lifecycle provisional (provisional age -- để phát hiện doc bị bỏ quên không promote), số cảnh báo trùng lặp/tuần (duplicate warnings/week -- từ doctor check doc-source-conservation và các check liên quan). Mục đích: chứng minh registry thực sự chặn được sprint corpus growth (Goal 1 của design doc) theo thời gian, không chỉ chặn tại thời điểm viết. Không phải cổng chặn merge nào, có thể làm độc lập song song với việc bật enforce/migration apply (2 item khác vừa submit: tsk-1uj, tsk-5mh) -- không có deps.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3kj
old status: todo
kind: feature
deps: none
refs: none
