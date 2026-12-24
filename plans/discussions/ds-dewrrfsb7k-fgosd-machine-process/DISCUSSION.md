---
id: ds-dewrrfsb7k
title: "fgosd: what the long-lived process of a machine is, and what it controls"
status: settled
source:
  - p-feeimsknln
  - p-kseqejvrjg
created: 2026-12-24
---

discussion: open

## Hand-off

**Kết quả cần có.** Mỗi máy (chính xác: mỗi tài khoản người dùng trên máy) có đúng một daemon `fgosd`, luôn sống, tự được khôi phục, phát nhịp cho mọi project trên
máy đó, trên Linux, macOS và Windows. Nó thay mọi nhịp hệ điều hành riêng của từng project. Đích: nhanh, ổn định, ít phụ thuộc, dễ cài đặt.

**Ràng buộc.** D1-D6 ở §4. Hệ điều hành chỉ dùng vừa đủ: một mục cài đặt để bật và dựng lại `fgosd`. Không cần quyền admin. Người dùng không
thêm bước cài nào. `fgosd` không làm việc nghiệp vụ. Khởi động lại nó không giết phiên agent.

**Không làm.** Giữ gateway, bus, connector (cụm gateway gắn vào sau); nhịp cho máy không có systemd; đổi việc của scheduler
hay watcher.

**Tiêu chí nghiệm thu.** Mười tám tiêu chí ở cuối §6.

**Còn mở, chỉ chặn một phần.**

- Phần Windows: ba điều phải thử trên máy thật trước (§7). Không đạt thì quay lại hỏi owner.

**Giao cho việc riêng về cầu nối máy và bus (`p-zkqi6v7h45`, tách khỏi cụm gateway ở vòng 28), không thuộc kế hoạch `fgosd`.** Nối máy thành cluster, §3 "Nối máy thành cluster": D7, D8 đã chốt; danh sách lệnh
(Q7) owner tạm đồng ý; ghép nghĩa là "máy của tôi" (Q8 = A). Còn mở ở đó: chọn thư viện cho cầu và bus (phép thử phải thêm luồng dài); sổ giành việc nhanh, thuộc `p-visehu5hoy`.

**Nguồn.** `p-feeimsknln`, `p-kseqejvrjg`; quyết định cũ ở `ds-64l3h22msc` (bảng ở §6), `ds-5o4n4rmclt` D7.

## 1. Trạng thái hiện tại

Vòng 27 (2026-12-24): thiết kế xong, D1-D8 đã chốt; bộ điều phối và ngân sách chất lượng ở §6 đã qua hai lượt cố vấn Fable, lượt cuối đồng ý duyệt. Đang chờ owner `Approve`. Phần nối
máy thành cluster (D7, D8, Q7, Q8 ở §3) giao cho `p-zkqi6v7h45`; cụm gateway chỉ còn REST, MCP và dashboard. Không thuộc phạm vi câu duyệt.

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
| Q2: bỏ nhịp hệ điều hành của từng project | chốt, D3 |
| `fgosd` chạy bản nào, ai nâng cấp | §6 "Nâng cấp": file chạy ở chỗ cố định cạnh `fgctl`; bản fgOS mới hơn được kích hoạt thì thay nó |
| Scheduler mỗi project một hay mỗi máy một | mỗi project một bảng việc và một bộ khoá như hiện nay (F4); chỉ nguồn nhịp đổi |
| `fgosd` chết thì các tiến trình nó khởi động ra sao | việc và phiên agent do nhịp mở phải sống tiếp (§6); gateway, bus, connector để cụm gateway quyết |
| Cách Windows giữ `fgosd` sống | đề xuất: Task Scheduler, bật khi người dùng đăng nhập, không cần admin (theo RUL16). Chưa thấy tài liệu Microsoft xác nhận quyền cần có; planner phải thử trên Windows thật |

### Phản biện của cố vấn Fable (vòng 6) và cách xử lý

