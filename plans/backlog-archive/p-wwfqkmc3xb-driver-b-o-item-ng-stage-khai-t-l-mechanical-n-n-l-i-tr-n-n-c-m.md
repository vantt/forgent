---
id: p-wwfqkmc3xb
title: Driver báo item đứng ở stage đã khai tử là 'mechanical' nên lỗi trở nên câm
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Driver báo item đứng ở stage đã khai tử là 'mechanical' nên lỗi trở nên câm. skillForStage(coding, 'clarify') trả về null vì clarify đã bị gỡ khỏi skillMap. Nhánh null của .claude/skills/fgos-coding-driving/SKILL.md dòng 314-319 viết: nếu skill là null thì dừng, vị trí này là mechanical, không còn gì cho skill này nạp, bước kế của caller đã lo rồi. Nhưng với một item đứng ở stage không còn tồn tại thì KHÔNG có bước kế nào lo cả, nên /fgOS:discover trên item đó dừng lại và báo một câu CÓ HÌNH DẠNG THÀNH CÔNG trong khi item không nhúc nhích. Giá trị null đang gộp hai nghĩa khác hẳn nhau: 'stage này mechanical theo thiết kế' như executing của một domain không khai skill, và 'stage này không còn tồn tại'. Cần phân biệt hai trường hợp và làm trường hợp thứ hai kêu to. Phát hiện trong bản kiểm toán tsk-2mt, ghi ở docs/history/discover-stage-graph-and-skill-layering/FINDINGS.md mục F1b, nhưng bị bỏ sót không mở item lúc dựng cây tsk-5sr — ba item thật đã từng kẹt kiểu này và không cơ chế nào báo động. CẬP NHẬT 2026-08-12: lúc item này được nộp, mô tả nói tsk-64h 'vừa merge' và đã có lưới đỡ ở tầng doctor. Điều đó SAI tại thời điểm đó — nhánh fgw/tsk-64h chưa hề vào main, kiểm bằng git merge-base --is-ancestor. Nay đã land thật qua tsk-1l9, nên doctor CÓ hai phép kiểm liên quan: work-stage-vocabulary (tsk-64h) bắt item mở đứng ở stage domain không còn đăng ký, và delivered-not-on-trunk (tsk-1l9) bắt item khai đã giao mà nhánh chưa vào trunk. Cả hai đều là lưới đỡ SAU sự việc, chạy khi ai đó gọi doctor. Vấn đề của item này vẫn nguyên vẹn và độc lập: driver báo một câu CÓ HÌNH DẠNG THÀNH CÔNG ngay lúc chạy, nên người gọi /fgOS:discover tin là xong trong khi item không nhúc nhích. Lưới doctor không thay được việc đó.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-21f
old status: todo
kind: bug
deps: none
refs: none
