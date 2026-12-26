---
id: ds-oeexio66vo
title: "A fast front for shared state: read and write at local speed, persist to git behind it, with nothing lost and no conflict"
status: open
source:
  - p-visehu5hoy
created: 2026-12-25
---

discussion: open

## Hand-off

Chưa bàn giao. Khối cũ rút ở vòng 14 vì owner đổi sứ mệnh; viết lại sau khi chốt sổ nào lên git.

## 1. Trạng thái hiện tại

Vòng 14 (2026-12-26): owner đổi sứ mệnh Event Store (§2): cơ sở dữ liệu của hệ đang chạy, đồng bộ nhanh liên tục giữa các máy, git chỉ giữ bền cho những sổ được chọn và bị dùng ít nhất có thể.
Hướng mới ở §3, "Theo sứ mệnh mới". §6 viết cho sứ mệnh cũ: phần 1-4 còn dùng, phần 5 và các tiêu chí phải viết lại. Vòng 15: các sổ chia hai mức, mọi máy và git, hoặc mọi máy không git (Q5). Bước tiếp: viết lại §6.

## 2. Mục tiêu & đề bài

Owner (2026-12-25, vòng 3): "mọi thứ qua event store phải nhanh (đối với người gọi) và dữ liệu an toàn, không mất." Nối tiếp lời ngày 2026-12-22
(`ds-wp7ibx6xtx` vòng 9): git vẫn là sự thật, nhưng làm đường chính thì nghẽn vì khoá và lag; cần đọc ghi nhanh ở phía trước, xuống git chậm
hơn ở phía sau, không mất, không xung đột. "Với người gọi" nghĩa là đo từ lúc gọi lệnh tới lúc có trả lời, không phải chỉ phần ghi bên trong kho.

**Sứ mệnh mới (owner, 2026-12-26, vòng 14, thay phần "git vẫn là sự thật" của lời ngày 2026-12-22):** "event-store được dùng như một database cho hệ hoạt động, đồng bộ nhanh liên tục giữa các
máy trong cluster, nhanh vừa đủ, lưu trữ bền (có chọn sổ) trên git, hạn chế số lần đẩy và chiếm dụng git."

## 3. Vấn đề rõ / chưa rõ

### Theo sứ mệnh mới (vòng 14, đề xuất, chưa chốt) {#mission}

| Vai | Trước | Nay |
|---|---|---|
| Nơi trả lời lệnh | dựng lại từ lịch sử mỗi lần | trạng thái giữ sẵn tại máy |
| Đường đồng bộ giữa các máy | git | nối thẳng (`fgosd`, `message-bus`); git chỉ dự phòng cho sổ có lên git |
| Máy vừa bật lại | lấy phần lỡ từ git | hỏi thẳng máy khác phần còn thiếu theo số thứ tự |
| Git | sự thật của mọi sổ | bản bền của sổ được chọn, đẩy theo lô |

Hai mức (Q5, sau vòng 15), đếm trên 62.645 sự kiện của fg-server2:

| Mức | Sổ | Vì sao |
|---|---|---|
| Mọi máy và git | việc, câu hỏi, cổng duyệt, quyết định, lựa chọn của model, điểm kiến trúc, khoá và sổ máy | mất thì không dựng lại được; khoá và sổ máy còn cần để nối cầu lần đầu |
| Mọi máy, không git | mục giám sát báo và xử lý, nhật ký việc keeper đã làm, phiên agent mở và đóng, thư, kết quả kiểm xanh | cần chung để điều phối, hết giá trị sau vài ngày |

