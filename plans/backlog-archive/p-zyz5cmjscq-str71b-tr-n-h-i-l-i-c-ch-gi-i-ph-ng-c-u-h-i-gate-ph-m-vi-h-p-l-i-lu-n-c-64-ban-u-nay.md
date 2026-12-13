---
id: p-zyz5cmjscq
title: "STR71b: Trần hỏi lại + cơ chế giải phóng câu hỏi gate (phạm vi đã HẸP LẠI — luận cứ 64% ban đầu nay"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

STR71b. LƯU Ý ĐỌC TRƯỚC: item này được submit 2026-08-08 với luận cứ '64% lượt hỏi người là tranh chấp verify máy-vs-máy'. Vòng 6 của cuộc bàn đã chứng minh con số đó là LỊCH SỬ — LLM judge sinh ra nó đã bị tsk-1x3 khai tử 2026-08-07 (commit 794df20, src/intake/verify-pattern-check.mjs giờ chỉ còn hàm cơ học 14 dòng). Tranh chấp verify về 0 suốt 26 giờ sau đó, tỉ lệ hỏi người giảm 65% khi chuẩn hoá theo work.stage. ĐỪNG lập kế hoạch dựa trên con số 64%.

PHẠM VI CÒN LẠI (hai mảnh thật):
(1) TRẦN HỎI LẠI — không có cơ chế nào chặn việc hỏi lại cùng một item mãi. tsk-48i bị hỏi 23 lần, tsk-4xg và tsk-66o mỗi cái 10 lần, 34 item bị hỏi >=3 lần. Gốc là S1: không có cơ chế chung 'câu trả lời này giải phóng câu hỏi kia' — chỉ 2 cổng tự vá tay bằng so khớp chuỗi (src/intake/decompose.mjs:638,646 dùng gate.ask.includes(<literal>)). Cần chốt N và hành vi tại trần (chuyển blocked kèm chẩn đoán? blocked cũng cần người nên có thể không phải đáp án đúng).
(2) D1 ĐÃ CHỐT — kênh chú-ý STR48 đi SAU hoặc ĐỒNG THỜI với việc sửa chất lượng/định tuyến câu hỏi, không bao giờ trước. Ghi ở event log seq 9733. Đây là ràng buộc thứ tự đã có, không phải việc phải làm.

CẬP NHẬT 2026-08-11 — Q8 ĐÃ ĐÓNG Ở VÒNG 12, THAY CHO CẢNH BÁO 'CHỜ Q8' CỦA BẢN SUBMIT ĐẦU. Bản đầu viết: item này nhiều khả năng phải tan vào hạng mục #task-gate-schema, cân nhắc wontfix nếu Q8 chọn gộp, đừng lập kế hoạch trước khi Q8 ngã ngũ. Cả ba câu đó nay SAI. Q8 đóng theo hướng HOÃN tầng 0 như một khối, nhưng cấp riêng một ngoại lệ đúng cho mảnh (1) của item này — nguyên văn: 'Tách riêng S2 nếu trần-hỏi-lại được làm — nó là hợp đồng giải phóng cổng, hỏng thật, và sửa được mà KHÔNG đụng lược đồ event.' Nên: KHÔNG wontfix, KHÔNG tan vào #task-gate-schema, KHÔNG còn chờ Q8. Phạm vi thật còn lại = mảnh (1) một mình: trần hỏi lại + cơ chế giải phóng S1/S2, làm được mà không đụng lược đồ event.

CÒN CHẶN, VÀ CHỈ NGƯỜI TRẢ LỜI ĐƯỢC — hai chốt, không phải item nào khác (deps rỗng là đúng, không phải thiếu sót):
- Q3: trần N bằng bao nhiêu, và tại trần thì làm gì. Chuyển blocked kèm chẩn đoán là đề xuất hiện tại, nhưng blocked cũng cần người nên có thể không phải đáp án đúng; có thể cần một trạng thái/nhãn khác.
- Q10: thay gate.ask.includes(<literal>) (src/intake/decompose.mjs:638,646) bằng gì — một gateId ổn định trên mỗi ask, hay một trường releases trỏ ngược. Q10 quyết định item này là LUẬT ĐỊNH TUYẾN hay CƠ CHẾ DỮ LIỆU.

VERIFY chưa xác định được LÀ CÓ CHỦ Ý: phụ thuộc Q10 — hai hướng ra hai lệnh verify khác hẳn nhau. Viết một lệnh verify trước khi chốt Q10 sẽ đúng thứ chính item này phê phán. Cửa đúng để chốt Q3+Q10 là một lượt fgos-exploring ở stage clarify có người trong phòng, không phải hand-edit mô tả.

Bối cảnh đầy đủ 12 vòng: docs/history/gate-question-quality-and-routing/DISCUSSION.md muc task-routing; Q8 đóng + carve-out S2 nằm ở bảng 'Chưa rõ — cần bàn' hàng Q8.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-65i
old status: todo
kind: bug
deps: none
refs: docs/history/gate-question-quality-and-routing/DISCUSSION.md#task-routing
