---
id: ds-j63lxb55ws
title: "fleet-coordination: cửa hỏi và ra lệnh giữa các máy của owner; sự kiện do ai khai, message-bus giữ cấu trúc nào"
status: settled
source:
  - p-npjpgarwkb
created: 2026-12-29
---

discussion: open

## Hand-off

**Kết quả cần có.** `message-bus` giữ cấu trúc sự kiện, kênh, giao và lọc, không biết nghĩa của tên nào. Module nào sinh sự kiện hay làm một thao tác thì tự khai tên trong hợp đồng của nó. `fleet-coordination`
giữ cửa cho câu hỏi và lệnh từ máy khác (quyền, sổ ghi) và sự kiện của riêng nó.

**Ràng buộc.** D1 đến D27 ở §4 (D20 thay một phần D13 và thay D14; D23 sửa D1, D2 và các mục theo sau); các điểm owner đã đồng ý ghi ở dòng backlog `p-npjpgarwkb` (§2) không bàn lại.

**Không làm.** Đường nối (`machine-link`, `p-jkyxkkojjl`); ba loại tin, người đăng ký, phát tới nhiều người nhận, trả lời, lỗi từng người nhận (`message-bus`, `p-wwrnes2bub`); kho sự kiện và thư;
trả lời dài, huỷ được (`p-wwrnes2bub`), và chở hàng lớn.

**Tiêu chí nghiệm thu.** Ở cuối §6.

**Đã duyệt.** Owner chọn `Approve` ngày 2026-12-29 (`q-s2bwwknloh`): thiết kế D1 đến D27. Câu duyệt cho ghi nhận và lập kế hoạch; không cấp quyền, không land code, không release, không bật công tắc nhận lệnh.

**Còn mở.** Không còn câu hỏi nào.

**Việc theo sau.**
1. Sửa chữ dòng `p-npjpgarwkb`: `fleet-coordination` không còn sở hữu `notice`, `status` hay mức độ (D23); nó giữ cửa hỏi và lệnh từ máy khác trên `fleet-query`, `fleet-command` (D25).
2. Sửa chữ dòng `p-wwrnes2bub`: thêm trả lời dài, huỷ được (D15); tên ở phong bì và bộ lọc theo tên, module tự khai tên (D22, D23); kênh `broadcast` và tên `<module>.<việc>` (D26, D27); kênh `fleet-query`,
   `fleet-command` (D25).
3. Người làm bước ba loại tin nhận các yêu cầu ở §3, gồm cả hai chỗ code trên nhánh đang lệch: tên kênh `query`, `command`, và người nghe khai trong bảng kênh.
4. Khi lập kế hoạch: khai component bằng `fgos coding authority declare`, `--approved-by discussion:ds-j63lxb55ws#D1`; một người soát bảo mật độc lập cho phần lệnh.

**Miền.** coding.

**Nguồn.** `p-npjpgarwkb`; `ds-tavwapf4xk` §3, §4; `q-6c5uiamul7`, `q-zzmp2zxzef`, `q-jxqtlbwszs`; lời owner trong chat về người dẫn việc (§5).

## 1. Trạng thái hiện tại

Đã chốt (2026-12-29): owner `Approve` thiết kế D1 đến D27 (`q-s2bwwknloh`). Bước tiếp theo là lập kế hoạch; chưa có code của `fleet-coordination`. Việc theo sau ở phần Hand-off.

## 2. Mục tiêu & đề bài

Ngày 2026-12-28 owner đặt tên `fleet-coordination`: `message-bus` chỉ chở, chưa bộ phận nào sở hữu nội dung và luật của những gì các máy báo và hỏi nhau, cũng chưa có cửa nhận một câu hỏi hay lệnh từ
xa. Dòng backlog đã ghi các điểm owner đồng ý: `message-bus` sở hữu ba loại `event`, `query`, `command` và việc giao; `fleet-coordination` sở hữu nội dung cụ thể (`notice`, `status`, lệnh nào), mức
độ, ai được gửi, luật quyền cho lệnh và sổ ai nhờ; bộ phận sinh ra sự kiện sở hữu ý nghĩa của nó; watcher, identity và dashboard đăng ký nghe và dùng; mức `info`, `warning`, `error` là trường của
tin; lỗi cần xử lý thì ghi Store trước, bus chỉ báo sớm; host-surface chỉ định tuyến. Sự thật ở git và Store. Không bao giờ qua bus: khoá, duyệt thay owner, quyền hay cấu hình, đưa code lên main,
kích hoạt bản mới.

Đoạn trên là đề bài lúc mở. Lời owner ngày 2026-12-29 (D23) thay phần "`fleet-coordination` sở hữu `notice`, `status`, mức độ". Dòng backlog `p-npjpgarwkb` chưa được sửa theo.

## 3. Vấn đề rõ / chưa rõ

### Sự thật đã kiểm

