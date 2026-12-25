---
id: ds-oeexio66vo
title: "A fast front for shared state: read and write at local speed, persist to git behind it, with nothing lost and no conflict"
status: open
source:
  - p-visehu5hoy
created: 2026-12-25
---

discussion: open

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-25): owner nói lại mục tiêu (§2). Phạm vi thu về: mọi lệnh đọc, ghi qua Event Store phải nhanh **với người gọi**, dữ liệu an toàn.
Sổ giành việc ra khỏi phạm vi; gom lượt gọi origin để ở `p-kmxllnn47a`. Đang làm: tách xem người gọi chờ gì ở từng lệnh đọc và ghi.
Còn mở: mức "nhanh" bằng số, và nghĩa của "không mất" (Q3); cả hai xin duyệt cùng thiết kế.

## 2. Mục tiêu & đề bài

Owner (2026-12-25, vòng 3): "mọi thứ qua event store phải nhanh (đối với người gọi) và dữ liệu an toàn, không mất." Nối tiếp lời ngày 2026-12-22
(`ds-wp7ibx6xtx` vòng 9): git vẫn là sự thật, nhưng làm đường chính thì nghẽn vì khoá và lag; cần đọc ghi nhanh ở phía trước, xuống git chậm
hơn ở phía sau, không mất, không xung đột. "Với người gọi" nghĩa là đo từ lúc gọi lệnh tới lúc có trả lời, không phải chỉ phần ghi bên trong kho.

## 3. Vấn đề rõ / chưa rõ

### Số đo (2026-12-25, fg-server2, 24 nhân, tải 20-60) {#measures}

Nguồn: phiếu lệnh của các phiên head (`.fgos/runtime/head-tickets`), hồ sơ giữ khoá (`.fgos/locks/*.holds.jsonl`), hồ sơ observe, và lệnh
chạy tay 3 lần.

| Việc | Số lần | Trung vị | p90 | Lâu nhất |
|---|---|---|---|---|
| Lệnh không mở kho (`fgos friction classes`) | 2 | 0,04 giây | - | 0,05 |
| Đọc một việc (`fgos backlog show`) | 5 | 0,66 giây | - | 1,0 |
| Đọc thứ tự việc (`fgos backlog query ready`) | 3 | 7,2 giây | - | 10,2 |
| Giữ khoá ghi việc (`work-item-record`), khoảng 13 giờ | 251 | 0,88 giây | 4,0 | 82,5 |
| Giữ khoá hiệu lực khi đổi trạng thái (`backlog set`) | 13 | 12,0 giây | - | 58,4 |
| Giữ khoá hiệu lực, keeper | 10 | 22,2 giây | - | 43,0 |
| Giữ khoá hiệu lực, nhận việc cho planner | 4 | 7,6 giây | - | 15,5 |
| Một lượt tới origin (`git ls-remote`) | 3 | 0,71 giây | - | 0,73 |
| Đưa vài file lên main, từ 23/12 | 145 | 16,7 giây | 49,8 | 379 |
| Đưa một nhánh lên main, từ 23/12 | 45 | 29,4 giây | 53,7 | 179 |
| Một lượt keeper | 448 | 59,6 giây | 152,8 | 352 |

- Đưa vài file lên main (385 phiếu có tách phần): 66% thời gian là đang giữ lượt vào main, 14% là chờ lượt (trung vị chờ bằng 0), 9% là dọn
  sau đó. Bên trong lúc giữ lượt gồm những gì: chưa tách được.
- Keeper: 35% ở bước `snapshot` (đọc lại kho sự kiện, và các kế hoạch), 32% `wake`, 24% `disk`.
- Số ở row (trung vị 100 giây cho vài file) là của fg-server từ 08/12; số trên là fg-server2 từ 23/12. Khác máy và khác bản, không so thẳng được.

### Đọc ra được gì

