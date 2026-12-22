---
id: ds-wp7ibx6xtx
title: "Free lead slots: a trusted way to tell how many processes each machine can still carry, published so another machine can place a claim"
status: settled
source:
  - p-ylxxt3ehx3
created: 2026-12-22
---

discussion: settled

## Bàn giao

- **Outcome.** Mỗi máy tự biết, theo thời gian thực, còn mở thêm được mấy agent mà không nghẽn; mọi project trên máy dùng chung con số
  đó; máy khác đọc được nó để không giữ việc cho một máy đã kín.
- **Constraints.** Một máy, nhiều project (§2). Không LLM trong việc đo. Không component mới: `process` đọc hệ điều hành, `supervision` giữ mức
  và cửa nhận việc, `scheduler` gõ nhịp, `run-supervisor` giữ khoá chỗ, `identity` giữ bản ghi presence. Không dừng agent đang chạy.
  Khoá config mới vào `core/config-standard` và `core/config-schema`. Loại đo không đọc được là "không biết", không phải 0.
- **Non-goals.** Bus, connector, fgosd (`ds-64l3h22msc`); chọn máy cho từng việc và "máy nào làm được project nào" (`p-6l2wynngvu`); đường ghi
  nhanh trước git (`p-visehu5hoy`); bộ đọc áp lực của macOS và Windows (Q9; hai hệ đó giữ cách hiện nay); đo từng tiến trình theo phút; tự nâng
  `maxLeads`; chia đều trên cả cluster.
- **Acceptance criteria.**
  1. `[core]` Hai project trên một máy không mở vượt mức L của máy; hai bên cùng giành chỗ cuối thì đúng một bên được. Test: hai project,
     một thư mục khoá.
  2. `[core]` L tăng, giữ, giảm đúng ba vùng của §6 và nhiều nhất một lần mỗi 10 phút; giảm L không dừng agent nào. Test với đồng hồ và áp lực giả.
  3. `[core]` Không tự khoá: dù L thấp tới đâu, một lead đang chạy vẫn có lúc mở được một worker.
  4. `[core]` Còn một chỗ, nhiều project cùng chờ: project ít agent nhất được trước; bằng nhau thì project chờ lâu hơn.
  5. `[core]` Áp lực không đọc được, hoặc máy không phải Linux: dùng `maxLeads`, chỗ worker và sàn RAM, đĩa như hôm nay.
  6. `[core]` Bản ghi presence mang số chỗ còn lại; gợi ý máy (lúc nhận plan và lúc giành claim chết) bỏ qua máy có số 0 hoặc thiếu số; phép
     đoán cũ trong `preference_holds` bị xoá.
  7. `[core]` Mỗi lượt `fgos coding test run` ghi thêm số agent và áp lực trung bình trong lúc chạy.
  8. `[debt-ok]` Báo cáo chạy 1, 2, 3, 4 lượt test chuẩn cùng lúc trên fg-server; `CARGO_SLOTS` giữ hoặc đổi theo kết quả.
  9. `[debt-ok]` Máy có từ 30 lượt việc chuẩn tự tính lại ngưỡng.
  10. `[core][live-proof: supervisor]` Trên bản phát hành đã kích hoạt, L đổi theo áp lực thật ít nhất một lần, và một gợi ý tới máy kín được máy
      khác lấy.
- **Điểm mở.** Q9 chỉ chặn macOS và Windows.
- **Nguồn.** Row `p-ylxxt3ehx3`; `ds-ipvis4jkpc` D13; `ds-czb3fvckeo` V21.

## 1. Trạng thái hiện tại

**Đã chốt** ngày 2026-12-22, sau 16 vòng; owner: "chốt". Phạm vi là năng lực của từng máy: D1-D6, thiết kế ở §6, việc ở §7, khối bàn giao ở đầu
file. Phần điều phối nhanh giữa các máy (origin giữ sự thật, sổ theo project, bus) được bàn ở vòng 9-16 nhưng **không thuộc bàn giao này**:
nó là đầu vào cho `p-visehu5hoy` và `ds-64l3h22msc`.

## 2. Mục tiêu & đề bài

Một plan được **gợi ý** cho máy B (ưu tiên mềm, không phải ghim cứng) chỉ nên chờ B khi B còn sống **và** thật sự nhận
thêm được một lead (phiên dẫn một plan); nếu không, máy khác lấy ngay. Hôm nay máy khác chỉ biết B còn sống. Thảo luận
này chốt "nhận thêm được" nghĩa là gì, và B công bố điều đó thế nào để máy khác tin được. Nguồn: row `p-ylxxt3ehx3`;
nối tiếp `ds-czb3fvckeo` (gợi ý máy, V21) và plan `261221-1051-host-aware-claims` (tiêu chí 9, nửa "còn chỗ" là nợ).