| # | Sự thật | Nguồn |
|---|---|---|
| F1 | Bảng kênh khai mỗi kênh một người nhận, không khai người gửi. Bốn kênh: `mail`, `notice`, `status`, `events` | `packages/message-bus/contracts/channels.v1.json` |
| F2 | `notice` chỉ mang `{kind}`: `main-moved`, `question-answered`. Bên nhận không đọc nội dung: tải sự kiện rồi gọi một lượt watcher | `apps/fgos/src/wiring/message_bus/send.rs`, `notice.rs` |
| F3 | `status` mang `kind: presence` (identity sinh) hoặc `kind: link` (chính bus sinh); bên nhận giữ các trường lạ, từ chối `kind` lạ | `apps/fgos/src/wiring/message_bus/status.rs` |
| F4 | `events` là kênh chép sự kiện của Store giữa các máy. Tên trùng chữ với loại `event` sắp khai | `channels.v1.json`; `docs/platform/message-bus/spec.md` §6 |
| F5 | `remote_invocation.rs` chỉ phục vụ một thao tác, `distribution.build.show`, trong tiến trình gateway. Danh mục thao tác của host-runtime không có `session start`, `session stop` | `apps/fgos-gateway/src/remote_invocation.rs`; `packages/host-runtime/rust/src/catalog.rs` |
| F6 | Cửa của phiên head đã kiểm lại từng tham số và dựng lệnh từ trường có tên, không từ chuỗi tự do; việc lâu trả phiếu | `docs/platform/session-host/spec.md` §8.9 |
| F7 | Bảng quyền được biên dịch vào chương trình. Vai không có dòng thì được mọi lệnh chỉ đọc; lệnh có ghi thì hỏi owner. Hai danh sách đóng `closedReads`, `cageReads` là các lệnh đọc lộ dữ liệu riêng hoặc mở file do người gọi nêu | `packages/session-host/contracts/head-permissions.v1.json` |
| F8 | Thư sang máy khác đã đánh thức được agent đang sống (`--wake`) | `docs/platform/agent-mailbox/spec.md` |
| F10 | Luật nhận kế hoạch (`maxLeads`, chỗ trống, sàn bộ nhớ và đĩa) nằm ở cửa đánh thức của giám sát, không nằm trong `session start` | `docs/platform/supervision/spec.md` |
| F11 | Mỗi kế hoạch có một claim trên origin, một máy giữ; người giữ chuyển được sang máy khác (`backlog claim --handoff --to`) | `fgos backlog --help` |
| F12 | Kế hoạch `261229-0955-machine-link-and-message-types` đang làm; bước 2 (ba loại tin) chưa viết tiêu chí. Trả lời dài, huỷ được thuộc `p-wwrnes2bub` theo lời owner hôm nay (người điều phối chuyển lại); dòng backlog trên main chưa ghi | `plan.md` của kế hoạch đó |
| F13 | `message-bus` giao tin bằng cách mở `<bản đang kích hoạt của project>/bin/fgos internal message-bus deliver --channel <tên> --dir <project>` cho mỗi lượt; không cần phiên agent nào | `packages/message-bus/rust/service/src/deliver.rs` |
| F14 | Mọi gói qua đường nối đều kèm mã project; hai máy chỉ nối được khi có ít nhất một project chung có bản ghi cầu của nhau | `channels.v1.json` (`peerFrame`); `packages/identity/rust/src/bridge.rs` (`usable_peers`) |
| F15 | Presence không mang bản (chỉ `freeLeads`, `rooms`, `plannersAndLeads`). `fgos version` cho `packageVersion` (`0.2.0`, không phân biệt được hai lần dựng) và `gitCommit` rỗng ở bản cài. `manifest.json` của bản phát hành có `artifactDigest`, `sourceRevision`, `createdAt`; `fgosd` ghi `digest`, `sourceTime` của file `fgosd` và `message-bus` đã cài; `status.json` của tiến trình đang chạy chỉ có `version` | `packages/identity/rust/src/presence.rs`; `packages/distribution/rust/src/lib.rs`; `~/.local/state/fgos/fgosd/` |
| F16 | `distribution.build.show` trả bản của một project (`artifact_digest`, `release_version`); đường `remote_invocation.rs` chỉ là một chủ của nó qua gateway | `packages/distribution/rust/src/lib.rs` |
| F17 | Bước 2 của kế hoạch `261229-0955` đã commit (`2b290ee0a8`, trên nhánh, chưa ở main): bảng kênh khai kênh `query`, `command` với người nhận `fleet-coordination`, và khai `subscribers` ngay trong bảng kênh | `packages/message-bus/contracts/channels.v1.json` của nhánh đó |
| F9 | Chưa bộ phận nào sở hữu việc này: `authority locate` chỉ trả `message-bus` theo nghĩa gần | `fgos coding authority locate` |

### Đã chọn, không cần hỏi (ghi ở §4)

Nơi lọc và lắp ráp khai báo, mức độ nằm đâu, watcher và keeper, dùng lại quyền và phiếu, `remote_invocation.rs`, máy đích đang tắt, sổ ai nhờ.

### Chờ owner

| # | Vấn đề | Câu hỏi |
|---|---|---|
| M1 | Đợt đầu làm tới đâu: cả ba (D11) | đã trả lời, `q-6c5uiamul7` |
| M2 | Danh sách lệnh đầu tiên: mở và dừng phiên (D12) | đã trả lời, `q-zzmp2zxzef` |
| M3 | Ai được phát lệnh: thư ký, giám sát, owner (D13, thu hẹp bởi D20) | đã trả lời, `q-jxqtlbwszs`; sau đó owner thu hẹp trong chat |
| M4 | Người dẫn việc được mở gì ở máy kia: đợt đầu không mở gì (D20) | owner trả lời trong chat; `q-k75mrrz22t` đã huỷ, store không ghi câu trả lời |

### Yêu cầu gửi người đang làm `p-wwrnes2bub` và `p-jkyxkkojjl`

