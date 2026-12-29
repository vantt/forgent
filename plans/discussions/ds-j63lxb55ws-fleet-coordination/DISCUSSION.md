---
id: ds-j63lxb55ws
title: "fleet-coordination: các máy của owner báo, hỏi và ra lệnh cho nhau điều gì, theo luật nào"
status: open
source:
  - p-npjpgarwkb
created: 2026-12-29
---

discussion: open

## Hand-off

**Kết quả cần có.** Một bộ phận `fleet-coordination` sở hữu nội dung và luật của những gì các máy của owner báo, hỏi và ra lệnh cho nhau. `message-bus` chỉ chở; bộ phận này quyết định được chở
cái gì, ai gửi, ai nhận, và cửa nào cho một câu hỏi hay một lệnh từ máy khác đi vào.

**Ràng buộc.** D1 đến D10 ở §4; các điểm owner đã đồng ý ghi ở dòng backlog `p-npjpgarwkb` (§2) không bàn lại.

**Không làm.** Đường nối (`machine-link`, `p-jkyxkkojjl`); ba loại tin, người đăng ký, phát tới nhiều người nhận, trả lời, lỗi từng người nhận (`message-bus`, `p-wwrnes2bub`); kho sự kiện và thư;
trả lời dài, huỷ được, và chở hàng lớn.

**Tiêu chí nghiệm thu.** Ở cuối §6.

**Còn mở.** Ba câu ở store: phạm vi đợt đầu `q-6c5uiamul7`, danh sách lệnh `q-zzmp2zxzef`, agent nào được phát lệnh `q-jxqtlbwszs`. Sau khi có ba câu trả lời mới hỏi `Approve`.

**Miền.** coding.

**Nguồn.** `p-npjpgarwkb`; `ds-tavwapf4xk` §3, §4.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-29). Thiết kế đã viết xong tới mức làm được khi chưa có câu trả lời của owner. Còn chờ ba câu ở §3 (M1, M2, M3). Chưa hỏi `Approve`, chưa đưa lên main.

## 2. Mục tiêu & đề bài

Ngày 2026-12-28 owner đặt tên `fleet-coordination`: `message-bus` chỉ chở, chưa bộ phận nào sở hữu nội dung và luật của những gì các máy báo và hỏi nhau, cũng chưa có cửa nhận một câu hỏi hay lệnh từ
xa. Dòng backlog đã ghi các điểm owner đồng ý: `message-bus` sở hữu ba loại `event`, `query`, `command` và việc giao; `fleet-coordination` sở hữu nội dung cụ thể (`notice`, `status`, lệnh nào), mức
độ, ai được gửi, luật quyền cho lệnh và sổ ai nhờ; bộ phận sinh ra sự kiện sở hữu ý nghĩa của nó; watcher, identity và dashboard đăng ký nghe và dùng; mức `info`, `warning`, `error` là trường của
tin; lỗi cần xử lý thì ghi Store trước, bus chỉ báo sớm; host-surface chỉ định tuyến. Sự thật ở git và Store. Không bao giờ qua bus: khoá, duyệt thay owner, quyền hay cấu hình, đưa code lên main,
kích hoạt bản mới.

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
| F9 | Chưa bộ phận nào sở hữu việc này: `authority locate` chỉ trả `message-bus` theo nghĩa gần | `fgos coding authority locate` |

### Đã chọn, không cần hỏi (ghi ở §4)

Nơi khai người gửi, mức độ nằm đâu, watcher và keeper, dùng lại quyền và phiếu, `remote_invocation.rs`, máy đích đang tắt, sổ ai nhờ.

### Chờ owner

| # | Vấn đề | Câu hỏi |
|---|---|---|
| M1 | Đợt đầu làm tới đâu (khuyên: tin báo và hỏi) | `q-6c5uiamul7` |
| M2 | Danh sách lệnh đầu tiên (khuyên: mở và dừng phiên) | `q-zzmp2zxzef` |
| M3 | Agent nào được phát lệnh (khuyên: thư ký, giám sát, owner) | `q-jxqtlbwszs` |

### Yêu cầu gửi người đang làm `p-wwrnes2bub` và `p-jkyxkkojjl`

1. `message-bus` không đọc nội dung, nên mỗi loại sự kiện cần định tuyến riêng là một kênh (`notice`, `status`), danh sách người đăng ký của kênh do bảng kênh khai.
2. `notice` và `status` đang gộp (`merge`): gộp phải giữ đúng khi một kênh có nhiều người nghe.
3. Kênh `query`, `command`: đúng một người nhận, một lần trả lời, có hạn; máy bên kia không hiểu kênh thì bên gửi được báo ngay, không im lặng.
4. Kênh `events` (chép Store) nên được ghi rõ là không phải loại `event`.
5. Giữ nguyên nội dung `notice`, `status` trên dây, để máy bản cũ vẫn hiểu.

## 4. Quyết định đã chốt