**Ràng buộc (owner, 2026-12-22):** fgOS cài một lần trên một máy và quản nhiều project. Năng lực là của máy; mọi con số tính riêng
theo project đều phải cộng lại không vượt năng lực đó.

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
| Ai đo | Chính máy đó, bằng code, không dùng LLM: job của scheduler (nhịp 60 giây) đọc áp lực đĩa, RAM, CPU mà nhân Linux tính sẵn (`/proc/pressure`), qua cửa `/proc` duy nhất là crate `process`. macOS và Windows đo bằng nguồn khác, xem "Đo trên ba hệ điều hành" |
| Tính số còn lại | Mỗi máy giữ một mức song song tự chỉnh L; còn lại = L - số đang chạy. Áp lực thấp **và** đang có việc chờ: L + 1. Áp lực vượt ngưỡng: giảm L theo tỉ lệ (cách TCP chống nghẽn). Chỉ ngừng mở thêm, không dừng agent đang chạy. Sàn RAM và đĩa giữ nguyên làm phanh cứng |
| Học thông lượng | Ghi mỗi lượt việc chuẩn: số agent, áp lực, thời gian, thông số máy. Độ chậm = thời gian thật / thời gian tốt nhất của cùng việc trên cùng máy. Đường cong này chỉnh ngưỡng và mức L khởi đầu riêng từng máy |
| Hai mức, không phải một | Agent đang nghĩ gần như không tốn máy; test và build mới gây nghẽn. Mức L cho agent, và hàng đợi việc nặng đang có cho test/build |
| `maxLeads` | Từ con số quyết định thành trần an toàn |
| Trần ngoài máy | Hạn mức tài khoản LLM cũng giới hạn số agent; lấy số nhỏ hơn |
| Công bố | Số còn lại đi vào bản ghi báo sống; Q3-Q6 bên dưới vẫn dùng được. Watcher tắt thì công bố 0 (F8) |

### Ba phép đo và ai đo (vòng 3, đề xuất)

Sự thật mới kiểm:

- Nhân Linux tự cộng dồn thời gian chờ đĩa, RAM, CPU liên tục, kèm trung bình 10, 60, 300 giây (`/proc/pressure/*`). Lấy hiệu
  hai lần đọc là ra trung bình chính xác của cả khoảng giữa, nên **không cần tiến trình nào đứng canh**. Đọc cả bốn file tốn
  dưới 1 ms (đo tại chỗ).
- fgosd (gateway mỗi máy một cái) chưa có: thảo luận `ds-64l3h22msc` còn mở, đang dừng ở checkpoint.
- Watcher chỉ được phát hiện và báo sự kiện (`docs/platform/supervision/spec.md`), và mặc định tắt (`watcher.enabled: false`).
- Scheduler đã có một nhịp 60 giây, chạy mỗi job trong tiến trình riêng, không cần LLM; nhưng mỗi **project** một bộ, không phải
  mỗi máy.
- Mỗi run supervisor có một nhóm tiến trình (cgroup) riêng, nhưng agent chạy trong cửa sổ terminal thì không nằm trong đó
  (kiểm trên chính phiên này: nằm chung `session-3.scope`). Bộ đếm byte đĩa theo nhóm (`io.stat`) không bật. Vì vậy "mỗi agent
  tốn bao nhiêu" hiện không đọc được bằng một con số có sẵn.

| Phép đo | Đo gì | Khi nào | Ai |
|---|---|---|---|
| 1. Phần cứng | số nhân, model CPU, tổng RAM, model và dung lượng đĩa | một lần, lưu kèm dấu nhận dạng phần cứng; dấu đổi thì đo lại. Không chạy benchmark: tốc độ thật lấy từ việc chuẩn ở phép đo 3 | hàm đọc của crate `process`; job đo gọi khi thiếu hoặc dấu đổi |
| 2. Còn lại | áp lực đĩa, RAM, CPU; RAM và đĩa trống; số agent và việc nặng đang chạy | đọc tươi ngay lúc sắp mở agent; thêm một mẫu mỗi phút để chỉnh mức L và vẽ đường cong | cửa nhận việc tự đọc; job `measure` mới của scheduler ghi mẫu |
| 3. Tiến trình | theo **lượt**, không theo từng tiến trình mỗi phút: loại việc, bắt đầu, kết thúc, giây CPU, số agent và áp lực trung bình trong lúc chạy | một dòng khi lượt kết thúc | nơi đang chạy lượt đó: `fgos coding test run` đã ghi thời gian và giây CPU của cargo, chỉ cần thêm áp lực và số agent; run supervisor ghi lượt agent |

- **Không đo:** RAM, CPU, đĩa từng tiến trình theo phút. Agent đang nghĩ gần như không tốn máy, và công thức L không dùng tới số
  đó. Mở lại khi máy nghẽn mà mẫu theo máy và theo lượt không chỉ ra được việc nào gây ra.
- **Vì sao không phải watcher:** nó có một việc là phát hiện; và máy tắt watcher sẽ không có số đo.
- **Vì sao không phải fgosd, kể cả khi đã có (D2):** việc của nó là sống dai và giữ các tiến trình khác sống; thêm việc nghiệp vụ là
  thêm lý do để chết. Đo vẫn là job của scheduler; fgosd nhiều nhất là thay OS timer làm nguồn nhịp, qua cổng `Pulse` đã có
  (`ds-5o4n4rmclt` D7). (Vòng 3 shaper ghi fgosd là "chỗ hợp hơn"; rút lại.)
