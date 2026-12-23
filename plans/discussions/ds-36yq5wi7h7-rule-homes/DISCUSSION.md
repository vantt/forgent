---
id: ds-36yq5wi7h7
title: "Each rule about how work is done has one home, and workflow is the entry point"
status: open
source:
  - p-ujgl4hfxm4
created: 2026-12-23
---

discussion: open

## 1. Trạng thái hiện tại

Mới mở. Owner đã đồng ý sáu chỗ đặt luật trong chat ngày 2026-12-23, với một điều chỉnh: mã không hardcode phán đoán.
Còn mở: workflow có phải entry point và phần quản chính của cả hệ không. Đọc row `p-ujgl4hfxm4` trước vòng đầu.

## 2. Mục tiêu & đề bài

Workflow, task-spec, skill và persona đang kể lặp và nói ngược nhau về cách làm việc. Cần một luật đặt chỗ để mỗi câu
có một chủ, rồi dọn các mâu thuẫn bằng cách xoá và trỏ, không thêm cơ chế (RUL104).

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Trạng thái |
|---|---|
| Sáu chỗ đặt, hỏi từ trên xuống, đúng câu nào thì dừng | rõ: (1) mã chỉ giữ thứ không được phép sai (quyền, việc không đảo ngược, owner đồng ý, đúng dữ liệu) và đưa công cụ, bằng chứng; (2) đúng cho nhiều việc: luật chung; (3) ràng buộc kết quả một việc: task-spec; (4) thứ tự bước: workflow; (5) cách làm: skill; (6) giọng và thái độ: persona. `AGENTS.md` ngoài phạm vi |
| Workflow là entry point và phần quản chính | chưa rõ (owner nghiêng về có) |
| Một file workflow coding chứa cả `steps` lẫn phần `kind: guide` tả cùng một việc | chưa rõ ("guide" là tên cũ của workflow, D-ADR0073) |
| Hai chỗ nói khác nhau thì bên nào thắng | chưa rõ |
| Mâu thuẫn đã kiểm: `core/agents/lead.yaml` `on_wake` bảo ghi `done` vào file plan rồi land, `fgos-lead` bảo không land trạng thái | cần sửa |
| Advisor báo, mới đọc chứ chưa kiểm lại: `shape-plan.md` với `fgos-coding-planning` về `CONTEXT.md`; `fgos-shaping` với `fgos-coding-exploring` về lúc cấp D-ID; `fgos-coding-validating` cấm review lần hai trong khi `plan.yaml` chạy; `fix-verify-red.md` còn nhắc `land --test` đã bỏ; khoảng 8% hồ sơ giao việc có nhắc task-spec | cần kiểm |

## 4. Quyết định đã chốt

## 5. Q&A log

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