Thừa kế, không chốt lại: `ds-tavwapf4xk` D1, D3, D4, D5, D7; các điểm ghi ở dòng backlog (§2).

Các mục dưới do shaper quyết trong khung đã duyệt, có hiệu lực khi owner duyệt thiết kế.

| D-ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | `fleet-coordination` sở hữu: danh mục đóng các loại sự kiện, câu hỏi, lệnh; phong bì chung và mức độ; luật ai được gửi và cái gì được nhận; cửa nhận hỏi và lệnh; sổ lệnh đã nhận. Không sở hữu: chuyên chở và giao (`message-bus`), đường nối (`machine-link`), khoá và ghim máy (`identity`), ý nghĩa nội dung (bộ phận sinh ra), việc người nghe làm, bảng quyền (`session-host`), Store và thư. Phụ thuộc một chiều vào hợp đồng của `message-bus` | 1 | dòng backlog; F1, F9 |
| D2 | Người gửi khai ở danh mục của `fleet-coordination` (tên, kênh, bộ phận sinh, mức phát ra, hình nội dung). Người nghe khai ở bảng kênh của `message-bus`. Gửi một loại chưa khai thì bị từ chối ở cửa gửi chung | 1 | F1; `p-wwrnes2bub` |
| D3 | Mức độ là trường `level` trong phong bì sự kiện, do `fleet-coordination` định nghĩa, `message-bus` không đọc. Vắng là `info`. `warning`, `error` chỉ được khai khi có nơi phát thật; hôm nay chưa có | 1 | dòng backlog; F2, F3 |
| D4 | `notice` và `status` giữ tên kênh và nội dung trên dây. Chuyển quyền sở hữu danh mục và cửa gửi, không đổi giao thức. `kind: link` là tin của chính bus về đường nối, ở lại `message-bus` | 1 | F2, F3 |
| D5 | Watcher và keeper chỉ là người dùng: watcher đăng ký `notice`, keeper không nhận thẳng từ bus. Dashboard đăng ký như mọi người nghe | 1 | dòng backlog |
| D6 | Phía gửi dùng bảng quyền sẵn có (dòng cho từng vai). Phía nhận không xét vai (giữ D5 của `ds-tavwapf4xk`), chỉ xét danh sách đóng, kiểm lại từng trường, dựng lệnh từ trường có tên. Không lệnh nào nhận chuỗi tự do hay đường dẫn | 1 | F6, F7 |
| D7 | Việc lâu trả mã phiếu, hỏi lại bằng một câu hỏi `ticket`; dùng lại cơ chế phiếu của cửa phiên head, không viết cơ chế thứ hai | 1 | F6 |
| D8 | Không mở rộng `remote_invocation.rs` cho cửa này. Cửa nhận gọi lệnh `fgos` của bản đang kích hoạt ở máy nhận, như cách `message-bus` giao tin. Gateway và dashboard sau này là khách của cùng cửa | 1 | F5; owner: host-surface chỉ định tuyến |
| D9 | Máy đích tắt hoặc bản cũ: báo ngay, không xếp hàng, không tự gửi lại. Một lệnh làm nhiều nhất một lần theo mã; chết giữa chừng thì trả `unknown`, không làm lại | 1 | `ds-tavwapf4xk` §3 "Câu cần chốt" |
| D10 | Mỗi lệnh được nhận hay bị từ chối ghi một sự kiện vào Store của project ở máy nhận (máy đã chứng minh bằng khoá, người nhờ theo lời máy gửi, tên, tham số, kết quả), loại giữ bản chụp và sự kiện gần đây. Câu hỏi chỉ đọc không ghi từng lần, trừ khi bị từ chối. Cửa lệnh có công tắc riêng mỗi máy, mặc định tắt | 1 | dòng backlog; D5 của `ds-tavwapf4xk` |

## 5. Q&A log

- 2026-12-29, vòng 1: shaper chạy như một phiên phụ, không nói trực tiếp với owner. Ba câu gửi vào store.
- 2026-12-29: khi được duyệt còn cần `fgos coding authority declare` cho `fleet-coordination` (`--approved-by discussion:ds-j63lxb55ws#D1`); chưa khai claim cho thảo luận này.

## 6. Thiết kế đã chốt {#design}

Hai trục đã đồng ý: loại của sự kiện (`notice`: có chuyện, đi xem; `status`: đang thế nào, chỉ giữ mới nhất) và mức độ. `message-bus` sở hữu ba loại trao đổi `event`, `query`, `command`;
`fleet-coordination` sở hữu từng cái cụ thể chở trong đó (D1).

```mermaid
flowchart LR
  P[bộ phận sinh: land, questions, identity] --> F1[fleet-coordination: cửa gửi, danh mục]
  U[agent hay owner] -->|bảng quyền| F1
  F1 --> B[message-bus: chở, giao, trả lời] --> B2[message-bus máy kia]
  B2 -->|event| W[watcher] & I[identity] & D[dashboard]
  B2 -->|query, command| F2[fleet-coordination: cửa nhận]
  F2 --> X[lệnh fgos của bản đang kích hoạt]
  F2 --> S[(Store: sổ lệnh)]
```