1. Theo D21, D22: không tạo kênh cho mỗi tên sự kiện; danh sách kênh đóng, mỗi kênh ghi lý do trong bảng kênh. Phong bì thêm trường tên, bus chỉ đọc trường đó, không đọc nội dung. Người nghe khai tên muốn
   nhận trên kênh, không khai là nhận tất cả; bus lọc trước khi giao. Tin không có tên (máy bản cũ) đi tới mọi người nghe.
2. Gộp theo máy gửi, project và tên; gộp cũng phải đúng khi một kênh có nhiều người nghe.
3. Loại tin `query`, `command`: đúng một người nhận, một lần trả lời, có hạn; `query` trả lời dài và huỷ được; máy bên kia không hiểu kênh thì bên gửi được báo ngay, không im lặng. (D25) Hai kênh đang khai tên `query`, `command` đổi thành
   `fleet-query`, `fleet-command`, loại tin giữ `query`, `command`, mỗi kênh ghi lý do.
4. Kênh `events` (chép Store) nên được ghi rõ là không phải loại `event`.
5. (D26) Gộp `notice`, `status` thành một kênh sự kiện chung tên `broadcast` (D27). Tên sự kiện: `land.main-moved`, `questions.answered`, `identity.presence`, `message-bus.link`. Luật giao của kênh: giữ tin mới nhất theo máy gửi, project và tên; cỡ tối đa 4096; hạn 60 giây. Người nghe phải khai tên (watcher không
   được nhận `presence`, nếu không mỗi nhịp máy kia lại gọi một lượt watcher). Giới hạn thời gian giao hôm nay miễn theo tên kênh `notice` (watcher chạy lâu), phải chuyển sang theo người nghe. Không cần
   mang `kind` trong nội dung cho máy bản cũ nữa: máy bản cũ không hiểu kênh mới, hai bên đi theo nhịp git.
6. (D23) `message-bus` giữ cấu trúc sự kiện (phong bì, tên, `level`), kênh, giao và lọc; không giữ danh sách tên. Module gửi khai tên mình phát (nghĩa, hình nội dung), module nhận khai tên mình đăng ký,
   mỗi bên trong hợp đồng của mình; lắp lại lúc dựng bản. Cửa phát của `message-bus` từ chối tên chưa khai. Người nghe không khai trong bảng kênh. `notice`, `status` là cách giao, không phải phân
   loại sự kiện thứ hai.

## 4. Quyết định đã chốt

Thừa kế, không chốt lại: `ds-tavwapf4xk` D1, D3, D4, D5, D7; các điểm ghi ở dòng backlog (§2).

Các mục dưới do shaper quyết trong khung đã duyệt, có hiệu lực khi owner duyệt thiết kế.

