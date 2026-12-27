---
id: ds-lorujvg22u
title: "Cửa ghi tài liệu của lõi (documentation H2, bước 2): ý thiết kế của owner"
status: open
source:
  - p-ixrbglli5o
created: 2026-12-27
---

# Cửa ghi tài liệu của lõi — Discussion

discussion: open

## 1. Trạng thái hiện tại

Miền: coding. Vòng 1 (27/12): shaper đã đọc kế hoạch nháp, spec và mã, và chạy thử cửa. Chưa chốt gì. Đang chờ owner kể ý
thiết kế của mình (Q1, `q-kfc7wye4u6`). Phát hiện chính: phần tìm theo nghĩa của cửa không chạy được trong phiên bị giới hạn ghi (F2), nên con
số "11 lượt" không chứng minh cửa ít được dùng (F3). Kế hoạch nháp chưa tính tới điều này.

## 2. Mục tiêu & đề bài

Ngày 27/12 owner đồng ý mở thảo luận về cửa ghi tài liệu trước khi kế hoạch nháp
`plans/261127-1003-h2-step2-core-write-door` được duyệt: kế hoạch đã được làm mới mà chưa qua thảo luận, nên các ý
thiết kế của owner chưa được ghi lại. Sau khi thảo luận chốt, planner cập nhật kế hoạch hiện có (giữ D1-D11 của kế
hoạch trừ khi thảo luận lật lại), không viết lại. Kế hoạch giữ `draft`; câu `q-c5xmzcyh3a` chưa được trả lời.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| F1 | Cửa hiện nay là một quy trình viết sẵn (tìm, đọc, ghi thêm hoặc xin mở tài liệu mới) và một dòng nhắc mọi agent. Không có gì chặn người bỏ qua cửa | rõ | `core/skills/_shared/write-door.md`; `core/instructions/documentation-door.md`; D4 của kế hoạch |
| F2 | Trong phiên shaper này, `fgos doc locate` trả `state: broken`, 0 ứng viên, vì không ghi được chỉ mục (`Read-only file system`). Chỉ phần quét chữ còn chạy. Mỗi worktree có chỉ mục riêng; chỉ mục của main checkout sẵn sàng (43.043 đoạn) nhưng worktree không dùng tới | rõ cho phiên này; worker và lead chưa thử | chạy thật 27/12; `docs/platform/semantic-search/spec.md`, dòng "Per-worktree index" |
| F3 | Kho số đo có 11 lượt locate từ 24/11. Lượt hỏng ở F2 không được ghi ở worktree lẫn main, nên 11 là số tối thiểu | rõ | `fgos metrics query --kind fgos.doc.locate` ở cả hai nơi |
| F4 | Từ 01/12 có 686 commit (không kể merge) chạm `docs/`, trong đó 660 chạm `docs/platform/`. Người ghi rút kinh nghiệm chỉ viết vào `docs/knowledge`, `docs/how-to`, `docs/explanation`. Số này gồm cả file được sinh ra | rõ về số; chưa biết bao nhiêu commit nên qua cửa | `git log --since=2026-12-01 --no-merges -- docs` |
| F5 | Kế hoạch nháp (pha 8 và 6) sửa đường rút kinh nghiệm rồi đo trên 5 plan; nếu worker không gọi được locate thì dừng và báo | rõ | pha 6, bước 2 |
| O1 | Ý thiết kế của owner cho cửa ghi | chờ owner, Q1 (`q-kfc7wye4u6`) | |
| O2 | Cửa nhắm người ghi nào trước: người rút kinh nghiệm, hay mọi agent sửa spec trong lúc làm việc | chưa rõ, sau O1 | F4 |
| O3 | Phiên trong worktree lấy chỉ mục ở đâu để tìm được | chưa rõ | F2 |

## 4. Quyết định đã chốt

## 5. Q&A log

- 2026-12-27 08:28Z, vòng 1. Shaper soát hiện trạng (F1-F5) và hỏi owner Q1: những ý thiết kế nào của owner cho cửa ghi tài
  liệu chưa có trong kế hoạch. Chưa có trả lời.

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