- Mức không lên git chiếm khoảng 81% số sự kiện (50.695), nên git bớt chừng đó sự kiện mới; số lần đẩy giảm bao nhiêu tuỳ nhịp gom lô.
- Bền hơn nay khi có từ hai máy bật: bản sao sang máy kia trong vài giây, thay vì chờ lần đẩy git.
- Đổi lại: sổ không lên git mất nếu mọi máy giữ nó cùng hỏng; cầu đứt thì hai máy không thấy phần đó của nhau tới khi nối lại; một máy chạy một mình không có bản sao.
- Sổ không lên git thì dọn được: phần đã xong và quá hạn xoá khỏi máy, không vướng lịch sử git.
- Phải thay, cần owner duyệt: luật L3 điều 1 và `D-ADR0055` (sự thật nằm trong git), câu "không có tiến trình thường trực, không gửi tín hiệu" của spec Event Store, và D1 của
  `ds-tavwapf4xk` ("máy đang tắt lấy phần đã lỡ từ git").
- Không đổi: ghi chắc xuống đĩa rồi mới trả lời; mỗi máy ghi sổ của mình; cùng thứ tự ở mọi máy; luật gộp hai máy; quyền giữ việc vẫn do origin phân xử.
- SQLite: xét lại. Quyết định "không có cơ sở dữ liệu vận hành thứ hai" (2026-10-17) không còn đứng khi sứ mệnh là một database. Chọn file hay SQLite sau khi đo, sau cùng một cửa.
- Cách "đẩy nhánh ngay rồi báo máy kia tải" (vòng 12) rút lại: nó làm tăng số lần đẩy.

### Bắt kịp giữa các máy và nhịp git (vòng 16, đề xuất; các con số là lựa chọn của shaper, chưa đo, đặt thành cấu hình) {#catch-up}

**Bắt kịp: một cơ chế cho mọi trường hợp.** Mỗi máy nhớ đã có sổ của từng máy tới số thứ tự nào. Ghi xong thì gửi ngay; khi nối lại, và mỗi 30 giây, hai máy so số và bên thiếu hỏi phần thiếu. Rơi tin,
tắt máy, đứt mạng đều là "thiếu từ số N".

- Vắng lâu hơn thời hạn giữ của sổ: nhận trạng thái hiện tại cộng phần mới, không phát lại lịch sử. Máy mới vào dùng cùng đường này. Vì vậy dọn sổ phải để lại trạng thái.
- Đứt cầu quá 2 phút: sổ có lên git đồng bộ tạm qua git, 5 phút một lần, tới khi cầu nối lại. Sổ không lên git thì chờ; máy tiếp tục việc của mình và nói rõ lần cuối thấy máy kia.
- Không bao giờ suy từ "mất liên lạc" ra "máy kia chết" để lấy việc của nó: quyền giữ việc vẫn hỏi origin.
- Máy hỏng đĩa hay khôi phục từ bản cũ phải nhận mã sổ mới, không dùng lại số thứ tự cũ.
- Từ ba máy: máy nào đang giữ sự kiện cũng được đưa cho máy thiếu. Trái "không máy nào giữ hộ" (D1 của `ds-tavwapf4xk`), cần nêu khi duyệt.

**Nhịp git: theo tuổi của dữ liệu chỉ nằm trên một ổ đĩa, không theo từng lần ghi.**

| Tình huống | Đẩy |
|---|---|
| Có máy khác đã xác nhận ghi xuống đĩa | 30 phút một lần, chỉ khi có gì mới |
| Chưa máy nào khác có bản sao (cầu đứt, chạy một mình) | trong 2 phút, gom hết vào một lần |
| Máy tắt bình thường | một lần trước khi tắt, không chặn việc tắt |

- Đóng gói chỉ khi đẩy: một lô, một commit, một lần đẩy. Bỏ việc đóng gói sau từng lần ghi.
- Cầu khoẻ thì không tải sự kiện từ git theo nhịp; chỉ tải khi khởi động lần đầu hoặc khi cầu đứt.
- Vì sao không thưa hơn 30 phút: các máy có thể cùng gặp một sự cố; git là bản ở nơi khác.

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
| F4 | `query ready` chậm hơn `show` khoảng 10 lần, nên phần thêm không nằm ở việc đọc kho mà ở dữ kiện gom thêm để xếp thứ tự | hai lệnh đọc cùng một view | vòng 7 xác nhận: tải 1,5-2 mà vẫn 3,0-4,4 giây, còn `show` 0,31-0,42 giây; xem "Đo lại lúc máy rảnh" |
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
  thấy chỗ nào báo lại. Spec mục 12 đòi ghi thành xung đột.
