---
id: p-gfg4vp3wv3
title: fgos return nhận một item mà stage chưa hề tiến, để lại dấu vết state nói dối
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos return nhận một item mà stage chưa hề tiến, để lại dấu vết state nói dối. Quan sát thật 2026-08-12 trên tsk-2t5: item về awaiting-approval trong khi stage vẫn là planning và KHÔNG có bản ghi gate planApprove nào. Phiên làm đã sửa file thẳng thay vì đi qua fgos plan để bước planning -> executing trước, và fgos return vẫn nhận vì verify xanh và branch có commit mới. Sản phẩm là thật, nhưng đọc lại nhật ký thì thấy một item nhảy từ planning sang awaiting-approval mà không qua executing, không có dấu gate — người đọc sau không phân biệt được 'đã làm đúng quy trình' với 'đã bỏ qua hai stage'. Phiên đó chọn đúng khi không tự sửa state cho đẹp sổ sau khi return, vì làm vậy là ngụy tạo dấu vết kiểm toán. Câu hỏi cần quyết: return có nên từ chối một item chưa ở stage executing không, hay chỉ ghi cảnh báo, hay coi đây là hợp lệ và bỏ luôn kỳ vọng rằng stage phản ánh quá trình. Liên quan: cùng lượt đó return còn phải dùng cờ --no-new-commits-ok vì commit được tạo trước khi claim lại, nên lần return ấy chứng minh verify xanh nhưng không chứng minh có commit mới trong lúc claim.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-249
old status: todo
kind: bug
deps: none
refs: none