- **Nhiều project trên một máy:** số đo là của máy, nên lưu ở thư mục state của máy; job của project nào tới trước thì ghi, project sau
  thấy mẫu còn mới thì bỏ qua.
- **Chủ:** `process` đọc sự thật của hệ điều hành; `supervision` giữ mức L và cửa nhận việc; `scheduler` chỉ gõ nhịp. Không cần
  component mới.

### Đo trên ba hệ điều hành (vòng 4, đề xuất)

Owner: đo trên Linux, Windows, macOS là khác nhau. Tín hiệu thô của ba hệ **không so được với nhau**, nên không dùng chung một
ngưỡng "áp lực đĩa 45%".

| | Linux | macOS | Windows |
|---|---|---|---|
| RAM và đĩa trống | đã có trong crate `process` | đã có | đã có |
| Áp lực RAM | PSI memory: % thời gian phải chờ | mức hệ thống báo (bình thường, cảnh báo, nguy cấp), không phải % | cờ "RAM sắp cạn" / "RAM còn nhiều" (`CreateMemoryResourceNotification`), không phải % |
| Áp lực đĩa | PSI io: % thời gian phải chờ | bộ đếm cộng dồn của driver đĩa (IOKit `IOBlockStorageDriver`: byte, thời gian đọc ghi, độ trễ, tính bằng nano giây) | bộ đếm cộng dồn của đĩa (`IOCTL_DISK_PERFORMANCE`: thời gian đọc, ghi, rảnh, độ sâu hàng đợi) |
| Áp lực CPU | PSI cpu | tải và % bận | % bận và hàng đợi CPU |
| Đo theo lượt chạy | cgroup hoặc `/proc/<pid>` | `proc_pid_rusage` | Job Object (agent vốn đã chạy trong một job) |
| Nhịp mỗi phút | có (systemd) | có (launchd) | **chưa có** (`packages/distribution/rust/src/timer.rs` chỉ có hai loại trên) |

Mức chắc chắn: phần "đã có" và dòng nhịp đọc từ code. Tên trường Windows và cờ RAM đọc từ trang Microsoft; trang đó **không** nói
rõ quyền truy cập cần có và đơn vị thời gian. Bộ đếm đĩa macOS mới thấy qua kết quả tìm kiếm header của Apple; các giá trị số của
mức áp lực RAM macOS có nguồn mâu thuẫn. CPU và đo theo lượt trên macOS, Windows là hiểu biết chung, chưa kiểm. Chưa chạy thử gì
trên hai hệ này.

Đề xuất:

- **Một cửa, ba bộ đọc.** Crate `process` thêm một hàm "áp lực máy" cạnh các hàm RAM và đĩa đã tách theo hệ. Trả về từng loại kèm
  nguồn; loại không đọc được là "không biết", không bao giờ là 0.
- **Thước chung là độ chậm của việc chuẩn**, không phải áp lực: thời gian thật / thời gian tốt nhất của cùng loại việc trên
  cùng máy. Nó nghĩa như nhau trên mọi hệ và khớp trần 1,5 lần của Q7. Áp lực chỉ là tín hiệu báo sớm; mỗi máy tự học ngưỡng áp
  lực của nó từ độ chậm.
- **Chưa đủ dữ liệu thì giữ như hôm nay:** `maxLeads` và sàn RAM, đĩa. Không đoán.
- **Thứ tự:** Linux trước (hai server chạy agent), rồi macOS, rồi Windows. Windows còn cần nhịp chạy định kỳ; đến lúc đó cửa nhận
  việc vẫn đọc tươi được nhưng không có mẫu mỗi phút.

### Nhiều project trên một máy (vòng 6, đề xuất)

Hiện trạng trong code: số lead đang chạy chỉ đếm lead của **chính project đó** (`lead_load` trong
`packages/supervision/rust/src/supervisor.rs`), và `maxLeads` là của từng project. Ba project mỗi cái thấy "còn 3 chỗ" thì cùng mở tới 9.
Riêng chỗ worker (lane) đã là của cả máy: khoá file `<lockRoot>/lane/<k>.lock`, nhưng phiên lead, planner, shaper không lấy chỗ này
(`packages/run-supervisor/rust/src/lanes.rs`).

Đề xuất: mức L là của máy, giữ bằng cơ chế khoá có sẵn của lane (kernel tự nhả khi tiến trình chết): mỗi agent sắp mở phải lấy được
một chỗ. Hai project cùng thấy còn 1 chỗ thì chỉ một bên lấy được. `maxLeads` của project còn là trần riêng của project. Số công
bố ở bản ghi báo sống là số còn lại của máy, nên project nào trên máy đó cũng công bố cùng một số. Lỗi ở row `p-vetmecol6r` vì vậy
không còn là chuyện xa: máy hai project sẽ gặp.