| # | Điều | Bằng chứng | Độ chắc |
|---|---|---|---|
| F1 | Ghi một sự kiện vốn đã là "ghi tại chỗ trước, git sau": lệnh trả lời sau khi ghi đĩa, việc đóng gói vào git chạy ở tiến trình riêng | `docs/platform/event-store/spec.md` mục 9, 16 | đã kiểm trong tài liệu |
| F2 | Phần ghi của kho từng đo p95 43,5 ms | `plans/reports/verification-261020-2012-event-store-store-proof-gate.md`, 2026-10-20 | số cũ, chưa đo lại |
| F3 | Một lần đọc claim là ba lượt tới origin (hỏi; rồi lượt tải tự hỏi lại và tải), một lần đẩy cũng ba (hỏi, đẩy, hỏi lại). Tạo claim: 3 lượt; kết thúc bằng `backlog set`: 6; trả claim: 9. Sửa số "hai đọc, một đẩy" shaper ghi lúc đầu vòng 1 | `read_doc`, `publish_doc` trong `backlog_door.rs`; `packages/git/rust/src/remote.rs` | code: shaper kiểm phần hỏi trước và sau; bảng số lượt theo lệnh là của cố vấn |
| F3a | Đọc hay ghi claim phải lấy khoá `event-seal`, chờ tối đa 10 giây; lượt đồng bộ sự kiện giữ khoá này suốt lúc tải và đẩy qua mạng | `on_ref` trong `backlog_door.rs`; `sync_guarded` trong `packages/event-store/rust/src/sync.rs`; `p-r3th6yhciw` cũng ghi các lần chờ 10 giây này | đã kiểm trong code |
| F3b | 11 trên 23 lần giữ khoá dài (6 của keeper, 5 của `set`) có khoảng trống đúng khoảng 10 giây, tức nhiều khả năng là hết giờ chờ `event-seal`. Sáu lần `set` sạch chỉ 5,9-6,8 giây, trong đó mạng khoảng 80% | cố vấn ghép hồ sơ khoá với thời điểm thao tác git | suy luận: chưa thấy ai giữ khoá vì khoá này chưa có hồ sơ |
| F4 | `query ready` chậm hơn `show` khoảng 10 lần, nên phần thêm không nằm ở việc đọc kho mà ở dữ kiện gom thêm để xếp thứ tự | hai lệnh đọc cùng một view | suy luận, chưa tách |
| F5 | Tranh nhau một việc không phải chỗ nghẽn: không thấy ca nào hai máy cùng thắng; nhiều nhất 14 claim còn thấy trong một ngày | `ds-dewrrfsb7k` §3 | đã đo ở đó, là số tối thiểu |
| F6 | Kế hoạch `261224-2100` (done) đặt tiêu chí khoá `work-item-record` giữ dưới 1 giây; hồ sơ hôm nay có 106 trên 251 lần vượt | hồ sơ khoá | đã đo; chưa rõ bao nhiêu lần thuộc bản trước bản sửa |

### Người gọi đang chờ gì (vòng 3, đọc code, chưa đo từng bước)

| Lệnh | Người gọi chờ | Bằng chứng |
|---|---|---|
| Đọc một việc | Có bản lưu sẵn **sự kiện** (không đi lại git từ đầu), nhưng mỗi lệnh vẫn nạp hết sự kiện và dựng lại **trạng thái** từ đầu. Sửa câu vòng 3 "dựng lại toàn bộ" cho đúng | `StoreLog::checkpoint` trong `identity_log.rs`; `Door::view` gọi `read_since(0)`; spec Event Store mục 15: view cũ `state.json` đã bỏ cùng kho Node, nay không nơi nào giữ view |
| Xem việc sẵn sàng | Như trên, cộng đọc các file kế hoạch, thảo luận và dữ kiện luồng để xếp thứ tự | `lens_inputs` trong `backlog_host.rs` |
| Đổi trạng thái có kèm trả quyền giữ việc | Chờ khoá `event-seal` và các lượt mạng tới origin, rồi mới có trả lời | F3, F3a, F3b |