| # | Phát hiện | Bằng chứng shaper đã kiểm | Xử lý |
|---|---|---|---|
| A1 | Khởi động lại `fgosd` không được giết phiên agent mà một việc đã mở | `timer.rs:132-135`, `:337-339`, `:406-408` | nhận |
| A2 | Bỏ tiến trình canh: Linux và macOS tự dựng lại nhanh; Windows chỉ lợi vài chục giây; thêm nguy cơ hai `fgosd` cùng chạy | F3; phần còn lại là lập luận | nhận ở vòng 6, **không nhận nữa từ vòng 7**: nguy cơ hai `fgosd` đã do khoá ở A9 chặn; gateway, bus, connector chắc chắn đến sau nên 1 phút trên Windows sẽ là mất cả cụm |
| A3 | Mỗi project cần môi trường riêng (PATH, herdr); một daemon chỉ có một môi trường | `timer.rs:139-153` | nhận |
| A4 | "Chạy bản mới nhất, hỏng thì tự lùi" không có ai làm: tiến trình hỏng không tự lùi được, và thư mục release có thể bị xoá | `packaging-distribution/spec.md:195` | nhận |
| A5 | Gỡ nhịp cũ theo từng project, không theo máy: project dùng bản cũ sẽ tự cài lại nhịp, bản trước 2026-12-21 còn chưa có lệnh `scheduler pulse` | commit `38d0684a48` | nhận |
| A6 | Windows mặc định dừng tác vụ sau 72 giờ, và dừng khi máy chuyển sang pin | [TaskSettings](https://learn.microsoft.com/en-us/windows/win32/taskschd/tasksettings), [StopIfGoingOnBatteries](https://learn.microsoft.com/en-us/windows/win32/taskschd/tasksettings-stopifgoingonbatteries) | nhận |
| A7 | Windows có thể nháy cửa sổ đen mỗi nhịp | `packages/process/rust/src/detached.rs` dùng `DETACHED_PROCESS`; hiện tượng chưa thử | nhận |
| A8 | Gọi nhịp các project song song, mỗi cái có hạn giờ | lập luận | nhận |
| A9 | Chống hai `fgosd` bằng khoá của nhân hệ điều hành, không bằng file pid | cùng cách với khoá đang dùng | nhận |
| A10 | Linux cần linger, nếu không nhịp dừng khi đăng xuất; hiện không chỗ nào kiểm | không có `linger` trong code cài đặt | nhận: doctor kiểm và in lệnh |
| A11 | Bất kỳ lệnh `fgos` nào cũng dựng `fgosd` khi thấy nó chết | - | hoãn: đợt đầu chưa cần; ghi ở "Ý thêm" |
| A12 | Giữ thêm kiểu chạy một nhịp rồi thoát, cho máy không có systemd | - | không nhận: máy đó cũng không có gì gọi nó định kỳ |

Ý thêm (không làm nếu owner không chọn): A11, để máy không có systemd (WSL, container) vẫn có nhịp và để khôi phục nhanh hơn trên Windows.

### Năng lực của `fgosd` (vòng 9-10, chốt ở D5, D6)

**Phép thử:** một việc chỉ được nằm trong `fgosd` khi đủ ba điều: là chuyện của cả máy; cần có mặt liên tục; `fgosd` khởi động lại thì không mất gì.
Thiếu một điều thì nó là tiến trình con hoặc một việc của scheduler.

| # | Năng lực | Nghĩa là |
|---|---|---|
| N1 | Biết | máy này có project nào, phần nào phải chạy, phần nào đang chạy |
| N2 | Giữ | bật, tắt, dựng lại từng phần theo bản khai: lệnh chạy, điều kiện bật, cách biết còn sống. Thêm một phần là thêm một dòng khai, không sửa code `fgosd` |
| N3 | Phát nhịp | gõ nhịp cho scheduler của mọi project (D3) |
| N4 | Cho biết | trạng thái từng phần, lần chết gần nhất và lý do |
| N5 | Nghe lệnh | bật, tắt, khởi động lại cả nhóm hoặc một phần |

Không nằm trong `fgosd`:

| Việc | Chỗ của nó |
|---|---|
| Phát hiện, quyết định, đo năng lực máy | việc của scheduler (`ds-wp7ibx6xtx` D2) |
| Theo dõi file, báo tin nhanh | bus |
| Nối máy, ghép máy | connector |
| Sổ giành việc nhanh giữa các máy (`ds-wp7ibx6xtx` vòng 10-15) | tiến trình con riêng nếu sau này làm; thuộc `p-visehu5hoy` |
| Trông phiên agent và lượt chạy | bộ giám sát của từng lượt như hiện nay; `fgosd` chết không được kéo theo |

Q5: ngoài các phần của fgOS, project có được khai tiến trình sống lâu của riêng nó (ví dụ một bot, một nơi nhận webhook) để `fgosd` giữ không? Tiền
lệ: `ds-5o4n4rmclt` D3 cho project thêm việc định kỳ vào bảng của scheduler, đợt đầu chỉ làm việc nội bộ. Shaper khuyên theo đúng tiền lệ đó.

### Nối máy thành cluster (vòng 11, đầu vào cho `ds-64l3h22msc`, chưa chốt)

**Yêu cầu 1 của owner:** cầu truyền dẫn thật sự trung lập: không biết domain, dữ liệu, bản ghi, định dạng, schema; truyền gì cũng được; loại
thông tin mới thêm bớt được trên cầu, không chỉ sự kiện.

Thiết kế cũ chưa đạt: connector chở đúng byte của sự kiện Event Store kèm mã băm (D2, D3 của `ds-64l3h22msc`) và đi qua bus. Đề xuất:

- **Đảo tầng:** cầu nằm dưới, bus chỉ là một người dùng của cầu. Sự kiện, tin "main đã đổi", ghép máy đều là các kênh trên cầu.
- **Cầu chỉ đọc phong bì:** từ máy nào, tới máy nào, kênh nào, dài bao nhiêu. Ruột là byte, cầu không mở.
- **Cầu chỉ có hai kiểu chở:** gửi một chiều, và hỏi có trả lời. Cả hai chở được từ vài byte tới luồng dài; luồng dài không được làm nghẽn tin ngắn.
- **Thêm loại thông tin là thêm kênh**, do nơi sở hữu dữ liệu khai và tự lo định dạng, phiên bản. Máy chưa biết kênh đó thì bỏ qua và báo, không hỏng.
- **Cầu không hứa bền.** Đứt thì mất phần đang chở; kênh nào cần bền thì chủ kênh tự ghi trước, như luật của Event Store (D5 cũ).
- **Cầu vẫn phải biết quyền:** chỉ nhận từ máy đã xác nhận, và mỗi kênh nói rõ máy nào được gửi. Trung lập về nội dung, không trung lập về ai được nói.
- **Kéo theo:** phép thử thư viện (Zenoh, iroh) đang chỉ đo sự kiện 1 KB; phải thêm luồng dài chạy cùng lúc với tin ngắn.

**Yêu cầu 2 của owner:** những thứ sẽ được truyền trên cầu. Hiện các máy chỉ trao đổi qua origin (`git ls-remote`, 2026-12-24): sự kiện của chín nơi dùng Event
Store (`packages/event-store/contracts/consumers.v1.json`), claim, presence, nội dung thư, bộ đếm, và code. Owner chia data, command, query, rồi hỏi: "thật ra 3 hay 2: command và query". Shaper: "data" không phải một loại, vì loại nào cũng mang dữ liệu; nhưng có một
loại thứ ba thật là **event** (báo tin). Các loại là quy ước của tầng trên cầu; cầu không biết ruột là loại nào.

| Loại | Nghĩa | Ví dụ | Kiểu chở | Mất hoặc gửi lại thì sao |
|---|---|---|---|---|
| Event | "chuyện này đã xảy ra"; người gửi không biết và không cần biết ai nghe, làm gì | "main đã đổi", thư mới, việc đổi trạng thái, máy còn sống, còn bao nhiêu chỗ | một chiều, tới nhiều máy | mất thì git hoặc nhịp 60 giây bù; nhận hai lần vô hại |
| Query | "cho tôi xem"; không đổi gì | "máy kia đang chạy gì"; lấy file, commit; xem log trực tiếp (câu trả lời là luồng dài) | hỏi có trả lời | hỏi lại thoải mái |
| Command | "làm việc này đi"; có đổi | mở hoặc dừng phiên, đánh thức agent, giao việc | hỏi có trả lời | nguy hiểm nhất: xem luật dưới |

Vì sao không gộp event vào command: báo "main đã đổi" mà viết thành lệnh "hãy tải về" thì máy gửi phải biết từng máy nhận làm gì, thêm người nghe là phải
sửa người gửi; và tin báo vô hại sẽ phải chịu luật chặt của command, hoặc command bị nới theo tin báo. Dữ liệu lớn không bao giờ được đẩy đi:
event chỉ báo là có, ai cần thì query để lấy.

Luật đề xuất cho command:

- Là một lệnh `fgos` có tên và tham số, không bao giờ là dòng shell tự do; máy nhận chạy qua đúng cửa và bảng quyền của nó.
- Máy nhận quyết có làm không, không phải máy gửi.
- Mỗi command có mã riêng; gửi lại cùng mã không làm hai lần.
- Hết giờ chờ nghĩa là "chưa biết", không phải "chưa làm"; bên gửi hỏi lại bằng mã đó.
- Có ghi lại: máy nào nhờ, làm gì, kết quả.

Cầu chở được mọi thứ, nhưng fgOS không gửi khoá, mật khẩu, tài khoản LLM. Quyết định cuối về claim vẫn ở origin (D21 cũ); cầu chỉ báo sớm.

Q7 (owner tạm đồng ý, vòng 14): máy đã ghép được ra lệnh gì cho máy kia. Shaper khuyên: một danh sách lệnh cố định, có hiệu lực ngay khi ghép; ngoài danh sách thì từ chối.
Danh sách khởi đầu đề xuất: mở, dừng, đánh thức một phiên; giao một việc; khởi động lại gateway, bus. Không bao giờ qua cầu: trả lời hay duyệt thay owner, đổi
cấu hình hay quyền, đưa code lên main, kích hoạt bản mới.

**Yêu cầu của owner (vòng 14):** an toàn nhưng không quan liêu, không gây phiền, không làm chậm. Đề xuất:

1. **Hỏi người đúng một lần, lúc ghép máy.** Sau đó không có câu xin phép nào cho từng lệnh.
2. **Chỉ có được hoặc không, trả lời ngay.** Không có trạng thái "chờ duyệt". Từ chối phải kèm cách làm được.
3. **Kiểm một lần, ở máy nhận.** Máy gửi không kiểm trước. Dùng lại cách viết dòng và cách so khớp của bảng quyền đang có
   (`packages/session-host/contracts/head-permissions.v1.json`, `permissions.rs`), không viết bộ kiểm thứ hai.
4. **Thêm bớt bằng một dòng cấu hình** (mục dưới).
5. **Đo sự phiền.** Tiêu chí: sau khi ghép, 0 câu hỏi owner vì lý do quyền; phần kiểm quyền thêm không quá 50 ms mỗi lệnh (con số đề xuất, chưa đo).

**Danh sách lệnh nằm ở đâu (vòng 15).** Sửa điều shaper nói ở vòng 14: bảng quyền hiện nay biên dịch cứng vào file chạy (`permissions.rs:18`, "changes only through a
landed code change") và lệnh không có dòng nào thì thành câu hỏi cho owner; cả hai đều không hợp ở đây. Đề xuất:

- Command trên cầu là nguyên một lệnh `fgos` (tên và tham số). Code chỉ làm bốn bước chung cho mọi lệnh: nhận, so với danh sách, chạy, trả kết quả. Không có
  nhánh code riêng cho lệnh nào.
- Danh sách mặc định đi kèm bản fgOS (`core/config-standard`); chủ máy thêm hoặc tắt từng dòng ở `~/.fgos/config.yaml`. Có hiệu lực ở lệnh kế tiếp, không
  phải khởi động lại.
- Mỗi dòng: tên lệnh, cho hay không, tham số bị cấm (nếu có). Không có dòng thì từ chối ngay, không hỏi owner.
- Chỉ đọc từ cấu hình của máy, không từ cấu hình project: tải một project về không được tự mở quyền. Agent không sửa được mục này
  (thêm vào `protectedConfigPaths`).
- Giới hạn: chỉ thêm được lệnh `fgos` đã có. Việc chưa có lệnh thì phải viết lệnh đó trước; phần cầu vẫn không đổi.

Chốt chặn chỉ đặt ở việc khó đảo ngược hoặc nói thay owner; việc đảo ngược được thì cho làm và ghi lại.

**Ghép máy (vòng 16).** Cách tìm thấy và xác nhận giữ nguyên D23, D26 của `ds-64l3h22msc`: không có bước tìm; tự xác nhận khi cùng tài khoản Tailscale, không thì so mã 6 số
một lần. Đã kiểm trên fg-server2 (`fgos identity pins`): ba máy design-lap, fg-server, fg-server2 đều đã `confirmed`, nên lần nối đầu tiên giữa chúng không cần xác nhận lại.
Còn thiếu: địa chỉ để gọi tới nhau.

Điều mới: từ khi có command (D8), "đã ghép" cho nhiều quyền hơn lúc D23 được chốt. Q8 (owner chọn A, vòng 17): ghép nghĩa là "máy này là của tôi", một mức duy nhất,
dùng cho mọi project trên máy; máy của người khác cùng project không ghép, vẫn trao đổi qua git như nay.

**Giành việc nhanh giữa các máy (vòng 18).** Owner: `fgosd` cần là phương tiện giành việc nhanh; git còn dùng tốt lâu dài thì dùng tiếp, không thì đi ra từ từ.

Đo ngày 2026-12-24 trên fg-server2, từ phiếu lệnh của các phiên head từ 2026-12-08 (`.fgos/runtime/head-tickets`):

| Việc | Số lần xong | Trung vị | p90 |
|---|---|---|---|
| Một lượt đọc claim trên origin (`git ls-remote`, 5 lần) | 5 | 0,89 giây | 0,90 giây |
| Đưa vài file lên main | 332 | 17 giây | 60 giây |
| Đưa một nhánh lên main | 90 | 168 giây | 755 giây |

- Claim thưa: các claim còn thấy có nhiều nhất 14 cái trong một ngày (claim đã nhả thì không còn dấu, nên đây là số tối thiểu).
- Đưa nhánh lên main bị từ chối 156 lần, xong 90 lần. Lý do nhiều nhất: cổng kiểm tra không đạt (39), git vượt giới hạn đầu ra (21), git quá giờ (15), xung đột (12). Không
  lý do nào là hai máy tranh một claim. Chờ lượt vào main: p90 bằng 0, lâu nhất 319 giây.
- Kết luận: chỗ nghẽn là **đưa thay đổi lên main**, không phải **giành quyền**. Sổ giành việc nhanh không chữa được chỗ nghẽn đó; nó thuộc `p-visehu5hoy`.
- Chưa đo: thời gian trọn một lần claim (ước 2-3 lượt tới origin); số của các máy khác (`p-visehu5hoy` ghi trung vị 100 giây cho vài file trên fg-server).

**Việc này đã bàn và chốt trước đây (owner nhắc, vòng 19).** Shaper viết lộ trình ở vòng 18 mà chưa đối chiếu đủ; đối chiếu lại:

| Phần | Đã có ở đâu | Tình trạng |
|---|---|---|
| Origin là trọng tài duy nhất; quyền có số nhiệm kỳ và chữ ký máy | `ds-izibwo45vm` D1, D7; `ds-czb3fvckeo` D3, D5 | chốt, đã xây (plan `261221-1051-host-aware-claims`, done) |
| Máy giữ quyền im quá 30 phút thì máy khác giành lại | `ds-czb3fvckeo` D4 | chốt, đã xây |
| Báo sớm "tôi định lấy X" và "còn sống" qua cầu; chỉ là bằng chứng, không phải quyết định | `ds-64l3h22msc` D21, `ds-czb3fvckeo` D2 | chốt, chờ có cầu |
| Sổ nhanh: mỗi project một máy giữ sổ, git quyết ai giữ, máy giữ sổ chết thì dựng lại từ origin | `ds-wp7ibx6xtx` vòng 10-16 | đã bàn, chưa chốt; giao cho `p-visehu5hoy`, kèm yêu cầu của owner: hỏi cố vấn ba tầng có nhanh thật không, và gom nhóm lượt chạm origin |

- Không chốt gì mới ở đây. Phần đóng góp mới của vòng 18 chỉ là số đo và ngưỡng đề xuất (claim p90 trên 5 giây, hoặc trên 60 claim một giờ, hoặc cần giành từng bước
  nhỏ); cả hai là đầu vào cho `p-visehu5hoy`.
- Điểm phải giải ở đó: sổ nhanh có một máy điều phối, trong khi luật đang có là "không có điều phối trực tuyến" (`docs/platform/event-store/spec.md`, owner 2026-10-17) và "không
  leader, không lease" (`ds-64l3h22msc` §6). Muốn làm thì phải thay luật đó một cách tường minh.

**Cơ chế git hiện nay đã ổn chưa (vòng 21, kiểm trên fg-server2 ngày 2026-12-24).**

- Đang chạy thật: 92 claim trên origin, hai máy đang phát tín hiệu còn sống; claim mới có nhiệm kỳ và chữ ký. Không thấy ca nào hai máy cùng thắng một claim.
- Chưa chứng minh: thử thật giữa hai máy (cắt một máy, máy kia giành lại, máy cũ bị chặn) còn là việc mở `p-6xmkj55ktp`.
- Yếu nhất: nhịp "còn sống". Trong 2.489 dòng ghi của việc `presence`, 227 dòng là lỗi (189 vì khoá bận). 400 lần phát gần nhất: trung vị cách nhau 5,2 phút, lâu nhất 41
  phút, quá mốc 30 phút mà máy khác được giành lại. Giành nhầm không làm hỏng main (máy cũ bị chặn bằng nhiệm kỳ) nhưng làm phí việc.
- So với ở đây: cùng nguyên tắc (origin quyết, tín hiệu nhanh chỉ là bằng chứng). `fgosd` không thay cơ chế này; nó phát nhịp đều hơn, và cầu thêm tín hiệu nhanh.
  Lỗi khoá bận là chuyện của kho sự kiện và git tại máy, `fgosd` không tự chữa được.
- Tín hiệu "còn sống" khi có `fgosd` (owner hỏi, vòng 24): không bị thay. Đợt đầu chỉ đổi nơi gõ nhịp: việc `presence` của scheduler vẫn ghi lên origin. Khi có cầu thì thêm tín hiệu
  nhanh giữa các máy, để biết sớm; giành lại việc vẫn chỉ dựa vào tín hiệu trên origin (`ds-czb3fvckeo` D2), vì cầu im có thể chỉ là đứt mạng.
- Hệ quả phải nhớ: `fgosd` chết quá 30 phút thì máy trông như đã chết, dù agent trên đó vẫn chạy, và máy khác có thể giành việc của nó. Hôm nay nhịp hệ điều hành chết cũng
  vậy. Tiến trình canh và dòng doctor giảm nguy cơ này; nhiệm kỳ trên claim giữ main an toàn.

### Chất lượng và bộ điều phối (vòng 25-26)

Thiết kế nằm ở §6 "Bộ điều phối" và "Ngân sách". Mốc đo (fg-server2, 2026-12-24): `fgos internal gate`, một tiến trình sống lâu, có RSS 12,7 MB nhưng bộ nhớ riêng 0,09 MB; `fgctl` nặng 4,6 MB, `fgos`
92 MB; một lệnh nhẹ `fgos scheduler jobs` tốn 0,18 giây CPU.

Cố vấn Fable phản biện bản nháp 12 điểm; shaper kiểm các bằng chứng trong code:

| # | Phát hiện | Xử lý |
|---|---|---|
| B1 | Bắt mỗi phần báo nhịp đều: khó trên Windows, dễ giết nhầm phần đang bận | nhận: bỏ; phần bị treo tự thoát, như `fgosd` |
| B2 | Biết phần chết bằng việc tiến trình thoát, không bằng ống đứt | nhận; ống chỉ để báo "sẵn sàng" và để phần biết `fgosd` đã chết |
| B3 | Mở mọi tiến trình qua cửa của `packages/process`, không để lọt ống sang phiên agent (`windows_spawn.rs:3-8`, `mapped.rs:6-15`); không dùng `spawn_detached` (`mapped.rs:297-299`) | nhận |
| B4 | Khoá mới là sự thật, file trạng thái chỉ để xem | nhận |
| B5 | Bật lại lần đầu sau 1 giây trái với ngân sách "dưới 1 giây" | nhận: lần đầu 0,1 giây |
| B6 | Mỗi hệ một cách chờ, đặt trong `packages/process`; một luồng làm việc cộng một luồng canh treo | nhận |
| B7 | Mỗi phần một file "cần chạy gì", để hai lệnh cùng lúc không mất nhau | nhận |
| B8 | Bỏ phụ thuộc giữa các phần; dừng song song thay vì theo thứ tự | nhận |
| B9 | Trần bộ nhớ từng phần: để tới khi có phần thật | nhận |
| B10 | Mọi hạn giờ theo đồng hồ đơn điệu; máy ngủ dậy thì đặt lại hạn; đĩa đầy không được làm `fgosd` thoát; dòng khai hỏng thì bỏ qua và báo | nhận |
| B11 | Làm ngay đợt đầu phần lõi (quyết định, trạng thái, bật lại, vòng lặp): tiến trình canh và nhịp dùng thật; phần còn lại làm cùng gateway | nhận |

Chi phí lớn không nằm ở `fgosd` mà ở lệnh nó gọi: ước 20 project x 0,18 giây mỗi phút là khoảng 6% một nhân. Hôm nay cũng vậy; tách thành việc riêng.

### Vì sao tiến trình canh từng bị bỏ (vòng 7)

| Lý do lúc bỏ (vòng 6) | Còn đứng không |
|---|---|
| L1. Đợt đầu chỉ có nhịp 60 giây và scheduler chịu được trễ một nhịp, nên khôi phục trong vài giây không mua được gì. **Lý do gốc** | Không: gateway, bus, connector chắc chắn đến sau; nền phải xét theo cái nó sẽ đỡ, không theo đợt đầu |
| L2. Tiến trình canh chết mà `fgosd` còn sống thì sinh `fgosd` thứ hai. Cách chặn quen thuộc trên Windows là buộc hai tiến trình chết cùng nhau, nhưng cách đó có thể giết luôn phiên agent do nhịp mở (A1). **Lý do nặng nhất** | Không, với điều kiện: không buộc chết cùng nhau, mà dùng khoá A9 để chặn bản thứ hai. Tiêu chí 2 và 14 phải chứng minh |
| L3. Bản nháp không nói tiến trình canh phát hiện treo ra sao | Không: `fgosd` tự phát hiện và tự thoát |
| L4. Linux và macOS đã tự dựng lại nhanh | Còn đúng: ở hai hệ này lợi ích nhỏ, chủ yếu là cùng một hành vi trên cả ba hệ |
| L5. Thêm một tiến trình phải nuôi trên cả ba hệ | Còn đúng: là cái giá phải trả; giữ nhỏ bằng cách chỉ cho nó một việc |

Bỏ lại nếu: thử trên Windows cho thấy không có cách nào vừa giữ phiên agent sống, vừa chặn được `fgosd` thứ hai.

### Phương án đã loại

- Gộp gateway và bus vào trong cùng một tiến trình `fgosd`: owner đã chọn mỗi phần một tiến trình con (`ds-64l3h22msc`, 27/11 17:38).
- Linux và macOS để hệ điều hành giữ, chỉ Windows có `fgosd` thật: phải nuôi hai cơ chế cho cùng một việc.
- Không daemon, chỉ một nhịp hệ điều hành cho cả máy: đơn giản nhất cho riêng phần nhịp, nhưng gateway, bus, connector vẫn cần một nơi giữ sống,
  và trên Windows không có trình giữ dịch vụ cho người dùng thường (theo cố vấn, chưa kiểm).

## 4. Quyết định đã chốt

| D | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | `fgosd` là một daemon thật của fgOS: nó nắm cách dựng, giữ và khôi phục các phần còn lại. Hệ điều hành chỉ dùng vừa đủ: bật lúc máy lên và giữ lớp ngoài cùng sống. Thay D17 của `ds-64l3h22msc` | 2→5 | owner, vòng 2; giữ qua vòng 3-5 |
| D2 | Mỗi máy đúng một `fgosd`, canh mọi project trên máy đó | 4→5 | owner, vòng 4 |
| D3 | Bỏ nhịp hệ điều hành của từng project; `fgosd` là nguồn nhịp duy nhất. Nhịp cũ của một project chỉ bị gỡ sau khi `fgosd` đã phát nhịp thành công cho chính project đó. Thay phần "nhịp hệ điều hành làm lưới an toàn" trong D8 của `ds-64l3h22msc` | 5→6 | owner chọn A vòng 5; điều kiện gỡ theo A5 |
| D4 | Có tiến trình canh giữa hệ điều hành và `fgosd`, chỉ một việc: `fgosd` thoát thì chạy lại. Cùng một file chạy với `fgosd`. Không buộc hai tiến trình chết cùng nhau; khoá chặn `fgosd` thứ hai. Lý do: §3, L1-L5 | 2→8 (bỏ ở vòng 6, trở lại vòng 7) | owner, vòng 8 |
| D5 | `fgosd` có đúng năm năng lực: biết, giữ, phát nhịp, cho biết, nghe lệnh (N1-N5, §3). Một việc chỉ được vào `fgosd` khi là chuyện của cả máy, cần có mặt liên tục, và khởi động lại thì không mất gì | 9→10 | shaper vòng 9, owner không sửa vòng 10 |
| D6 | Bản khai của N2 dùng chung cho phần của fgOS và tiến trình sống lâu của project. Đợt đầu của N2 chỉ chạy phần của fgOS; mở cho project sau, và khi mở thì chủ máy phải đồng ý trên từng máy trước khi một tiến trình của project được chạy | 9→10 | owner chọn A (Q5), vòng 10 |
| D7 | Cầu nối giữa các máy trung lập với nội dung: chỉ đọc phong bì (máy gửi, máy nhận, kênh, độ dài), không biết domain, định dạng hay schema. Thêm loại thông tin là thêm kênh. Bus là một người dùng của cầu. Đầu vào cho `ds-64l3h22msc`; thay phần "connector chở sự kiện và là khách của bus" (D2, D10 ở đó) | 11→13 | owner, vòng 11 |
| D8 | Trên cầu có ba loại: event, command, query. Ở cầu chỉ có hai kiểu chở: gửi một chiều (event) và hỏi có trả lời (command, query). Dữ liệu lớn được lấy bằng query, không bị đẩy đi. Đầu vào cho `ds-64l3h22msc` | 12→13 | owner, vòng 13 |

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

- 2026-12-24 (vòng 6) — Owner: "nhưng anh cần advisor xịn như Fable nhìn giúp approach và cách thiết kế này xem hợp lý chưa và có cải tiến nào
  không. mục tiêu quan trọng; nhanh, ổn định, ít phục thuộc, dễ cài đặt." Cố vấn Fable phản biện (A1-A12); shaper kiểm bằng chứng, sửa §6, §7.
  Lượt soát lại: cố vấn đồng ý duyệt; shaper làm rõ chỗ đặt khoá, thứ tự phiên bản, khoá lúc thay bản và cách chứng minh bốn tiêu chí.

- 2026-12-24 (vòng 7) — Owner: "ủa sao bỏ tiến trình canh?", rồi "chắc chắn các thứ khác sẽ xuất hiện sau fgosd vì nó là thứ phải có trước. ý là
  với lợi ích của tiến trình canh thì điều gì quá quan trọng khiến bỏ nó đi?" Shaper: không có điều gì như vậy; đưa trở lại ở dạng nhỏ nhất
  (A2). 

- 2026-12-24 (vòng 7) — Owner: "không, em phải xác định được lý do ban đầu khiến bỏ nó. quyết định nào cũng có lý do". Shaper truy lại năm lý
  do (L1-L5, §3) và huỷ câu duyệt `q-gqutbwhban` vì nó mô tả bản không có tiến trình canh.

- 2026-12-24 (vòng 8) — Owner: "giữ tiến trình canh. nhưng nó là một bin khác hay sao?" → D4. Shaper: cùng một file, hai tiến trình: hệ điều hành
  chạy `fgosd` ở vai canh, nó chạy lại chính file đó ở vai làm việc. Một file để cài, nâng cấp và lùi; hai vai không bao giờ lệch bản.

- 2026-12-24 (vòng 9) — Owner: "ok, rồi tiếp tục thảo luận về năng lực của fgosd." Shaper hiểu "ok" là đồng ý một file hai vai, chưa phải duyệt; huỷ
  câu duyệt `q-hphlgybgsc`; đề xuất N1-N5, phép thử và hỏi Q5.

- 2026-12-24 (vòng 10) — Owner: "A" (Q5: thiết kế bản khai cho cả project, mở sau). Mint D5, D6; xin duyệt lại.

- 2026-12-24 (vòng 11) — Owner: "ứng dụng tiếp theo quan trọng nhất của fgosd là nối các máy thành cluster (connector/bus). chổ này anh thấy có 2 thứ quan
  trọng: 1) cầu truyền dẫn giữ liệu, anh muốn nó thật là generic, domain/data/record/format/schema agnostic, tức là truyền gì cũng được, các loại
  thông tin sau này có thể được thêm bớt, mở rộng trên cầu truyền dẫn này không chỉ là events". Shaper đề xuất đảo tầng (§3); hỏi thứ hai là gì.

- 2026-12-24 (vòng 11, tiếp) — Owner: "à cái thứ 2 là những thứ sẽ được truyền trên đó". Rồi: "nó có thể là data, command, query".
  Shaper bỏ bốn nhóm nháp, xếp theo ba loại này, đề xuất luật cho command và hỏi Q7.
- 2026-12-24 (vòng 12) — Owner: "thật ra 3 hay 2: command và query". Shaper: "data" không phải một loại; đề xuất event, command, query. Q7 còn chờ.
- 2026-12-24 (vòng 13) — Owner: "đồng ý ba loại event, command, query và 2 loại ở cầu". Mint D7, D8. Hỏi lại Q7 kèm danh sách cụ thể.
- 2026-12-24 (vòng 14) — Owner: "tạm thời đồng ý danh ách lệnh. nhưng làm sao để đừng bị quan liêu và phiền quá. đồng ý là an toàn nhưng nếu
  process/workflow bảo an không tốt dẫn tới rất nhiều phiền nhiếu và làm chậm." Shaper đề xuất năm luật (§3).
- 2026-12-24 (vòng 15) — Owner: "ok, có chổ nào để dễ dàng thêm bớt lệnh mà không phải hard-code, ý là dễ thêm bớt và logic của code ít thay đổi." Shaper: danh sách
  là cấu hình của máy, code chỉ có bốn bước chung (§3).
- 2026-12-24 (vòng 16) — Owner: "ok." Shaper đọc lại quyết định cũ về ghép máy, giữ nguyên, hỏi Q8.
- 2026-12-24 (vòng 17) — Owner yêu cầu mở việc tách cấu hình thành nhóm hay đổi và nhóm vận hành của core → `p-fvcfka7scy`. Trả lời Q8: "A".
- 2026-12-24 (vòng 18) — Owner: "Đúng rồi cần 1 chức năng quan trọng là fgosd cần colab như phương tiên giành việc nhanh giữa các máy. Hiện chúng ta đang dựa dẫm và git và có
  vẻ gây tắt nghẽn. nếu git dùng được và lâu dài vẫn tốt cho việc giành quyền thì cứ dùng tiếp , không thì phải tìm cách đi ra từ từ." Shaper đo và đề
  xuất một lộ trình ba bước.
- 2026-12-24 (vòng 19) — Owner: "hình như việc giành quyền này đã từng thảo luận một lần rồi". Đúng: bốn thảo luận trước. Shaper thay lộ trình bằng bảng đối
  chiếu (§3); không chốt gì mới.
- 2026-12-24 (vòng 20) — Owner: "ok" cho việc sửa lời của row `p-feeimsknln` (bỏ mã nội bộ, không đổi nghĩa). Đã gửi lời sửa cho phiên tạo row,
  `claude-xkmn@fg-server2`. Câu duyệt `fgosd` vẫn chờ.
- 2026-12-24 — Sổ câu hỏi đã ghi câu trả lời Q1 (`q-tz6crnvy2a`): "Tiến trình thật, nhưng rất mỏng", khớp với D1.

- 2026-12-24 (vòng 21-22) — Owner hỏi cơ chế git đã ổn chưa và có giống ở đây không; shaper kiểm và trả lời (§3). Owner: "ok" → mở `p-psb6nbdcin` (nhịp "còn
  sống" lỗi vì khoá bận), nhờ supervisor xếp `p-6xmkj55ktp`. "ok" này không phải duyệt `fgosd`.
- 2026-12-24 (vòng 23) — Owner "ok" cho phần bổ sung `p-visehu5hoy`: phải chốt giữ hay thay luật "không có điều phối trực tuyến", hỏi cố vấn về ba tầng, dẫn tới
  `ds-wp7ibx6xtx` và số đo ở §3. Đã gửi `claude-xkmn@fg-server2` để ghi vào row.
- 2026-12-24 (vòng 24) — Owner: "như vậy khi có fgosd thì tín hiệu còn sống sẽ thay thế bởi fgosd?" Shaper: không thay, chỉ đổi nơi gõ nhịp; cầu thêm tín hiệu nhanh (§3).

- 2026-12-24 (vòng 25) — Owner: "thêm một yêu cầu về chất lượng: fgosd là hệ trọng yếu nên phải: memory footprint nhỏ nhẹ, tốc độ nhanh và ổn định. hãy làm thật kỹ, thiết kế thật
  tốt đặc  biệt nó sẽ cần một cơ chế điều phối các phần từ khác cần thiết kế tốt." Shaper huỷ câu duyệt, đo mốc, viết nháp bộ điều phối, nhờ Fable phản biện.
- 2026-12-24 (vòng 26) — Shaper nhận B1-B11, viết bộ điều phối và ngân sách vào §6, thêm tiêu chí 15-18. Cố vấn soát lại: đồng ý, thêm luật 8 và sửa tiêu chí 14.
- 2026-12-24 (vòng 28) — Owner: "(2) anh nghĩ cầu khác gateway nếu anh hiểu đúng vì vậy nên tách thành item khác, sai thì để vậy." Shaper: đúng; mở `p-zkqi6v7h45` cho cầu và bus,
  nhờ supervisor mở thảo luận riêng. Những chỗ ở §3, §4 ghi "đầu vào cho `ds-64l3h22msc`" về cầu nay thuộc việc này.

## 6. Thiết kế đã chốt {#design}

Mỗi máy có đúng một `fgosd` (D2; nói chính xác: một cho mỗi tài khoản người dùng trên máy). Nó là một daemon của fgOS (D1), phát nhịp cho mọi
project trên máy (D3), và là nơi giữ gateway, bus, connector ở đợt sau.

```mermaid
flowchart TD
  OS[Hệ điều hành: một mục cài đặt] -->|bật, dựng lại| G[Tiến trình canh]
  G -->|dựng lại sau vài giây| F[fgosd]
  R[(Danh sách project của máy)] --> F
  F -->|nhịp 60 giây| P1[scheduler của project 1, bản fgOS của project 1]
  F -->|nhịp 60 giây| P2[scheduler của project 2, bản fgOS của project 2]
  F -.đợt sau.-> GW[gateway]
  F -.đợt sau.-> B[bus]
  F -.đợt sau.-> C[connector]
```

- **Giữ sống.** Hệ điều hành bật tiến trình canh và dựng lại nó khi nó chết. Tiến trình canh chỉ có một việc: `fgosd` thoát thì chạy lại, giãn dần
  khi hỏng liên tiếp nhưng không bỏ cuộc. Nó là cùng một file chạy với `fgosd`, không đọc cấu hình, không mở mạng. Nhờ nó cả ba hệ khôi phục
  `fgosd` trong vài giây theo cùng một cách, không dựa vào khả năng riêng của từng hệ.
- **Bị treo.** `fgosd` tự theo dõi vòng làm việc của mình và tự thoát khi treo; tiến trình canh không phải dò treo.
- **Tiến trình canh chết mà `fgosd` còn sống.** `fgosd` chạy tiếp, nhịp không dừng. Hệ điều hành dựng lại tiến trình canh; nó thử chạy `fgosd`, thấy khoá
  đang bị giữ thì chờ và thử lại, nên không có `fgosd` thứ hai. Không buộc hai tiến trình chết cùng nhau.
- **Dừng và nâng cấp** luôn dừng tiến trình canh trước, rồi tới `fgosd`.
- **Mỗi người dùng một `fgosd`.** Nó giữ một khoá của nhân hệ điều hành suốt đời chạy, đặt ở thư mục state mặc định của người
  dùng (đổi `FGOS_STATE_HOME` không tạo ra `fgosd` thứ hai); bản thứ hai thấy khoá thì thoát.
- **Danh sách project của máy.** Mỗi dòng: thư mục project và môi trường cần để chạy việc (PATH thêm, biến của herdr). Thư mục mất hoặc đã dời
  thì bỏ qua, báo lên, và doctor dọn.
- **Nhịp.** Mỗi 60 giây, `fgosd` gọi (rải lệch nhau trong phút, nhiều nhất 4 lệnh cùng lúc) `fgos scheduler pulse --dir <project>` cho từng project, bằng bản fgOS của project đó, trong tiến trình
  riêng, môi trường riêng, có hạn giờ. Giữa `fgosd` và project chỉ có đúng lệnh này và mã thoát của nó. Máy ngủ dậy thì phát một nhịp, không
  phát bù. Việc của scheduler, trong đó có watcher, không đổi.
- **Không giết việc đang chạy.** `fgosd` dừng, chết hay nâng cấp thì các việc và phiên agent do nhịp mở vẫn sống.
- **Năm năng lực (D5).** Biết máy cần chạy gì; giữ từng phần; phát nhịp; cho biết trạng thái và lần chết gần nhất; nghe lệnh bật, tắt, khởi động lại. Không
  phát hiện, không quyết định, không đo.
- **Bản khai một phần (D6).** Mỗi phần là một dòng: tên; lệnh chạy; khi nào bật (luôn luôn, hoặc theo một điều kiện như "có máy đã ghép"); cách biết còn
  sống; thuộc fgOS hay thuộc project nào. Thêm phần là thêm dòng. Phần hỏng được dựng lại riêng, giãn dần, không kéo phần khác. Tiến
  trình của project chỉ chạy khi chủ máy đã đồng ý trên máy đó, nên tải một project về không tự chạy gì.
- **Chuyển từ nhịp cũ.** Gỡ nhịp cũ từng project, sau khi `fgosd` phát nhịp cho project đó thành công. Project dùng bản fgOS cũ hơn giữ nhịp cũ và
  được báo. Trong lúc chuyển có thể trùng nhịp, scheduler đã chịu được: việc chưa tới hạn thì không chạy, việc đang chạy thì có khoá.
- **Nâng cấp.** File chạy của `fgosd` nằm ở chỗ cố định cạnh `fgctl`, không trỏ vào thư mục release. Khi một project kích hoạt bản fgOS mới hơn, cửa
  kích hoạt đó thay `fgosd`, khởi động lại, chờ nó báo sống; không lên được thì đặt lại bản trước. Không tự hạ bản. "Mới hơn"
  so theo số phiên bản ghi trong manifest của release; việc thay chạy dưới khoá cài đặt của máy, nên hai project kích hoạt cùng lúc không giẫm nhau.
- **Cài và gỡ.** Người dùng không thêm bước nào: `fgctl init` như hiện nay ghi mục cài đặt và thêm project vào danh sách. `fgos daemon uninstall` gỡ
  hết.
- **Khi `fgosd` hỏng hẳn.** Việc định kỳ của mọi project trên máy dừng; `fgos doctor` ở bất kỳ project nào báo lỗi kèm cách sửa. Dữ liệu không mất.

**Bộ điều phối.** Hệ trọng yếu nên nhỏ và đoán trước được. Tám luật:

1. **Quyết định tách khỏi hành động.** Một hàm thuần nhận (cần chạy gì, đang chạy gì, đồng hồ) và trả việc phải làm. Mọi tình huống hỏng thử được bằng đồng hồ giả.
2. **So trạng thái, không đếm sự kiện.** Mỗi vòng so lại từ đầu; lỡ một tín hiệu thì vòng sau tự sửa. Người dùng chỉ đổi "cần chạy gì".
3. **Một vòng lặp, ngủ tới việc kế tiếp.** Một luồng làm việc, một luồng canh treo. Thức khi tới giờ hoặc khi một tiến trình thoát; xem "cần chạy gì" mỗi 2 giây, đợt gateway thay bằng tín hiệu đánh thức.
4. **Trạng thái có hạn giờ:** tắt, đang bật, sẵn sàng, đang dừng, chờ bật lại, không dừng được. Quá hạn thì chuyển, không kẹt. "Không dừng được" thì báo một lần và không bật bản thứ hai
   khi khoá của nó còn bị giữ; trạng thái này không có hạn, `fgosd` xem lại khoá đó mỗi vòng.
5. **Bật lại giãn dần:** 0,1 giây, rồi 1, 2, 4... tối đa 60 giây; ổn 5 phút thì về đầu. Không bỏ cuộc; hỏng 5 lần trong 10 phút thì báo một lần.
6. **Khoá là sự thật.** `fgosd` và từng phần giữ khoá riêng suốt đời chạy; file trạng thái chỉ để xem. Không ghi được file (đĩa đầy) thì bỏ qua và thử lại, không thoát.
7. **Đồng hồ đơn điệu.** Đổi giờ hay máy ngủ dậy không bị hiểu là treo.
8. **Một cửa mở tiến trình.** Mọi tiến trình mở qua cửa của `packages/process`, không chờ chặn vòng lặp, và được vòng lặp dọn khi thoát. Không dùng `spawn_detached` hay `run_bounded`.

Cho các phần con, làm cùng gateway: phần báo "sẵn sàng" một lần; tự thoát khi `fgosd` chết hoặc khi chính nó treo; phần này hỏng không kéo phần khác; dừng là xin dừng tất cả cùng lúc, chờ
một hạn chung, rồi buộc dừng; mỗi phần một file "cần chạy gì". Nâng cấp `fgosd` làm mọi phần khởi động lại; phiên agent thì không.

**Ngân sách** (hai vai cộng lại, 20 project, không tính tiến trình được gọi):

| Mặt | Mức | Cách đo |
|---|---|---|
| Bộ nhớ riêng | tối đa 10 MB | số đo riêng của từng hệ, không dùng RSS |
| Rò bộ nhớ | tăng tối đa 256 KB giữa vòng 1.000 và 10.000 | test với đồng hồ giả |
| CPU khi rảnh | dưới 0,06 giây CPU mỗi phút (0,1% một nhân) | giây CPU của tiến trình qua một số vòng tương đương một phút |
| File chạy | tối đa 5 MB | kích thước file phát hành |
| Vào chương trình tới lần gọi nhịp đầu | dưới 50 ms | đo bên trong; thời gian hệ điều hành mở tiến trình chỉ ghi lại, không làm CI đỏ |
| Thấy một tiến trình chết tới lúc bật lại lần đầu | dưới 1 giây | đo bên trong |

Cách đạt: file chạy riêng, không gắn vào `fgos`; không runtime bất đồng bộ, không mở mạng; mọi danh sách và log có trần.

Riêng từng hệ điều hành:

| | Cách giữ | Điều cần nhớ |
|---|---|---|
| Linux | systemd user service, luôn dựng lại | cần linger để chạy khi chưa đăng nhập; doctor kiểm và in lệnh bật |
| macOS | launchd agent | chỉ chạy sau khi đăng nhập màn hình |
| Windows | Task Scheduler, bật khi đăng nhập và nhắc lại mỗi phút, bỏ qua nếu đang chạy | phải tắt giới hạn 72 giờ và hai cờ về pin; không được hiện cửa sổ |
| Không có systemd (WSL, container) | chưa có nhịp, như hiện nay | doctor nói rõ |

Với các quyết định cũ của `ds-64l3h22msc`:

| Cũ | Kết quả |
|---|---|
| D7 (daemon giữ các tiến trình con) | trở lại hiệu lực |
| D8 (một cửa ghi mục cài đặt của hệ điều hành) | giữ phần một cửa; phần nhịp làm lưới an toàn thay bằng D3 |
| D9 (tên `fgosd`, lệnh `fgos daemon start/stop/status`) | giữ, thêm `uninstall` |
| D10 (con là gateway, bus, connector) | giữ; gắn vào ở đợt của cụm gateway |
| D17 (hệ điều hành giữ từng con) | thay bằng D1 |
| D18 (công thức giữ sống bằng hệ điều hành) | áp cho chính `fgosd`; cách giữ các con do cụm gateway quyết |

### Tiêu chí nghiệm thu

1. `[core]` Giết `fgosd` thì nó chạy lại trong 10 giây trên cả ba hệ. Phần tự thoát khi bị treo được chứng minh bằng test của crate với đồng hồ
   giả, không thêm công tắc gây treo vào sản phẩm.
2. `[core]` Một phiên agent do một việc mở vẫn sống sau khi `fgosd` bị giết, dừng hoặc nâng cấp, trên cả ba hệ.
3. `[core]` Hai project dùng hai bản fgOS khác nhau đều nhận nhịp mỗi 60 giây (lệch không quá 5 giây); làm treo một project không làm trễ project kia.
4. `[core]` Một việc do `fgosd` phát nhịp tìm ra `node`, `claude`, herdr ở đúng đường dẫn như khi còn nhịp riêng của project đó.
5. `[core]` Khi mọi project trên máy đã ở bản có `fgosd`, chỉ còn một mục cài đặt của fgOS trong hệ điều hành. Lúc chuyển, không project nào hở nhịp quá 120
   giây; project dùng bản cũ vẫn giữ nhịp của nó.
6. `[core]` Khởi động `fgosd` lần hai thì bản thứ hai thoát, không phát nhịp.
7. `[core]` Đưa vào một bản `fgosd` không lên được thì bản trước được đặt lại và phát nhịp tiếp.
8. `[core]` `fgosd` không chạy, hoặc Linux thiếu linger: `fgos doctor` báo rõ; `--fix` sửa phần sửa được an toàn. Thư mục project mất thì bị bỏ qua và báo.
9. `[core]` Trên Windows, tác vụ được ghi với giới hạn giờ tắt và hai cờ về pin tắt (đọc lại cấu hình đã ghi).
10. `[core]` `fgos daemon uninstall` gỡ mục cài đặt và dừng `fgosd`, không đụng tới dữ liệu project.
11. `[core]` Máy ngủ rồi dậy thì mỗi project nhận một nhịp, không phát bù (test với đồng hồ giả).
12. `[core][live-proof: supervisor]` Khởi động lại máy fg-server2 sau khi kích hoạt bản mới thì nhịp tự có lại.
13. `[core][live-proof: supervisor]` Trên một máy Windows thật: đăng nhập lại thì nhịp tự có lại, và không cửa sổ nào hiện ra khi phát nhịp.
14. `[core]` Giết riêng tiến trình canh thì nhịp vẫn chạy; giết tiếp `fgosd` thì nhịp có lại trong 10 giây trên Linux và macOS, 90 giây trên Windows; không lúc nào có
    hai `fgosd` phát nhịp.
15. `[core]` Ngân sách ở §6 đạt trên cả ba hệ với 20 project; vượt thì CI đỏ.
16. `[core]` Bộ điều phối qua hết bảng tình huống bằng đồng hồ giả: chết liên tục, không dừng được, máy ngủ dậy, đổi giờ, đĩa đầy, dòng khai hỏng, tiến trình canh bật lại khi `fgosd` còn sống.
17. `[core]` `fgos daemon status` báo "không chạy" khi khoá trống, dù file trạng thái ghi gì.
18. `[core][live-proof: supervisor]` Chạy 24 giờ trên fg-server2: `fgosd` không tự chết lần nào, bộ nhớ riêng không tăng quá 1 MB.

## 7. Danh mục hạng mục / task {#tasks}

### Daemon và nhịp {#task-daemon-and-pulse}

- **Mục tiêu:** tiến trình canh, `fgosd`, danh sách project của máy, nhịp cho mọi project, mục cài đặt trên ba hệ, chuyển từ nhịp cũ, nâng cấp, `fgos daemon`, dòng doctor.
- **Quyết định:** D1-D6.
- **Năng lực trong đợt này:** N1, N3, N4, và N5 cho cả nhóm; lõi bộ điều phối (tám luật ở §6), được tiến trình canh và nhịp dùng thật. N2 (giữ các phần) và N5 cho từng phần làm cùng phần đầu tiên cần tới nó, là gateway; bản khai
  đã chốt hình dạng ở §6 để lúc đó không thiết kế lại.
- **Không gồm:** giữ gateway, bus, connector. Cụm gateway (`ds-64l3h22msc`, `p-i33nf2avje`) gắn vào sau, vì release chưa kèm file chạy của gateway (F9),
  còn bus và connector chưa chọn thư viện. Đợt này không viết trước code giữ tiến trình con vì chưa có con nào để thử.
- **Dùng lại:** `packages/process` (mở tiến trình; cách chờ tiến trình thoát của từng hệ cũng đặt ở đây), `packages/holder-lock` (khoá), `packages/distribution/rust/src/timer.rs` (cửa ghi mục cài đặt),
  cách thay file chạy của `fgctl upgrade`.
- **Phải thử trước trên Windows thật:** người dùng thường tự đăng ký được tác vụ bật khi đăng nhập không; dừng tác vụ có giết tiến trình con không;
  có hiện cửa sổ không. Không đạt thì quay lại hỏi, vì đổi cách cài.
- **Cửa cần khai báo:** component `fgosd` (đã duyệt ở `q-7unthrvp6b`, D12 của `ds-64l3h22msc`).
- **Kiểm (nháp):** test của crate mới, test của `packages/distribution/rust`, test giết và dựng lại tiến trình trong CI ba hệ.
