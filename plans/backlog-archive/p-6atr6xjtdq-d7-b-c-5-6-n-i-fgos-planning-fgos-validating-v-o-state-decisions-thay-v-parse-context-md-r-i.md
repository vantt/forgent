---
id: p-6atr6xjtdq
title: "D7 bước 5+6: nối fgos-planning/fgos-validating vào state.decisions thay vì parse CONTEXT.md, rồi"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

D7 bước 5+6: nối fgos-planning/fgos-validating vào state.decisions thay vì parse CONTEXT.md, rồi giải phóng CONTEXT.md cho người đọc.

=== PHỤ THUỘC CỨNG — ĐỌC TRƯỚC TIÊN ===
Item này BỊ CHẶN bởi item làm sạch vùng máy (D7 bước 1+3). KHÔNG được bắt đầu cho tới khi phép kiểm độ sạch của item đó xanh. Lý do là phần chính của quyết định D7 (event log seq 10187), không phải lời khuyên: vùng máy hiện có 35% ghi-sổ máy móc (592/1.711) — nối skill vào lúc này thì agent nhận 35% nhiễu và 12% quyết định không lý do. Người chủ sản phẩm nêu ràng buộc này nguyên văn: 'phải làm thật chặt không thì state.decisions lại không còn thông tin gì cho agent'.

=== VẤN ĐỀ ===
Hai vùng lưu trữ đã tồn tại sẵn nhưng vùng máy không ai đọc:
- CONTEXT.md (người): 199 file, ~1.973 token/file, cao nhất 4.978 — MỌI skill đọc. fgos-planning/SKILL.md:14 'Turns the decisions locked in docs/history/<feature>/CONTEXT.md', :48 'reading CONTEXT.md', :66 'Do not reopen or reinterpret a decision already locked in CONTEXT.md'.
- state.decisions (máy): 1.711 bản ghi, ~100 token/bản — 0 skill đọc. Chỉ fgos show <id> (bin/fgos.mjs:1700) và một bộ đếm (:2015).
Chênh ~20 lần. Mỗi lượt clarify/planning, agent nuốt ~2.000 token văn xuôi viết cho NGƯỜI để lấy thứ đã có sẵn dạng ~100 token có cấu trúc.

=== VÌ SAO GỘP HAI MỤC ĐÍCH LÀM HỎNG CẢ HAI ===
CONTEXT.md hôm nay phải phục vụ cả người lẫn máy, nên nó không dám dài dòng tường minh (agent phải đọc) mà cũng không dám cô đọng (người phải hiểu). Kết quả là thứ ở giữa — đúng lời phàn nàn gốc của người chủ sản phẩm: 'agent cứ mỗi lần hỏi là trích một đoạn ngắn thiếu thông tin, khó hiểu'. Tách audience ra thì CẢ HAI được tự do tối ưu.

=== PHẠM VI — hai việc, theo thứ tự ===
(5) NỐI SKILL VÀO VÙNG MÁY. fgos-planning và fgos-validating lấy quyết định đã lock từ state.decisions (qua fgos show <id> hoặc fgos list --id <id> --json, đường đọc đã có sẵn) thay vì parse CONTEXT.md. Cắt ~1.900 token mỗi lượt. Giữ nguyên luật 'không mở lại quyết định đã lock' — chỉ đổi CHỖ ĐỌC, không đổi ngữ nghĩa.
(6) GIẢI PHÓNG CONTEXT.md CHO NGƯỜI. Khi agent thôi phụ thuộc nó, bỏ ràng buộc ngầm về độ dài. Nó được viết theo yêu cầu người chủ sản phẩm: tường minh, narrative, trình bày thoáng, markdown đầy đủ (bảng, sơ đồ, mục gập), sắp xếp mở dần theo tiến trình để người duyệt nắm nhanh và quyết được. Tiêu chuẩn chất lượng đổi từ 'đủ cho máy' sang 'người nắm được nhanh'.

=== ĐÂY LÀ NƠI WEB UI SẼ RENDER ===
Không cần xây thêm gì cho UI. Sau item này, CONTEXT.md (người) + state.decisions (máy) đã là hai nguồn có cấu trúc rõ; web UI chỉ là renderer trên đúng thứ fgos show đã trả về. Làm ngược lại (xây UI trước) thì được một khung đẹp hiển thị đúng những đoạn trích ngắn khó hiểu hiện tại.

=== KHÔNG THUỘC PHẠM VI ===
- KHÔNG làm sạch vùng máy — đó là item chặn, phải xong trước
- KHÔNG xây web UI
- KHÔNG đổi lược đồ event (Q8 chốt hoãn tầng 0 ở vòng 12)
- KHÔNG thêm file thứ ba mỗi feature (đã cân nhắc DIALOGUE.md ở vòng 12 và LOẠI: artifact đã mang detail, thêm file là tăng dung lượng không tăng thông tin; askHistory là bằng chứng sống về việc ghi trước khi có người đọc — 314 entry, 184KB, 0 nơi đọc)

=== RỦI RO PHẢI XỬ LÝ ===
Nếu state.decisions thiếu một quyết định mà CONTEXT.md có, skill sẽ mất thông tin im lặng. Cần một phép đối chiếu: mỗi D-ID trong CONTEXT.md phải có một bản ghi decision tương ứng. fgos-coding-shaping/SKILL.md muc 4 da yeu cau dieu nay ('Each entry that lands here is also recorded via a real fgos decision call the moment it stabilizes — never deferred') nhung chua ai kiem.

Bối cảnh đầy đủ 12 vòng: docs/history/gate-question-quality-and-routing/DISCUSSION.md muc task-wire-machine-zone, muc 3-H, va muc 'Hop dong hai vung' trong section 6.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3uw
old status: todo
kind: bug
deps: tsk-1ud
refs: docs/history/gate-question-quality-and-routing/DISCUSSION.md#task-wire-machine-zone