### Công thức trên Linux (vòng 7, đề xuất)

"Lúc máy rảnh" lấy là **trung vị của các lượt chạy khi áp lực đĩa dưới 20%** (714 giây), không lấy lượt nhanh nhất (519 giây): lấy
lượt nhanh nhất thì 25/39 lượt đã bị coi là chậm quá 1,5 lần. Với mốc trung vị, trần 1,5 lần là 1.072 giây:

| Áp lực đĩa của lượt | Số lượt | Chậm quá 1,5 lần |
|---|---|---|
| dưới 45% | 31 | 0 |
| từ 45% | 8 | 6 |

Ngưỡng chọn và kiểm trên cùng 39 lượt, một máy, bốn ngày: đủ để khởi đầu, chưa đủ để coi là hằng số. 22% số cửa sổ 10 phút từ 19 tới 22/12
ở mức từ 45%, nên vùng đỏ là chuyện thường gặp.

| Vùng (trung bình 5 phút của áp lực đĩa) | Mức L |
|---|---|
| Xanh: dưới 30% | L + 1 nếu đang dùng hết L và có việc chờ |
| Vàng: 30-45% | giữ nguyên |
| Đỏ: từ 45% | L = 3/4 số agent đang chạy, làm tròn xuống, tối thiểu 1; không dừng agent nào |

- Đổi L nhiều nhất một lần mỗi 10 phút: agent mới mở một lúc sau mới chạy test, tăng dồn sẽ vượt quá rồi mới thấy.
- RAM có vùng riêng, ngưỡng chưa có dữ liệu; tới lúc đó sàn RAM hiện có giữ. CPU chỉ ghi, không dùng để quyết.
- L đếm lead, planner, worker (sửa ở vòng 9, D6; trước đó gồm cả shaper). Khởi đầu 4 (bằng số chỗ worker mặc định), sau đó nhớ mức cuối.
- Số còn lại = L - số chỗ đang bị giữ; bằng 0 khi dưới sàn RAM hay đĩa.
- `maxLeads` vẫn là trần của project, nên lúc mới bật, cơ chế này chỉ có thể **giữ bớt**, không thể mở nhiều hơn hôm nay. Muốn mở nhiều
  hơn thì owner nâng `maxLeads` sau khi có số liệu.
- Ngưỡng tự học: khi máy có từ 30 lượt việc chuẩn, tính lại điểm mà độ chậm vượt 1,5 lần. Chưa đủ thì dùng 30/45 trên Linux.

Phép thử, thay cho 1, 2, 4, 6, 8 agent thật: số agent không thấy liên hệ với tốc độ, còn việc nặng thì có, mà chạy agent thật tốn hạn mức
LLM. Vì vậy (1) chạy 1, 2, 3, 4 lượt test chuẩn **cùng lúc**, không có LLM, mỗi mức hai lần, để tìm mức cho tổng việc mỗi giờ cao nhất;
kiểm con số cố định 3 lượt build cùng lúc đang ghi trong `domains/coding/rust/src/test/run.rs` (`CARGO_SLOTS`). (2) Số agent để vòng điều
khiển tự dò khi chạy thật. Shaper không chạy test; việc này là một phase của plan.

### Cluster: nhiều máy, nhiều project (vòng 8, góp ý)

Owner: cluster fgOS là nhiều máy nối nhau bởi fgosd qua event bus hoặc cơ chế khác; cluster quản nhiều project để dùng hết nguồn lực của
các máy. Khớp với D1, D5, D16, D21, D25 của `ds-64l3h22msc` (chưa xây; thư viện cho bus và connector chưa chọn).

Đề xuất cách dùng hết nguồn lực: **máy rảnh tự kéo việc, không có máy nào đứng ra chia việc.**

1. Máy còn chỗ tự nhìn các project nó phục vụ, lấy việc đứng đầu, claim trên origin; ai claim tới trước thì được (cơ chế đã có).
2. Không có điều phối trung tâm: giữ quyết định "no online coordinator" (2026-10-17). Máy nào chết, cluster vẫn chạy.
3. Để máy rảnh hơn được trước: máy càng gần đầy thì chờ càng lâu rồi mới claim (vài giây). Chưa đo, cần chỉnh khi chạy thật.
4. Bus làm nhanh, không giữ sự thật: mất bus thì chậm về nhịp mỗi phút, không sai, không mở trùng (D5, D21 của `ds-64l3h22msc`).
5. Bus chở tín hiệu và bản sao sự kiện nhỏ. Code, nhánh, kết quả vẫn đi bằng git: cần bền, có lịch sử, và origin là trọng tài.

Điều làm nguồn lực không dùng hết được, dù bus nhanh tới đâu: một máy chỉ nhận được việc của project mà nó **có bản clone, đủ công cụ,
đúng hệ điều hành và có tài khoản LLM**. Chưa có chỗ nào ghi "máy nào làm được project nào" cho việc chọn máy; row `p-6l2wynngvu` là
chỗ gần nhất.

Tác động lên thảo luận này:

