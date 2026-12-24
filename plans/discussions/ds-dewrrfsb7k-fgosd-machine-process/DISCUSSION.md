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

Vòng 5 (2026-12-24): chốt D1 (`fgosd` là daemon thật) và D2 (mỗi máy một cái, canh mọi project). Owner chọn A cho Q2: bỏ nhịp hệ điều hành
của từng project; giữ thêm một vòng rồi mint. §6 và §7 đã viết đủ để owner xem cả bức tranh. Kế tiếp: owner xem, rồi lên main và xin `Approve`.
Sổ câu hỏi còn ghi `q-tz6crnvy2a` đang mở: cửa trả lời từ chối phiên này, đã nhờ ghi hộ.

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

| F9 | `fgos gateway start` tự biên dịch gateway từ mã nguồn; bản release không kèm file chạy của gateway | `apps/fgos/src/wiring/gateway_control.rs:379`; `docs/platform/packaging-distribution/spec.md` |

### Câu cần chốt

| Vấn đề | Trạng thái |
|---|---|
| Q1: tiến trình thật hay chỉ là tên nhóm | chốt, D1 |
| Q2: bỏ nhịp hệ điều hành của từng project khi đã có `fgosd` (thay D8 của `ds-64l3h22msc` ở phần này) | owner chọn bỏ (A, vòng 5); chờ giữ qua một vòng |
| `fgosd` chạy bản release nào khi các project dùng bản khác nhau (F8) | shaper đề xuất (vòng 5): bản mới nhất mà một project trên máy đã kích hoạt; không tự lùi, trừ khi bản mới không lên được thì về bản trước |
| Scheduler mỗi project một hay mỗi máy một | mỗi project một bảng việc và một bộ khoá như hiện nay (F4); chỉ nguồn nhịp đổi |
| `fgosd` chết thì các tiến trình con chết theo hay được nhận lại | cho planner; hành vi cần có: dựng lại xong thì mọi phần chạy lại, không có bản thứ hai của cùng một phần |
| Cách Windows giữ `fgosd` sống | đề xuất: Task Scheduler, bật khi người dùng đăng nhập, không cần admin (theo RUL16). Chưa thấy tài liệu Microsoft xác nhận quyền cần có; planner phải thử trên Windows thật |

### Hình dạng đề xuất (vòng 2-4; bản tổng hợp ở §6)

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

| D | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | `fgosd` là một daemon thật của fgOS: nó nắm cách dựng, giữ và khôi phục các phần còn lại. Hệ điều hành chỉ dùng vừa đủ: bật lúc máy lên và giữ lớp ngoài cùng sống. Thay D17 của `ds-64l3h22msc` | 2→5 | owner, vòng 2; giữ qua vòng 3-5 |
| D2 | Mỗi máy đúng một `fgosd`, canh mọi project trên máy đó | 4→5 | owner, vòng 4 |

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

- 2026-12-24 (vòng 5) — Owner: "A" (Q2: bỏ hẳn nhịp riêng của từng project). Mint D1, D2. Shaper viết §6, §7 và tự quyết hai điểm kỹ thuật:
  bản `fgosd` theo bản mới nhất đã kích hoạt trên máy; đợt đầu chỉ gồm daemon và nhịp (F9).

## 6. Thiết kế đã chốt {#design}

Bản nháp chờ owner xem; phần chưa có D-ID ghi rõ.

Mỗi máy có đúng một `fgosd` (D2), một daemon của fgOS giữ mọi phần sống lâu và phát nhịp cho mọi project trên máy (D1).

```mermaid
flowchart TD
  OS[Hệ điều hành: một mục cài đặt mỗi máy] --> G[Tiến trình canh, rất nhỏ]
  G --> F[fgosd]
  F -->|nhịp 60 giây| P1[scheduler của project 1, bản fgOS của project 1]
  F -->|nhịp 60 giây| P2[scheduler của project 2, bản fgOS của project 2]
  F -.đợt sau.-> GW[gateway]
  F -.đợt sau.-> B[bus]
  F -.đợt sau.-> C[connector, chỉ khi có máy đã ghép]
```

- **Lớp canh.** Hệ điều hành bật và giữ tiến trình canh. Tiến trình canh chỉ làm một việc: dựng lại `fgosd` khi nó chết hoặc treo. Nó không đọc
  cấu hình project, không mở mạng. (đề xuất vòng 2)
