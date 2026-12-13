---
id: p-u3c63mmr7w
title: events.lock timeout co dinh (2s/10ms, events.mjs, RUL10) khong hop voi moi loai viec -- mot agent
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

[CẬP NHẬT 2026-08-09 -- quét tsk-36i] NGUYÊN NHÂN BỊ NÓI NHẸ (quét tsk-36i). Item khung vấn đề là "timeout cố định không hợp với mọi loại thao tác"; thực chất: MỘT thao tác mà con số 2s được tính cho nay tốn 60-90 lần ước lượng ghi trong tài liệu. src/state/events.mjs:41-51 ghi nguyên văn giả định "one read-parse + one appendFileSync (sub-millisecond to low-ms)". src/state/store.mjs:457-673 sau đó nới phạm vi giữ lock để bao cả rebuildView đầy đủ (:458) và resolveWriterIdentity (:509). Đo đúng thân đó trên log thật: 65ms (có biến môi trường session), 88ms/78ms (terminal trần / git hook) -> ngân sách 2s chỉ phủ ~22-35 holder nối tiếp, trong khi song song cấu hình là maxRoots 4 x maxLeavesPerRoot 4 = 16 worker. Xấu đi theo độ dài log. Bằng chứng đầy đủ: plans/reports/project-instability-scan-260809-1608-ship-faster-stability-report.md. --- MÔ TẢ GỐC GIỮ NGUYÊN BÊN DƯỚI --- events.lock timeout co dinh (2s/10ms, events.mjs, RUL10) khong hop voi moi loai viec -- mot agent tung bao chi can nhich timeout len 1 chut la lock giai duoc, cho thay policy nay qua cung nhac. Can can nhac (a) timeout thich ung theo tung stage/loai dispatch, hoac (b) bo han co che timeout co dinh, chuyen sang probe con-song-khong (liveness check) truoc khi ket luan lock-timeout. Deferred khoi tsk-1c6 (khac tang: tsk-1c6 sua propagate tin hieu lock-timeout xuyen cac lop skill invocation, khong doi ban than chinh sach lock).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-r87
old status: todo
kind: task
deps: none
refs: none
