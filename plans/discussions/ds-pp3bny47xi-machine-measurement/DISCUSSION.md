---
id: ds-pp3bny47xi
title: "Một phép đo tài nguyên máy: dung lượng theo filesystem, cổng mở phiên và keeper cùng đọc, cảnh báo trước khi đầy"
status: open
source:
  - p-7un4dbrpoo
created: 2026-12-29
planner: head:shaper-machine-measurement
host: fg-server2-jdp2bv
---

## 1. Trạng thái hiện tại

Owner đã chốt hướng trong chat ngày 2026-12-29 (§4). Chưa thiết kế. Còn mở: bốn điểm ở §3.

## 2. Mục tiêu & đề bài

Ba nơi đang tự đọc dung lượng đĩa, mỗi nơi một kiểu, và không nơi nào cảnh báo trước khi đầy. Gom về một phép đo tài nguyên máy: đo mỗi filesystem mà fgOS ghi vào đúng một lần (kể cả `/tmp`), cổng mở phiên và keeper quyết định từ số đó, và có cảnh báo trước khi chạm sàn. Ngày 2026-12-29 quota `/tmp` của fg-server2 đã hết mà không có cảnh báo nào.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái |
|---|---|---|
| C1 | Job `presence measure` chỉ đọc dung lượng của checkout chính (`run_measure`, `apps/fgos/src/wiring/supervision.rs`); keeper đọc `disk_protected_dirs`; cổng mở phiên đọc `start_write_dirs` | rõ |
| C2 | `disk_space` dùng `statvfs` nhưng bỏ inode; không nơi nào đọc quota của user trên `/tmp` | rõ |
| C3 | Convention `buildDirectories` chỉ khai cache build; `/tmp`, `~/.cache/fgos-confinement`, `.fgos/assignments`, `target` của checkout chính và `CARGO_TARGET_DIR` không được khai | rõ |
| U1 | Số đo cũ bao lâu thì cổng mở phiên không tin và phải tự đo | chưa rõ |
| U2 | Một máy nhiều project: ai đo đường dẫn của ai, khi `measure` bỏ lượt vì project khác vừa đo | chưa rõ |
| U3 | Ngưỡng cảnh báo và người nhận | chưa rõ |
| U4 | Dạng khai báo thư mục kèm chủ sở hữu và lệnh dọn | chưa rõ |

## 4. Quyết định đã chốt

| ID | Quyết định |
|---|---|
| D1 | Một phép đo; cổng mở phiên và keeper cùng đọc nó (owner chọn gom, không giữ ba nơi đọc) |
| D2 | Đo theo filesystem, mỗi filesystem một lần, chỉ những filesystem fgOS có ghi vào |
| D3 | Phép đo mỗi phút chỉ lấy số rẻ, không duyệt cây thư mục |
| D4 | Component nào ghi vào thư mục thì khai thư mục đó; mở rộng `buildDirectories`, không tạo danh sách mới |

Ngoài phạm vi: lệnh dọn mới cho những thư mục chưa có lệnh dọn là một plan sau.

## 5. Q&A log

- 2026-12-29 11:48 — Owner đồng ý D1 đến D4 và bảo mở dòng backlog cùng shaper.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có. Đọc trước khi thiết kế: `plans/discussions/ds-wp7ibx6xtx-free-lead-slots-trusted-capacity/DISCUSSION.md` và plan `261222-1321-free-agent-slots-per-machine` (nguồn gốc job `measure`), plan `261227-1520-disk-floor-per-filesystem`, discussion `ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup`. Dòng liên quan: `p-54ilseqmjr`, `p-krvypnakvz`, `p-isgymk7mgn`, `p-koquzbgoiq`.