- **Đã đếm (vòng 7):** chạy lại luật gộp trên 7.511 sự kiện việc trong bản lưu của fg-server2 (10/12 tới 25/12, đủ hai máy từ 11/12). 27 sự kiện bị bỏ, đều do
  hai máy ghi gần nhau; 22 trong số đó ở hai ngày 24 và 25/12:

| Loại | Số sự kiện | Hại gì |
|---|---|---|
| Hai máy ghi cùng một giá trị | 18 | Không |
| Hai máy cùng tự ước lượng rủi ro, ra khác nhau | 3 | Nhẹ: một ước lượng bị bỏ |
| Mất ý định thật | 6 (2 vụ) | `p-2gepw5ndww` (23/12): mất liên kết "gộp vào" và trạng thái `wontfix`, vì máy kia vừa thêm một liên kết khác. Kế hoạch `261225-1225` (25/12): lệnh `parked` bị `ready` của máy kia đè, 4 lần ghi, kế hoạch vẫn chạy tới `done` |

- Đề xuất: khác trường (hoặc khác liên kết) thì giữ cả hai; cùng trường, cùng giá trị thì coi như xong; cùng trường, khác giá trị thì một bên thắng, bên thua
  thành xung đột có báo cho người ghi. Luật này xử lý được cả hai vụ mất thật. Tính vào "không mất".

### Đo lại lúc máy rảnh (vòng 7, fg-server2, tải 1,3-2,1)

| Lệnh | Người gọi chờ |
|---|---|
| Không mở kho (`friction classes`), 5 lần | 28-36 ms |
| `backlog show`, 5 lần | 310-420 ms |
| `backlog query goals`, `health`, `stale-blocked`, mỗi lệnh 1 lần | 306-332 ms |
| `backlog query ready`, 5 lần | 3,0-4,4 giây |
| `query ready` và `order` lọc theo `event-store`, mỗi lệnh 1 lần | 3,0 giây: lọc hẹp không bớt gì |

- **Không phải do tải:** máy rảnh vẫn 3 giây. Lệnh gọi từ phiên bị giới hạn đi qua socket ra ngoài; gần hết thời gian là chờ phía ngoài.
- ~~Không phải do dữ liệu lớn~~ **Sai, sửa ở vòng 8:** nạp hết các bản lưu (47 MB) bằng Python đúng là chỉ khoảng 0,2 giây, nhưng số đó chỉ đo phần đọc file, không đo
  phần xếp lại thứ tự và dựng trạng thái mà `fgos` làm sau đó.
- **Đã thấy trong code:** `query ready` dựng trạng thái việc hai lần, đọc file kế hoạch, câu hỏi và trở ngại hai lần, rồi mở thêm hàng đợi giám sát (`lens_inputs`,
  `flow_facts`, `work_facts`). Mỗi lần mở một luồng là một lượt kiểm ref qua Git; `p-razedv4um5` ghi 4 tiến trình Git và bwrap cho mỗi lệnh.
- Vòng 7 suy luận 2,7 giây thêm là do số lần mở kho nhân với giá kiểm Git. Vòng 8 đo từng phần: xem mục kế.

### Chỗ chậm lớn nhất: hàng đợi giám sát (vòng 8, fg-server2, tải 28-43) {#queue}

Đo từng phần mà `query ready` gom thêm, qua lệnh đọc riêng của nó:

