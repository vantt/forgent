---
id: p-tfjr527w75
title: fgos-exploring/SKILL.md dòi commit CONTEXT.md lên nhánh fgw/<id> trước khi gọi fgos discover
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

fgos-exploring/SKILL.md dòi commit CONTEXT.md lên nhánh fgw/<id> trước khi gọi fgos discover ("uncommitted CONTEXT.md invisible tới phiên re-claim sau"), nhưng .gitignore đã từng loại trừ TOÀN BỘ /docs/history/ -- CONTEXT.md không bao giờ commit được như luật đòi. Phát hiện dogfood thật (decision 0018, scenario expr-eval-chain, item tsk-1wd, 2026-07-28) khi chạy clarify thật lần đầu qua fgos-exploring. Đã fix tại nhánh tsk-1wd lúc dogfood (un-ignore /docs/history/ + 3 path liên đới cùng gốc /.gitignore) và đã merge về main -- item này để XÁC MINH lại fix còn đúng + đóng vòng chính thức qua fgOS thay vì chỉ backlog row tĩnh. Việc: xác nhận .gitignore hiện tại (main) không còn loại trừ docs/history/, viết test/kiểm chứng CONTEXT.md commit được bình thường vào nhánh fgw/<id>, đóng row backlog p-4b7dd2ed tương ứng.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2gw
old status: blocked
kind: bug
deps: none
refs: none