Đề xuất đích đo với người gọi, chờ duyệt cùng thiết kế: đọc hoặc ghi một việc p95 dưới 0,3 giây; danh sách việc sẵn sàng p95 dưới 1 giây. Riêng **giành** quyền
giữ việc phải chờ origin trả lời, nên không nằm trong đích này.

### Hai máy cùng ghi (vòng 4, đọc spec và code)

- Mỗi máy ghi vào sổ riêng của mình rồi gộp khi đồng bộ, nên không chờ nhau và không đè file nhau. Đồng bộ đặt 60 giây một lần; 25 commit gần nhất của mỗi
  máy cách nhau trung vị 66 và 70 giây, lâu nhất 644 và 991 giây.
- **Lỗ hổng:** hai máy cùng sửa một việc từ cùng một phiên bản thì khi gộp chỉ một bên có hiệu lực, kể cả khi sửa hai trường khác nhau. Bên thua đã được
  trả lời "xong". Sự kiện vẫn còn trong lịch sử nhưng tác dụng bị bỏ (`apply_converging`, `packages/work-item/rust/src/model/view.rs`). Tìm trong code chưa
  thấy chỗ nào báo lại. Spec mục 12 đòi ghi thành xung đột. Chưa đếm đã xảy ra bao nhiêu lần.
- Đề xuất: khác trường thì giữ cả hai; cùng trường thì một bên thắng, bên thua thành xung đột có báo. Tính vào "không mất".

### Tốc độ kiểu SQLite, nhiều máy, vẫn ghi vào git (vòng 6, đề xuất)

Đo trên fg-server2, ext4, tải khoảng 10, dữ liệu giả 5.000 việc (file thử đã xoá):

| Bước | Trung vị | p95 |
|---|---|---|
| Ghi một sự kiện và fsync | 7,6 ms | 7,8 ms |
| SQLite: mở và đọc một việc | 0,28 ms | 0,47 ms |
| SQLite: 1.000 việc đang mở theo thứ tự | 3,2 ms | 5,7 ms |
| SQLite: cập nhật view, gồm đóng kết nối | 22,8 ms | 23,5 ms |
| `backlog query ready` thật, 3 lần, cùng lúc | 3,5 giây | - |

- Sự thật vẫn là sổ sự kiện; SQLite chỉ là view dựng lại được. Hợp luật L3 và spec mục 15 (người dùng kho được chọn SQLite). Không phải kho thứ hai
  (spec mục 2). `rusqlite` đã có trong repo, ở `packages/execution/engine`.
- Ghi: fsync sổ, cập nhật view, trả lời; đóng gói vào git và đẩy origin chạy sau. Máy khác nhận qua git, nhanh hơn khi có bus.
- Không làm nhanh như tại chỗ được: thấy ngay thay đổi của máy khác, và giành quyền giữ việc.
- Còn phải chọn: SQLite hay một file view; mỗi luồng một view hay chung.

### Loại dữ liệu nào ghi trước được (đề xuất)

| Loại | Ví dụ | Ghi tại chỗ rồi xuống git sau? | Vì sao |
|---|---|---|---|
| Dữ kiện chỉ cộng thêm | sự kiện việc, thư, câu hỏi, số đo | Được, đã làm vậy | hai máy cùng ghi thì gộp lại, không đè nhau |
| Chữ sinh ra từ dữ kiện | trạng thái trong `plan.md`, bảng backlog | Được; không cần lên main theo từng lần đổi | dựng lại được từ sự kiện |
| Chữ người hoặc agent viết | thảo luận, nội dung kế hoạch, báo cáo | Lưu ở nhánh riêng trước, lên main một lần ở mốc | hai bên có thể sửa cùng đoạn |
| Code | nhánh kế hoạch | Không | phải qua kiểm tra và gộp |
| Quyền giữ việc | claim | Không, cần một trọng tài | hai máy đều tưởng mình thắng |

