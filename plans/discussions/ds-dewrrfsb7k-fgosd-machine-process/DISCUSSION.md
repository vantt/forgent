---
id: ds-dewrrfsb7k
title: "fgosd: what the long-lived process of a machine is, and what it controls"
status: open
source:
  - p-feeimsknln
  - p-kseqejvrjg
created: 2026-12-24
---

discussion: open

## 1. Trạng thái hiện tại

Mới mở ngày 2026-12-24, tách khỏi `ds-64l3h22msc` theo lệnh của owner (qua phiên supervisor). Chưa có vòng nào. Câu đầu tiên cần chốt: `fgosd` là một tiến trình giám sát thật, hay chỉ là tên của nhóm unit hệ điều hành (row `p-kseqejvrjg`).

## 2. Mục tiêu & đề bài

Chốt tiến trình sống lâu trên mỗi máy: nó có tồn tại không, nó giữ và điều khiển những gì (bus, gateway, watcher, scheduler), ai giữ nó sống, và chạy ra sao trên từng hệ điều hành.

Quyết định cũ nằm ở `ds-64l3h22msc`, ở đây chỉ dẫn mã, không chép:

- Mở lại để bàn: D7, D10, D17, D18, D8, D9. D11 đã bị `ds-5o4n4rmclt` D7 thay.
- Giữ ở gateway: REST và MCP, bus, connector, ghép máy, việc chạy một lần cho mỗi project.
- Discussion gateway không sửa; khi mở lại, nó đọc kết quả ở đây.

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Trạng thái |
|---|---|
| Tiến trình thật hay chỉ là tên nhóm: D17 (27/11) để hệ điều hành giám sát; ngày 22/12 owner mô tả `fgosd` điều khiển bus, gateway, watcher, scheduler | chưa rõ |
| Ai chạy scheduler, mỗi máy một hay mỗi project một; watcher là con của scheduler | chưa rõ |
| Windows chưa có nhịp định kỳ (`packages/distribution/rust/src/timer.rs` chỉ biết systemd và launchd), theo lời row `p-kseqejvrjg` | chưa kiểm |

## 4. Quyết định đã chốt

## 5. Q&A log

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
