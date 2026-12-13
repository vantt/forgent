---
id: p-zuoh7a47hf
title: 2 điểm evidence-doc-accuracy phát hiện trong hậu kiểm batch tsk-51m (2026-08-13), gộp vì cùng loại
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

2 điểm evidence-doc-accuracy phát hiện trong hậu kiểm batch tsk-51m (2026-08-13), gộp vì cùng loại (docs/history-only, không đụng src/), không xung đột session nào khác: (1) docs/history/merge-conductor-throughput-and-human-release/iron-law-evidence-tsk-51m-root.md dòng 60-78 claim 'npm test' chạy trên 'fgw/tsk-51m's real HEAD (7ebc0cdc)... root's own post-merge tree containing all 5 children' cho ra 2985 test -- nhưng MỖI child's own evidence file báo NHIỀU test hơn: tsk-55p 2991, tsk-2ypd 3003, tsk-xyr 3017, tsk-4ax 3029 (đã grep xác nhận từng file). Một cây chứa đủ 5 child không thể có ÍT test hơn 1 child riêng lẻ. Khớp với chính commit 254f61e9 ('fix: restore content accidentally reverted by a stale worktree index in the previous commit') đã phải sửa: commit trước đó (docs(tsk-51m): record root-level Iron Law evidence) chạy từ worktree tsk-51m-wSxZpU có index/working tree stale, vô tình revert 405 dòng bin/fgos.mjs + 2838 dòng/20 file về trước khi có 5 children -- nghĩa là con số 2985 test trong evidence file được đo trên CÂY STALE ĐÓ, không phải cây thật đã land. Chưa từng có addendum sửa lại con số này sau khi 254f61e9 vá xong. Việc cần làm: thêm addendum vào file evidence, chạy lại 'npm test' thật trên main hiện tại, ghi con số đúng, giải thích vì sao con số cũ sai. (2) docs/history/tsk-60h-merge-conflict-catchup-playbook/'s tsk-60h stored verify field (xem qua fgos show tsk-60h) grep chuỗi y nguyên 'catchup playbook already attempted' trong plugins/fgOS/skills/merge-loop/SKILL.md -- chuỗi này không còn tồn tại nữa, tsk-4xq's later rewrite gộp chung 4b's rule chỉ còn 'playbook already attempted' (bỏ tiền tố catchup). Hành vi thật vẫn đúng (semantics preserved, DRY), chỉ chuỗi verify không còn reproducible verbatim. tsk-60h's own plan.md risk map đã tự dự đoán đúng collision này ('chồng lấn văn bản với tsk-4xq') và yêu cầu re-verify sau merge sau -- bước đó chưa từng xảy ra. Việc cần làm: KHÔNG sửa tsk-60h's stored verify field (đã delivered, immutable historical record) -- thay vào đó thêm 1 note/addendum vào docs/history/tsk-60h-merge-conflict-catchup-playbook/'s plan.md ghi nhận drift này với bằng chứng cụ thể (dòng, commit), để người đọc sau không tưởng nhầm verify string đó vẫn còn đúng nguyên văn.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5x4
old status: blocked
kind: bug
deps: none
refs: none