| Lệnh | Người gọi chờ | Số lần |
|---|---|---|
| Không mở kho (`friction classes`) | 0,06-0,11 giây | 2 |
| Trở ngại (`friction rank`) | 0,07-0,09 giây | 2 |
| Câu hỏi (`questions`) | 0,55-0,76 giây | 2 |
| Đọc một việc (`backlog show`) | 0,58-0,60 giây (tải 34); 0,94-1,08 (tải trên 40) | 3; 2 |
| Đọc mọi kế hoạch trên main (`supervisor plans`) | 2,3-2,8 giây | 3 |
| **Hàng đợi giám sát (`supervisor queue`)** | **2,6-2,7 giây** (tải 34); 3,4-3,5 (tải trên 40) | 3; 2 |
| `backlog query ready` | 9,9 giây (tải trên 40); 11,3-48,1 | 1; 3 |

- **Nguyên nhân (đã kiểm trong code và trên bản lưu thật):** hàng đợi nằm chung luồng `project`. Mỗi lần mở, `Queue::fold` nạp bản lưu 26 MB, xếp lại thứ tự 44.827 sự kiện,
  rồi mới lọc ra mục còn mở. Trong đó 17.252 mục từng được báo, **chỉ 9 mục còn mở** (8 KB).
- **Sẽ còn chậm dần:** ngày 22 tới 24/12 thêm 3.000 tới 5.500 sự kiện mỗi ngày; không có gì làm phần phải đọc nhỏ lại.
- Bản lưu 26 MB được ghi lại cả file mỗi khi một lần đọc thấy có commit sự kiện mới.
- Phần đọc kế hoạch: liệt kê cây git và đọc khoảng 420 file `plan.md` ở đầu main, dù đầu main chưa đổi từ lần trước.
- Hai phần này cũng nằm trong lượt keeper và supervisor, nên sửa ở đây thì hai bên kia cùng nhanh.
- **Chưa biết:** trong 2 giây của hàng đợi, bao nhiêu là xếp thứ tự, bao nhiêu là Git và ghi file. Các số trên đo lúc máy bận, mỗi lệnh gồm cả phần chung, nên không cộng thẳng
  được. Task đầu tiên của kế hoạch tách ra trên máy chủ.

### Hướng đề xuất (vòng 7, sửa ở vòng 8)

Bốn phần, viết đầy đủ ở §6. Vòng 8 thêm phần đầu tiên, "giữ kết quả đã dựng", vì đó là chỗ chậm lớn nhất. Hai máy cùng sửa, và không giữ khoá khi chờ mạng: giữ như vòng 7.

- **SQLite: để lại, chưa làm.** Thứ thiếu là *kết quả đã dựng sẵn*, không phải loại cơ sở dữ liệu: 9 mục đang mở nằm gọn trong một file nhỏ. Bản lưu này đi theo cùng cửa
  bản lưu đang có, vẫn dựng lại được từ sổ (luật L3, spec Event Store mục 15).
