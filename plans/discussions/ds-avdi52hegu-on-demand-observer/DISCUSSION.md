---
id: ds-avdi52hegu
title: "Observer theo yêu cầu: nhìn mọi agent đang chạy, ghi nhận sự việc, không đụng việc của người khác"
status: open
domain: coding
source:
  - p-xtoff5w3za
created: 2026-12-29
---

discussion: open

# Observer theo yêu cầu

## 1. Trạng thái hiện tại

Mở ngày 2026-12-29. Owner đã đồng ý hướng ở mục 4 trong chat. Còn mở các điểm ở mục 3. Shaper không hỏi lại các điểm đã chốt.

## 2. Mục tiêu & đề bài

Một vai chuyên ngồi quan sát các tiến trình khi owner gọi: đọc được mọi thứ, không ghi vào chỗ của người khác, viết báo cáo,
ghi và cập nhật backlog và friction. Nó cần công cụ nhìn vào mọi loại agent đang chạy và không được ngủ quên trong lúc đang
được giao. Hạn chế viết code, không cấm.

Bằng chứng từ đêm 28 và 29/12 (quan sát bằng tay): hai lần ngừng canh nhiều giờ, sót một seat timeout, báo sai là không có câu
hỏi cho owner, phải ghép trạng thái từ màn hình phiên, hồ sơ lượt chạy, log ticket, câu hỏi, git và tải máy. Danh sách vấn đề đã
thấy ở cuối plans/reports/analysis-261225-0824-lead-workflow-design-review.md.

## 3. Vấn đề rõ / chưa rõ

- Chưa rõ: phạm vi "đọc mọi thứ" với transcript chứa lời riêng của owner, và cách lược khi viết vào file được git theo dõi.
- Chưa rõ: quyền đọc ngoài sandbox (ví dụ /tmp, pane của phiên khác) là nới ranh giới tin cậy tới mức nào.
- Chưa rõ: observer dùng model nào và nhịp quét bao lâu.
- Chưa rõ: persona mới hay một chế độ của coach. Đề xuất đã nêu với owner: persona mới, mượn quyền và luật báo cáo của coach.
- Chưa rõ: cái gì trong watcher và session hiện có đã đủ cho lệnh chụp toàn cảnh.

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Observer chỉ chạy khi được yêu cầu, không tự chạy mặc định. |
| D2 | Đọc được mọi thứ; không ghi vào chỗ của người khác; được viết báo cáo, ghi và cập nhật backlog và friction. |
| D3 | Trong lúc đang được giao thì không được ngủ quên: có lệnh chờ đánh thức khi có chuyện đáng xem hoặc hết nhịp quét. |
| D4 | Observer không gỡ tắc; nó ghi nhận và báo supervisor hoặc owner. |
| D5 | Hạn chế viết code, không cấm; dự kiến chỉ một lệnh chụp toàn cảnh kèm chế độ chờ. |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm vai này không; chốt chỉ hoạt động khi được yêu cầu.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
