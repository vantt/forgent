---
id: p-wwtfyegefm
title: "work.parent bị hiểu nhầm thành 'gom nhóm milestone' trong khi system chỉ chấp nhận nghĩa chặt:"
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

work.parent bị hiểu nhầm thành 'gom nhóm milestone' trong khi system chỉ chấp nhận nghĩa chặt: decompose-lineage thật, con phải có branch fgw/<parent> merge vào cha (work.mjs dòng 352-373). Set parent=<milestone chưa từng claim, không có branch> khiến fgos approve's changedFiles crash với git error khó hiểu (git diff fgw/<parent>...fgw/<id>: ambiguous argument/unknown revision), không có validation nào chặn sớm hoặc báo lỗi rõ ràng lúc fgos edit --parent. Phát hiện thật khi merge tsk-3xo (set parent=tsk-3w3 theo ngôn ngữ lỏng của report/decision log, phải tự unset lại mới approve được). Đề xuất: fgos edit --parent nên validate/warn nếu parent không có branch fgw/<parent> tồn tại, hoặc approve nên báo lỗi rõ ràng hơn khi diff base không resolve được thay vì để git raw error lọt ra.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4jj
old status: todo
kind: bug
deps: none
refs: none