- Mở lại SQLite khi: làm xong mà vẫn không đạt đích đo, và số đo cho thấy phần còn lại là nạp và dựng trạng thái; hoặc sổ việc (nay 6,5 MB) lớn gấp khoảng 5 lần.
- Không làm nhanh như tại chỗ được: thấy ngay thay đổi của máy khác, và giành quyền giữ việc.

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
| Q5 | Sổ nào lên git, sổ nào chỉ đồng bộ giữa các máy, sổ nào ở tại máy? | owner sửa một dòng ở vòng 15 (nhật ký keeper: mọi máy, không git), không phản đối phần còn lại; xác nhận trong câu duyệt cuối. Bảng ở "Theo sứ mệnh mới" |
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
| `p-razedv4um5` (backlog query quá 100 ms), kế hoạch nháp `261216-2346` pha 1 | Nhiều nhất: nguyên nhân đầu ghi ở row là dựng lại trạng thái từ khoảng 15 MB sự kiện mỗi lần, đúng phần read view; pha 1 sửa cùng file | Vòng 7: phần tiến trình Git và bwrap của nó chính là mục 2 của hướng đề xuất, nên làm chung một lần; không cần chờ read view nữa. Pha 2, 3 không ảnh hưởng |
| `p-7ixrgeamjh` (sổ không qua git mỗi lần) | Trùng một phần: tiêu chí "trả lời sau khi ghi đĩa, không giữ khoá khi git chạy" | Tiêu chí đó về đây; bên kia giữ kiểm kê, gộp, bỏ và dọn sổ |
| `p-7a5iu2ferg` (ghi một việc vẫn giữ khoá hơn 1 giây vì đọc lại cả sổ trong lúc giữ), mở 2026-12-25 | Cùng nguyên nhân, cùng file `backlog_door.rs` | Làm chung kế hoạch (vòng 8) |
| `p-n6navlplnv` (watcher, keeper), nháp `261224-2247` | Một phần: hưởng lợi khi đọc kho nhanh; footprint có `packages/event-store/rust/**`. Một phần code đã ở main (`e8e62e398d`) | Không cần chờ; tránh sửa kho sự kiện cùng lúc |

Row `p-razedv4um5` ghi 106-114 ms (tải máy dưới 4 là điều kiện đo của kế hoạch), shaper đo 6-10 giây ngày 2026-12-25 (tải khoảng 50, gọi từ phiên bị
giới hạn). Vòng 7: máy rảnh vẫn 3,0-4,4 giây, nên phần lớn là chậm đi thật, không phải do tải.

Còn trống, chưa ai lo: luật chung "không giữ khoá trong lúc chờ git hay mạng" cho mọi cửa ghi, và chữ sinh ra từ dữ kiện không phải lên main theo từng
lần đổi.

## 4. Quyết định đã chốt

| ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | Mọi đọc, ghi qua Event Store phải nhanh, đo từ lúc gọi tới lúc có trả lời, và không mất dữ liệu. ~~Git vẫn là sự thật~~ (owner đổi ở vòng 14, xem §2) | 3, giữ nguyên tới 8 | lời owner 2026-12-25 |
| D2 | Không dựng sổ giành việc giữa các máy trong việc này | 2, giữ nguyên tới 8 | lời owner 2026-12-25 |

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
- 2026-12-26 (vòng 7) — Phiên mới tiếp quản, owner chưa trả lời vòng 6. Shaper đo lại lúc máy rảnh và đếm ghi bị mất. Rút đề xuất SQLite vì số đo cho thấy nạp dữ
  liệu không phải chỗ chậm; thay bằng bốn việc ở "Hướng đề xuất" (§3).
- 2026-12-26 (vòng 8) — Phiên mới tiếp quản, owner chưa trả lời vòng 6 và 7. Shaper đo từng phần của `query ready`, thấy hàng đợi giám sát đọc lại 44.827 sự kiện để lấy 9 mục
  còn mở; sửa kết luận sai của vòng 7 về "không phải do dữ liệu lớn". Viết §6, §7 và xin duyệt.
- 2026-12-26 (vòng 9) — Owner: "vậy có nên dọn hàng đợi giám sát không? hàng đợi này có đi vào git không đó?" Shaper: có vào git (ref sự kiện riêng của từng máy, đẩy lên origin,
  không lên main); sự kiện giám sát chiếm khoảng 96% số sự kiện của luồng `project` (43.154 trên 44.827). Đề xuất: không xoá lịch sử cũ, vì sổ đánh số liên tục và thiếu một đoạn thì lệnh đọc bị
  từ chối; giữ kết quả đã dựng (§6 phần 1) để hết chậm. Ghi ít đi, và loại nào không cần vào git, là việc của `p-7ixrgeamjh`. Chờ owner phản hồi.
