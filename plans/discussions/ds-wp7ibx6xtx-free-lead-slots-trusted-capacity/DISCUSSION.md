---
id: ds-wp7ibx6xtx
title: "Free lead slots: a trusted way to tell how many processes each machine can still carry, published so another machine can place a claim"
status: open
source:
  - p-ylxxt3ehx3
created: 2026-12-22
---

discussion: open

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-22). Owner chỉnh hướng: con số phải **tính từ năng lực thật của máy theo thời gian thực**, và nên đo thông
lượng ứng với phần cứng và số agent cùng chạy. Phương án A của vòng 1 (công bố lại luật nhận việc với trần đặt tay) trả lời
sai câu hỏi; `q-fuszrk5get` đã huỷ. Ý này owner đã chốt từ 2026-11-26 (`ds-ipvis4jkpc` D13: không dùng số cố định); row
`p-kvqp2ih4mf` đóng `done` nhưng plan 261205-1653 chỉ thêm sàn RAM và đĩa, trần cố định vẫn còn. Shaper bỏ sót điều này ở
vòng 1. Đề xuất hiện tại: vòng điều khiển ở §3 "Hướng vòng 2".

Đang mở (hỏi trong hội thoại, chưa vào kho câu hỏi): Q7 — tối ưu tổng việc xong mỗi giờ hay thời gian xong của từng việc.

## 2. Mục tiêu & đề bài

Một plan được **gợi ý** cho máy B (ưu tiên mềm, không phải ghim cứng) chỉ nên chờ B khi B còn sống **và** thật sự nhận
thêm được một lead (phiên dẫn một plan); nếu không, máy khác lấy ngay. Hôm nay máy khác chỉ biết B còn sống. Thảo luận
này chốt "nhận thêm được" nghĩa là gì, và B công bố điều đó thế nào để máy khác tin được. Nguồn: row `p-ylxxt3ehx3`;
nối tiếp `ds-czb3fvckeo` (gợi ý máy, V21) và plan `261221-1051-host-aware-claims` (tiêu chí 9, nửa "còn chỗ" là nợ).

## 3. Vấn đề rõ / chưa rõ

### Sự thật đã kiểm

| # | Sự thật | Bằng chứng |
|---|---|---|
| F1 | Mỗi máy đã có sẵn một luật nhận plan, chạy tươi trước từng plan: còn chỗ lead (`maxLeads`, cộng chỗ dành riêng cho plan nhỏ `fastLaneLeads`) → còn chỗ worker (lane) → RAM và đĩa trên sàn | `ready_plan_hold` trong `packages/supervision/rust/src/wake.rs`; `capacity_hold` trong `packages/process/rust/src/facts.rs` |
| F2 | Sàn tài nguyên chỉ trả lời "bây giờ bắt đầu thêm một cái được không" (mặc định 1024 MiB RAM; đĩa 20 GiB ở repo này). Nó không đếm được "còn mấy cái" | `core/config-standard/supervisor.yaml`, `.fgos/config.yaml` |
| F3 | Có **hai** nơi đọc gợi ý, không phải một: lúc nhận plan `ready` (`preference_holds`) và lúc giành claim của máy đã chết (`claim_moves` trong `watcher.rs`). Nơi thứ hai chỉ xét "còn sống" | `packages/supervision/rust/src/portfolio.rs`, `watcher.rs` |
| F4 | `preference_holds` đang đoán máy kia bận bằng cách đếm plan đang chạy ở đó so với `maxLeads` **của máy này**; nó không thấy plan nhỏ, planner, lane, RAM hay đĩa của máy kia | `portfolio.rs` |
| F5 | Presence ra origin khoảng **5 phút** một lần, không phải 60 giây như ghi lúc mở: job pulse 60 giây nhưng cửa chỉ cho publish mỗi T/6 = 300 giây | `heartbeat_if_due` trong `apps/fgos/src/wiring/presence.rs`; 12 commit gần nhất của ref cách nhau 5-9 phút |
| F6 | Máy đọc bản cũ gặp bản ghi có thêm trường nằm trong phần ký: chữ ký sai → `Invalid` → `unknown`. Hệ quả ở máy cũ: bỏ gợi ý, **không** giành claim, và báo owner một dòng cho mỗi claim | `check()`, `survey()` trong `packages/identity/rust/src/presence.rs`; `ClaimMove::PresenceUnknown` |
| F7 | Đổi domain chữ ký sang `fgos-presence/2` không giúp gì máy cũ: nó vẫn từ chối, vẫn ra `unknown` như F6 | suy ra từ code F6, chưa chạy thử |
| F8 | Job presence **không có công tắc**, còn job nhận việc (`keep`) theo `watcher.enabled` (mặc định `false`). Một máy tắt watcher vẫn "sống" mà không tự nhận plan nào: gợi ý cho nó sẽ giữ plan vô hạn, và claim chết gợi ý cho nó cũng không ai giành | `core/config-standard/scheduler.yaml` |

