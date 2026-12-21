---
id: p-susgoatxp3
title: Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn báo đã kiểm. MODULE_RULES là hằng số private trong src/evolve/iron-law.mjs (9 dòng, đóng cứng src/runner/, bin/fgos.mjs, src/state/store.mjs...), không caller nào truyền rule vào, không key config, không đọc .fgos/config.json — đã grep toàn src/ và bin/ xác nhận. docs/specs/distribution.md và docs/distribution-vision.md không nhắc Iron Law một chữ nào. Chứng minh thực nghiệm (chạy classifyIronLaw với đường dẫn project khác): Next.js sửa auth + prisma/schema.prisma -> required FALSE; Python xoá bảng + infra/terraform/rds.tf -> required FALSE; Go sửa .github/workflows/deploy.yml deploy production -> required FALSE; cả bốn ca modules rỗng 100%. Bỏ mô tả chỉ chạy trên file thì cả bốn đều required false. Chỉ nửa từ khoá còn bắn, và ca duy nhất bắt được (Rails thanh toán) trúng nhờ may vì tu thanh toan tình cờ có trong HEAVY_KEYWORDS. Tệ hơn không chạy: approve vẫn chạy gate, trả required false, tức báo đã kiểm và an toàn trong khi không kiểm gì liên quan. Đụng thẳng ưu tiên #1 AGENTS.md (tốc độ ship của project ĐANG DÙNG fgOS). Hướng chưa chốt: MODULE_RULES thành cấu hình per-project trong .fgos/config.json với 9 dòng hiện tại hạ xuống thành mặc định riêng của fgOS chứ không phải luật phổ quát; fgos setup khai tập module nhạy cảm lúc cài; fgos doctor báo khi project chưa khai gì (im lặng hôm nay là chỗ nguy hiểm nhất). Tiền lệ cùng họ khác cơ chế: tsk-65q (gate-bypass D8, fgOS cài global lên repo khác thì import repo-local hỏng). Phát hiện trong lúc shaping tsk-1y6; Q7 của tsk-1y6 (có hạ nửa từ khoá xuống warn không) BỊ CHẶN bởi item này vì ngoài fgOS nửa từ khoá là toàn bộ cổng.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1js
old status: todo
kind: bug
deps: none
refs: none
