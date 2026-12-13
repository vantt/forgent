---
id: p-tbtif5nirb
title: Hai nhánh fgw mang hơn 4000 dòng nhưng KHÔNG có work item nào, nên mọi cơ chế của fgOS đều mù với
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Hai nhánh fgw mang hơn 4000 dòng nhưng KHÔNG có work item nào, nên mọi cơ chế của fgOS đều mù với chúng. Quét 2026-08-12: dispatch-terminology-rename-260803 (26 file, 2133 dòng thêm, 9 commit không khớp patch-id với main) và retro-loop-docs-260802 (22 file, 2116 dòng thêm, 8 commit). Cả hai đặt tên theo lối cũ ngày-tháng chứ không phải fgw/tsk-<id>, nên không id nào tra ngược ra được. Hệ quả: phép kiểm delivered-not-on-trunk vừa thêm ở tsk-1l9 duyệt theo danh sách item rồi mới suy ra tên nhánh, nên nó KHÔNG THỂ thấy hai nhánh này; root-drift cũng vậy; fgos stale cũng vậy. Đây là điểm mù ngược với điểm mù mà tsk-1l9 vừa vá: chỗ đó là item có mà nhánh không lên main, chỗ này là nhánh có mà item không tồn tại. Việc cần làm: đọc hai nhánh xem nội dung còn giá trị không (đối chiếu bằng git rev-list --cherry-pick --no-merges để loại phần đã vào main bằng đường khác), rồi hoặc land qua một item mới theo tiền lệ tsk-13z/tsk-1l9, hoặc xoá ref nếu đã lỗi thời. Cân nhắc thêm một phép kiểm quét theo CHIỀU NGƯỢC: duyệt refs/heads/fgw/* rồi hỏi item nào ứng với nó, thay vì chỉ duyệt item rồi suy ra nhánh.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5cm
old status: todo
kind: bug
deps: none
refs: none
