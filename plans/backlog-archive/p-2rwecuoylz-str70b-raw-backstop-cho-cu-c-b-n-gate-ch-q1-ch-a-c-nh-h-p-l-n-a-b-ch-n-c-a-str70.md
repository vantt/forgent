---
id: p-2rwecuoylz
title: "STR70b: Raw backstop cho cuộc bàn ở gate — CHỜ Q1 (chưa có nhà hợp lệ), nửa bị-chặn của STR70"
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

STR70b: Raw backstop cho cuộc bàn ở gate — CHỜ Q1 (chưa có nhà hợp lệ), nửa bị-chặn của STR70 (docs/history/gate-dialogue-continuity/CONTEXT.md Q1, repo forgent gốc). Giữ lượt thô để khi người phủ định distillate thì đưa lại nguyên văn, drop khi chốt. Q1 LOẠI O1 (raw thành event core): log fgOS append-only bất khả xâm phạm (L3 platform-foundations.md:73-74; RUL11 work-state.md; KHÔNG cơ chế redact/prune/TTL) → drop-khi-chốt bất khả thi. Còn lại: O2 (kho phụ trong core) vướng L1 (mọi dữ liệu bền phải là log HOẶC state) ⇒ phải mở L1; O3 (daemon-consumer) đúng nhà theo decision 0014 nhưng lớp đó CHƯA TỒN TẠI (không file daemon/consumer trong repo/src|repo/bin; STR46/STR48 còn proposed). HOÃN có chủ đích: quyết bằng số đo thật (người phủ định distillate bao nhiêu lần) chứ không suy luận. CoS: Q1 chốt được nhà cho raw (O2 mở L1 / O3 chờ consumer) dựa trên tần suất phủ định thực tế; tới lúc đó nằm chờ, không chặn STR70a.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5dj
old status: todo
kind: feature
deps: none
refs: docs/backlog.md, docs/platform-foundations.md:73-74