- Số còn lại là sự thật **của máy**. Bản ghi có chữ ký giữ nguyên, đường chở thay được: hôm nay qua ref presence của từng project,
  sau này bus chở đúng bản đó, không có dạng thứ hai.
- Vì máy tự kéo việc, số công bố chỉ phục vụ gợi ý máy và hiển thị; không máy nào quyết thay máy khác. Trễ 5 phút vì vậy chấp nhận được.
- Chia đều giữa project (Q11) là luật **trong từng máy**. Chia đều trên cả cluster chưa cần; mở lại khi thấy một project chiếm hết các máy.
- Không chờ bus: phần này chạy đúng khi chưa có cluster.

### Câu hỏi

| # | Câu hỏi | Trạng thái | Đề xuất và lý do |
|---|---|---|---|
| Q1 | "Nhận thêm được" đo bằng gì | owner định hướng vòng 2 | Năng lực đo được, xem "Hướng vòng 2". Phương án A vòng 1 bỏ |
| Q2 | Cách tính số | đề xuất, chờ Q8 | L - số đang chạy, theo "Hướng vòng 2"; ngưỡng áp lực chưa chốt |
| Q3 | Bản ghi có chữ ký đổi phiên bản thế nào | đề xuất | Thêm trường vào phần được ký, **không** đổi domain (F7). Bên đọc mới kiểm chữ ký trên đúng nội dung nhận được thay vì trên struct đã dựng lại, nên lần thêm trường sau không hỏng nữa. Chấp nhận khoảng lệch bản của F6 tới khi cả hai máy chạy bản mới |
| Q4 | Đọc bản ghi thiếu số (máy còn bản cũ) | đề xuất | Coi như không chứng minh được còn chỗ: gợi ý không giữ plan. Đúng luật đang có "gợi ý không giữ thứ nó không chứng minh được" (`judge_preference`). Xoá phép đoán F4 trong cùng đợt |
| Q5 | Máy nhận có tự kiểm lại không | rõ, đã có sẵn | Có: F1 chạy tươi trước khi claim. Số công bố chỉ là gợi ý; không cần thêm gì |
| Q6 | Số cũ tới ~5 phút (F5) có sao không | đề xuất, tạm | Giữ nhịp 5 phút. Xấu nhất: plan chờ thêm khoảng 5 phút, hoặc máy khác lấy plan mà B vừa rảnh; không mất gì. Đổi lại khi thấy chờ vì số cũ lặp lại trong vận hành |
| Q7 | Tối ưu cái gì khi gần nghẽn | **owner chọn A** (2026-12-22) | Tổng việc xong mỗi giờ, không để một việc chậm quá 1,5 lần so với lúc máy rảnh |
| Q8 | Mức khởi đầu, ngưỡng, và cách dò điểm nghẽn an toàn | D6 | xem "Công thức trên Linux" |
| Q9 | macOS và Windows: quyền, đơn vị, giá trị của các bộ đếm | mở | kiểm bằng chạy thử trên máy thật hoặc CI trước khi làm bộ đọc của hệ đó; không chặn phần Linux |
| Q10 | Mức song song tính theo project hay theo máy | đề xuất | Theo máy, khoá chung như lane; `maxLeads` là trần riêng của project |
| Q11 | Máy còn một chỗ mà nhiều project cùng chờ thì ai được | **owner chọn A** (2026-12-22) | Project đang chạy ít agent nhất được trước; bằng nhau thì project chờ lâu hơn |
| Q12 | Cluster chia việc bằng cách nào | owner đồng ý (2026-12-22), D5 | Máy rảnh tự kéo, origin là trọng tài, bus chỉ báo nhanh; phần dựng cluster thuộc `ds-64l3h22msc` |

Ngoài phạm vi, đã ghi row riêng: dấu "lần publish cuối" (`presence-published`) nằm ở thư mục state chung của máy trong khi
ref presence nằm ở origin của từng project (`p-vetmecol6r`).

## 4. Quyết định đã chốt

| D | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | Khi gần nghẽn, tối ưu tổng việc xong mỗi giờ, không để một việc chậm quá 1,5 lần so với lúc máy rảnh | 2→5 | owner chọn A (vòng 3), giữ qua vòng 4-5 |
| D2 | Đo năng lực máy là một job của scheduler. Không đặt ở watcher (chỉ phát hiện) và không đặt trong fgosd, kể cả khi fgosd đã có | 3→5 | shaper đề xuất vòng 3, owner đồng ý vòng 5 |
| D3 | Mức song song là của cả máy, mọi project dùng chung một bộ chỗ; `maxLeads` là trần riêng của project | 6→7 | ràng buộc của owner vòng 6; owner chọn luật chia chỗ trên nền này vòng 7 |
| D4 | Còn một chỗ mà nhiều project chờ: project đang chạy ít agent nhất được trước; bằng nhau thì project chờ lâu hơn | 7→9 | owner chọn A vòng 7 |
| D5 | Cluster: máy rảnh tự kéo việc, origin là trọng tài, bus chỉ báo nhanh. Số công bố chỉ để tham khảo, máy nhận luôn tự kiểm lại | 8→9 | shaper vòng 8, owner đồng ý vòng 9 |
| D6 | Công thức Linux ở §6: vùng 30/45% áp lực đĩa, khởi đầu 4, đổi nhiều nhất 10 phút một lần. Sửa ở vòng 9: chỉ lead, planner, worker giữ chỗ; lead và planner chiếm nhiều nhất nửa L; luôn cho một worker chạy | 7→9 | shaper quyết (kỹ thuật, có bằng chứng §3); owner chốt vòng 16 |

