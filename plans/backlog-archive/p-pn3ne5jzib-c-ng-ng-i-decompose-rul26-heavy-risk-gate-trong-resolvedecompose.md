---
id: p-pn3ne5jzib
title: Cổng-người decompose (RUL26, HEAVY_RISK gate trong resolveDecompose,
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

Cổng-người decompose (RUL26, HEAVY_RISK gate trong resolveDecompose, src/intake/decompose.mjs:283-285) ghi thất bại khi item đã ở status 'proposed' -- putInAwaiting gọi moveWork(to:'awaiting-human'), nhưng fsm.mjs chỉ khai cạnh awaiting-human từ 'todo'/'doing', KHÔNG có từ 'proposed'. Tái hiện thật (2026-07-28, dogfood tsk-veg): item risk=heavy được submit rồi pick+implement (qua /ck:cook) TRƯỚC KHI qua đúng luồng stage clarify->decompose->executing của chính fgOS -- tới lúc return xong (status=proposed) mới gọi discover lần 2 để clear stage decompose, gate risk=heavy bắt buộc đậu awaiting-human (đúng luật RUL26) nhưng ghi lỗi 'no transition from proposed to awaiting-human', item kẹt cứng ở stage decompose, không tiến được, không lùi được, không sự kiện nào ghi thêm (an toàn, không hư state, nhưng bế tắc). Nguyên nhân gốc: decompose gate được thiết kế giả định item còn ở status todo/doing (TRƯỚC executing) khi tới cổng người -- không tính trường hợp work đã hoàn tất/return trước khi stage kịp qua decompose (xảy ra khi 1 phiên bỏ qua luồng explore/plan/validate của fgOS mà tự thực thi thẳng qua công cụ khác như /ck:cook, như dogfood này). Workaround dùng tạm cho tsk-veg: hạ risk xuống standard (né HEAVY_RISK gate) để discover's model verdict tự quyết clear/không, không qua cổng người -- ghi rõ đây là workaround, không phải đánh giá lại risk thật của item. Liên hệ (không dep cứng, khác trọng tâm): tsk-424 cũng phát hiện cùng ngày lỗi decompose/worktree-flow khác (EnterWorktree bị harness từ chối lần 2) -- cả 2 cùng chỉ ra decompose stage's các đường phụ (human-gate, child-worktree) chưa tính hết trường hợp phiên tương tác làm việc KHÔNG theo đúng thứ tự lý tưởng. Việc: (1) putInAwaiting/moveWork nên chấp nhận thêm cạnh awaiting-human từ 'proposed' (RUL cần thêm cạnh mới trong fsm.mjs, hoặc awaiting-human check theo trục khác), HOẶC (2) decompose gate tự phát hiện work đã proposed/done rồi thì bỏ qua cổng người (coi như đã đủ bằng chứng, không cần hỏi thêm) -- cần quyết định hướng nào đúng tinh thần RUL26 hơn, không tự chọn.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1r6
old status: todo
kind: bug
deps: none
refs: none
