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

Vòng 1 (2026-12-24): shaper đọc quyết định cũ, code và tài liệu Windows; chưa chốt gì. Đang chờ owner trả lời Q1 (`q-tz6crnvy2a`):
`fgosd` là tiến trình thật nhưng rất mỏng (shaper khuyên), hay hệ điều hành giữ từng tiến trình và `fgosd` chỉ là tên nhóm. Q1 chặn gần
hết phần còn lại; các câu ở §3 ghi "sau Q1" chờ câu này.

## 2. Mục tiêu & đề bài

Chốt tiến trình sống lâu trên mỗi máy: nó có tồn tại không, nó giữ và điều khiển những gì (bus, gateway, watcher, scheduler), ai giữ nó sống, và chạy ra sao trên từng hệ điều hành.

Quyết định cũ nằm ở `ds-64l3h22msc`, ở đây chỉ dẫn mã, không chép:

- Mở lại để bàn: D7, D10, D17, D18, D8, D9. D11 đã bị `ds-5o4n4rmclt` D7 thay.
- Giữ ở gateway: REST và MCP, bus, connector, ghép máy, việc chạy một lần cho mỗi project.
- Discussion gateway không sửa; khi mở lại, nó đọc kết quả ở đây.

## 3. Vấn đề rõ / chưa rõ

### Sự thật đã kiểm (vòng 1)

| # | Sự thật | Nguồn |
|---|---|---|
| F1 | Windows không có nhịp nào: `Host::scheduler()` trả `None` ngoài Linux và macOS | `packages/distribution/rust/src/timer.rs:556-574` |
| F2 | Windows là hệ được hỗ trợ (native), không cần quyền admin khi cài | `docs/platform/packaging-distribution/spec.md`, RUL16 |
| F3 | Task Scheduler của Windows dựng lại tác vụ hỏng sớm nhất sau 1 phút | [Microsoft, Interval (restartType)](https://learn.microsoft.com/en-us/windows/win32/taskschd/taskschedulerschema-interval-restarttype-element) |
| F4 | Hiện mỗi project có một nhịp hệ điều hành 60 giây, gọi `fgos scheduler pulse` bằng đúng bản release của project đó | unit `fgos-scheduler-*.service` trên fg-server2; `docs/platform/scheduler/spec.md` |
| F5 | Watcher là một việc (`detect`) trong bảng việc của scheduler, không phải tiến trình sống lâu; `fgosd` không trực tiếp giữ watcher | `docs/platform/scheduler/spec.md` §5 |
| F6 | Scheduler nhận nhịp qua cổng `Pulse`, đổi nguồn nhịp không phải viết lại scheduler | `docs/platform/scheduler/spec.md` §3; `ds-5o4n4rmclt` D7 |
| F7 | D16 của `ds-64l3h22msc` nói `fgosd` bật và tắt connector theo máy đã ghép; D17 nói `fgosd` chỉ là tên. Hai điều này hở: không còn ai bật tắt | `ds-64l3h22msc` §4 |
| F8 | Trên fg-server2, hai project đang dùng hai bản release khác nhau, còn `fgosd` là của máy | `activation.json` của `forgent` và `doors-audit-fixture` |

### Câu cần chốt

| Vấn đề | Trạng thái |
|---|---|
| Q1: tiến trình thật hay chỉ là tên nhóm | hỏi owner, `q-tz6crnvy2a`; shaper nghiêng về tiến trình thật, rất mỏng |
| Nhịp hệ điều hành trên Linux và macOS có giữ làm lưới an toàn khi đã có `fgosd` không (D8 của `ds-64l3h22msc`) | sau Q1 |
| `fgosd` chạy bản release nào khi các project dùng bản khác nhau (F8), và nâng cấp nó ra sao | sau Q1; giả định: gọi scheduler của từng project bằng bản release của project đó |
| Scheduler mỗi project một hay mỗi máy một | giả định: vẫn mỗi project một bảng việc và một bộ khoá (F4); chỉ nguồn nhịp đổi |
| `fgosd` chết thì các tiến trình con chết theo hay được nhận lại | sau Q1; cho planner nếu owner không quan tâm |
| Cách Windows giữ `fgosd` sống: Task Scheduler theo người dùng, có cần quyền admin không, có chạy khi chưa đăng nhập không | chưa kiểm |

### Phương án đã loại

- Gộp gateway và bus vào trong cùng một tiến trình `fgosd`: owner đã chọn mỗi phần một tiến trình con (`ds-64l3h22msc`, 27/11 17:38).
- Linux và macOS để hệ điều hành giữ, chỉ Windows có `fgosd` thật: phải nuôi hai cơ chế cho cùng một việc.

## 4. Quyết định đã chốt

## 5. Q&A log

- 2026-12-24 11:55 (vòng 1) — Shaper khảo sát (F1-F8) và hỏi Q1 (`q-tz6crnvy2a`). Khuyên tiến trình thật, rất mỏng; ngược với lời khuyên của
  shaper trước (`ds-64l3h22msc` D17, `ds-wp7ibx6xtx` vòng 6), vì Windows (F1-F3) và chỗ hở bật tắt connector (F7) chưa được tính khi đó.

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
