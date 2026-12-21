---
id: p-7njf4sgiu2
title: Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ TÌNH đi qua và cản trở NHIỀU work item khác nhau dù đồ thị deps/parent không hề nối chúng lại (item không PHỤ THUỘC nhau về logic, nhưng THỰC TẾ cùng bị chặn bởi cùng 1 nguyên nhân). Ví dụ cụ thể người dùng nêu (2026-07-28): 'làm gì cũng phải mở worktree mà mở worktree thì bị bug' -- worktree-creation là hạ tầng dùng chung (tsk-53f/tsk-1an/tsk-56t đang đào), nhưng deps graph không model được quan hệ 'mọi item executing đều tình cờ đi qua cùng 1 cơ chế' vì cần cạnh tới CẢ những item CHƯA TỒN TẠI -- đồ thị tĩnh không vẽ nổi. Cơ chế đề xuất: KHÔNG dùng category/nhãn tay (đã bị bác bỏ trong thảo luận -- đó chỉ là phân loại, không phải phát hiện) -- dùng field errorClass đã có sẵn, tự động, trên MỌI friction record (RUL13, addFriction, xác nhận qua code: 'verify-miss' xuất hiện ở 8 call site khác nhau, 'merge-conflict' ở 2 nơi -- cùng errorClass gắn xuyên nhiều item khi lỗi cùng loại lặp lại, không cần ai khai tay). Việc: (1) viết hàm gom TOÀN BỘ friction record trong log theo errorClass, đếm SỐ ITEM KHÁC NHAU bị dính mỗi errorClass (không đếm số lần, đếm distinct-item -- 1 item bị lặp nhiều lần không nên thổi phồng hạng); (2) xếp hạng errorClass theo số item bị ảnh hưởng, cao nhất lên đầu -- đây là tín hiệu 'nỗi đau lan rộng' khách quan từ dữ liệu thật, không suy đoán; (3) nối ngược (best-effort, không bắt buộc chính xác 100%) errorClass đang xếp hạng cao với work-item nào đang treo có khả năng là fix cho nó (match theo từ khóa mô tả, hoặc để trống nếu không match rõ -- không đoán bừa); (4) verb/view mới đọc-only, không ghi gì, không đổi machine envelope hiện có. Liên hệ (không phải dep cứng, khác nguồn dữ liệu -- kia đọc deps graph, đây đọc friction log): tsk-veg (view sort theo deps/milestone) -- 2 view có thể đứng cạnh nhau trong cùng lệnh list nâng cấp, nhưng nguồn số liệu khác hẳn nên tách item riêng theo đúng yêu cầu.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ci
old status: todo
kind: bug
deps: none
refs: none
