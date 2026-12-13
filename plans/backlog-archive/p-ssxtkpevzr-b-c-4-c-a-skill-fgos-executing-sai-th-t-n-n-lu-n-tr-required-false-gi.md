---
id: p-ssxtkpevzr
title: Bước 4 của skill fgos-executing sai thứ tự nên luôn trả required=false giả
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

Bước 4 của skill fgos-executing sai thứ tự nên luôn trả required=false giả. Skill bảo kiểm Iron Law before returning và commit iron-law-evidence.md in the same commit as the implementation, nhưng changedFiles (src/runner/merge.mjs) chỉ thấy việc đã commit. Session làm đúng thứ tự skill dạy sẽ chạy classifyIronLaw lúc chưa commit, nhận required=false, không viết evidence, rồi bị approve chặn. Tái hiện sống 2026-07-30 trên tsk-52g-1: cùng một đoạn node --input-type=module chạy trước commit trả {required:false,matchedModules:[]}, chạy sau commit 27d1f6a trả {required:true,matchedModules:[src/intake/classify.mjs,src/runner/loop.mjs,src/state/store.mjs]}. Vòng lặp chicken-and-egg: evidence phải nằm trong commit implementation nhưng chỉ biết có cần evidence hay không sau khi commit đó tồn tại.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-39z
old status: todo
kind: bug
deps: none
refs: none