### Câu hỏi

| # | Câu | Trạng thái |
|---|---|---|
| Q1 | Hướng: hoàn thiện Event Store làm lớp nhanh (đề xuất), hay dựng thêm sổ giành việc giữa các máy ngay bây giờ? | đã rút (`q-kkog6ptzre`): sổ là đề xuất của shaper, không phải yêu cầu của owner. Làm việc theo hướng Event Store, chưa chốt |
| Q2 | Ba tầng có nhanh thật không? | cố vấn: không đáng làm lúc này, xem "Ý kiến cố vấn" |
| Q3 | "Không mất": đề xuất giữ như nay. Trả lời khi đã ghi chắc xuống đĩa của máy này; sống qua tiến trình chết và máy tắt đột ngột; **không** sống qua hỏng ổ đĩa trước lần đẩy kế tiếp lên origin. Bắt chờ máy thứ hai giữ bản sao thì mỗi lần ghi thêm ít nhất một lượt mạng | giả định, chờ owner xác nhận khi duyệt thiết kế |

### Ý kiến cố vấn về ba tầng (vòng 1)

Cố vấn nhận số đo, không nhận kết luận của shaper. Kết luận: **chưa làm sổ**. Các con số ước tính dưới đây là của cố vấn, chưa đo.

- Sổ bớt khoảng 3,5-4 giây chờ mạng mỗi lần tạo claim, tức khoảng một phút một ngày; không giúp gì cho việc lên main, `query ready` hay keeper.
- Sổ thêm lỗi mới: máy giữ sổ chết khi quyền chưa tới origin; hai sổ lúc bàn giao; máy đã chạy rồi bị origin từ chối. Sổ là một bộ điều phối
  trực tuyến, trái quyết định 2026-10-17.
- Làm trước, theo thứ tự: (1) claim không chờ lượt đồng bộ sự kiện: không giữ `event-seal` qua mạng, hoặc cho ref claim khoá riêng, và ghi hồ
  sơ khoá này để biết chắc ai giữ; (2) tính thứ tự ưu tiên trước khi lấy khoá ghi; (3) gom lượt gọi origin, ước tạo claim còn 1,5-2 giây.
- Mở lại chuyện sổ khi, trong hai tuần sau các bước trên: chờ mạng vì claim quá 10 phút một ngày mỗi project, hoặc thua giành việc quá khoảng
  10 lần một ngày, hoặc có luồng việc thật cần claim dưới 1 giây.
- Phản biện mạnh nhất: claim ít có thể vì nó chậm và máy còn ít. Trả lời: có sổ thì vẫn cần các bước trên.
- Còn phải tìm: `backlog add` giữ khoá riêng trung vị 10,3 giây (35 lần), chưa rõ vì sao.

### Đã có chỗ khác lo, không bàn lại ở đây

| Phần | Ở đâu |
|---|---|
| Lượt watcher và keeper xong trong vài giây | `p-n6navlplnv`, kế hoạch nháp `261224-2247` |
| Đọc mọi claim bằng một lượt tới origin | `p-kmxllnn47a` |
| Có bao nhiêu loại sổ ghi, giữ hay bỏ, tự dọn | `p-7ixrgeamjh` |
| Tin báo nhanh giữa các máy | `ds-tavwapf4xk` (settled), kế hoạch `261224-2212` |
| Máy nào nhận việc nào | `ds-v3czqvjstq`, đang chờ owner duyệt |
| Tiến trình sống lâu của máy | `ds-dewrrfsb7k` (settled) |

Ảnh hưởng tới các việc về tốc độ (vòng 5, trạng thái kiểm 2026-12-26):