- 2026-12-26 (vòng 10) — Owner: "giám sát vào git làm gì?" Shaper tra: hàng đợi đặt trên luồng `project` từ 2026-11-18 (`374e18eb34`), lúc mọi máy dùng chung một hàng đợi; từ 2026-12-21
  (`2ead2b2773`) mỗi máy chỉ thấy và xử lý mục của mình. Trên bản lưu, 494 trên 17.258 mục (khoảng 3%) được xử lý ở máy khác máy đã báo. Còn cần qua máy: mục về việc máy khác đang giữ, tránh báo
  trùng, kết quả kiểm xanh dùng lại (30 lần). Đề xuất, chưa chốt: mặc định giữ tại máy, chỉ gửi qua git phần máy khác cần; làm ở `p-7ixrgeamjh`. Không thay §6 phần 1.
- 2026-12-26 (vòng 11) — Owner: "sổ điều phối thực chất phải thông 2 máy, chúng ta có fgosd thì dữ liệu có thể chạy nhanh." Shaper kiểm: `fgosd` và `message-bus` đang chạy trên fg-server2; cầu
  hiện chỉ có ba kênh (thư, tin báo, tình trạng máy), chưa chở sự kiện. Rút đề xuất "giữ tại máy" của vòng 10; thêm phần 5 vào §6.

- 2026-12-26 (vòng 12) — Owner hỏi đang bàn Event Store hay sổ điều phối, rồi yêu cầu liệt kê bản chất thiết kế. Shaper: đề tài là Event Store; đọc lại spec và nêu mười điểm.
- 2026-12-26 (vòng 13) — Owner: "event store đang được dùng để lưu những gì". Shaper đếm: 62.645 sự kiện, sáu sổ con, giám sát 69%; đề xuất cho giám sát sổ riêng.
- 2026-12-26 (vòng 14) — Owner: "ok tốt", rồi đổi sứ mệnh (nguyên văn ở §2). Shaper viết hướng mới ở §3 và hỏi Q5.
- 2026-12-26 (vòng 15) — Owner: "nhật ký keeper anh nghĩ cũng mọi máy và không git." Shaper đồng ý: bỏ được mức "chỉ tại máy", còn một đường đồng bộ chung cho mọi sổ; thêm khoảng 13% số sự kiện
  (8.177) đi qua cầu. Các dòng khác của bảng owner không sửa; tạm coi là theo phương án A, thư không lên git.
- 2026-12-26 (vòng 16) — Owner nhờ tư vấn cách bắt kịp và nhịp đẩy git. Shaper đề xuất ở §3, "Bắt kịp giữa các máy và nhịp git".

## 6. Thiết kế đã chốt {#design}

**Lỗi thời một phần từ vòng 14:** viết cho sứ mệnh cũ. Phần 1-4 còn dùng; phần 5, nghĩa của "không mất" và tiêu chí nghiệm thu viết lại sau khi owner trả lời Q5.

Bản đề nghị duyệt. Các điểm ngoài D1, D2 là đề xuất của shaper tới khi owner chọn `Approve`.

Hôm nay mỗi lệnh đọc dựng lại trạng thái từ toàn bộ lịch sử, nên càng dùng lâu càng chậm. Thiết kế giữ sẵn kết quả đã dựng, và chỉ xử lý phần mới. Sổ sự kiện không đổi vai: xoá
hết bản lưu thì dựng lại được đúng như cũ.

```mermaid
flowchart LR
  A[Lệnh ghi] --> B[Ghi chắc xuống đĩa máy này] --> C[Trả lời: xong]
  B -.chạy sau.-> D[Đóng gói vào git, đẩy lên origin]
  E[Lệnh đọc] --> F{Sổ có gì mới?}
  F -- không --> G[Dùng kết quả đã dựng]
  F -- có --> H[Chỉ xử lý phần mới, lưu lại] --> G
  D -.máy kia đồng bộ.-> F
```