### Sản xuất và tiêu thụ

| Cái | Loại bus | Ai sinh | Ai nhận trên máy kia | Trả lời |
|---|---|---|---|---|
| `notice`: `main-moved` | event | land | watcher, dashboard | không |
| `notice`: `question-answered` | event | questions | watcher, dashboard | không |
| `status`: `presence` | event | identity | identity, dashboard | không |
| câu hỏi: phiên đang có, chỗ còn trống, kế hoạch đang dở, xem một phiếu | query | lệnh `fgos`, sau này gateway | cửa nhận, đúng một | một |
| lệnh: theo `q-zzmp2zxzef` | command | vai theo `q-jxqtlbwszs` | cửa nhận, đúng một | một, kèm phiếu nếu lâu |

### Cửa nhận

Theo thứ tự: máy gửi đã được xác nhận (`message-bus` đã lo); tên có trong danh sách đóng; trường đúng khuôn; project có trên máy này; với lệnh thì công tắc đang mở và mã chưa làm (D9, D10); rồi mới
gọi. Câu hỏi là danh sách nêu tên, không phải "mọi lệnh chỉ đọc": các lệnh ở `closedReads`, `cageReads` không bao giờ vào (F7). Câu trả lời quá cỡ một gói thì từ chối `too-large`, chờ trả lời dài.
Câu trả lời của máy kia là dữ liệu không tin cậy: đọc, không thi hành.

Danh sách lệnh không bao giờ chứa: trả lời hay duyệt thay owner, đổi quyền hay cấu hình, khoá, đưa code lên main, kích hoạt bản mới, hay một lệnh chuyển tiếp sang máy thứ ba.

### Người gửi

Cửa gửi nhận loại đã khai, gắn `level`, giao cho `message-bus`. Agent bị giam không ghi được hộp đi nên đi qua cửa xin của phiên head. Hỏi thì mọi vai; ra lệnh theo `q-jxqtlbwszs`.

### Lỗi cần xử lý

Ghi vào Store trước, `message-bus` chỉ báo sớm. Mất tin thì không mất việc.

### Tiêu chí nghiệm thu

Tiêu chí 5 tới 8 chỉ áp cho đợt có phần đó (`q-6c5uiamul7`).

1. `[core]` `fleet-coordination` được khai với phần sở hữu và không sở hữu như D1; `message-bus` không phụ thuộc nó, `fgos coding authority check` xanh.
2. `[core]` Gửi một loại chưa khai bị từ chối; `main-moved`, `question-answered`, `presence` đi qua cửa gửi chung và đường gọi cũ bị xoá.
3. `[core]` Một bên bản cũ nhận `notice`, `status` như trước.
4. `[core]` Sự kiện không có `level` được hiểu là `info`.
5. `[core]` Một câu hỏi trong danh sách được trả lời từ máy kia; tên ngoài danh sách, trường sai khuôn, trả lời quá cỡ đều bị từ chối, mỗi trường hợp có test.
6. `[core]` Danh mục không chứa lệnh nào trong phần "không bao giờ" hay trong `closedReads`, `cageReads`; có test canh.
7. `[core]` Cùng một mã lệnh gửi hai lần chỉ làm một lần; công tắc tắt thì từ chối; mỗi lần nhận hay từ chối có một sự kiện trong sổ.
8. `[core]` Vai không được phép không phát được lệnh.
9. `[core][live-proof: supervisor]` Giữa fg-server và fg-server2 trên bản đã kích hoạt, một câu hỏi được trả lời dưới 5 giây.

## 7. Danh mục tác vụ / chuỗi triển khai {#tasks}

Thứ tự ngoài: `p-jkyxkkojjl`, rồi `p-wwrnes2bub`, rồi các phần dưới.

### Danh mục và cửa gửi sự kiện {#task-fleet-events}

Mục tiêu: khai bộ phận; danh mục; chuyển `notice`, `status` (D1 tới D5). Tiêu chí 1 tới 4. Lệnh kiểm nháp: `fgos coding verify --base main`.

### Cửa hỏi {#task-fleet-query}

Mục tiêu: cửa nhận, danh sách câu hỏi, lệnh hỏi máy khác (D6, D8). Cần `query` của `p-wwrnes2bub`. Tiêu chí 5, 6, 9. Theo `q-6c5uiamul7`.

### Cửa lệnh {#task-fleet-command}

Mục tiêu: danh sách lệnh, công tắc, sổ, phiếu, dòng bảng quyền (D7, D9, D10). Cần `#task-fleet-query`, `q-zzmp2zxzef`, `q-jxqtlbwszs`, và một người soát bảo mật độc lập. Tiêu chí 6, 7, 8.
