---
id: p-7a2zlfikxl
title: Thêm pointer chống-nhầm-nghĩa "orchestrator" (2 nghĩa lịch sử tách bởi ADR0026 vs ADR0029) vào…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Thêm pointer chống-nhầm-nghĩa "orchestrator" (2 nghĩa lịch sử tách bởi ADR0026 vs ADR0029) vào đúng điểm neo, không sửa docs/history cũ

Kind: bug (docs disambiguation — nguy cơ đọc sai nghĩa 1 từ vựng đã đổi nghĩa)
Risk: standard (docs-only, sửa/thêm đúng 3 file, không chạm docs/history/ frozen record ngoài 1 banner)

## Vấn đề

Từ "orchestrator" trong repo mang 2 nghĩa lịch sử KHÁC HẲN NHAU, tách bởi
mốc quyết định, không có tín hiệu rõ cho ai grep phẳng qua docs/history/:

- Nghĩa CŨ (ADR0026, retired) — vai trò quyết-định-dispatch, không cần
  soul. ADR0028 đổi tên nghĩa này thành "launcher" + thêm guard cấm dùng
  từ "orchestrator" trong prose fgOS.
- Nghĩa MỚI (ADR0029 D17, có hiệu lực từ khi 0029 được chấp nhận) —
  tầng hợp thành T0 (N-đơn-vị, ở lại), vd vai trò của
  /fgOS:retro-loop, /fgOS:merge-loop, /fgOS:discover-loop,
  /fgOS:cleanup-loop, fgos-fanout. ADR0031 gỡ guard cấm vì guard đang
  chặn chính nghĩa mới hợp lệ này.

Bằng chứng cụ thể:
- docs/decisions/index.md dòng 28-32 xác nhận đúng chain 0026→0028→0029→0031.
- docs/history/orchestrator-worker-slots/DISCUSSION.md dùng "orchestrator"
  theo nghĩa MỚI xuyên suốt, nhưng KHÔNG trích chain quyết định để tự giải
  thích.
- docs/explanation/why-the-launcher-vocabulary-word-guard-was-retired-
  right-after-tsk-1s5-fixed-it.md đã giải thích đúng, đầy đủ câu chuyện
  này nhưng KHÔNG được trỏ tới từ bất kỳ điểm nhập nào.
- >110 file dưới docs/history/ hit "orchestrator" (rg -l), rải cả trước
  lẫn sau mốc 0029 — một grep phẳng không tự phân biệt được kỷ nguyên nào.

Ghi chú phụ, KHÔNG thuộc scope item này: doc explanation ở trên đang trích
thẳng docs/decisions/0031-....md đã retired (tsk-1lv-4) — 1 trong ~124 chỗ
toàn repo còn trích file docs/decisions/00XX-*.md đã retired, vấn đề riêng
lớn hơn, không xử lý ở đây.

## Nguyên tắc xử lý

KHÔNG sửa bất kỳ file nào trong docs/history/ ngoài đúng 1 file nêu dưới
(bản ghi đông cứng). Chỉ thêm pointer tại điểm neo người đọc thật sự chạm
vào trước, không rewrite lịch sử.

## Việc cần làm

1. docs/history/orchestrator-worker-slots/DISCUSSION.md — thêm ĐÚNG 1
   dòng/khối ngắn ngay đầu file (theo pattern banner đã có tiền lệ, vd
   runtime-claim-doing-separation/CONTEXT.md's SUPERSEDED banner): nêu rõ
   "orchestrator" ở đây dùng nghĩa MỚI (ADR0029 D17, tầng hợp thành T0),
   khác nghĩa CŨ của ADR0026 (đổi tên "launcher" bởi ADR0028) — trỏ sang
   docs/decisions/index.md dòng 28-32 và docs/explanation/why-the-launcher-
   vocabulary-word-guard-was-retired-right-after-tsk-1s5-fixed-it.md.
   Không sửa nội dung kỹ thuật nào khác của file.

2. docs/explanation/why-the-launcher-vocabulary-word-guard-was-retired-
   right-after-tsk-1s5-fixed-it.md dòng 51 — sửa đúng 1 link chết: thay
   trích dẫn docs/decisions/0031-....md (đã retired) bằng trích dẫn
   docs/specs/runner.md's mục "0031 — Bỏ guard cấm từ orchestrator..."
   (dòng ~2107). Không sửa nội dung khác của file.

3. docs/specs/reading-map.md — thêm 1 dòng ngắn vào mục đang liệt kê
   docs/decisions/ (dòng có "hồ sơ quyết định dài hạn..."), nêu rằng
   "orchestrator" là 1 pinned term đã đổi nghĩa giữa chừng (0026→0028
   nghĩa cũ, 0029 nghĩa mới) — trỏ sang docs/decisions/index.md dòng
   28-32.

## Acceptance criteria

- Đúng 3 file bị sửa: docs/history/orchestrator-worker-slots/DISCUSSION.md
  (thêm banner đầu file), docs/explanation/why-the-launcher-vocabulary-
  word-guard-was-retired-right-after-tsk-1s5-fixed-it.md (sửa 1 link),
  docs/specs/reading-map.md (thêm 1 dòng pointer).
- Không file nào khác dưới docs/history/ bị đổi nội dung.
- Nội dung kỹ thuật hiện có của cả 3 file giữ nguyên byte-identical ngoài
  phần thêm/sửa nêu trên.
- Link mới trỏ tới docs/specs/runner.md's mục 0031 thật sự tồn tại đúng vị
  trí trích (không đoán số dòng, đọc lại file thật trước khi trích).

## Verify

grep xác nhận cả 3 điểm sửa tồn tại đúng nội dung; không cần chạy test
suite (docs-only, không chạm code/test).

## Footprint

docs/history/orchestrator-worker-slots/DISCUSSION.md
docs/explanation/why-the-launcher-vocabulary-word-guard-was-retired-right-after-tsk-1s5-fixed-it.md
docs/specs/reading-map.md

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4ah
old status: blocked
kind: bug
deps: none
refs: none