**1. Giữ kết quả đã dựng.**
- Hàng đợi giám sát: lưu tập mục còn mở, các mã đã từng báo (để không báo trùng) và các lần kiểm xanh. Mục chỉ có "đã báo" và "đã xử lý", thứ tự đến không đổi kết quả, nên
  cộng dồn phần mới là an toàn, kể cả phần từ máy kia.
- Sổ việc: thứ tự có ảnh hưởng (spec Event Store mục 12), nên chỉ dùng lại khi sổ không đổi, hoặc phần mới là của chính máy này và đúng điều kiện mục 12; còn lại thì dựng lại từ đầu.
- Kế hoạch trên main: dùng lại khi đầu main không đổi.
- Bản lưu hỏng, thiếu hay khác phiên bản: bỏ đi, dựng lại từ sổ. Không bao giờ trả lời từ bản lưu nghi ngờ.

**2. Mỗi lệnh đọc mỗi nguồn một lần.** Các phần của `query ready` dùng chung bản đã đọc. Kiểm "sổ có gì mới" không sinh tiến trình Git khi không có gì đổi.

**3. Không giữ khoá trong lúc chờ mạng hay đọc cả sổ.** Đọc trước khi lấy khoá, trong khoá chỉ kiểm phần mới (`p-7a5iu2ferg`). Lượt đồng bộ không giữ `event-seal` khi tải và đẩy. Khi
đổi trạng thái có kèm trả quyền giữ việc: lệnh ghi trạng thái và ý định trả quyền xuống đĩa rồi trả lời, việc xoá quyền trên origin chạy sau và được làm lại tới khi xong. Trong lúc đó máy khác
chỉ thấy việc còn người giữ, không bao giờ thấy hai người giữ.

**4. Hai máy cùng sửa một việc.**

| Hai bên sửa | Kết quả |
|---|---|
| Hai trường, hoặc hai liên kết khác nhau | Giữ cả hai |
| Cùng trường, cùng giá trị | Coi như xong, không báo |
| Cùng trường, khác giá trị | Một bên thắng theo cùng luật ở mọi máy; bên thua thành xung đột, báo cho người đã ghi |

Luật mới tính lại cả lịch sử cũ, nên trạng thái của vài việc cũ có thể đổi. Kế hoạch phải liệt kê trước những việc đổi (đã biết: `p-2gepw5ndww` và kế hoạch `261225-1225`) và đưa danh sách vào
báo cáo; việc đã đóng không được tự mở lại. Hai máy phải lên cùng bản trước khi luật có hiệu lực, vì hai luật khác nhau cho hai kết quả khác nhau.

**5. Sự kiện sang máy kia trong vài giây.** Sổ điều phối là của chung hai máy. Sau khi ghi chắc xuống đĩa và trả lời người gọi, máy gửi luôn một bản sao sự kiện qua đường nối trực tiếp
(`message-bus`, do `fgosd` giữ sống) trên một kênh mới. Máy nhận kiểm như sự kiện tới từ git, giữ tạm trong sổ của mình và dùng ngay; khi bản git tới thì nhận ra cùng một sự kiện qua mã băm.
Git vẫn chở bản gốc theo nhịp nền: cầu đứt, máy tắt hay tin rơi thì không mất gì, chỉ chậm về nhịp git như hôm nay. Người ghi không bao giờ chờ cầu. Sự kiện tới sớm mà thiếu sự kiện đứng
trước thì để chờ, không áp dụng. Hai máy thấy nhau sớm nên cũng ít sửa trùng hơn, nhưng luật ở phần 4 vẫn cần. Phụ thuộc: `p-67622caw26` (lần thử thật đầu tiên, thư gửi qua cầu chưa được trả lời).

**"Không mất" nghĩa là gì.** Khi lệnh trả lời "xong", dữ liệu đã nằm chắc trên đĩa máy này: tiến trình chết hay máy mất điện vẫn còn. Nếu **ổ đĩa hỏng** trước lần đẩy kế tiếp lên origin (thường
khoảng một phút, lâu nhất đã thấy trong mẫu là 16 phút) thì phần chưa đẩy mất. Đây là mức hiện nay, giữ nguyên.