- **`fgosd` đối chiếu rồi sửa.** Nó so "máy này cần chạy gì" với "đang chạy gì" và tự bật, tắt, dựng lại, giãn dần khi hỏng liên tiếp nhưng
  không bao giờ bỏ cuộc. Mỗi lần một phần chết hay được dựng lại đều có ghi lý do.
- **Nhịp.** Mỗi 60 giây, `fgosd` gọi `scheduler pulse` của từng project bằng bản fgOS project đó đã kích hoạt, trong tiến trình riêng, có hạn
  giờ. Mục nhịp riêng của từng project trong hệ điều hành bị gỡ (Q2), và chỉ gỡ khi `fgosd` trên máy đó đã phát được nhịp. Việc của
  scheduler, trong đó có watcher, không đổi.
- **Cách ly project.** Project hỏng thì bị bỏ qua và báo lên; các project khác vẫn đúng nhịp.
- **Không làm việc nghiệp vụ.** `fgosd` không phát hiện, không quyết định, không đo; mỗi việc thêm là một lý do để chết.
- **Bản chạy.** Bản mới nhất mà một project trên máy đã kích hoạt; bản mới không lên được thì về bản trước. (đề xuất vòng 5)
- **Khi `fgosd` hỏng hẳn.** Việc định kỳ của mọi project trên máy dừng. `fgos doctor` ở bất kỳ project nào báo lỗi rõ kèm cách sửa. Dữ
  liệu không mất.

Với các quyết định cũ của `ds-64l3h22msc`:

| Cũ | Kết quả |
|---|---|
| D7 (daemon giữ các tiến trình con) | trở lại hiệu lực, thêm tiến trình canh |
| D8 (một cửa ghi mục cài đặt của hệ điều hành) | giữ phần một cửa; bỏ phần "nhịp hệ điều hành làm lưới an toàn" |
| D9 (tên `fgosd`, lệnh `fgos daemon start/stop/status`) | giữ |
| D10 (con là gateway, bus, connector) | giữ; các phần này gắn vào ở đợt của cụm gateway |
| D17 (hệ điều hành giữ từng con) | thay bằng D1 |
| D18 (công thức giữ sống bằng hệ điều hành) | chỉ còn áp cho lớp ngoài cùng; với các con, `fgosd` lo. Giới hạn RAM từng con: để planner của cụm gateway |

### Tiêu chí nghiệm thu (nháp)

1. `[core]` Giết `fgosd` thì nó chạy lại và phát nhịp tiếp trong 10 giây, trên Linux, macOS và Windows; `fgosd` treo cũng được dựng lại.
2. `[core]` Giết cả tiến trình canh thì hệ điều hành dựng lại; trên Windows chấp nhận tới khoảng 1-2 phút.
3. `[core]` Hai project dùng hai bản fgOS khác nhau trên một máy đều nhận nhịp mỗi 60 giây; làm hỏng một project không làm trễ project kia.
4. `[core]` Mỗi máy chỉ còn một mục cài đặt của fgOS trong hệ điều hành; nâng cấp từ bản cũ gỡ các mục cũ và không bỏ lỡ quá một nhịp.
5. `[core]` Không bao giờ có hai `fgosd` cùng chạy trên một máy của cùng người dùng.
6. `[core]` `fgosd` không chạy thì `fgos doctor` báo lỗi, `--fix` sửa được; `fgos daemon status` cho thấy từng phần và lần chết gần nhất.
7. `[core][live-proof: supervisor]` Sau khi kích hoạt bản có `fgosd`, khởi động lại máy thì nhịp tự có lại (Windows: sau khi đăng nhập).

## 7. Danh mục hạng mục / task {#tasks}

### Daemon và nhịp {#task-daemon-and-pulse}

- **Mục tiêu:** tiến trình canh, `fgosd`, danh sách project của máy, nhịp cho mọi project, lệnh `fgos daemon`, dòng doctor, gỡ nhịp cũ, trên cả ba hệ.
- **Quyết định:** D1, D2, Q2.
- **Liên quan:** cụm gateway (`ds-64l3h22msc`, `p-i33nf2avje`) gắn gateway, bus, connector vào sau. Không gộp vào đợt này vì release chưa kèm file
  chạy của gateway (F9), còn bus và connector chưa chọn thư viện.
- **Cửa cần khai báo:** component `fgosd` (đã duyệt ở `q-7unthrvp6b`, D12 của `ds-64l3h22msc`); cửa `managed timer` đổi thành cửa ghi mục cài đặt.
- **Kiểm (nháp):** test của crate mới, test của `packages/distribution/rust/src/timer.rs`, và test giết tiến trình trong CI của ba hệ.