| D-ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | (sửa vòng 7 theo D23) `fleet-coordination` sở hữu: cửa cho câu hỏi và lệnh từ máy khác trên hai kênh `fleet-query`, `fleet-command` của nó, không phải mọi kênh loại `query`, `command` (D25); luật ai được gửi và thao tác nào được nhận từ xa; sổ lệnh đã nhận; sự kiện của riêng nó (đợt đầu chưa có). Không sở hữu: cấu trúc sự kiện, kênh, giao, lọc (`message-bus`); tên và nghĩa của sự kiện hay thao tác (module sinh ra hay làm ra); đường nối (`machine-link`); khoá và ghim máy (`identity`); bảng quyền theo vai (`session-host`); Store và thư | 1, 7 | owner; F1, F9 |
| D2 | (sửa vòng 7 theo D23) Module sinh khai tên mình phát (nghĩa, hình nội dung, kênh, mức phát ra) trong hợp đồng của nó; module nhận khai tên mình đăng ký trên kênh (không khai tên nào là nhận tất cả) trong hợp đồng của nó. Các khai báo được lắp lại lúc dựng bản: đóng, soát được, không đăng ký lúc chạy. Phát hay đăng ký một tên chưa khai thì bị từ chối (đăng ký: lúc dựng; phát: ở cửa phát của `message-bus`) | 1, 6, 7 | owner; `p-wwrnes2bub` |
| D3 | (sửa vòng 7 theo D23) Tên sự kiện ở phong bì; bus đọc nó để lọc và gộp. `level` là một thuộc tính của sự kiện, không phải cách phân loại: `message-bus` định nghĩa trường và ba giá trị, không đọc, không xử theo nó. Vắng là `info`. Module sinh chỉ khai `warning`, `error` khi phát thật; hôm nay chưa có | 1, 6, 7 | owner |
| D4 | (sửa vòng 9 theo D26) (tên theo D27) `land.main-moved`, `questions.answered`, `identity.presence`, `message-bus.link` đi chung kênh `broadcast`. Tên ở phong bì. Mỗi tên do đúng module đứng đầu tên khai. Trong lúc nâng cấp, máy bản cũ và bản mới không trao sự kiện này qua đường nối, đi theo git; không mất gì | 1, 6, 7, 9 | owner; F2, F3 |
| D5 | Watcher và keeper chỉ là người dùng: watcher khai đăng ký các tên `land.main-moved`, `questions.answered` trên kênh `broadcast`, keeper không nhận thẳng từ bus. Dashboard đăng ký như mọi người nghe | 1, 7 | dòng backlog |
| D6 | Phía gửi dùng bảng quyền sẵn có (dòng cho từng vai). Phía nhận không xét vai (giữ D5 của `ds-tavwapf4xk`), chỉ xét danh sách thao tác được nhận từ xa (đóng, owner duyệt), kiểm lại từng trường theo khai báo, dựng lệnh từ trường có tên. Không lệnh nào nhận chuỗi tự do hay đường dẫn | 1, 7 | F6, F7 |
| D7 | Việc lâu trả mã phiếu, hỏi lại bằng một câu hỏi `ticket`; dùng lại cơ chế phiếu của cửa phiên head, không viết cơ chế thứ hai | 1 | F6 |
| D8 | Không mở rộng `remote_invocation.rs` cho cửa này. Cửa nhận gọi lệnh `fgos` của bản đang kích hoạt ở máy nhận, như cách `message-bus` giao tin. Gateway và dashboard sau này là khách của cùng cửa | 1 | F5; owner: host-surface chỉ định tuyến |
| D9 | Máy đích tắt hoặc bản cũ: báo ngay, không xếp hàng, không tự gửi lại. Một lệnh làm nhiều nhất một lần theo mã; chết giữa chừng thì trả `unknown`, không làm lại | 1 | `ds-tavwapf4xk` §3 "Câu cần chốt" |
| D10 | Mỗi lệnh được nhận hay bị từ chối ghi một sự kiện vào Store của project ở máy nhận (máy đã chứng minh bằng khoá, người nhờ theo lời máy gửi, tên, tham số, kết quả), loại giữ bản chụp và sự kiện gần đây. Câu hỏi chỉ đọc không ghi từng lần, trừ khi bị từ chối. Cửa lệnh có công tắc riêng mỗi máy, mặc định tắt | 1 | dòng backlog; D5 của `ds-tavwapf4xk` |
| D11 | Đợt đầu gồm cả ba: tin báo, hỏi, lệnh | 2 | owner, `q-6c5uiamul7` |
| D12 | Danh sách lệnh đầu tiên có đúng hai lệnh: mở (hoặc đánh thức) một phiên agent trực theo vai và tên; dừng một phiên như vậy. Giao việc là mở người dẫn việc cho một kế hoạch đã duyệt | 2 | owner, `q-zzmp2zxzef` |
| D13 | (thay một phần bởi D20: người dẫn việc không phát lệnh) Được phát lệnh sang máy khác: thư ký, giám sát, owner, và người dẫn việc (chỉ mở). Planner, shaper và mọi vai khác bị từ chối | 2 | owner, `q-jxqtlbwszs` |
| D14 | (bỏ, thay bởi D20) Chống mở lan cho người dẫn việc: chỉ lệnh mở, không lệnh dừng; phía gửi lấy vai và kế hoạch từ phong bì của phiên (agent không tự khai được); một lệnh mở chưa xong mỗi kế hoạch; không quá 3 lần một kế hoạch trong 24 giờ; máy nhận áp đúng luật nhận kế hoạch đang có và luật một phiên một vai. Số 3 là phán đoán, chỉnh được trong cấu hình | 2 | `q-jxqtlbwszs` (phương án ghi "thêm chống mở lan"); F10, F11 |
| D15 | Câu trả lời của một câu hỏi được dài và huỷ được, dùng phần `p-wwrnes2bub` cung cấp; bỏ luật từ chối `too-large` cho câu hỏi. Câu trả lời của lệnh vẫn ngắn | 2 | F12 |
| D16 | Câu hỏi "máy đang chạy bản nào" nằm trong danh sách hỏi và là ca nghiệm thu đầu tiên. Trả lời: bản cài và trạng thái của `fgosd`, `message-bus`; với mỗi project trong danh sách của `fgosd`: mã, tên gọi, bản đang kích hoạt (`artifactDigest`, `sourceRevision`, lúc kích hoạt). Không trả đường dẫn. Là câu hỏi, không nhét thêm vào presence | 3 | owner; F15, F16 |
| D17 | Câu hỏi cấp máy không có đường địa chỉ riêng: gửi qua một project chung bất kỳ làm phương tiện, bản đang kích hoạt của project đó ở máy nhận trả lời về cả máy. Không đổi giao thức của `message-bus`. Người hỏi chỉ nêu tên máy; cửa gửi tự chọn project, hỏng thì thử project chung kế tiếp | 3 | F13, F14 |
| D18 | `fleet-coordination` là một component (thư viện và hợp đồng), không phải tiến trình và không nằm trong `fgosd`. Cửa nhận chạy trong chương trình `fgos` của bản đang kích hoạt, mở ra cho mỗi lượt giao rồi thoát | 3 | F13 |
| D19 | Trả lời phải lấy từ bản ghi và trạng thái thật trên máy lúc hỏi. Nếu không biết được bản của tiến trình đang chạy (khác bản đã cài) thì ghi rõ là bản đã cài | 3 | F15 |
| D20 | Đợt đầu người dẫn việc chỉ hỏi (chỉ đọc); cần thêm tay ở máy khác thì nhờ giám sát qua cửa nhờ đang có. Được phát lệnh mở, dừng: thư ký, giám sát, owner. Việc người dẫn việc tự mở phiên không xây trong đợt này, nên các lớp chống mở lan ở D14 cũng không xây. Máy nhận vẫn áp luật nhận kế hoạch cho mọi lệnh mở người dẫn việc | 4 | owner, trong chat (§5); thay một phần D13, thay D14 |
| D21 | (sửa vòng 6 theo D22, vòng 9 theo D26) Tên sự kiện mới không bao giờ cần kênh mới. Người nghe đăng ký kênh và khai các tên muốn nhận; bus lọc. Mặc định mọi sự kiện đi chung một kênh; thêm kênh chỉ khi thật sự không dùng chung được (ý định giao tiếp riêng hoặc luật giao khác hẳn); danh sách kênh đóng, mỗi kênh ghi lý do | 5, 6, 9 | owner, trong chat (§5) |
| D22 | `message-bus` (`p-wwrnes2bub`) cung cấp bộ lọc sự kiện trên kênh cho người nghe. Tên sự kiện ở phong bì; bus chỉ đọc tên, mức độ vẫn là nội dung. Người nghe khai tên trên kênh, không khai là nhận tất cả. Gộp theo project và tên. Tin không có tên đi tới mọi người nghe | 6 | owner, trong chat (§5) |
| D23 | `message-bus` quản cấu trúc sự kiện (phong bì), kênh, giao và lọc, và không biết nghĩa của tên nào. Tên sự kiện di chuyển trên bus do các module gửi và nhận tự khai; `fleet-coordination` chỉ khai sự kiện của mình và giữ cửa hỏi, lệnh từ xa; tên thao tác do module sở hữu khai theo cùng cách. `notice`, `status` là cách giao của kênh; `level` là thuộc tính | 7 | owner, trong chat (§5) |
| D24 | Thao tác hỏi và lệnh được khai bởi module làm ra nó (bản đang chạy: `distribution`; mở, dừng, liệt kê phiên, xem phiếu: `session-host`; chỗ trống, kế hoạch đang dở: `supervision`); khai thôi chưa đủ để gọi từ xa, phải có trong danh sách của cửa (D6). Bộ lọc và cửa phát là code của `message-bus` chạy trong `fgos` của bản đang kích hoạt, vì tiến trình bus có thể cũ hơn khai báo của project. Tên lạ tới từ máy bản mới không phải lỗi | 7 | shaper |
| D25 | `query`, `command` là loại tin chuẩn của `message-bus`. `fleet-query`, `fleet-command` là hai kênh thuộc các loại đó do `fleet-coordination` dùng; component khác sau này có thể mở kênh `query`, `command` khác. Kiểm quyền, sổ ghi và công tắc của `fleet-coordination` chỉ phủ hai kênh của nó | 8 | owner, trong chat (§5) |
| D26 | `notice` và `status` gộp thành một kênh sự kiện chung; chỉ thêm kênh khi thật sự không dùng chung được. Kênh giữ tin mới nhất theo máy gửi, project và tên. Máy bản cũ trong lúc nâng cấp đi theo git | 9 | owner, trong chat (§5); số 4096 và 60 giây do shaper lấy mức rộng hơn của hai kênh cũ |
| D27 | Kênh sự kiện chung tên `broadcast`. Tên sự kiện dạng `<module sinh>.<việc>`: `land.main-moved`, `questions.answered`, `identity.presence`, `message-bus.link` | 10 | owner, trong chat (§5) |

