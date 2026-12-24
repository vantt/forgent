---
id: ds-2zp4wajcnj
title: "A new Claude CLI version closes session type and mail wake: what is being protected, and how should a new version be accepted"
status: open
source:
  - p-7r4yxkqx3e
created: 2026-12-24
---

discussion: open

## 1. Trạng thái hiện tại

Mới mở ngày 2026-12-24 theo lệnh của owner (qua phiên supervisor), từ row `p-7r4yxkqx3e`. Chưa có vòng nào.

## 2. Mục tiêu & đề bài

Owner hỏi: vì sao cấm gõ vào phiên chạy bản CLI chưa ai thử, và cần bảo vệ cái gì. Hiện `claude.rs` nhận 2.1.353, 2.1.339, 2.1.337, 2.1.334, 2.1.332; máy đang chạy 2.1.357, và `typed_wake` (`pane_io.rs`) từ chối `untested-cli-version` trước khi đọc màn hình.

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Trạng thái |
|---|---|
| Thứ cần bảo vệ: không trộn vào chữ người đang gõ, không Enter trúng hộp thoại, không chen lúc agent bận; cả ba đọc từ chữ trên màn hình | đọc từ mã, chưa bàn với owner |
| Giữ danh sách version thêm tay, hay máy tự ghi màn hình, kiểm và nhận bản mới | chưa rõ |
| Đã có lần nào đọc sai thật trên bản chưa thử chưa | chưa kiểm |

## 4. Quyết định đã chốt

## 5. Q&A log

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