Chuyển sang thảo luận khác: owner mô tả fgosd là tiến trình **điều khiển** event bus, gateway, watcher, scheduler; `ds-64l3h22msc`
D17 lại chốt OS giữ các tiến trình con, fgosd chỉ là tên nhóm. Ghi ở row `p-kseqejvrjg`; không chặn thảo luận này.

## 5. Q&A log

- 2026-12-22 12:32 — Vòng 1, shaper khảo sát code và đo. Sửa hai điểm ghi lúc mở: nhịp presence là ~5 phút, không phải 60 giây
  (F5); đổi domain chữ ký không làm máy cũ từ chối "sạch" hơn (F7). Phát hiện thêm: nơi đọc gợi ý thứ hai (F3) và máy tắt
  watcher vẫn hiện là sống (F8). Hỏi owner Q1 (`q-fuszrk5get`).

- 2026-12-22 (vòng 2) — Owner: "ai sẽ là người do resources, do cái gì, làm sao realtime tính ra con số process (agents) còn
  lại có thể dùng mà không làm nghẽn vì mở song song có thể gây nghẽn, thậm chí nên cân nhắc việc đo lường và so sánh tốc độ
  througput của hệ thống ứng với cấu hình vật lý và ứng với số agent cùng hoạt động". Shaper huỷ `q-fuszrk5get`, tìm ra D13 của
  `ds-ipvis4jkpc`, đo 39 lượt test, đề xuất vòng điều khiển, hỏi Q7 trong hội thoại.

- 2026-12-22 (vòng 3) — Owner: "A. Nhưng trước mắt cần thảo luận: chúng ta cần làm từng bước: đo cấu hình vật lý (tài nguyên
  vật lý) làm một lần; đo tài nguyên hiện hữu còn lại; và đo các tiến trình (này em tư vấn đề đo vừa đủ cho các tính toán). Ai
  tiến trình nào làm việc đo, fgosd hay watcher hay cái gì khác?" Shaper ghi Q7 = A và đề xuất ba phép đo, job `measure` của
  scheduler.

- 2026-12-22 (vòng 4) — Owner: "đo trên linux, windows, macos là khác nhau nha". Shaper khảo sát nguồn đo của ba hệ, đổi thước chung
  từ áp lực sang độ chậm của việc chuẩn, thêm Q9.

- 2026-12-22 (vòng 5) — Owner: "thật ra thì đo tại scheduler như em nói là hợp lý nhỉ, vì thậm chí khi có fgosd thì nó cũng chỉ nên
  làm việc quan trọng nhất là bản thân nó sống dai không thể chết được và điều khiển các tiến trình nghiệp vụ khác như event bus,
  gateway, watcher, scheduler của nó, ...." → D2, chốt luôn D1; mở row `p-kseqejvrjg` cho chỗ lệch với D17 của `ds-64l3h22msc`.

- 2026-12-22 (vòng 6) — Owner hỏi cách giữ tiến trình mới (fgosd tự giữ) tốt hơn hay tệ hơn cách cũ (OS giữ). Shaper: tệ hơn cho mục
  tiêu sống dai, khuyên giữ D17 của `ds-64l3h22msc`; quyết định thuộc thảo luận đó (`p-kseqejvrjg`). Owner: "đúng, fgos chắc chắn sẽ cài
  trên một máy và quản lý nhiều projects đó là hiển nhiên rồi." → ràng buộc ở §2, thêm Q10, Q11.

- 2026-12-22 (vòng 7) — Owner: "A" cho Q11, chia đều: project chạy ít agent nhất được trước, bằng nhau thì project chờ lâu hơn. Shaper chốt
  D3, đề xuất công thức trên Linux và phép thử.

- 2026-12-22 (vòng 8) — Owner: "một điều rõ ràng cần hiểu hoặc cần được debate/advise: một cluster fgos là nhiều máy được nối với nhau bỏi các
  tiến trình fgosd thông qua event-bus (hoặc cơ chế khác cần bàn thêm, bus cần để truyền tín hiệu và data nhanh giữa các máy).
  cluster quản lý nhiều projects để sử dụng hết nguồn lực của các máy." Shaper góp ý ở §3 "Cluster", thêm Q12.