### Số đo (2026-12-22, fg-server: 24 nhân, 31,4 GiB RAM)

- Tiến trình Claude của một head (chính phiên shaper này): đỉnh 254 MiB. **Mới đo một head, là shaper, trong vài phút
  đầu**; từ trong sandbox không thấy tiến trình của lead khác nên chưa đo được lead, plan nhỏ và planner.
- Thứ nặng là việc lead **chạy sau đó**: một lượt test JS đạt đỉnh 5977 MiB ở 6 luồng
  (`plans/261213-0816-narrow-test-evidence/reports/phase-03-release-memory.md`). Tức hơn 20 lần tiến trình head.
- RAM còn dùng được lúc đo: 22,5-23 GiB. Chia cho cỡ một head ra khoảng 85 chỗ, trong khi `maxLeads` ở repo này là 3: con số
  "đo được" sẽ không bao giờ là cái chặn, trừ khi RAM đã xuống dưới sàn, mà sàn (F2) đã bắt được.

### Hướng vòng 2: máy tự tìm mức song song (đề xuất)

Đo trên fg-server, 19-22/12: 39 lượt test cargo gần như cùng khối lượng (1.600-2.300 giây CPU), ghép với `sar` cửa sổ 10
phút (507 cửa sổ). Đã bỏ một lượt 2.648 giây vì lệch hẳn. Tương quan hạng (Spearman) với thời gian chạy:

| Yếu tố | Tương quan | Đọc là |
|---|---|---|
| Áp lực đĩa (PSI io: % thời gian có tiến trình phải chờ đĩa) | 0,84 | mạnh nhất |
| Áp lực RAM (PSI memory) | 0,59 | có |
| Áp lực CPU (PSI cpu) | -0,22 | không phải cái chặn |
| Số agent cùng chạy | -0,03 | không thấy liên hệ |

| Áp lực đĩa | Số lượt | Thời gian trung vị |
|---|---|---|
| dưới 20% | 11 | 714 giây |
| 20-30% | 10 | 793 giây |
| 30-45% | 10 | 890 giây |
| trên 45% | 8 | 1.221 giây (chậm hơn 1,7 lần) |

Giới hạn của số đo: tương quan, chưa phải nhân quả (chính lượt test cũng tạo áp lực đĩa); số agent bị đếm thiếu (chỉ thấy
phiên đã đóng còn giữ hồ sơ) và chỉ tới khoảng 5; chưa đo fg-server2. Vì vậy **chưa biết điểm nghẽn theo số agent**.

| Phần | Đề xuất |
|---|---|
| Ai đo | Chính máy đó, bằng code, không dùng LLM: job của scheduler (nhịp 60 giây) đọc áp lực đĩa, RAM, CPU mà nhân Linux tính sẵn (`/proc/pressure`), qua cửa `/proc` duy nhất là crate `process`. macOS và Windows không có PSI: cần nguồn khác, chưa khảo sát |
| Tính số còn lại | Mỗi máy giữ một mức song song tự chỉnh L; còn lại = L - số đang chạy. Áp lực thấp **và** đang có việc chờ: L + 1. Áp lực vượt ngưỡng: giảm L theo tỉ lệ (cách TCP chống nghẽn). Chỉ ngừng mở thêm, không dừng agent đang chạy. Sàn RAM và đĩa giữ nguyên làm phanh cứng |
| Học thông lượng | Ghi mỗi lượt việc chuẩn: số agent, áp lực, thời gian, thông số máy. Độ chậm = thời gian thật / thời gian tốt nhất của cùng việc trên cùng máy. Đường cong này chỉnh ngưỡng và mức L khởi đầu riêng từng máy |
| Hai mức, không phải một | Agent đang nghĩ gần như không tốn máy; test và build mới gây nghẽn. Mức L cho agent, và hàng đợi việc nặng đang có cho test/build |
| `maxLeads` | Từ con số quyết định thành trần an toàn |
| Trần ngoài máy | Hạn mức tài khoản LLM cũng giới hạn số agent; lấy số nhỏ hơn |
| Công bố | Số còn lại đi vào bản ghi báo sống; Q3-Q6 bên dưới vẫn dùng được. Watcher tắt thì công bố 0 (F8) |

