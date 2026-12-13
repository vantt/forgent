---
id: p-3jddda2hdq
title: "fgos ready trả false positive: liệt kê item đã ở status done"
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

fgos ready trả false positive: liệt kê item đã ở status done. Bằng chứng live (main, 2026-08-10 11:12 UTC): fgos ready --json trả 5 item, trong đó tsk-38t-4 và tsk-38t-7 đều có status=done. Cả hai mang statusCategory=todo.

CƠ CHẾ. src/state/frontier.mjs isTodoStatus() đọc item.statusCategory khi field tồn tại, chỉ fallback về so sánh literal status==='todo' khi field vắng. src/state/replay.mjs:82 cố ý KHÔNG cập nhật statusCategory khi move vào bốn status đuôi (delivered/retrospective/cleanup/done) — fold để nguyên giá trị cuối. Comment tại replay.mjs:61-81 tự khai lý do là 'nothing reads this field yet, so a momentarily-stale category sitting on a delivered item is inert' và đẩy quyết định sang 'tsk-38t-4's decision to make'. Giả định 'chưa ai đọc' đã bị chính tsk-38t-4 phá: nó là cell consumer-migration, nối isTodoStatus vào đọc statusCategory, nhưng không xử ca đuôi. Rồi bản thân tsk-38t-4/-7 đi todo -> done thẳng nên giữ nguyên cat=todo và tự lọt lên frontier.

PHẠM VI THẬT (đo trên toàn 536 item). Không item nào ở status đuôi mang category đúng với status của nó: done->review 239, done->in-progress 8, done->todo 2, cleanup->review 127, cleanup->in-progress 7, retrospective->review 36. Field đông cứng ở mọi ca, nhưng chỉ ca cat=todo mới lọt ready — tức chỉ item đi thẳng todo -> done (bỏ qua doing/awaiting-approval). Hôm nay 2 item; mọi item tương lai đi tắt cùng đường sẽ lọt tiếp.

HAI HƯỚNG SỬA, ĐỀ NGHỊ ĐỂ PLANNING CHỌN, KHÔNG CHỐT SẴN. (a) Sửa phía đọc: isTodoStatus loại trừ bốn status đuôi bằng literal status trước khi tin statusCategory — khớp đúng D1 của decision record 0027 ('bốn status đuôi không bao giờ bị domain relabel, literal status là đủ mãi mãi'), không đụng lược đồ event, không cần backfill. (b) Sửa phía ghi: moveWork stamp statusCategory cho cả move vào đuôi — đúng nguồn hơn nhưng là thay đổi lược đồ ghi cộng backfill 409 item lịch sử, và phải cân với L3 cấm derive-on-read.

FILE LIÊN QUAN: src/state/frontier.mjs (isTodoStatus, ~dòng 149-152), src/state/replay.mjs:61-83, src/state/work.mjs:95-124 (STATUS_CATEGORIES + doc comment D1), scripts/backfill-status-category.mjs, test/state/frontier.test.mjs.

Phát hiện lúc đọc frontier ready trong phiên bàn gate-question-quality; chưa sửa gì.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-43x
old status: todo
kind: bug
deps: none
refs: none