**Tiêu chí nghiệm thu**

1. [core] Tải dưới 4 trên fg-server2, dữ liệu thật: `backlog show`, và `backlog set` không kèm trả quyền, p95 dưới 0,3 giây (nay `show` 0,31-0,42).
2. [core] Cùng điều kiện: `backlog query ready` p95 dưới 1 giây (nay 3,0-4,4).
3. [debt-ok] Tải thường ngày (20-40): `show` p95 dưới 1 giây, `query ready` p95 dưới 2 giây (nay khoảng 0,6-1,1 và 10 giây trở lên).
4. [core] Kết quả từ bản lưu giống hệt kết quả dựng lại từ đầu, trên bản sao dữ liệu thật và khi bản lưu hỏng, thiếu hoặc bị ghi dở.
5. [core] Gấp đôi số mục giám sát đã xử lý thì thời gian mở hàng đợi tăng không quá 10%.
6. [core] Origin chậm hoặc không trả lời: không khoá ghi nào bị giữ vì chờ nó, và lệnh ghi của tiến trình khác vẫn trả lời trong đích.
7. [core] Hai máy cùng sửa cho đúng bảng ở phần 4; hai vụ mất thật được chạy lại và không còn mất lặng lẽ.
8. [core] Giết tiến trình ngay sau khi trả lời "xong": dữ liệu còn, và việc trả quyền dở dang được làm nốt.
9. [core][live-proof: supervisor] Sau 24 giờ dùng thật trên bản phát hành: đo lại tiêu chí 1, 2 và 3, ghi số.
10. [core] Cầu tắt, đứt giữa chừng, gửi trùng hoặc sai thứ tự: trạng thái cuối của hai máy giống hệt khi chỉ dùng git.
11. [core][live-proof: supervisor] Hai máy cùng bật: sự kiện ghi ở máy này đọc được ở máy kia trong 5 giây, p95 (nay theo nhịp git, thường khoảng một phút trở lên).

## 7. Danh mục hạng mục / task {#tasks}

### Đo từng phần trên máy chủ {#task-measure}
Tách thời gian của `query ready`, `show`, `set` theo bước (Git, nạp, xếp thứ tự, ghi bản lưu), ngoài vùng giới hạn. Làm trước; số này chọn thứ tự các phần sau. Phục vụ D1.

### Giữ kết quả đã dựng {#task-folded-state}
Phần 1 của §6, cho hàng đợi, sổ việc và kế hoạch trên main. Thành phần: `supervision`, `event-store`, `work-item`. Lệnh kiểm nháp: `cargo test -p fgos-supervision -p fgos-event-store -p fgos-work-item`.

### Đọc mỗi nguồn một lần {#task-read-once}
Phần 2 của §6. Cùng file với `{#task-folded-state}` ở `apps/fgos/src/wiring`, nên làm nối tiếp. Gồm `p-razedv4um5`.

### Không giữ khoá khi chờ {#task-no-lock-while-waiting}
Phần 3 của §6. Gồm `p-7a5iu2ferg`. Rủi ro cao: thứ tự khoá, chết giữa hai bước.

### Luật gộp hai máy {#task-merge-rule}
Phần 4 của §6. Độc lập với ba phần tốc độ, làm song song được. Rủi ro cao: đổi cách đọc lịch sử. Lệnh kiểm nháp: `cargo test -p fgos-work-item`.

### Sự kiện qua đường nối trực tiếp {#task-events-over-bridge}
Phần 5 của §6. Thành phần: `event-store` (nhận, kiểm, giữ tạm), `message-bus` (một kênh mới). Độc lập với các phần tốc độ tại máy; chờ `p-67622caw26` để chứng minh thật.