### Câu hỏi

| # | Câu hỏi | Trạng thái | Đề xuất và lý do |
|---|---|---|---|
| Q1 | "Nhận thêm được" đo bằng gì | owner định hướng vòng 2 | Năng lực đo được, xem "Hướng vòng 2". Phương án A vòng 1 bỏ |
| Q2 | Cách tính số | đề xuất, chờ Q7 | L - số đang chạy, theo "Hướng vòng 2"; ngưỡng áp lực chưa chốt |
| Q3 | Bản ghi có chữ ký đổi phiên bản thế nào | đề xuất | Thêm trường vào phần được ký, **không** đổi domain (F7). Bên đọc mới kiểm chữ ký trên đúng nội dung nhận được thay vì trên struct đã dựng lại, nên lần thêm trường sau không hỏng nữa. Chấp nhận khoảng lệch bản của F6 tới khi cả hai máy chạy bản mới |
| Q4 | Đọc bản ghi thiếu số (máy còn bản cũ) | đề xuất | Coi như không chứng minh được còn chỗ: gợi ý không giữ plan. Đúng luật đang có "gợi ý không giữ thứ nó không chứng minh được" (`judge_preference`). Xoá phép đoán F4 trong cùng đợt |
| Q5 | Máy nhận có tự kiểm lại không | rõ, đã có sẵn | Có: F1 chạy tươi trước khi claim. Số công bố chỉ là gợi ý; không cần thêm gì |
| Q6 | Số cũ tới ~5 phút (F5) có sao không | đề xuất, tạm | Giữ nhịp 5 phút. Xấu nhất: plan chờ thêm khoảng 5 phút, hoặc máy khác lấy plan mà B vừa rảnh; không mất gì. Đổi lại khi thấy chờ vì số cũ lặp lại trong vận hành |
| Q7 | Tối ưu cái gì khi gần nghẽn | **chờ owner** | Tổng việc xong mỗi giờ, nhưng không để một việc chậm quá 1,5 lần so với lúc máy rảnh |
| Q8 | Mức khởi đầu, ngưỡng, và cách dò điểm nghẽn an toàn | mở | cần thử có kiểm soát ở 1, 2, 4, 6, 8 agent; chưa làm |

Ngoài phạm vi, đã ghi row riêng: dấu "lần publish cuối" (`presence-published`) nằm ở thư mục state chung của máy trong khi
ref presence nằm ở origin của từng project (`p-vetmecol6r`).

## 4. Quyết định đã chốt

Chưa có D-ID. Theo luật, một điểm chỉ thành D-ID sau khi đứng vững qua hơn một vòng.

## 5. Q&A log

- 2026-12-22 12:32 — Vòng 1, shaper khảo sát code và đo. Sửa hai điểm ghi lúc mở: nhịp presence là ~5 phút, không phải 60 giây
  (F5); đổi domain chữ ký không làm máy cũ từ chối "sạch" hơn (F7). Phát hiện thêm: nơi đọc gợi ý thứ hai (F3) và máy tắt
  watcher vẫn hiện là sống (F8). Hỏi owner Q1 (`q-fuszrk5get`).

- 2026-12-22 (vòng 2) — Owner: "ai sẽ là người do resources, do cái gì, làm sao realtime tính ra con số process (agents) còn
  lại có thể dùng mà không làm nghẽn vì mở song song có thể gây nghẽn, thậm chí nên cân nhắc việc đo lường và so sánh tốc độ
  througput của hệ thống ứng với cấu hình vật lý và ứng với số agent cùng hoạt động". Shaper huỷ `q-fuszrk5get`, tìm ra D13 của
  `ds-ipvis4jkpc`, đo 39 lượt test, đề xuất vòng điều khiển, hỏi Q7 trong hội thoại.

## 6. Thiết kế đã chốt {#design}

Chưa chốt; viết sau khi Q7 có câu trả lời.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