- 2026-12-22 (vòng 9) — Owner: "đồng ý cả 3. nhưng số (2) cần có item để đào sâu vì mặc dù chấp nhận git/code là sự thật thì nếu dựa vào nó
  làm chính thì hiện cảm nhận rõ đang nghẽn vì lock và vì lag. cần một cơ chế view hoặc front-proxy làm cớ chế tăng tốc và buffer an toàn, đảm bảo tốc
  độ nhanh nhất có thể và dữ liệu luôn được persist chậm hơn thông qua git, không mất và it hoặc không xung đột" → mở `p-visehu5hoy` kèm số đo (đưa vài
  file text lên main: trung vị 100 giây, p90 1.582 giây, 95 lượt từ 08/12). Chốt D4-D6, viết §6, §7.

- 2026-12-22 (vòng 10) — Owner: "fgosd có thể là có một bộ giành nhanh (hơn git) để điều phối giữa các máy không?" Shaper: được, ở dạng **giữ
  chỗ tạm**: báo ý định qua bus, luật phá hoà cố định, máy thắng bắt đầu ngay và đẩy claim lên origin song song; origin vẫn là trọng tài cuối, thua
  thì dừng trong vài giây. Không dùng bộ giành nhanh làm trọng tài duy nhất: hai máy mất liên lạc thì không phân biệt được máy kia chết hay mạng đứt.
  Thuộc `p-visehu5hoy` và `ds-64l3h22msc` (D21 đã có phần báo ý định); không đổi thiết kế ở đây.

- 2026-12-22 (vòng 11) — Owner: "thật ra bộ này chỉ nên canh là ai yêu cầu trước thôi nhỉ? rồi dựa vào yêu cầu trước đã được cấp mới quyết định
  các việc khác?" Shaper: đúng, và gọn hơn luật "máy rảnh hơn thắng" của vòng 10 (rút lại). Bộ này chỉ xếp thứ tự và cấp; "trước" là tới **một
  sổ** trước, không so đồng hồ các máy; máy bận tự xin muộn hơn. Quyền cấp có số thứ tự và được nhả; ghi tiếp lên origin, sổ hỏng thì giành thẳng
  trên origin. Ai giữ sổ của project nào: để `p-visehu5hoy` và `ds-64l3h22msc`.

- 2026-12-22 (vòng 12) — Owner: "vậy phải có leader eleciton à". Shaper: cần một máy giữ sổ, không cần thuật toán bầu (Raft, đa số phiếu). "Giữ sổ của
  project X" là một claim trên origin như mọi claim khác, có epoch và luật giành lại khi máy giữ im quá lâu (đã có). Lúc trống hoặc lỡ có hai máy cùng
  giữ thì origin vẫn quyết, chỉ chậm hoặc mất vài giây. Đề xuất cho `p-visehu5hoy` và `ds-64l3h22msc`, chưa chốt.

- 2026-12-22 (vòng 13) — Owner: "chưa rõ, một máy có thể giữ nhiều projects và mỗi project lại có thể được làm đồng thời trên nhiều máy, vậy sổ này giữ
  như nào". Shaper: sổ theo **project**, mỗi project một sổ ở một máy tại một thời điểm; một máy giữ được nhiều sổ; giữ sổ không phải là làm việc. Sổ ghi
  "việc nào, máy nào". Số chỗ là chuyện riêng của từng máy, không nằm trong sổ. Thứ tự: máy giữ một chỗ của mình trước, rồi mới xin việc ở sổ
  của project; bị từ chối thì xin việc kế hoặc nhả chỗ. Đề xuất cho `p-visehu5hoy`.

- 2026-12-22 (vòng 14) — Owner: "như vậy phải có election chứ ? làm sao quyết ai giữ sổ và làm sao agent biết xin ticket từ máy nào đang giữ sổ?"
  Shaper: đúng, đó là election (vòng 12 nói chưa rõ); chỉ không cần các máy tự bỏ phiếu, vì origin làm trọng tài: ref `giữ sổ` của project chỉ nhận
  một người tạo hoặc thay, kèm số nhiệm kỳ. Agent không cần biết: nó gọi `fgos` trên máy mình, fgosd tại chỗ biết người giữ sổ từ ref đó và tin báo
  qua bus; hỏi nhầm thì được chỉ sang người giữ mới; không ai trả lời thì giành thẳng trên origin. Đề xuất cho `p-visehu5hoy` và `ds-64l3h22msc`.

- 2026-12-22 (vòng 15) — Owner: "ok hiểu, vậy git quyết. như vậy vẫn phải giải quyết đồng bộ sổ giữa các máy và khi máy đang giữ sổ bị chết?"
  Shaper: không đồng bộ sổ giữa các máy; sổ là bản nhanh dựng lại được từ các claim trên origin. **Máy được cấp** tự ghi claim lên origin, không phải máy
  giữ sổ, nên máy giữ sổ chết không làm mất quyền đã cấp. Người giữ mới đọc claim trên origin là có sổ. Khoảng hở là quyền vừa cấp chưa kịp ghi
  (khoảng một giây): có thể cấp trùng, origin nhận một. Origin mất thì không nhận việc mới, việc đang chạy vẫn chạy. Đề xuất cho `p-visehu5hoy`.