## 5. Q&A log

- 2026-12-29, vòng 1: shaper chạy như một phiên phụ, không nói trực tiếp với owner. Ba câu gửi vào store.
- 2026-12-29: khi được duyệt còn cần `fgos coding authority declare` cho `fleet-coordination` (`--approved-by discussion:ds-j63lxb55ws#D1`); chưa khai claim cho thảo luận này.
- 2026-12-29 10:44 (+07), owner: `q-6c5uiamul7` = "Cả ba: tin báo, hỏi, lệnh"; `q-zzmp2zxzef` = "Mở và dừng phiên"; `q-jxqtlbwszs` = "Thêm người dẫn việc".
- 2026-12-29, vòng 2: viết lại §6 theo ba câu trả lời; hỏi thêm `q-k75mrrz22t`.
- 2026-12-29, owner (người điều phối chuyển): "use case rõ là agent ở máy này có thể hỏi máy khác đang chạy version nào, khi này là hỏi máy không phải hỏi 1 tiến trình agent đang chạy"; hỏi ai giữ `fleet-coordination`: `fgosd`, hay nhúng trong `fgosd`.
- 2026-12-29, vòng 4: owner trả lời `q-k75mrrz22t` trong chat bằng "Chưa cho mở" (người điều phối chuyển): người dẫn việc đợt đầu chỉ hỏi, cần giúp thì nhờ giám sát. Đây không phải một nhãn phương án của câu hỏi, nên store không
  ghi câu trả lời; người điều phối đã huỷ câu hỏi với lý do đó.