| Việc | Ảnh hưởng | Đề xuất |
|---|---|---|
| `p-razedv4um5` (backlog query quá 100 ms), kế hoạch nháp `261216-2346` pha 1 | Nhiều nhất: nguyên nhân đầu ghi ở row là dựng lại trạng thái từ khoảng 15 MB sự kiện mỗi lần, đúng phần read view; pha 1 sửa cùng file | Chờ thiết kế này; nhận read view từ đây, giữ phần tiến trình Git và bwrap. Pha 2, 3 không ảnh hưởng |
| `p-7ixrgeamjh` (sổ không qua git mỗi lần) | Trùng một phần: tiêu chí "trả lời sau khi ghi đĩa, không giữ khoá khi git chạy" | Tiêu chí đó về đây; bên kia giữ kiểm kê, gộp, bỏ và dọn sổ |
| `p-n6navlplnv` (watcher, keeper), nháp `261224-2247` | Một phần: hưởng lợi khi đọc kho nhanh; footprint có `packages/event-store/rust/**`. Một phần code đã ở main (`e8e62e398d`) | Không cần chờ; tránh sửa kho sự kiện cùng lúc |

Row `p-razedv4um5` ghi 106-114 ms (tải máy dưới 4 là điều kiện đo của kế hoạch), shaper đo 6-10 giây ngày 2026-12-25 (tải khoảng 50, gọi từ phiên bị
giới hạn). Chưa biết bao nhiêu do tải, bao nhiêu do chậm đi thật.

Còn trống, chưa ai lo: luật chung "không giữ khoá trong lúc chờ git hay mạng" cho mọi cửa ghi, và chữ sinh ra từ dữ kiện không phải lên main theo từng
lần đổi.

## 4. Quyết định đã chốt

| ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|

## 5. Q&A log

- 2026-12-25 (vòng 1) — Phiên mở từ row `p-visehu5hoy`. Supervisor báo qua thư: owner hỏi về tốc độ của Event Store; dặn đo trước khi chọn cơ
  chế và đọc các row, thảo luận liên quan. Shaper đo và ghi §3; nhờ cố vấn độc lập đánh giá ba tầng.
- 2026-12-25 (vòng 1, tiếp) — Cố vấn: chưa làm sổ (§3). Shaper kiểm lại trong code điểm chính (F3a), sửa F3, hỏi owner Q1 (`q-kkog6ptzre`).
- 2026-12-25 (vòng 2) — Owner: "direction mới có khác với củ không?", rồi "build book là build gì, anh đâu có yêu cầu build sổ?". Đúng: owner chỉ
  hỏi có thể có bộ giành nhanh hơn git không (`ds-wp7ibx6xtx` vòng 10); "sổ" là cách shaper đề xuất để trả lời, chưa chốt. Shaper rút câu hỏi,
  đưa sổ ra khỏi phạm vi.
- 2026-12-25 (vòng 3) — Owner thấy câu trả lời lẫn sang thảo luận khác, hỏi mục tiêu gốc. Shaper nhận: sổ là của `ds-wp7ibx6xtx`, và đã bỏ sót phần
  đọc. Owner: "đúng mọi thứ qua event store phải nhanh (đổi với người gọi) và dữ liệu an toàn, không mất." → viết lại §1, §2.
- 2026-12-26 (vòng 4) — Owner: "(1) anh tưởng đã có read view lâu rồi á. event store hoạt động trên 2 máy vậy việc ghi của nó có ảnh hưởng gì không".
  Shaper kiểm code, sửa câu về phần đọc, ghi lỗ hổng khi hai máy cùng sửa một việc (§3).
- 2026-12-26 (vòng 5) — Owner hỏi bốn việc về tốc độ có bị ảnh hưởng không. Shaper đối chiếu, ghi bảng ở §3.
- 2026-12-26 (vòng 6) — Owner: "làm sao mà chúng ta có dạng tốc độ như sqlite/cross machine và ghi vào git được không?" Shaper đo và đề xuất SQLite làm
  view trên sổ sự kiện (§3).

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
