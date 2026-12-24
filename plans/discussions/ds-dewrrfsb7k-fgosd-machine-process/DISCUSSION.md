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

Vòng 4 (2026-12-24): `fgosd` là một daemon thật, mỗi máy một cái, canh mọi project trên máy; hệ điều hành vẫn canh lớp ngoài cùng của nó.
Q2 (bỏ nhịp hệ điều hành của từng project) owner chưa chọn; shaper viết tạm theo phương án bỏ. Chưa mint D-ID. Sổ câu hỏi còn ghi
`q-tz6crnvy2a` đang mở: cửa trả lời từ chối phiên này, đã nhờ ghi hộ.

## 2. Mục tiêu & đề bài

Chốt tiến trình sống lâu trên mỗi máy: nó có tồn tại không, nó giữ và điều khiển những gì (bus, gateway, watcher, scheduler), ai giữ nó sống, và chạy ra sao trên từng hệ điều hành.

Quyết định cũ nằm ở `ds-64l3h22msc`, ở đây chỉ dẫn mã, không chép:

- Mở lại để bàn: D7, D10, D17, D18, D8, D9. D11 đã bị `ds-5o4n4rmclt` D7 thay.
- Giữ ở gateway: REST và MCP, bus, connector, ghép máy, việc chạy một lần cho mỗi project.
- Discussion gateway không sửa; khi mở lại, nó đọc kết quả ở đây.

Ràng buộc của owner (vòng 4): mỗi máy đúng một `fgosd`, canh mọi project trên máy đó.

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
| Q1: tiến trình thật hay chỉ là tên nhóm | owner chọn tiến trình thật (vòng 2); mint D-ID khi giữ qua thêm một vòng |
| Q2: bỏ nhịp hệ điều hành của từng project khi đã có `fgosd`, hay giữ làm lưới an toàn (D8 của `ds-64l3h22msc`) | đang hỏi owner; shaper khuyên bỏ |
| `fgosd` chạy bản release nào khi các project dùng bản khác nhau (F8), và nâng cấp nó ra sao | chưa bàn; giả định: gọi scheduler của từng project bằng bản release của project đó |
| Scheduler mỗi project một hay mỗi máy một | giả định: vẫn mỗi project một bảng việc và một bộ khoá (F4); chỉ nguồn nhịp đổi |
| `fgosd` chết thì các tiến trình con chết theo hay được nhận lại | cho planner; hành vi cần có: dựng lại xong thì mọi phần chạy lại, không có bản thứ hai của cùng một phần |
| Cách Windows giữ `fgosd` sống: Task Scheduler theo người dùng, có cần quyền admin không, có chạy khi chưa đăng nhập không | chưa kiểm |

### Hình dạng đề xuất (vòng 2, chưa chốt)

1. **Hệ điều hành chỉ làm một việc:** giữ `fgosd` sống, bằng một mục cài đặt cho mỗi máy.
2. **`fgosd` nắm phần còn lại:** nó biết máy này cần có gì (project nào, máy nào đã ghép, phần nào bật), so với cái đang chạy, rồi tự
   bật, tắt, dựng lại cho khớp. Nó không làm việc nghiệp vụ.
3. **Khôi phục sớm nhất, giống nhau trên ba hệ:** tách `fgosd` làm hai tiến trình. Một tiến trình canh rất nhỏ, chỉ dựng lại tiến trình
   chính khi nó chết hoặc treo; hệ điều hành chỉ phải lo khi chính tiến trình canh chết. Nhờ vậy Windows cũng khôi phục trong vài
   giây ở trường hợp thường gặp, thay vì 1 phút (F3). Thay phần "phát hiện treo" riêng cho từng hệ của D18.
4. **Cài lần đầu:** `fgctl init` hoặc `fgos doctor --fix` đặt mục cài đặt duy nhất đó và ghi project vào danh sách của máy.

5. **Một `fgosd` cho mọi project (ràng buộc owner, vòng 4), kéo theo:**
   - Gateway, bus, connector: mỗi máy một cái, dùng chung cho mọi project. Nhịp: `fgosd` phát cho từng project.
   - Danh sách project nằm ở cấp máy, không nằm trong project nào. Thêm hoặc bớt project không phải khởi động lại `fgosd`.
   - Project hỏng (thư mục mất, cấu hình sai, việc treo) chỉ project đó bị bỏ qua và được báo; các project khác vẫn có nhịp đúng giờ.
   - `fgosd` không nạp code hay cấu hình của project vào trong nó: nó gọi bản `fgos` mà project đó đã kích hoạt, trong tiến trình riêng.
   - Bản `fgosd` là của máy, không theo project nào. Còn mở: ai nâng cấp nó (F8).

### Phương án đã loại

- Gộp gateway và bus vào trong cùng một tiến trình `fgosd`: owner đã chọn mỗi phần một tiến trình con (`ds-64l3h22msc`, 27/11 17:38).
- Linux và macOS để hệ điều hành giữ, chỉ Windows có `fgosd` thật: phải nuôi hai cơ chế cho cùng một việc.

## 4. Quyết định đã chốt

## 5. Q&A log

- 2026-12-24 11:55 (vòng 1) — Shaper khảo sát (F1-F8) và hỏi Q1 (`q-tz6crnvy2a`). Khuyên tiến trình thật, rất mỏng; ngược với lời khuyên của
  shaper trước (`ds-64l3h22msc` D17, `ds-wp7ibx6xtx` vòng 6), vì Windows (F1-F3) và chỗ hở bật tắt connector (F7) chưa được tính khi đó.

- 2026-12-24 (vòng 2) — Owner: "đầu tiên là cần 1 daemon luôn được sống và được khôi phục sớm nhất và nó hiểu và biết cách để setup các
  cơ chế còn lại. tại sao cần? -> vì ít phụ thuộc quá nhiều vào setup trên hệ điều hành. tất nhiên không chối bỏ việc sử dụng vừa phải, vừa đủ
  vào hệ điều hành. nhưng vì đó logic riêng nên nếu có 1 đơn vị nội bộ nắm sẽ tốt hơn." Shaper hiểu là chọn A của Q1, đề xuất hình dạng ở §3
  và hỏi Q2.

- 2026-12-24 (vòng 3) — Owner: "vậy không nhờ OS canh fgosd?" Shaper: vẫn nhờ, một mục cho mỗi máy: bật lúc máy khởi động và dựng lại lớp
  ngoài cùng. Q2 chỉ bỏ nhịp riêng của từng project.
- 2026-12-24 (vòng 4) — Owner: "cần nhớ 1 điểm quan trọng: fgosd là canh mọi project trên cùng 1 máy." Ghi thành ràng buộc ở §2 và hệ quả
  ở §3. Q2 chưa được trả lời trực tiếp; viết tạm theo phương án bỏ.

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