- 2026-12-29, vòng 5, owner trong chat (người điều phối chuyển): "đồng ý, vì nhiều khi các component quan tâm vài loại sự kiện chẳng lẻ tạo N kênh khác nhau, trong khi có filter đầu nhận là tốt, phát sinh kênh riêng là thể hiện ý độ giao tiêp riêng, giao tiếp nội bộ".
- 2026-12-29, vòng 6, owner trong chat (người điều phối chuyển): "tức là bus nên cung cấp bộ lọc sự kiện (trên kênh) cho người nghe". Người điều phối báo đã chuyển các yêu cầu cho người làm `message-bus`.
- 2026-12-29, vòng 7, owner sửa trong chat (người điều phối chuyển): "đúng tên sự kiện nó thể hiện luôn bản chất của sự kiện đó, chỉ là chi tiết. tuy nhiên lại đang gán sự kiện vào fleet-co quản lý là không đúng, structure chuẩn của sự kiện là bus quản lý, còn các tên sự kiện di chuyển trên bus thì do các module gửi, nhận đăng ký chứ?".
- 2026-12-29, vòng 8, owner trong chat (người điều phối chuyển): "duyệt đổi tên hai kênh query, command thành fleet-query, fleet-command. nhưng cần làm rõ là chúng ta có message type chuẩn là Query/Command, fleet-query và fleet-command là 1 loại sử dụng bởi fleet-co, sau này component khác có thể sử dụng command/query khác."
- 2026-12-29, vòng 9, owner trong chat (người điều phối chuyển): "duyệt, gộp thành một kênh sự kiện chung". Tài liệu đã lên main ở `361b55bd1a`; tên kênh và tên sự kiện đang được xác nhận.
- 2026-12-29, vòng 10, owner trong chat (người điều phối chuyển): "đồng ý" với tên kênh `broadcast` và bốn tên sự kiện ở D27. Đây không phải duyệt thiết kế.
- 2026-12-29: owner chọn `Approve` ở `q-s2bwwknloh`. Trạng thái `settled` đã đặt qua cửa (`discussion:ds-j63lxb55ws`); dòng `status:` của file do lần checkpoint sau dựng lại.

## 6. Thiết kế đã chốt {#design}

Sự kiện có một phân loại duy nhất là tên. `level` là thuộc tính; "có chuyện, đi xem" và "chỉ giữ mới nhất" là cách giao, nay chung một kênh (D26). `message-bus` giữ cấu trúc và chuyên chở, module giữ nghĩa, `fleet-coordination` giữ cửa hỏi và lệnh
từ xa (D23). Đợt đầu làm cả tin báo, hỏi, lệnh (D11).

```mermaid
flowchart LR
  M[module sinh: khai tên mình phát] -->|phát| B[message-bus: phong bì, kênh, lọc, giao] --> B2[message-bus máy kia]
  B2 -->|event, lọc theo tên| N[module nhận: khai tên mình đăng ký]
  U[người hỏi, người ra lệnh] -->|bảng quyền| F1[fleet-coordination: cửa gửi] --> B
  B2 -->|fleet-query, fleet-command| F2[fleet-coordination: cửa nhận]
  F2 --> O[thao tác do module sở hữu khai]
  F2 --> S[(Store: sổ lệnh)]
```

### Nó chạy ở đâu

`fleet-coordination` không phải một tiến trình, không nằm trong `fgosd` (D18). Ba thứ khác nhau:

| Thứ | Là gì | Việc của nó ở đây |
|---|---|---|
| `fgosd` | tiến trình thường trực của máy | giữ `message-bus` sống; giữ danh sách project của máy (kèm môi trường) mà `message-bus` đọc; gọi nhịp. Không xử lý câu hỏi hay lệnh nào |
| `message-bus` (`fgos-message-bus`) | tiến trình thường trực, con của `fgosd` | nối máy, nhận gói, mở `fgos` của project để giao |
| `fleet-coordination` | code trong chương trình `fgos` | mỗi lượt giao, `fgos` được mở, kiểm, trả lời, rồi thoát |

Vì vậy phiên bản của luật và danh sách đi theo bản đang kích hoạt của project, không theo `fgosd`: hai project trên một máy có thể trả lời theo hai bản.

### Hỏi máy, không hỏi agent

Đường đi: agent A nêu tên máy B. Cửa gửi chọn một project mà A và B cùng có, bỏ câu hỏi vào hộp đi của project đó. `message-bus` ở B nhận và mở `fgos` của bản đang kích hoạt của project ấy (D17).
`fgos` đọc danh sách project của `fgosd`, bản ghi kích hoạt của từng project, bản ghi cài và trạng thái của `fgosd`, `message-bus`, rồi trả lời. Không phiên agent nào tham gia; lệnh hỏi bên A đứng
chờ câu trả lời.

Cần: `fgosd` và `message-bus` ở B đang chạy, công tắc `messageBus.enabled` mở, máy đã được owner xác nhận, có ít nhất một project chung. Thiếu một thứ thì A được báo không tới được. Hai máy không
có project chung thì không hỏi được nhau; đó là giới hạn của đường nối hôm nay, không sửa ở đây. Project của owner không chung với A vẫn được nêu trong câu trả lời, vì mọi máy đều của owner.

### Cấu trúc, tên, kênh

| Thứ | Ai quản | Nội dung |
|---|---|---|
| Phong bì sự kiện (tên, `level`, máy gửi, hạn) | `message-bus` | một cấu trúc chung; bus đọc tên, không đọc `level` và nội dung |
| Kênh và cách giao | `message-bus` | danh sách đóng, mỗi kênh ghi lý do (D21) |
| Tên được phát, nghĩa, hình nội dung | module sinh | khai trong hợp đồng của module |
| Tên được đăng ký | module nhận | khai trong hợp đồng của module; không khai tên là nhận tất cả |

Khai báo được lắp lại lúc dựng bản, không đăng ký lúc chạy (D2). Tên có dạng `<module sinh>.<việc>` (D27). Thêm một tên là thêm một dòng trong hợp đồng của module sinh, không thêm kênh. `message-bus` không phụ thuộc module nào. Máy bản mới gửi
một tên mà bản cũ chưa khai thì người nghe nhận tất cả bỏ qua, người nghe có khai tên không thấy nó; không phải lỗi. Tin không tên đi tới mọi người nghe.

