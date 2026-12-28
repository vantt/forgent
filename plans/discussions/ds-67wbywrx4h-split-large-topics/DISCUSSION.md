---
id: ds-67wbywrx4h
title: "Shaper và planner tách được vấn đề quá lớn thành nhiều item và discussion nhỏ, khi owner yêu cầu hoặc đồng ý"
status: open
domain: coding
source:
  - p-oeoxkrbqg6
created: 2026-12-28
planner: head:shaper-ds-67wbywrx4h
host: fg-server2-jdp2bv
---

discussion: open

# Tách vấn đề quá lớn

## 1. Trạng thái hiện tại

Mở ngày 2026-12-28. Owner đã nêu yêu cầu và chốt các điểm ở mục 4 trong chat, trước khi discussion này được tạo. Còn mở:
các điểm chưa rõ ở mục 3. Shaper không hỏi lại các điểm đã chốt.

## 2. Mục tiêu & đề bài

Một shaper hoặc planner đang làm việc, thấy vấn đề quá lớn, có thể tách nó thành các vấn đề nhỏ hơn: tạo item và
discussion mới, chuyển nội dung đã bàn sang đó, và để tham chiếu ở discussion, item, plan cũ. Làm bằng prose và skill,
không thêm code.

## 3. Vấn đề rõ / chưa rõ

- Chưa rõ: shaper hoặc planner có được phép ghi một discussion mới bằng các cửa hiện có không.
- Chưa rõ: ai mở shaper cho discussion con, và planner đang viết plan tách thì plan cũ xử lý ra sao.
- Chưa rõ: `fgos-coding-shaping` trỏ tới mục "split-list" của `fgos-coding-planning` step 4 mà tìm nhanh không thấy.

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-28) |
|---|---|
| D1 | Không agent nào tự tách: owner yêu cầu, hoặc agent đề nghị cách cắt và owner đồng ý. |
| D2 | Chuyển hẳn nội dung sang chỗ mới, không đánh dấu rồi giữ: mỗi nội dung chỉ có một chỗ chứa. |
| D3 | Chỗ cũ chỉ còn tham chiếu: quyết định đã chuyển giữ mã và nơi mới thay cho chữ, nhật ký thành một dòng trỏ, kèm commit trước khi tách. |
| D4 | Nội dung dùng chung cho nhiều phần nằm một chỗ, các phần khác trỏ về. |
| D5 | Discussion đã settled và có plan đang chạy thì không tách. |
| D6 | Luật chỉ ghi thêm của bảng quyết định và nhật ký hỏi đáp có đúng một ngoại lệ là việc tách này. |
| D7 | Làm bằng prose và skill, không thêm code; dùng lệnh sẵn có, lệnh nào không làm được thì báo owner. |

## 5. Q&A log

- 2026-12-28: owner chọn cách chuyển hẳn sau khi hỏi về rủi ro trùng kiến thức và agent đọc nhầm bản cũ.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
