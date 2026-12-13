---
id: p-qc6hw7md7s
title: Reality check bị khoá vào STAGE thay vì vào RỦI RO, nên một item risk standard vào nhầm làn thì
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

Cơ chế an toàn bị khoá vào STAGE thay vì vào RỦI RO, nên một item risk standard vào nhầm làn thì mất luôn phần bảo vệ. HAI cơ chế cùng dính, không phải một.

CƠ CHẾ 1 -- reality check không GỌI ĐƯỢC. fgos-validating chỉ chạy ở stage decompose (skillMap trong src/state/workflow-stage-graphs.mjs), mà item tạo bằng fgos add nằm vĩnh viễn ở executing (tsk-621) -- nên hai item risk standard tsk-2k1/tsk-503 không có đường nào gọi được reality check qua máy. Phiên 2026-08-06 phải chạy checklist MODE FIT / REPO FIT / ASSUMPTIONS / SMALLER PATH / PROOF SURFACE bằng tay như prose rồi dán vào description, vì không có cửa nào ghi được một verdict có kiểu. Chi phí thật, đo được: chính lần chạy tay đó BẮT ĐƯỢC MỘT TIỀN ĐỀ SAI trong tsk-503 -- bản mô tả nói work.tier là tier ceremony còn dispatch mượn nó, trong khi src/state/work.mjs:136-144 khai ngược lại (tier->model là mục đích gốc, PROVISIONAL, kèm cảnh báo 'Do not let the two drift apart'), tức gate-bypass mới là bên mượn. Một item risk standard suýt được implement trên tiền đề ngược chiều, và thứ cứu nó là một checklist chạy tay ngoài mọi cơ chế.

CƠ CHẾ 2 -- advisory xung đột footprint không NHÌN THẤY (bằng chứng thứ hai, thêm 2026-08-06). fgos conflicts chỉ ghép cặp trong frontier, mà src/state/frontier.mjs:16-27 ghi rõ 'an item still at stage clarify is not [ready]'. Kiểm thật: sau khi khai footprint đầy đủ cho tsk-621/tsk-4zj/tsk-3cb (cả ba chồng nhau ở bin/fgos.mjs; 621 và 3cb còn chồng workflow-stage-graphs.mjs và test/skills/fgos-mirror.test.mjs), fgos conflicts vẫn chỉ báo đúng ba cặp cũ ở nhánh executing và KHÔNG hề thấy ba item này. Nghĩa là footprint khai cho item còn trong làn shaping không mua được gì cho tới khi item đó tới executing -- đúng lúc đã muộn, vì shaping mới là lúc còn re-slice được. Cùng gốc với cơ chế 1: an toàn key theo stage.

Đề xuất cân nhắc ở clarify: (a) tách reality check thành verb gọi được ở bất kỳ stage nào, ghi verdict có kiểu vào log giống fgos decision, thay vì để nó sống bên trong một skill stage-bound; hoặc (b) để rigor key theo risk/tier chứ không theo stage -- item risk standard/heavy luôn phải có verdict reality-check trước khi rời executing, bất kể vào bằng cửa nào, và advisory footprint nhìn được item ở mọi stage đã khai footprint; hoặc (c) chỉ sửa cửa vào (tsk-621) và chấp nhận rigor vẫn key theo stage. Ba hướng khác nhau về triết lý nên cần người chốt, không phải chi tiết kỹ thuật. Lưu ý khi chốt: (c) KHÔNG xử được cơ chế 2 -- kể cả item vào đúng làn clarify thì advisory footprint vẫn mù cho tới executing.

Bối cảnh phát hiện: docs/history/two-layer-dispatch/DISCUSSION.md vòng 8 (item tsk-2t6). Liên quan tsk-621 (cửa vào) và tsk-4zj (stage hiệu dụng không nhìn thấy được) -- cùng đợt, cùng gốc, khác mặt.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3cb
old status: todo
kind: bug
deps: none
refs: none
