---
id: ds-manamp7ukt
title: "Land queue: các nhánh chờ land được gom lại verify một lần rồi land khi xanh"
status: open
domain: coding
source:
  - p-cafuievjnm
created: 2026-12-29
---

discussion: open

# Land queue

## 1. Trạng thái hiện tại

Mở ngày 2026-12-29 theo yêu cầu của owner, để làm sau. Chưa bàn vòng nào.

## 2. Mục tiêu & đề bài

Giảm nghẽn verify và land: mỗi nhánh đang tự trả nguyên một lượt verify và xếp hàng sau nhau vì máy có một suất verify.
Số đo (27 đến 29/12, fg-server2): 19 lượt verify tốn 14,1 giờ, có lượt 40 đến 110 phút; cửa land chỉ 0,4 giờ cho 68 lần và đã
xếp hàng từng lượt.

## 3. Vấn đề rõ / chưa rõ

- Rõ: cần gom những nhánh đang chờ, verify một lần, xanh thì land hết và báo từng head.
- Chưa rõ: ai chịu khi lô đỏ, và cách quy lỗi mà không chạy lại mọi nhánh.
- Chưa rõ: gom tối đa mấy nhánh; khi nào không chờ thêm.
- Chưa rõ: phần nào là quy trình (workflow, skill), phần nào cần công cụ.

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Làm land queue sau, không phải ngay: trước hết hết đỏ giả (p-ytwruswjbk, p-dsitfzygc6) và mỗi worktree một thư mục build (p-7uqio5zlge). |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm merge queue; đồng ý mở dòng backlog và discussion.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