Kênh trong đợt đầu: `broadcast`, kênh sự kiện chung (giữ mới nhất theo máy gửi, project và tên; D26), `mail` (gửi đích danh, có "đã nhận"), `events` (chép Store, nội bộ, có điều nhịp;
không phải kênh sự kiện này), `fleet-query`, `fleet-command` (loại `query`, `command`, do `fleet-coordination` dùng; D25). Máy bản cũ không hiểu kênh chung: trong lúc nâng cấp hai bên đi theo git, không
mất gì.

### Ai khai gì trong đợt đầu

| Tên | Loại tin (kênh) | Module khai | Ai đăng ký hay nhận | Trả lời |
|---|---|---|---|---|
| `land.main-moved` (kênh `broadcast`) | event | `land` | watcher, dashboard | không |
| `questions.answered` (kênh `broadcast`) | event | `questions` | watcher, dashboard | không |
| `identity.presence` (kênh `broadcast`) | event | `identity` | `identity`, dashboard | không |
| bản đang chạy | query (`fleet-query`) | `distribution` | cửa nhận | một, được dài (D15) |
| phiên đang có, xem phiếu | query (`fleet-query`) | `session-host` | cửa nhận | một, được dài |
| chỗ trống, kế hoạch đang dở | query (`fleet-query`) | `supervision` | cửa nhận | một, được dài |
| mở phiên, dừng phiên | command (`fleet-command`) | `session-host` | cửa nhận | một, kèm phiếu nếu lâu |

### Cửa nhận

Theo thứ tự: máy gửi đã được xác nhận (`message-bus` đã lo); thao tác đã được module khai và có trong danh sách nhận từ xa; trường đúng khuôn khai báo; project có trên máy này; với lệnh thì công tắc của máy đang mở (mặc định tắt) và mã
chưa làm (D9, D10); với lệnh mở người dẫn việc thì luật nhận kế hoạch cho phép (số người dẫn tối đa, chỗ trống, sàn bộ nhớ và đĩa; dùng đúng hàm đang có, không viết bản thứ hai); rồi mới gọi.
Câu hỏi là danh sách nêu tên, không phải "mọi lệnh chỉ đọc": các lệnh ở `closedReads`, `cageReads` không bao giờ vào (F7). Câu trả lời của máy kia là dữ liệu không tin cậy: đọc, không thi hành.

Danh sách lệnh chỉ có mở và dừng (D12): không có chữ tự do, không gõ vào phiên, không trả lời hay duyệt thay owner, không đổi quyền hay cấu hình, không khoá, không đưa code lên main, không
kích hoạt bản mới, không chuyển tiếp sang máy thứ ba. Vai và tên theo đúng luật ràng buộc phiên đang có: mở một phiên người dẫn việc hay planner chỉ được cho kế hoạch có thật, chưa xong.

### Kênh hỏi, lệnh của component khác

Cửa này chỉ đứng trước `fleet-query`, `fleet-command`. Một kênh `query` hay `command` của component khác không được nó kiểm quyền, không ghi vào sổ của nó, công tắc của nó không tắt được (D25). Component
đó phải tự mang: cách nhận người gọi từ xa (ai được gửi, từ vai nào ở máy gửi, thao tác nào trong danh sách đóng, kiểm từng trường, không chuỗi tự do), công tắc tắt và sổ ghi riêng nếu làm thay đổi gì ở
máy nhận, và dòng bảng quyền cho phía gửi. `message-bus` chỉ chứng minh máy gửi, không cho phép hộ.

Thêm một kênh `command` là đổi bảng kênh đóng: một dòng mới có tên người nhận và lý do (D21), qua code được duyệt. Đó cũng là mở thêm đường cho máy khác tác động vào máy này, nên là một ranh giới tin cậy mới:
phải hỏi owner khi lập kế hoạch.

### Người gửi và quyền

| Vai | Hỏi | Mở | Dừng |
|---|---|---|---|
| owner (cửa sổ lệnh, bảng điều khiển) | được | được | được |
| thư ký, giám sát | được | được | được |
| người dẫn việc | được | không | không |
| planner, shaper, vai khác | được | không | không |

Máy nhận chỉ tin theo máy (`ds-tavwapf4xk` D5), nên mọi chặn theo vai nằm ở máy gửi, ngoài hộp giam của agent.

### Người dẫn việc cần thêm tay

Người dẫn việc hỏi máy kia được (bản đang chạy, chỗ còn trống), rồi nhờ giám sát bằng `coordination-help`. Giám sát quyết có mở phiên ở máy kia không; máy nhận vẫn áp số người dẫn tối đa, chỗ trống,
sàn bộ nhớ và đĩa, và claim của kế hoạch. Dời một kế hoạch đang chạy sang máy khác cần chính máy đang giữ chuyển claim (F11); việc đó không được thiết kế ở đây.

Người dẫn việc tự mở phiên để sau (D20). Khi làm thì phải chốt lại phạm vi mở và cách chống mở lan.

### Người gửi

Module phát sự kiện thẳng qua cửa phát của `message-bus`, không qua `fleet-coordination`. Câu hỏi và lệnh sang máy khác đi qua cửa gửi của `fleet-coordination` (bảng quyền). Agent bị giam không ghi được hộp đi
nên đi qua cửa xin của phiên head.

### Lỗi cần xử lý