- 2026-12-22 (vòng 16) — Owner: "chốt. nhưng có nên hỏi advisor để đánh giá các làm 3 tầng này có thể nhanh thật sự không. việc touch với origin phải gom
  nhóm và giới hạn tối thiểu mới nhanh được không thì anh sợ vẫn chậm." → chốt thảo luận này; yêu cầu đánh giá ba tầng và gom nhóm lượt chạm origin
  chuyển sang `p-visehu5hoy`.

## 6. Thiết kế đã chốt {#design}

Mỗi máy có một bộ chỗ cho agent, dùng chung cho mọi project. Số chỗ (mức L) không đặt tay mà tự chỉnh theo việc máy đang nhẹ hay nghẽn. Số còn
mở được = L - số chỗ đang bị giữ; bằng 0 khi RAM hoặc đĩa trống dưới sàn.

**Giữ chỗ.** Lead, planner và worker lấy một chỗ trước khi mở, bằng khoá file dùng chung cả máy như chỗ worker hôm nay; tiến trình chết thì hệ
điều hành tự nhả. Shaper, supervisor, secretary và coach không giữ chỗ: chúng không chạy test hay build. Lead và planner chiếm nhiều nhất nửa L (ít nhất
một), để worker của chúng còn chỗ; và một worker luôn được chạy dù L đã bị dùng hết, nếu không thì lead giữ chỗ chờ worker, worker chờ chỗ,
không ai tiến được. `maxLeads` là trần riêng của project.

**Đo.** Job `measure` của scheduler mỗi phút đọc áp lực đĩa, RAM, CPU và ghi mẫu vào thư mục state của máy; project tới sau thấy mẫu còn mới
thì bỏ qua. Cửa nhận việc đọc tươi trước khi mở. Thông số phần cứng ghi một lần, đổi phần cứng thì ghi lại. Mỗi lượt test ghi thêm số agent và áp lực.

**Chỉnh L** (Linux, trung bình 5 phút của áp lực đĩa, nhiều nhất một lần mỗi 10 phút): dưới 30% thì L + 1 nếu đang dùng hết và có việc chờ;
30-45% giữ nguyên; từ 45% thì L = 3/4 số agent đang giữ chỗ, tối thiểu 2. Khởi đầu 4, sau đó nhớ mức cuối. Từ 30 lượt việc chuẩn, máy tính
lại ngưỡng tại điểm độ chậm vượt 1,5 lần so với trung vị lúc máy rảnh. Hệ chưa có bộ đọc áp lực thì giữ cách hiện nay.

**Chia giữa project.** Còn ít chỗ hơn số project chờ: project ít agent nhất trước, rồi tới project chờ lâu hơn.

**Công bố.** Số còn lại nằm trong phần được ký của bản ghi presence, cùng domain chữ ký; bên đọc kiểm chữ ký trên nội dung nhận được. Project có
watcher tắt thì công bố 0 trên origin của project đó. Hai nơi đọc gợi ý máy cùng dùng số này; thiếu số hoặc số 0 thì gợi ý không giữ việc.

```mermaid
flowchart LR
  OS[Áp lực đĩa, RAM, CPU của máy] --> M[job measure, mỗi phút]
  T[Lượt test chuẩn: thời gian, áp lực] --> L
  M --> L[Mức L của máy]
  L --> G{Cửa nhận việc: còn chỗ?}
  OS --> G
  P1[project A] --> G
  P2[project B] --> G
  G -->|lấy một chỗ| A[agent chạy]
  L --> R[presence: số còn lại] --> O[máy khác: gợi ý còn giữ không]
```

## 7. Danh mục hạng mục / task {#tasks}

### Bộ chỗ chung của máy {#task-machine-slots}
Lead, planner, worker lấy chỗ chung; luật nửa L và một worker luôn chạy; chia đều giữa project. D3, D4, D6. Tiêu chí 1, 3, 4. Đi trước các task khác.
Verify nháp: `cargo test -p fgos-run-supervisor lanes`, `cargo test -p fgos-supervision wake`.

### Đo và chỉnh mức L {#task-measure-and-level}
Hàm áp lực trong `process`, job `measure`, vòng chỉnh L, khoá config. D1, D2, D6. Tiêu chí 2, 5. Verify nháp: `cargo test -p fgos-process facts`,
`cargo test -p fgos-supervision`.

### Công bố và gợi ý máy {#task-publish}
Trường mới trong presence, hai nơi đọc gợi ý, xoá phép đoán cũ. D5. Tiêu chí 6. Cần task-machine-slots. Nên làm cùng hoặc sau `p-vetmecol6r`, vì máy
nhiều project sẽ gặp lỗi đó. Verify nháp: `cargo test -p fgos-identity presence`, `cargo test -p fgos-supervision portfolio`.

### Học từ thông lượng {#task-throughput}
Ghi thêm vào lượt test, phép thử 1-4 lượt cùng lúc, tính lại ngưỡng. D1, D6. Tiêu chí 7, 8, 9. Cần task-measure-and-level.
