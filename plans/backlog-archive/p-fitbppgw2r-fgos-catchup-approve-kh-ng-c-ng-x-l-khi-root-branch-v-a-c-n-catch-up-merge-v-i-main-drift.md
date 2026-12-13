---
id: p-fitbppgw2r
title: fgos catchup/approve không có đường xử lý khi root branch vừa cần catch-up merge với main (drift…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos catchup/approve không có đường xử lý khi root branch vừa cần catch-up merge với main (drift lớn) VỪA có conflict nội dung thật (không phải chỉ .fgos): fgos catchup <id> abort toàn bộ ngay khi gặp bất kỳ conflict textual nào (all-or-nothing, đúng thiết kế của nó), buộc phải tự git merge main thủ công để resolve conflict — nhưng git merge main thủ công LUÔN kéo theo .fgos/* (vd .fgos/approve-post-success-faults.jsonl, không có .gitattributes merge=union như events.jsonl) vào commit của worker branch, vì file này liên tục lớn dần trên main (mọi approve trên mọi item đều có thể ghi vào đây). Bế tắc cấu trúc: pre-commit hook (worker branch không được lệch .fgos/* so với first-parent của CHÍNH commit đó) và approve's fgos-write-rejected check (merge fgw/<id> vào main không được stage bất kỳ thay đổi .fgos/* nào so với main hiện tại) đòi hỏi 2 giá trị .fgos KHÁC NHAU không thể thoả mãn đồng thời bằng bất kỳ snapshot tĩnh nào — dù main đứng yên hay đang di chuyển. Thử nghiệm thực tế (tsk-3ve, 2026-08-24): merge main vào fgw/tsk-3ve xong, dù restore .fgos về giá trị gốc (root branch point), giá trị cũ (first-parent trước merge), hay giá trị main hiện tại — approve luôn từ chối ở MỘT trong hai bước (git commit hook hoặc fgos approve's fgos-write-rejected). Đề xuất hướng fix: (a) thêm .gitattributes merge=union hoặc merge=ours (kèm git config cần thiết) cho .fgos/approve-post-success-faults.jsonl và mọi .fgos/*.jsonl append-only khác tương tự events.jsonl, hoặc (b) cho performCatchUp/mergeRunnerItemLocked tự động git checkout --ours (hướng phù hợp theo chiều merge) cho MỌI path .fgos/* ngay sau bước git merge --no-commit, trước khi kiểm tra staged diff — loại .fgos hoàn toàn khỏi diện xét conflict thay vì để merge tự nhiên rồi phát hiện sau. Repro: fgw/tsk-3ve tại thời điểm phát hiện, xem lịch sử approve/catchup/pick/return calls trên tsk-3ve 2026-08-24 ~21:30-22:00 UTC trong .fgos/events.jsonl.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2xg
old status: blocked
kind: bug
deps: none
refs: none