Ghi vào Store trước, `message-bus` chỉ báo sớm. Mất tin thì không mất việc.

### Tiêu chí nghiệm thu

1. `[core]` Ca đầu tiên (lời owner): agent ở máy A hỏi máy B đang chạy bản nào và nhận được, khi B không có phiên agent nào đang chạy. Trả lời nêu bản `fgosd`, `message-bus` và bản đang kích hoạt của từng
   project trên B; hai project chung đủ để hỏi qua một; chỗ không đọc được ghi `unknown`, không đoán. Một project chung có bản cũ thì hỏi qua project chung khác; không còn cái nào thì báo "chưa hỗ trợ".
2. `[core]` `message-bus` và `fleet-coordination` được khai với phần sở hữu như D1, D23; `message-bus` không phụ thuộc module nào sinh hay nhận sự kiện, `fgos coding authority check` xanh.
3. `[core]` Phát một tên chưa khai bị từ chối; đăng ký một tên chưa khai làm hỏng bước dựng; `land.main-moved`, `questions.answered`, `identity.presence` được khai bởi module sinh, đi qua cửa phát chung và đường gọi cũ bị xoá.
4. `[core]` Giữa một bên bản cũ và một bên bản mới, sự kiện đi theo git, không lỗi, không mất; thư như trước. Bảng kênh không còn `notice`, `status`; watcher không bị gọi bởi `identity.presence`, `message-bus.link`.
5. `[core]` Sự kiện không có `level` được hiểu là `info`; `message-bus` không lọc hay xử theo `level`.
6. `[core]` Một câu hỏi trong danh sách được trả lời từ máy kia, kể cả câu trả lời dài hơn một gói; huỷ thì dừng; tên ngoài danh sách và trường sai khuôn bị từ chối, mỗi trường hợp có test.
7. `[core]` Danh sách nhận từ xa không chứa lệnh nào ngoài mở và dừng, không chứa lệnh ở phần "không có" hay trong `closedReads`, `cageReads`; một thao tác đã khai nhưng ngoài danh sách bị từ chối; có test canh.
8. `[core]` Cùng một mã lệnh gửi hai lần chỉ làm một lần; công tắc tắt thì từ chối; mỗi lần nhận hay từ chối có một sự kiện trong sổ.
9. `[core]` Đúng bảng quyền ở trên: chỉ thư ký, giám sát, owner phát được lệnh; người dẫn việc và mọi vai khác hỏi được nhưng mở, dừng đều bị từ chối; agent không tự khai được vai.
10. `[core][live-proof: supervisor]` Giữa fg-server và fg-server2 trên bản đã kích hoạt: câu hỏi về bản đang chạy được trả lời dưới 5 giây khi máy kia không có phiên agent nào, và một phiên được mở rồi dừng từ máy kia.
11. `[core]` Thêm một tên sự kiện chỉ đổi hợp đồng của module sinh (và của người nghe nào muốn khai tên đó), không đổi bảng kênh hay code của `message-bus`, `fleet-coordination`; mỗi kênh trong bảng ghi lý do.
12. `[core]` Người nghe khai tên chỉ nhận đúng tên đó; không khai thì nhận tất cả; tin không có tên tới mọi người nghe; hai tên khác nhau gửi liền nhau trong một project không đè nhau; bus không đọc nội
    dung để lọc.
13. `[core]` Cửa, sổ và công tắc của `fleet-coordination` chỉ áp cho `fleet-query`, `fleet-command`; bảng kênh không còn kênh tên `query`, `command`; mỗi kênh loại `command` trong bảng nêu người nhận và lý do, có
    test canh danh sách kênh loại `command`.

## 7. Danh mục tác vụ / chuỗi triển khai {#tasks}

Thứ tự ngoài: `p-jkyxkkojjl`, rồi `p-wwrnes2bub`, rồi các phần dưới; đợt đầu gồm cả ba (D11). Phần sự kiện thuộc `message-bus` và các module, không thuộc `fleet-coordination`.

### Khai báo sự kiện trên message-bus {#task-event-declarations}

Mục tiêu: phong bì có tên, khai báo của module sinh và nhận, lắp lúc dựng, cửa phát, lọc, gộp; chuyển sang `broadcast` với `land.main-moved`, `questions.answered`, `identity.presence`, `message-bus.link` (D2 tới D5, D22 tới D24). Thuộc `p-wwrnes2bub`; kế hoạch của
dòng đó nhận hay mở phần riêng là việc của planner. Tiêu chí 2 tới 5, 11, 12. Lệnh kiểm nháp: `fgos coding verify --base main`.

### Cửa hỏi {#task-fleet-query}

Mục tiêu: khai component `fleet-coordination`; khai báo thao tác ở các module; cửa nhận, danh sách câu hỏi, lệnh hỏi máy khác, trả lời dài (D6, D8, D15, D24). Cần `query` và trả lời dài của `p-wwrnes2bub`. Tiêu chí 1, 6, 7, 13; câu hỏi về bản đang chạy làm trước. Lệnh kiểm nháp: như trên.

### Cửa lệnh {#task-fleet-command}

Mục tiêu: hai lệnh, công tắc, sổ, phiếu, dòng bảng quyền (D7, D9, D10, D12, D13, D20). Cần `#task-fleet-query` và một người soát bảo mật độc lập. Tiêu chí 7 tới 10.
Planner xác minh sớm: dùng lại phiếu cho người gọi không phải head. Lệnh kiểm nháp: như trên.
