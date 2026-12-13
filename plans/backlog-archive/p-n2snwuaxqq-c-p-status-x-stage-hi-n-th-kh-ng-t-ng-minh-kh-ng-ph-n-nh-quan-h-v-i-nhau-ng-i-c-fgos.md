---
id: p-n2snwuaxqq
title: Cặp status x stage hiển thị không tường minh, không phản ánh quan hệ với nhau -- người đọc fgos
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cặp status x stage hiển thị không tường minh, không phản ánh quan hệ với nhau -- người đọc fgos list không hiểu vì sao 1 tổ hợp cụ thể lại xảy ra. Bằng chứng thật từ view hiện tại (2026-07-28): tsk-3fb và tsk-37v có status 'doing' + stage 'clarify' -- đọc như đang code nhưng thực ra đang khoá quyết định (RUL18: stage/status là 2 trục độc lập CÓ CHỦ Ý, claim-lock cho phép claim ở clarify/decompose), không có chú giải nào giải thích sự độc lập này ở tầng hiển thị. doc-fgos-rollup-howto có status 'proposed' + stage 'compound-learn', trong khi str89-case-study-executing có CÙNG status 'proposed' + stage 'executing' -- cùng status khác stage, không rõ tại sao (RUL51: compound chỉ chạy khi status proposed, nên proposed có thể đứng ở CẢ 2 stage tuỳ đã gọi 'fgos compound' hay chưa -- đúng theo thiết kế nhưng không hiển thị). Các item done: 3 item cũ (bo-hardcode-ten-trunk-main-trong-merge-e-5i0, loai-tru-data-dir-39c, them-view-rollup-theo-bo-cho-item-goc-6ct) dừng ở stage 'executing'; tsk-1op (mới hơn) dừng ở 'compound-learn' -- cùng status done, stage cuối khác nhau tuỳ item tạo trước/sau RUL49 (compound-learn stage), không có dấu hiệu nào ở output nói rõ lý do lệch. Liên hệ trực tiếp tsk-66l (nhãn status 'proposed' đơn lẻ đã khó hiểu) -- item NÀY mở rộng sang quan hệ status<->stage kết hợp, không chỉ 1 nhãn đơn. Việc: (1) liệt kê đầy đủ ma trận status x stage hợp lệ thực tế (đối chiếu fsm.mjs + domains.mjs + RUL4/18/35/49/50/51), đánh dấu tổ hợp nào là 'đang làm dở dang bình thường' vs 'đã hoàn tất một nhánh nhưng còn nhánh khác'; (2) thêm chú giải ngắn ở TẦNG HIỂN THỊ NGƯỜI ĐỌC (list/check, không đổi machine envelope) giải thích tổ hợp hiện tại của 1 item nghĩa là gì, đặc biệt phân biệt done@executing (item cũ, chưa từng qua compound-learn) vs done@compound-learn (item mới, đã qua); (3) không đổi bất kỳ giá trị status/stage nào trong log/view, giữ tương thích ngược RUL11.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-u8w
old status: doing
kind: feature
deps: tsk-66l
refs: none
