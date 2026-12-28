---
id: ds-oeexio66vo
title: "A fast front for shared state: read and write at local speed, persist to git behind it, with nothing lost and no conflict"
status: settled
source:
  - p-visehu5hoy
created: 2026-12-25
planner: head:planner-ds-oeexio66vo
host: fg-server2-jdp2bv
---

discussion: open

## Hand-off

Cho planner, chỉ dùng khi owner đã chọn `Approve` cho thiết kế (câu hỏi `discussion:ds-oeexio66vo-shared-state-fast-front#Q13`, thay các câu duyệt trước).

- **Kết quả:** Event Store là cơ sở dữ liệu của hệ đang chạy: đọc, ghi ở tốc độ máy tại chỗ, đồng bộ trong vài giây giữa N máy đã ghép, giữ bền trên git theo lô cho sổ được chọn (§2, §6).
- **Ràng buộc:** không mất dữ liệu đã trả lời "xong"; không máy trưởng; kho không biết nghĩa của sổ, không giành quyền giữa các máy; ports và adapters áp chặt (D4): lõi không phụ thuộc khoá, cầu, git, và chỗ ghi bền chọn theo từng sổ; dữ liệu cũ vẫn đọc được; chỉ giảm nhịp git sau khi cầu ổn định (`p-67622caw26`).
- **Không làm:** sổ giành việc giữa các máy (D2, `p-qbrx6up64v`); tách kho thành sản phẩm riêng; các row ở cuối §7.
- **Nghiệm thu:** 20 tiêu chí ở cuối §6.
- **Điểm mở, chỉ chặn từng phần:** SQLite là lựa chọn của thiết kế, `{#task-measure}` xác nhận trên dữ liệu thật và code Rust trước khi chuyển dữ liệu. Các con số nhịp ở §3 chưa đo, đặt thành cấu hình. Bản sửa G1-G6 chưa được soát lại; `{#task-floor}` kiểm bằng mô hình trước khi viết code đồng bộ.
- **Nguồn:** `p-visehu5hoy`, `ds-oeexio66vo`, `ds-wp7ibx6xtx`, `ds-tavwapf4xk`.

## 1. Trạng thái hiện tại

Vòng 14 (2026-12-26): owner đổi sứ mệnh Event Store (§2): cơ sở dữ liệu của hệ đang chạy, đồng bộ nhanh liên tục giữa các máy, git chỉ giữ bền cho những sổ được chọn và bị dùng ít nhất có thể.
Hướng mới ở §3, "Theo sứ mệnh mới". Vòng 15: các sổ chia hai mức, mọi máy và git, hoặc mọi máy không git (Q5). Vòng 17: owner đặt ranh giới: Event Store là kho, chỉ lo dữ liệu mới, đúng, đủ; logic khác thuộc component xây bên trên. §6 và §7 đã viết lại theo đó, chờ owner xem. Vòng 29: soát lần bốn xong, đã sửa. Vòng 30: khoá, cầu, git theo ports và adapters, component kho giữ luôn phần cắm (§6 phần 7), xác nhận trong câu duyệt cuối. Vòng 31: thêm §6 phần 10, nhiều project trên một đường nối; rút câu duyệt Q7. Vòng 33-41: mọi gói trên cầu mang nơi gửi (máy, project, bản clone); sổ danh tính rời kho thành việc riêng `p-ofj47ikhk4`; chưa dựng kho cấp máy hay cấp cụm, nhưng lõi kho phải mở được ở phạm vi khác (tiêu chí 13). Vòng 42: owner yêu cầu áp chặt ports và adapters, chỗ ghi bền chọn theo từng sổ (D4, §6 phần 1 và 7, tiêu chí 14). Vòng 43: owner bảo khoan duyệt để tìm công nghệ có sẵn (§3, "Công nghệ có sẵn"). Vòng 45: SQLite là nơi lưu chính trên máy, dữ liệu có hàng và cột (§6 phần 2). Vòng 47-48: gom các việc tồn đọng cùng gốc (§6 phần 11) và đổi tên component từ Event Store thành Store (§6 phần 12). Đang chờ: owner trả lời câu duyệt Q13.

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
| Mọi máy và git | việc, câu hỏi, cổng duyệt, quyết định, lựa chọn của model, điểm kiến trúc, sổ danh tính (phiên agent, khoá nối máy) cho tới khi rời kho | mất thì không dựng lại được; sổ danh tính giữ như nay, `p-ofj47ikhk4` đưa nó ra khỏi kho |
| Mọi máy, không git | mục giám sát báo và xử lý, nhật ký việc keeper đã làm, thư, kết quả kiểm xanh | cần chung để điều phối, hết giá trị sau vài ngày |

- Mức không lên git chiếm khoảng 81% số sự kiện (50.695), nên git bớt chừng đó sự kiện mới; số lần đẩy giảm bao nhiêu tuỳ nhịp gom lô.
- Bền hơn nay khi có từ hai máy bật: bản sao sang máy kia trong vài giây, thay vì chờ lần đẩy git.
- Đổi lại: sổ không lên git mất nếu mọi máy giữ nó cùng hỏng; cầu đứt thì hai máy không thấy phần đó của nhau tới khi nối lại; một máy chạy một mình không có bản sao.
- Sổ không lên git thì dọn được: phần đã xong và quá hạn xoá khỏi máy, không vướng lịch sử git.
- Phải thay, cần owner duyệt: luật L3 điều 1 và `D-ADR0055` (sự thật nằm trong git), câu "không có tiến trình thường trực, không gửi tín hiệu" của spec Event Store, và D1 của
  `ds-tavwapf4xk` ("máy đang tắt lấy phần đã lỡ từ git").
- Không đổi: ghi chắc xuống đĩa rồi mới trả lời; mỗi máy ghi sổ của mình; cùng thứ tự ở mọi máy; luật gộp hai máy; quyền giữ việc vẫn do origin phân xử.
- SQLite: xét lại. Quyết định "không có cơ sở dữ liệu vận hành thứ hai" (2026-10-17) không còn đứng khi sứ mệnh là một database. *(Vòng 45: đã chọn SQLite.)* Chọn file hay SQLite sau khi đo, sau cùng một cửa.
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

- Đóng gói chỉ khi đẩy: mỗi sổ có gì mới một commit, tất cả trong một lần đẩy. Bỏ việc đóng gói sau từng lần ghi.
- Chỉ ngừng tải git theo nhịp khi mọi máy có nhánh sự kiện trên origin đều đang nối được qua cầu; còn máy nào không thì tải 5 phút một lần.
- Vì sao không thưa hơn 30 phút: các máy có thể cùng gặp một sự cố; git là bản ở nơi khác.

### Soát độc lập tìm chỗ hỏng (vòng 24) {#red-team}

Người soát chỉ đọc, không chạy thử. Shaper kiểm lại trong code bằng chứng của số 1, 2, 6, 7, 8, 10; các số còn lại dựa vào trích dẫn của người soát. Nhận cả mười, không cái nào đổi hướng đã chọn.

| # | Chỗ hỏng | Sửa ở §6 |
|---|---|---|
| R1 | B đẩy lên git một sự kiện dựa trên sự kiện của A mà A chưa đẩy; A hỏng đĩa thì máy thứ ba bị chặn đọc và ghi sổ đó | phần 4 |
| R2 | Xoá từng mục đã xong để lại lỗ trong dãy số; chính máy đó bị từ chối ghi tiếp | phần 6 (mốc) |
| R3 | Cụm ghép khoẻ thì không tải git, nên không bao giờ thấy máy chưa ghép | phần 4 |
| R4 | Máy vắng lâu quay lại mang sự kiện cũ, làm mục đã xong mở lại | phần 6 (mốc) |
| R5 | Đã xoá lịch sử thì không dựng lại được khi luật tính đổi | phần 2, 6 (mốc) |
| R6 | Đĩa khôi phục tại chỗ dùng lại số cũ, hai sự kiện khác nhau cùng một số | phần 3 |
| R7 | Bật git lại sau khi đã xoá thì đứt dãy số, và lỗi một sổ chặn mọi sổ | phần 4, 8 |
| R8 | "Một lô một commit" cần định dạng mới mà bản cũ không đọc được | phần 4: giữ định dạng cũ |
| R9 | Lúc các máy lệch phiên bản, mục giám sát ở sổ cũ bị bỏ sót | phần 8 |
| R10 | Khoá nối máy và phiên agent chung một sổ (`project:identity`) nhưng khác mức | vòng 41: không tách nữa, cả sổ rời kho ở `p-ofj47ikhk4` |

**Soát lần hai (vòng 25):** kín R2, R3, R5, R8, R10; kín một phần R1, R4, R6, R7, R9; thêm năm lỗi do bản sửa. Đã sửa ở §6:

| # | Lỗi | Sửa |
|---|---|---|
| N1 | Bỏ mã sổ cũ làm kẹt máy đã dựa trên phần bị rút | sự kiện đóng mã cũ (phần 3) |
| N2 | Hai máy cùng đặt mốc chung khác nhau | bỏ mốc chung, mỗi máy một mốc, trạng thái gộp được (phần 6) |
| N3 | Mốc là sự kiện trong sổ tự mâu thuẫn thứ tự | hết, vì mốc không còn là sự kiện |
| N4 | Phần đẩy hộ bị các phép kiểm hiện nay từ chối | nối tiếp nhánh gốc, nhận lại theo mã băm (phần 3) |
| N5 | Bật git lại từ mốc cũ thì thiếu phần sau mốc | bắt đầu bằng trạng thái lúc bật (phần 8) |

**Soát lần ba (vòng 27):** mốc riêng từng máy đứng vững, không cần máy trưởng. Bảy trong mười số còn hở đã kín; ba số còn lại nằm ở ba lỗi mới, đã sửa ở §6 phần 3 và 6:

| # | Lỗi |
|---|---|
| F1 | Đóng mã sổ cũ có thể bỏ mất sự kiện thật mà một máy đang tắt còn giữ |
| F2 | Dọn xong thì keeper quên đã chạy bao nhiêu vòng |
| F3 | Chọn "mới nhất" theo đồng hồ thì máy chạy nhanh giờ thắng mãi |

**Soát lần bốn (vòng 29):** ba lỗi gốc đã kín, nhưng bản sửa còn hở sáu chỗ. Shaper kiểm lại trích dẫn code của G3, G5, G6, nhận cả sáu, đã sửa ở §6 phần 3 và 6. Các bản sửa này chưa được soát lại; mô hình ở
`{#task-floor}` phải chứng minh chúng trước khi viết code thật.

| # | Chỗ hở | Sửa |
|---|---|---|
| G1 | Mốc chỉ ghi số, không ghi mã băm: sau khi dọn, máy vắng lâu quay lại với sự kiện khác cùng số thì không ai biết là lệch, sự kiện thật bị bỏ im lặng | mốc giữ mã băm của mọi số đã gồm |
| G2 | Khôi phục đĩa hai lần: mã đã đóng rồi vẫn có sự kiện trùng số xuất hiện, hoặc một sự kiện bị ghi lại hai lần | nhận thêm lời đóng; tính một lần theo mã băm gốc |
| G3 | Đổi mã sổ làm mất hoặc tính trùng số vòng của keeper | giữ tập các lần bắt đầu, không giữ con số |
| G4 | Dọn giữa lúc keeper bắt đầu và lúc được trả lại vòng thì mất lần trả lại | giữ tập các lần được trả lại |
| G5 | Hai máy ghi cùng một nấc thì không rõ ai mới hơn | có luật phân định khi bằng nhau |
| G6 | Đặt nấc vào `ts` thì một máy chạy nhanh giờ làm mọi lần bắt đầu trông như vừa xảy ra, keeper không chạy lại bước đó | tách nấc khỏi `ts` |

### Chỗ code đang trộn việc của kho với việc khác (vòng 18, đọc code) {#mixed}

Chiều 1: việc của component khác đang nằm trong kho, hoặc dùng nhờ ruột của kho.

| # | Trộn gì | Bằng chứng | Tách thế nào |
|---|---|---|---|
| X1 | Quyền giữ việc, tình trạng máy và nội dung thư mượn khoá `event-seal` của kho để tự đọc, ghi ref riêng qua mạng. Kho đồng bộ thì chúng chờ, và ngược lại | `GitClaims::on_ref` trong `backlog_door.rs`; `mailbox_body.rs` ("the way every outside caller of the publication port borrows the seal"); `publication.rs` của Git chỉ nhận khoá tên `event-seal` | Cửa công bố ref của Git nhận khoá riêng cho từng loại ref; kho giữ `event-seal` cho mình |
| X2 | Luật đăng ký loại sự kiện của kho biết tên `work.` và `decision` | `registry.rs` dòng 96-114 | Luật chung theo khai báo của sổ; bỏ tên riêng |
| X3 | Mỗi lần đọc sổ chung đều kèm đọc định dạng cũ của hệ việc trước (tên file, `events.jsonl`) | `reads_legacy`, `legacy_files` trong `read.rs`; `legacy.rs`, `legacy_import.rs`, `fence.rs` | Chỉ ai cần lịch sử cũ mới đọc, qua một cửa riêng; không xoá dữ liệu cũ |
| X4 | Khả năng "sổ theo nhánh" và "đưa sổ nhánh vào sổ chung lúc land" nằm trong kho nhưng không component nào khai dùng; nay cũng không còn sổ chỉ ở tại máy | mọi loại đã đăng ký đều là `project`; `promote.rs`, phần promote trong `order.rs`, `publish.rs` | Bỏ, thay bằng khai báo mức của sổ |
| X5 | Sổ chung chứa bốn chủ khác nhau: giám sát, lựa chọn của model, điểm kiến trúc, quyết định cũ | đếm ở vòng 13 | Mỗi chủ một sổ |
| X6 | Kết quả kiểm xanh của bản phát hành nằm trong hàng đợi giám sát | `record_check_green`, `check_green` trong `queue.rs` | Sổ riêng của phần phát hành |

Chiều 2: việc của kho đang do bên ngoài tự làm.

| # | Trộn gì | Bằng chứng | Tách thế nào |
|---|---|---|---|
| Y1 | Bốn nơi tự lắp việc mở kho, đọc, kiểm đủ: `identity_log.rs` (việc, câu hỏi, thư, phiên, cổng duyệt dùng chung), `queue.rs`, `event_reader.rs`, và cửa của chính kho `clone.rs`. Nơi dùng bản lưu, nơi không: `event_reader.rs` đi lại từ đầu mỗi lần | `StoreIdentity::open`, `ReadRequest`, `read_checkpointed` ở các file đó | Một cửa đọc, ghi trong kho; `StoreLog` ở `identity_log.rs` chuyển vào kho vì nó phục vụ mọi sổ |
| Y2 | Chỗ đặt bản lưu do người gọi chọn: hai nơi, hai kiểu đặt tên | `checkpoint` trong `identity_log.rs`, `checkpoint_file` trong `clone.rs` | Kho tự giữ |
| Y3 | Mỗi component tự dựng trạng thái từ đầu mỗi lệnh | `Door::view`, `Queue::fold`, `fold` của câu hỏi, phiên | Kho giữ trạng thái, component chỉ đưa luật tính |

Chưa kết luận: phần kho trong gói Node (`packages/execution/node-addon/src/event_store.rs`) chỉ thấy test và script gọi; kế hoạch kiểm rồi bỏ nếu đúng. Không soát: tài liệu và `domains/`.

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

### Công nghệ có sẵn (vòng 43-45, xác nhận trong câu duyệt Q12) {#prior-tech}

| Phần | Ứng viên | Kết luận | Căn cứ |
|---|---|---|---|
| Lưu trên máy | SQLite, chế độ WAL | **đề xuất dùng** | nhiều tiến trình cùng máy được hỗ trợ; `synchronous=FULL` giữ chắc từng lần ghi ([sqlite.org/wal.html](https://www.sqlite.org/wal.html)). Repo đã có `rusqlite` 0.41.1, kèm SQLite 3.54.1, sau bản vá lỗi WAL-reset (3.51.3) |
| Lưu trên máy | redb | chưa chọn; xem lại khi phần nhiều tiến trình đã chạy ổn lâu hơn | nhanh hơn SQLite nhiều lần theo số của tác giả ([redb](https://docs.rs/crate/redb/4.6.0)); nhưng mở từ nhiều tiến trình mới có từ 4.3.0 (2026-09-14, thử nghiệm), đổi cách khoá ở 4.5 và 5.0, còn vá lỗi trong tháng 11 ([changelog](https://raw.githubusercontent.com/cberner/redb/master/CHANGELOG.md)) |
| Lưu trên máy | LMDB | phương án thứ hai | đọc nhanh nhất, nhiều tiến trình đã lâu năm; phải đặt trước cỡ file và tự lo tiến trình đọc chết ([lmdb.h](https://raw.githubusercontent.com/LMDB/lmdb/mdb.master/libraries/liblmdb/lmdb.h)) |
| Đồng bộ | Corrosion (Fly.io) | không hợp | tiến trình riêng, dựng cho mạng lớn; dùng cr-sqlite gộp theo cột, còn kho là sổ chỉ ghi thêm ([repo](https://github.com/superfly/corrosion), [bài học](https://fly.io/blog/corrosion)) |
| Đồng bộ | p2panda-sync | gần nhất, chưa dùng được | đồng bộ sổ chỉ ghi thêm, nhưng tự ghi "APIs are not yet considered stable for production use" ([repo](https://github.com/p2panda/p2panda)) |
| Đồng bộ | iroh-docs | không hợp | kho khoá và giá trị, kéo theo mạng iroh cạnh `quinn` đang dùng ([repo](https://github.com/n0-computer/iroh-docs)) |
| Đồng bộ | NATS JetStream | không hợp | cụm hai máy mất một máy là dừng ([Synadia](https://www.synadia.com/insights/checks/nats-even-cluster-size)); thêm một máy chủ phải nuôi |
| Kiểm đồng bộ | Stateright | **đề xuất dùng** cho `{#task-floor}` | thư viện Rust kiểm mô hình hệ phân tán ([docs](https://docs.rs/stateright)); chưa xác nhận cách nó mô phỏng rơi và trùng gói |

Đo thử SQLite trên fg-server2, tải khoảng 20, dữ liệu giả (mỗi sự kiện khoảng 600 byte), bằng Python và SQLite 3.46.1, ghi chắc xuống đĩa:

| Phép đo | 45.000 sự kiện | 90.000 sự kiện |
|---|---|---|
| Mở kho và đọc 700 mục trạng thái, p50 / p95 | 1,1 / 2,2 ms | 0,5 / 0,6 ms |
| Ghi sự kiện và trạng thái trong một lần, p50 / p95 | 8,2 / 10,0 ms | 7,6 / 9,7 ms |

- Tám tiến trình cùng ghi, 1.200 lần: đủ cả 1.200, kiểm toàn vẹn đạt, p95 21 ms, nhưng lần chờ lâu nhất 4,2 giây: SQLite không xếp hàng công bằng. Cần khoá xếp hàng ở ngoài hoặc cách chờ khác.
- Đo tách (vòng 44, 300 lần mỗi loại, hai lượt): ghi file trần rồi xả đĩa p50 8,1 ms; SQLite FULL 8,8-8,9 ms; SQLite không xả đĩa 0,01-0,02 ms. Hơn 90% thời gian ghi là ổ đĩa, nên đổi thư viện không làm một lần ghi chắc nhanh hơn đáng kể.
- Chưa đo: dữ liệu thật, code Rust, macOS, Windows, tắt điện đột ngột. Phép đo không gồm kiểm git, khởi động lệnh và luật tính trạng thái.
- Đề xuất: SQLite giữ cả sự kiện lẫn trạng thái, ghi trong cùng một giao dịch, nên trạng thái không lệch sự kiện. Phần lưu trên máy cũng là một cửa; git vẫn nhận JSONL như nay. Đồng bộ vẫn tự viết trên `quinn`. Đổi này chạm tên luật
  L3 ("truth ở JSONL, db là view"), cần owner duyệt.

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

- *(Đã thay ở vòng 43-45: SQLite là nơi lưu chính, §6 phần 2.)* **SQLite: để lại, chưa làm.** Thứ thiếu là *kết quả đã dựng sẵn*, không phải loại cơ sở dữ liệu: 9 mục đang mở nằm gọn trong một file nhỏ. Bản lưu này đi theo cùng cửa
  bản lưu đang có, vẫn dựng lại được từ sổ (luật L3, spec Event Store mục 15).
- *(Đã thay, như trên.)* Mở lại SQLite khi: làm xong mà vẫn không đạt đích đo, và số đo cho thấy phần còn lại là nạp và dựng trạng thái; hoặc sổ việc (nay 6,5 MB) lớn gấp khoảng 5 lần.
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
| Q6 | Các máy chưa ghép thì sổ "không lên git" đi đường nào? | owner chia ba trường hợp (vòng 21): một máy thì không ghép; hai máy làm đồng thời thì bắt buộc ghép; hai máy không đồng thời: shaper đề xuất bàn giao qua git, xem §6 phần 9. Rút đề xuất "chưa ghép thì mọi sổ qua git" |
| Q8 | Duyệt thiết kế ở §6, gồm phần 10 và các quyết định cũ bị thay? | rút ở vòng 41 (`q-ua6bxq7eqa`), thay bằng Q10 |
| Q10 | Duyệt thiết kế ở §6 sau vòng 41? | rút ở vòng 42 (`q-povjmtfrdn`), thay bằng Q11 |
| Q11 | Duyệt thiết kế ở §6 sau vòng 42? | rút ở vòng 45 (`q-d5i7x2umnz`), thay bằng Q12 |
| Q12 | Duyệt thiết kế ở §6 sau vòng 45? | rút ở vòng 48 (`q-cm3oyrqjoo`), thay bằng Q13 |
| Q13 | Duyệt thiết kế ở §6 sau vòng 48? | hỏi qua kho câu hỏi ở vòng 48 |
| Q9 | Mọi gói trên cầu mang cùng một bộ định danh? | trả lời ở vòng 35-38: nơi gửi (máy, project, bản clone) nằm trên mọi gói; người gửi (phiên agent) nằm trong nội dung, Identity tra ra tên, vai, pane. Owner chốt phần Identity ở vòng 39; phần còn lại xác nhận trong Q13 |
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
| D3 | Event Store là cơ sở dữ liệu của hệ đang chạy: đồng bộ nhanh liên tục giữa các máy, nhanh vừa đủ, giữ bền trên git cho sổ được chọn, hạn chế số lần đẩy và chiếm dụng git. Thay phần git của D1 | 14, giữ nguyên tới 17 | lời owner 2026-12-26 |
| D2 | Không dựng sổ giành việc giữa các máy trong việc này | 2, giữ nguyên tới 8 | lời owner 2026-12-25 |
| D4 | Kho theo ports và adapters, áp chặt: lõi chỉ biết các cửa do nó định nghĩa. Chỗ ghi bền là một cửa, chọn theo từng sổ: có sổ ghi bền qua git, có sổ chỉ cần nằm trên máy | 28, 30, 42 | lời owner 2026-12-26 |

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
- 2026-12-26 (vòng 17) — Owner: "hệ này có thể coi là store, đảm bảo dữ liệu của mọi loại sổ được mới, đúng, đủ giữa các máy và lên git. logic khác là của component khác build on top." Shaper
  tách phần không thuộc kho ra khỏi thiết kế, viết lại §6 và §7.
- 2026-12-26 (vòng 18) — Owner: "thảo luận này cũng ghi nhận và phát hiện nếu event-store trong code hiện tại mà mix reponsisbilities giữa kho và việc khác ontop thì cũng ghi nhận để tách và làm
  luôn." Shaper soát code hai chiều, ghi chín chỗ ở §3, "Chỗ code đang trộn", và đưa việc tách vào §6, §7.
- 2026-12-26 (vòng 19) — Owner hỏi thời hạn 30 ngày nghĩa là gì, rồi: "đồng ý 30 ngày". Ghi vào §6 phần 6.
- 2026-12-26 (vòng 20) — Owner: "rồi, thảo luận gì tiếp". Shaper soát chỗ hổng trước khi xin duyệt: thêm cách chuyển đổi (§6 phần 8) và hỏi Q6.
- 2026-12-26 (vòng 21) — Owner: "chưa hiểu bối cánh câu hỏi. nếu cluster có 1 máy thì không ghép, 2 máy thì bắt buộc phải ghép nếu làm việc đồng thời, vấn đề là 2 máy khác nhau không ghép và không
  làm việc đồng thời thì xử lý như nào?" Shaper viết §6 phần 9, rút đề xuất ở vòng 20.
- 2026-12-26 (vòng 22) — Owner: "ở đay 2 máy là nhiều hơn 1 máy chứ không phải chỉ có 2 nha". Shaper soát §6 theo N máy, thêm mục "Cho N máy" và tiêu chí thử ba máy.
- 2026-12-26 (vòng 23) — Owner: "thì bàn giao qua git cũng đâu khác gì đúng không, tức là nhịp làm việc không có đồng bộ giữa các máy, còn nhịp ghi bền thì vẫn ghi?" Shaper: đúng; bỏ khái niệm
  bàn giao, viết lại §6 phần 9 thành hai nhịp độc lập.
- 2026-12-26 (vòng 24) — Người soát độc lập tìm được mười chỗ hỏng (§3, "Soát độc lập"). Shaper nhận cả mười, sửa §6 và §7.
- 2026-12-26 (vòng 25) — Soát lần hai thêm năm lỗi, chủ yếu quanh mốc chung. Owner: "đấy mốc chung, khi xuất hiện n máy trong cluster thì phải cần master không?" Shaper: không cần master; bỏ mốc chung,
  mỗi máy tự đặt mốc trên trạng thái gộp được.
- 2026-12-26 (vòng 26) — Owner: "việc giành quyền giữ việc này có cần phải làm 1 component riêng không? vì rất rất nhiều việc cần giành quyền nhưng không chắc là cần store." Shaper: nên, và không
  cần kho; mở `p-qbrx6up64v`, chờ owner đồng ý tạo component mới.
- 2026-12-26 (vòng 27) — Owner: "ý là kho có cần giành quyền không?" Shaper: giữa các máy thì không; trong một máy chỉ cần khoá ngắn (§6 phần 5). Soát lần ba thêm ba lỗi, đã sửa.
- 2026-12-26 (vòng 28) — Owner hỏi kho có nên tự làm khoá không; ý là sau này muốn dùng kho cho project khác mà nó phụ thuộc khoá. Shaper đo phụ thuộc (`holder-lock` 13.000 dòng, `git` 38.100,
  `config` và `identity` 14.700): không tự viết khoá, đặt các phần này sau cửa nhỏ của kho (§6).
- 2026-12-26 (vòng 29) — Phiên mới tiếp quản. Owner hỏi vì sao đổi phiên giữa lúc chat và đang bàn tới đâu; shaper trả lời, hỏi lại ý của vòng 28 (khoá). Soát lần bốn: ba lỗi F1-F3 kín, thêm sáu
  chỗ hở G1-G6, đã sửa §6 phần 3 và 6.
- 2026-12-26 (vòng 30) — Owner: "ý là hexagon?", rồi "phần implement port thì trong project này kho nắm luôn chứ?" Shaper: đúng là ports và adapters; component kho giữ luôn phần cắm, ở crate riêng để
  lõi vẫn mang đi được. Ghi vào §6 phần 7.
- 2026-12-26 (vòng 31) — Owner, trước khi duyệt: `fgosd` nối máy với máy trong cụm, dữ liệu của nhiều project đi chung một đường; phần chung của cụm phía trên cần phân biệt máy và project; "vậy store có liên quan gì
  không?" Shaper đọc code: cầu đã gắn mã project vào từng gói và chỉ gửi tới máy có project đó; kho là một cho mỗi bản clone. Bản thiết kế viết "máy" ở chỗ phải là bản clone hoặc máy có project. Thêm §6 phần 10 và
  tiêu chí 12, rút Q7.
- 2026-12-26 (vòng 32) — Phiên mới tiếp quản. Shaper kiểm lại phần 10 trong code: gói qua cầu mang mã project, cầu chỉ nhận và giao cho máy có project đó, giới hạn hàng chờ và nhịp gửi tính theo máy
  (`packages/message-bus/rust/service/src/decide.rs`). Gộp phần 10 vào một câu duyệt duy nhất, Q8, để owner không phải trả lời hai lần.
- 2026-12-26 (vòng 33) — Owner: "như vậy cầu và message-bus đã lo phần project và store không cần quan tâm việc đó?" Shaper: đúng; cầu còn thiếu kênh chở sự kiện và chia lượt theo project; kho chỉ phân biệt bản
  clone bằng mã kho.
- 2026-12-26 (vòng 34) — Owner: "có nên đồng nhất trên cầu là mọi gói dịch chuyển trên cầu đều mang định danh và định danh này luôn tính ra được máy, id, tên ngắn, tên dài, pane, id của bản clone, và các thứ khác đã có".
  Shaper đọc contract cầu và spec Identity: gói nay mang mã project và máy gửi (bên nhận đặt theo khoá đã chứng minh), không mang bản clone hay phiên. Identity tra được từ mã phiên ra tên, vai, pane, nhưng máy khác chỉ
  nhận mã, tên, loại CLI, project và vai; pane và bản clone không đi theo. Đề xuất ở Q9.
- 2026-12-26 (vòng 35) — Owner: "có vẻ đang nói về 2 loại danh tính?" Shaper: đúng, vòng 34 đã trộn nơi gửi với người gửi. Rút đề xuất đặt mã phiên trên gói; sự kiện của kho đã mang mã bản clone (`origin`). Sửa Q9.
- 2026-12-26 (vòng 36) — Owner: "chỉ có 1 component danh tính quản xuyên suốt; hay có 2 sổ, 1 sổ ít thông tin nắm định danh xuyên máy, xuyên clone; sổ khác chỉ giữ danh tính trên 1 clone?" Shaper: một component,
  hai sổ; ranh giới là trong một máy và giữa các máy, không phải theo clone. Sổ chung là phần trích của sổ máy. Mã bản clone do kho tự sinh (`store_id`), lệch với luật 3 ở §4 của spec Identity; đề xuất giữ như code.
- 2026-12-26 (vòng 37) — Owner: "đồng ý một component Identity. Mà 2 sổ thì hơi cấn. Sổ chung giữa các máy là sao? mà sổ chung giữa các máy mà phạm vi lại là các máy có cùng project?" Shaper: đúng là cấn. Phạm vi project
  chỉ vì kho nay gắn với bản clone, không có sổ cấp máy (spec Identity §5), trái luật 2 của chính spec đó. Rút "hai sổ"; đề xuất một sổ danh tính cho cả cụm, mỗi máy chỉ ghi phần của mình, các máy đồng bộ phần đó cho nhau, không qua
  project. Làm ở việc riêng của Identity; việc này chỉ cần kho mở được ở cấp máy (§6 phần 10). Chờ owner.
- 2026-12-26 (vòng 38) — Owner: "sổ máy nhưng lại đi qua git theo project? sổ này số lượng không nhiều và không cần ghi bền trên git, chủ yếu giải quyết chuyện các máy nhận ra nhau." Shaper đồng ý, kiểm code: xác nhận khoá đã nằm
  ở file cấp máy; git chỉ còn chở khoá và địa chỉ lúc đầu, mà Tailscale đã cho biết các máy cùng tài khoản. Đề xuất: sổ danh tính là file cấp máy của Identity, gửi thẳng qua cầu, chỉ giữ bản mới nhất, không qua git và không
  qua Event Store; ghép máy lần đầu làm trực tiếp qua Tailscale, owner xác nhận một lần. Rút yêu cầu "kho mở được ở cấp máy" của vòng 37; việc tách đôi sổ phiên (R10) không còn cần khi Identity chuyển xong. Chờ owner.
- 2026-12-26 (vòng 39) — Owner: "identity thì có thể chốt như vậy. về kho cấp máy thì sao, có việc gì xảy ra và cần lưu cấp máy không watcher event?" Shaper xem thư mục trạng thái cấp máy trên fg-server2 và tên các loại sự kiện
  giám sát trong code: thứ cấp máy là trạng thái hiện tại (chỗ trống, mức tải, `fgosd`, danh sách project, bản cài, terminal), cộng lịch sử đo tải (`capacity/samples.jsonl`, 1.642 dòng) chỉ một component dùng tại máy. Sự kiện giám sát
  gắn với việc của project; `user-manager-gone` là chuyện của máy nhưng dùng để gọi supervisor của project. Đề xuất: chưa dựng kho cấp máy, giữ cửa mở như §6 phần 10. Chờ owner.
- 2026-12-26 (vòng 40) — Owner: "thực chất các tiến trình phân việc có thể cần dữ liệu xuyên máy". Shaper: đúng, vòng 39 nói quá hẹp. Phân việc cần ba loại: tình trạng từng máy (bản mới nhất, gửi qua cầu), việc nào sẵn sàng (kho của từng
  project), ai đang giữ việc (component giành quyền, `p-qbrx6up64v`). Đề xuất: một bảng tình trạng cụm, mỗi máy ghi dòng của mình, không phải kho sự kiện; máy được chọn tự giữ chỗ và từ chối khi hết. Chờ owner.
- 2026-12-26 (vòng 41) — Owner: "à tức là store có thể mở rộng cho kho xuyên máy". Shaper: đúng; ghi thành yêu cầu ở §6 phần 10 và tiêu chí 13. Viết các điểm vòng 33-40 vào §6, §7, mở `p-ofj47ikhk4`, rút Q8, hỏi duyệt lại bằng Q10.
- 2026-12-26 (vòng 42) — Owner: "ok tốt vậy nguyên tắc hexagon phải được áp chặt và kho phải được thiết kế thật tốt để mở rộng, tức là chổ ghi bền thậm chí có thể được thay đổi tùy theo sổ, có sổ ghi bền qua git, sổ khác có thể không
  cần ghi bền chỉ cần ghi lên máy." Shaper: chốt D4; đổi "có lên git không" thành ba điều khai độc lập, định nghĩa cửa ghi bền, thêm tiêu chí 14, rút Q10, hỏi duyệt lại bằng Q11.
- 2026-12-26 (vòng 43) — Owner: "khoan, có nên research công nghệ hoặc lib đặc biệt nào có thể dùng ngay để đạt hiệu năng cao nhất (chúng ta mới viết không chắc tốt và ổn định bằng)." Shaper tra và đo thử: đề xuất SQLite cho phần lưu
  trên máy, Stateright để kiểm đồng bộ; không thấy thư viện đồng bộ nào vừa hợp vừa ổn định. Khác vòng 7: lúc đó SQLite bị rút với vai một view thêm vào, nay là phần lưu chính.
- 2026-12-26 (vòng 44) — Owner: "tại sao đề xướng redb và lmdb mà loại?" Shaper: lý do vòng 43 quá sơ. Đo tách phần ổ đĩa và đọc changelog redb; giữ đề xuất SQLite, xếp LMDB thứ hai, redb xem lại sau.
- 2026-12-26 (vòng 45) — Owner hỏi redb, LMDB là gì, có phải key-value không, rồi: "ôi chúng ta là database có row/column mà không phải kv". Shaper đồng ý, rút ý cửa kiểu key-value: sự kiện và trạng thái là hàng có cột, component khai trường cần
  lọc. Điều này cũng làm SQLite hợp hơn LMDB và redb. Viết vào §6, thêm tiêu chí 15, 16, rút Q11, hỏi duyệt lại bằng Q12.
- 2026-12-26 (vòng 46) — Owner: "ủa chúng ta là kv à". Shaper: không; dữ liệu có hàng và cột, nay trên đĩa là file JSONL, thiết kế mới là bảng trong SQLite.
- 2026-12-26 (vòng 47) — Owner: "kiểm lại xem có vấn đề gì khác đang tồn đọng có thể nhân cơ hội làm này mà giải quyết tận gốc không?" Shaper lọc 670 row đang mở, đọc các row gần kho nhất: thêm §6 phần 11, tiêu chí 17 tới 19, và mở
  `p-rbey23p7n3`.
- 2026-12-26 (vòng 48) — Owner: "nhân tiện đổi tên hệ này từ event-store thành store luôn nhé." Shaper đếm chỗ dùng, thấy tên chưa bị trùng: thêm §6 phần 12, tiêu chí 20. Rút Q12, hỏi duyệt lại bằng Q13.

## 6. Thiết kế đã chốt {#design}

Bản đề nghị; các điểm ngoài D1-D3 là đề xuất của shaper tới khi owner chọn `Approve`.

**Event Store là kho.** Nó hứa ba điều cho mọi sổ: **mới** (máy khác thấy trong vài giây), **đúng** (không sửa được, cùng dữ liệu thì cùng thứ tự ở mọi máy), **đủ** (không thiếu đoạn nào; đang
thiếu thì nói ra). Nó không biết nội dung sổ nghĩa là gì.

```mermaid
flowchart TB
  C[Component bên trên: việc, câu hỏi, giám sát, thư, phiên] -->|ghi, đọc, khai sổ| S[Event Store: kho]
  S --> L[(Sổ và trạng thái giữ sẵn trên đĩa máy này)]
  S <-->|gửi ngay, so số thứ tự| B[message-bus, fgosd giữ sống] <--> O[Event Store máy khác]
  S -->|gom lô, chỉ sổ được chọn| G[(git)]
```

**Thuộc kho, thuộc component bên trên**

| Kho lo | Component bên trên lo |
|---|---|
| Ghi chắc xuống đĩa rồi mới trả lời | Sự kiện nghĩa là gì |
| Gửi, nhận, bắt kịp, chống trùng, thứ tự | Hai người cùng sửa thì ai thắng, báo ai |
| Cho biết hai lần ghi có thấy nhau không | Ai được giữ việc; máy kia có chết không |
| Giữ sẵn trạng thái và chỉ đưa phần mới để tính tiếp | Luật tính trạng thái từ sự kiện |
| Cho biết dữ liệu tới số nào, lần cuối thấy từng máy | Phản ứng khi dữ liệu cũ hoặc thiếu |
| Đưa sổ tới chỗ ghi bền đã khai theo lô, dọn theo thời hạn đã khai | Chọn chỗ ghi bền, mức đồng bộ và thời hạn cho sổ của mình |

**1. Khai sổ.** Mỗi sổ khai ba điều độc lập, là dữ liệu chứ không phải nhánh code trong lõi:

| Điều khai | Giá trị lúc này |
|---|---|
| Đồng bộ | với các máy khác, hoặc chỉ ở máy này |
| Chỗ ghi bền, ngoài đĩa máy | git, hoặc không có |
| Giữ bao lâu | mãi, hoặc số ngày |

Mọi sổ, kể cả sổ chỉ ở máy này, đều ghi chắc xuống đĩa rồi mới trả lời "xong". Thêm một chỗ ghi bền mới là thêm một phần cắm, không sửa lõi và không sửa component đang dùng sổ. Sổ có chỗ ghi bền thì chưa dọn trong việc này.
Việc này chỉ làm phần cắm git. Lúc này chưa sổ nào khai "chỉ ở máy này"; bảng hai mức ở §3, "Theo sứ mệnh mới", là giá trị khởi đầu của từng sổ. Giám sát tách khỏi sổ chung thành sổ riêng; sổ danh tính giữ nguyên như nay, không tách, tới khi `p-ofj47ikhk4` đưa nó ra khỏi kho (R10).
**2. Trạng thái giữ sẵn.** Component đưa luật tính; kho giữ kết quả, cho biết phần mới, và dựng lại khi kết quả không còn khớp. Mỗi trạng thái ghi kèm phiên bản luật; đổi luật của sổ đã có mốc thì component phải đưa cách chuyển từ mốc cũ. Máy gặp phiên bản lạ thì giữ trạng thái đang có và báo mình đang chậm.

Nơi lưu trên máy là **SQLite**, sau một cửa của lõi:
- **Sự kiện là hàng, vỏ sự kiện là cột** (sổ, mã bản clone, số thứ tự, loại, giờ, mã băm); nội dung để nguyên khối, kho không đọc nghĩa.
- **Trạng thái cũng là hàng.** Component khai vài trường của trạng thái cần lọc hay xếp thứ tự (ví dụ còn mở, trạng thái, khu vực); kho lập cột và chỉ mục cho các trường đó mà không biết nghĩa. Hỏi "mục còn mở" thì chỉ đọc mục còn mở,
  không đọc hết 17.252 mục để lấy 9 (§3, "Chỗ chậm lớn nhất"). Ghép nhiều sổ và luật xếp thứ tự vẫn là việc của component.
- **Sự kiện và trạng thái ghi trong một giao dịch**, xả chắc xuống đĩa rồi mới trả lời "xong", nên trạng thái không lệch sự kiện.
- **SQL chỉ nằm trong phần cắm SQLite.** Cửa nói lời của kho: ghi một nhóm, đọc từ một số, lấy theo khoá, lọc và xếp theo trường đã khai.
- Người ghi xếp hàng qua khoá ngắn của kho rồi mới mở giao dịch, vì SQLite không xếp hàng công bằng.
- Phần cắm git vẫn đọc, ghi JSONL như nay. Phiên bị giới hạn vẫn gọi qua socket, không mở thẳng file.
**3. Đồng bộ và bắt kịp**, và **4. Nhịp git:** ở §3, "Bắt kịp giữa các máy và nhịp git". Thêm bốn luật:
- So cả số lẫn mã băm. Máy thấy nơi khác có nhiều hơn mình, hoặc khác mình, trên chính sổ của mình thì ngừng dùng mã sổ cũ, lấy mã mới và ghi lại phần lệch. Sự kiện đầu của mã mới đóng mã cũ: nêu
  chỗ hai bản bắt đầu lệch, vị trí cao nhất đã biết và các mã băm bị rút. Chỉ đúng các mã đó bị bỏ; bản gốc xuất hiện muộn hơn vẫn được nhận. Máy có mốc đã trùm qua chỗ lệch thì lùi về đó và hỏi lại.
  Lùi mốc là hạ số đã gồm và giữ nguyên trạng thái, rồi gộp phần nhận lại. Mã đã đóng vẫn nhận thêm lời đóng, các danh sách rút được hợp lại. Sự kiện ghi lại mang mã băm gốc và chỉ tính một lần theo mã đó.
  Tham chiếu tới phần không còn ai có thì coi là đã đủ. Trước khi có lời đóng, sự kiện trùng số bị để riêng, không làm hỏng cả sổ.
- Không đẩy lên git sự kiện dựa trên thứ origin chưa có: phải mang theo. Máy nào đang giữ phần chưa lên git của máy khác thì đẩy hộ khi quá hạn; phần đẩy hộ
  nối tiếp nhánh của máy đó trên origin, và máy đó nhận lại khi mã băm khớp bản của mình. Định dạng giữ nguyên, nhưng các phép kiểm hiện nay phải nhận được ca này.
- Xác nhận "đã có bản sao" mất hiệu lực khi máy kia quay lại với ít hơn.
- Lỗi của một sổ không chặn sổ khác. Đang thiếu một đoạn thì vẫn đọc được phần đủ và vẫn ghi được, kèm lời báo thiếu.
  Riêng khi chính sổ của máy mình đang bị treo thì từ chối ghi, không trả lời "xong" cho điều không ai thấy.

**5. Kho không giành quyền giữa các máy.** Mỗi bản clone là người ghi duy nhất của sổ mình (phần 10). Trong một máy, kho dùng khoá ngắn (holder-lock) cho các tiến trình cùng ghi, và không giữ khoá trong lúc chờ
mạng hay git.
**6. Dọn: mỗi máy tự đặt mốc, không cần máy trưởng.** Mốc là trạng thái của sổ, danh sách "đã gồm sổ của từng máy tới số nào" và mã băm của từng số đã gồm (nội dung thì xoá). Máy nào cũng tự đặt mốc và tự xoá trọn phần trước mốc của mình,
không hỏi ai, không cần giống máy khác. Được vậy vì sổ có dọn phải khai trạng thái **gộp được**: cùng tập sự kiện thì ra cùng trạng thái, bất kể thứ tự tới và mốc đặt ở đâu; gộp trùng hai lần không đổi gì.
- Mục giám sát, thư, kết quả kiểm xanh: tập "đã báo", "đã xong" chỉ lớn thêm. Mốc giữ mọi mục còn mở và mã các mục đã xong, nên sự kiện tới muộn không mở lại mục cũ. Hai máy cùng báo một mục thì lấy bản có khoá nhỏ nhất, để mọi máy
  thấy cùng một chủ.
- Nhật ký keeper: giữ hai tập theo mã băm gốc: các lần bắt đầu, và các lần được trả lại (mỗi lần nêu rõ trả cho lần bắt đầu nào). Gộp là hợp hai tập; số vòng là số lần bắt đầu chưa được trả lại. Không giữ sẵn một con số
  để cộng.
- "Mới nhất" không dựa thẳng vào đồng hồ: mỗi lần ghi mang một nấc, là số lớn hơn giữa đồng hồ máy và một nấc sau nấc cao nhất máy đã thấy trong sổ, nên máy chạy nhanh giờ không thắng mãi. Bằng nhau thì so mã sổ rồi số thứ tự.
  Nấc nằm trong nội dung sự kiện; `ts` vẫn là giờ máy và là thứ duy nhất dùng để tính tuổi. Mốc giữ nấc cao nhất đã thấy.
- Sổ mà thứ tự có ảnh hưởng (việc, câu hỏi, duyệt, quyết định) đều lên git và không dọn, nên không cần mốc.
- Mặc định 30 ngày, đổi được cho từng sổ (owner đồng ý vòng 19). Máy mới hay vắng lâu nhận mốc của bất kỳ máy nào cộng phần sau, rồi gộp với phần mình có.

**7. Tách phần đang trộn.** Chín chỗ X1-X6, Y1-Y3 ở §3, "Chỗ code đang trộn", nằm trong việc này. Mỗi chỗ chuyển mọi người gọi và xoá đường cũ trong cùng đợt. Dữ liệu cũ vẫn đọc được.

**Để sau này mang đi được (đề xuất vòng 28).** Chưa tách kho thành sản phẩm riêng, chỉ giữ cửa mở: phần lõi không gọi thẳng `config` và `identity` (nay kéo khoảng 14.700 dòng để lấy vài giá trị và hàm
nhỏ), người gọi đưa giá trị vào; khoá, cầu và git nằm sau cửa nhỏ do kho định nghĩa, bản mặc định dùng `holder-lock`, `message-bus`, `fgos-git`. Dùng kho mà không khai git thì vẫn chạy.

Trong project này, component Event Store giữ luôn phần cắm vào các cửa đó và một cách lắp sẵn, nên component khác chỉ mở kho, không tự lắp (đề xuất vòng 30, theo câu hỏi của owner). Phần cắm nằm ở crate
riêng cạnh lõi; crate lõi không phụ thuộc `holder-lock`, `message-bus`, `fgos-git`. Phần cắm chỉ nối, không chép logic khoá, git hay cầu. Mỗi cửa có một bộ kiểm thử chung mà mọi phần cắm phải qua.

**Cửa ghi bền** nói bằng lời của kho, không nhắc commit, ref hay nhánh. Nó có bốn việc: nhận một lô sự kiện liền số của một người ghi; cho biết đã giữ chắc tới số nào; đưa lại các sự kiện từ một số; báo lỗi mà không chặn việc
ghi tại máy. Luật chung cho mọi chỗ ghi bền nằm ở lõi: gom lô, không gửi sự kiện dựa trên thứ nơi đó chưa có, gửi hộ máy vắng. Cách git làm các việc đó (commit, nhánh của từng máy, nối tiếp trên origin) nằm trọn trong phần cắm git.
Các cửa khác của lõi: lưu trên máy (phần 2), khoá trong máy, đồng bộ với máy khác, giờ và mã ngẫu nhiên. Phần 3, 4 và 9 viết "git" là nói về các sổ khai chỗ ghi bền là git.

**8. Chuyển đổi.** Dữ liệu cũ chép vào SQLite một lần cho mỗi bản clone, so đủ số thứ tự và mã băm rồi mới dùng; file cũ giữ lại 30 ngày làm đường quay lại, kèm lệnh xuất sự kiện mới ra định dạng cũ. Code mới vào dần, nhưng các sổ chỉ rời git ở bước cuối, từng sổ một, bằng cấu hình: khi mọi máy của cụm đã lên bản mới và cầu chạy ổn 48 giờ. Đường quay lại: bật git lại
cho sổ đó: chưa dọn thì đẩy tiếp từ chỗ dừng, đã dọn thì mở sổ mới trên git bắt đầu bằng trạng thái ngay lúc bật. 30 ngày đầu chưa dọn sổ nào. Trong lúc các máy còn lệch phiên bản, component đọc cả sổ cũ lẫn sổ mới như
một nhưng vẫn ghi sổ cũ; mọi máy lên bản mới rồi mới ghi sổ mới, và đọc sổ cũ tới khi nó không còn mục mở. Định dạng trên git không đổi.

**9. Một máy, nhiều máy: hai nhịp độc lập.** Không có chế độ "bàn giao" riêng.
- **Nhịp đồng bộ** giữa các máy: chỉ chạy khi có máy đã ghép đang bật.
- **Nhịp ghi bền** xuống git: luôn chạy, theo phần 4.
- Máy bắt đầu làm thì tải phần mới từ git một lần. Bảng dưới chỉ là hệ quả của hai nhịp này.

| Trường hợp | Kho làm gì |
|---|---|
| Một máy | không ghép; sổ lên git được đẩy trong 2 phút |
| Nhiều máy làm đồng thời | bắt buộc ghép; đồng bộ qua cầu |
| Nhiều máy, dùng lần lượt, không ghép | không có nhịp đồng bộ; nhịp ghi bền vẫn chạy, máy bắt đầu tải về trước khi làm. Chỉ sổ lên git đi theo; sổ khác ở lại máy cũ, chờ máy đó bật lại |
| Nhiều máy đồng thời mà chưa ghép | kho cho biết điều đó và vẫn đồng bộ sổ lên git 5 phút một lần; component bên trên cảnh báo và chỉ cách ghép |

**Cho N máy, không riêng hai:**
- Mỗi máy nhớ đã có sổ của **từng** máy tới số nào, và so số với mọi máy nó nối được. Máy nào đang giữ sự kiện cũng đưa được cho máy thiếu, nên không cần mọi cặp đều nối thẳng.
- "Đã có bản sao" là ít nhất một máy khác đã ghi xuống đĩa. Máy tắt lâu không giữ chân các máy còn lại, kể cả việc dọn sau 30 ngày.
- Cụm có máy đã ghép và máy chưa ghép: máy chưa ghép trao đổi với cả cụm qua git như dòng dùng lần lượt.
- Điều kiện chuyển đổi ở phần 8 tính trên các máy còn hoạt động trong 30 ngày gần nhất; máy vắng lâu phải lên bản mới trước khi ghép lại.

Điều gì cần sống qua máy khác thì phải nằm ở sổ lên git (việc, câu hỏi, quyết định), không nằm trong thư hay mục giám sát.

**10. Nhiều project trên một đường nối (đề xuất vòng 31, sửa vòng 41).** Ba tầng, mỗi tầng biết một điều:

| Tầng | Biết gì | Không biết gì |
|---|---|---|
| `fgosd`, `message-bus`: một cho mỗi tài khoản trên máy | máy nào đang nối, gói này của project nào, máy nào có project đó | nội dung sổ |
| Event Store: một kho cho mỗi bản clone của một project | mã kho (mỗi bản clone một mã), sổ, số thứ tự | project khác, máy có những project nào |
| Phần chung của cụm: chỗ trống, tình trạng máy, chọn máy cho việc | cả máy lẫn project | cách dữ liệu được chở |

- Mọi gói trên cầu, ở mọi kênh, mang **nơi gửi**: máy (bên nhận đặt theo khoá đã chứng minh), project, và mã bản clone khi gói xuất phát từ một bản clone. Mã bản clone là mã kho do kho tự sinh, chỉ là lời khai của máy
  gửi nên không dùng để cấp quyền. **Người gửi** (phiên agent) nằm trong nội dung, không nằm trên phong bì.
- Kho không đọc mã project. Cầu chỉ gửi tới máy có project đó và giao vào kho của project đó. Phong bì đã mang mã project (`Frame` trong `decide.rs`); phải thêm mã bản clone.
- Người ghi được phân biệt bằng mã kho, không bằng mã máy: một máy có thể có hai bản clone của cùng project, chung mã máy. Ở §3 và §6, "sổ của máy" đọc là "sổ của bản clone".
- "Mọi máy", "máy khác", "cụm" trong thiết kế này là các máy **có project đó**. "Đã có bản sao" cần một **máy** khác, bản clone thứ hai trên cùng máy không tính. Điều kiện chuyển đổi (phần 8) và trần đẩy git (tiêu chí 5) tính riêng từng project.
- Đường nối là chung nên một project đang bắt kịp nhiều dữ liệu không được làm project khác chờ: cầu chia lượt theo project, phần bắt kịp nhường phần mới. Hiện giới hạn của cầu chỉ tính theo máy.
- Dữ liệu cấp máy và cấp cụm (danh tính, tình trạng máy, chỗ trống) chỉ cần bản mới nhất: mỗi máy ghi dòng của mình và gửi qua cầu, không dùng Event Store. Việc này không dựng kho cấp máy hay cấp cụm.
- **Mở rộng được về sau:** nơi mở kho đưa vào thư mục, mã người ghi, giá trị cấu hình và các cửa (khoá, đồng bộ, git nếu có); lõi không biết phạm vi đó là project, máy hay cụm. Muốn có kho xuyên máy không thuộc project thì mở thêm một
  kho như vậy và cho cầu một mã phạm vi để chuyển gói; lõi không phải sửa.

**11. Gom việc tồn đọng cùng gốc (vòng 47).** Ba thứ thêm vào cửa của kho, vì thiếu chúng thì lỗi cũ quay lại:
- **Mất hẳn một người ghi.** Kho của một bản clone mất mà không ai còn bản sao thì các sự kiện dựa trên nó bị hoãn mãi (từng hoãn 5.225 sự kiện, chỉ gỡ được bằng sửa ref tay). Có lời khai "người ghi này đã mất từ số nào", là một sự kiện có
  người ký tên, không bao giờ tự động; từ đó phần thiếu được coi là đã đủ. Nếu bản gốc xuất hiện lại thì vẫn được nhận.
- **Đọc rồi ghi có điều kiện trong một giao dịch.** Người ghi đưa số đã đọc tới; kho lấy khoá ngắn, đưa phần mới từ số đó để kiểm lại, rồi ghi. Không còn cảnh thử lại tám lần rồi bỏ cuộc vì "kho cứ đổi", và không phải đọc lại cả sổ
  trong lúc giữ khoá.
- **Tự nói tình trạng.** Lệnh trạng thái của kho nêu số sự kiện đang hoãn, đang thiếu và thiếu của ai; `fgos doctor` chỉ trỏ tới lệnh đó.

| Việc đang mở | Sau thiết kế này |
|---|---|
| `p-kwhf2xc2mi`, `p-r2x5lpgkpv` (mất một bản sao thì cả hàng đợi từ chối đọc), `p-wm4hdcucmu`, `p-dii7rycmes` | hết gốc; đóng khi có bằng chứng |
| `p-rh3lqhotp2`, `p-rzfmd4ggov` (bản phát hành hoặc cổng kiểm hỏng vì "event store kept moving") | hết gốc; đóng khi có bằng chứng |
| `p-7a5iu2ferg` mục 1 tới 3 (giữ khoá ghi việc lâu), `p-r3th6yhciw` (chờ khoá 10 giây) | hết gốc phần đọc lại và phần chờ khoá của kho; đo lại rồi đóng hoặc ghi phần còn lại |
| `p-v7kgptar2o` (xuất sự kiện không giới hạn), `p-cp5ucx45gk` (component câu hỏi phụ thuộc thẳng vào kho) | giải luôn khi làm cửa đọc và tách phần cắm |
| `p-7ixrgeamjh` (rà các sổ), `p-psb6nbdcin` (báo máy còn sống bị trễ) | giải một phần; phần còn lại giữ ở row |

Test chập chờn của cơ chế đóng gói cũ (`p-nga3o36bfv`, `p-hjuv72ytaa`, `p-htafr6t4nz`, `p-mg74o2g2lf`, `p-lkankv25yz`, `p-hmx2bqbepf`): cái nào còn canh một hành vi còn tồn tại thì sửa, cái nào canh cơ chế đã bỏ thì bỏ cùng cơ chế và nêu test thay.

**12. Đổi tên thành Store (lệnh owner, vòng 48; thay quyết định 2026-11-27 giữ tên Event Store).** Component, thư mục `packages/store`, `docs/platform/store`, crate `fgos-store`, khoá cấu hình `store`, mã lỗi `store-*` và chữ trong skill, tài liệu.
- Đổi một lần, thành commit cơ học riêng, trước khi viết code mới; không giữ tên cũ song song trong code. Cấu hình đang có ở các project được chuyển tự động.
- **Không đổi:** nhánh git `refs/fgos/events/...`, loại sự kiện, định dạng JSONL, lệnh `fgos events` (nó đọc sự kiện, tên vẫn đúng), và văn bản lịch sử trong `plans/` cùng các sổ quyết định.
- Vì "store" là từ thường, tài liệu viết `Store` khi nói component này; nơi lưu riêng của component khác gọi theo tên của nó.

**"Không mất" nghĩa là gì.** Trả lời "xong" là đã nằm chắc trên đĩa máy này. Vài giây sau có ở máy khác. Sổ lên git có thêm bản ở nơi khác trong 30 phút, hoặc 2 phút khi chưa máy nào có bản sao. Sổ
không lên git mất nếu mọi máy giữ nó cùng hỏng.

**Thay quyết định cũ (owner duyệt cùng):** luật L3 điều 1 và tên luật ("truth ở JSONL, db là view"): sự kiện trong kho là sự thật, đặt trong SQLite trên máy và ở chỗ ghi bền của từng sổ; trạng thái vẫn là bản dựng lại được; `D-ADR0055`; "không tiến trình thường trực, không gửi tín hiệu" ở spec Event Store; "máy đang tắt lấy phần lỡ từ git" và "không máy nào giữ
hộ" (D1 của `ds-tavwapf4xk`).

**Tiêu chí nghiệm thu**

1. [core] Mở một sổ và lấy trạng thái giữ sẵn, dữ liệu thật, máy rảnh: p95 dưới 100 ms. Gấp đôi lịch sử thì tăng không quá 10%.
2. [core] Trạng thái giữ sẵn giống hệt dựng lại từ đầu (sổ đã dọn: từ mốc), kể cả khi bản giữ hỏng, thiếu hay ghi dở.
3. [core] Rơi tin, gửi trùng, sai thứ tự, tắt máy, đứt cầu rồi nối lại: mọi máy có cùng sự kiện, cùng thứ tự. Thử với ít nhất ba máy, gồm ca A nối B, B nối C, A không nối C. Đang thiếu thì kho nói thiếu từ số nào.
4. [core] Giết tiến trình ngay sau khi trả lời "xong": dữ liệu còn.
5. [core] Cầu khoẻ: mỗi máy đẩy sự kiện không quá 48 lần một ngày, mỗi lần tối đa một commit cho mỗi sổ có gì mới (24 giờ tới 2026-12-26: 597 commit). Sổ khai không lên git thì không có trong git.
6. [core] Origin hay máy kia chậm: không khoá nào của kho bị giữ vì chờ nó.
7. [core] Máy vắng quá thời hạn giữ, và máy mới, bắt kịp được đúng trạng thái. Xoá file SQLite khi không có máy nào khác: dựng lại được mọi sổ ghi bền qua git, tới lần đẩy cuối.
8. [core][live-proof: supervisor] Các máy đã ghép cùng bật: ghi ở một máy, đọc được ở mọi máy còn lại trong 5 giây, p95.

9. [core] Kho không nhắc tên hay luật của component nào; ngoài kho không ai tự lắp việc đọc, ghi sổ hay lấy khoá của kho. Có kiểm tự động trong test kiến trúc.
10. [core] Dữ liệu ghi trước khi tách đọc ra giống hệt sau khi tách, trên bản sao dữ liệu thật.

11. [core] Các tình huống R1-R10, N1-N5, F1-F3 và G1-G6 ở §3, "Soát độc lập", mỗi cái có một phép thử không còn hỏng. R10 không cần, vì sổ danh tính không tách nữa.

12. [core] Hai máy cùng có project A và B, máy thứ ba chỉ có A: sự kiện của B không tới máy thứ ba và không lẫn vào kho của A; A đang bắt kịp lượng lớn thì sự kiện mới của B vẫn đạt tiêu chí 3. Một máy có hai bản clone của A: không lẫn số thứ tự.

13. [core] Lõi kho mở được ở một thư mục không phải bản clone git, không có project; hai kho như vậy ghi, đồng bộ với nhau qua phần cắm thử và ra cùng trạng thái.

14. [core] Chỗ ghi bền thay được theo sổ: cùng một bộ kiểm thử chạy qua trên phần cắm git và trên một phần cắm thử không dùng git; trong một kho, sổ ghi bền qua git, sổ không ghi bền và sổ chỉ ở máy này chạy cùng lúc, sổ chỉ ở máy này không gửi gói nào qua cầu.
    Đổi khai báo của một sổ không sửa lõi hay component dùng nó. Test kiến trúc chặn lõi phụ thuộc `rusqlite`, `holder-lock`, `message-bus`, `fgos-git`, `config`, `identity`.

15. [core] Lấy các mục còn mở theo trường đã khai: thời gian không tăng quá 10% khi số mục đã đóng gấp đôi. Không có SQL ngoài phần cắm SQLite, có kiểm tự động.
16. [core] Tám tiến trình cùng ghi, mỗi tiến trình 150 lần: đủ mọi sự kiện, không lần nào chờ quá 1 giây trên máy rảnh. Chép dữ liệu thật sang SQLite rồi xuất lại ra đúng từng byte sự kiện cũ.
17. [core] Mất hẳn kho của một người ghi: mọi lệnh đọc vẫn trả lời và báo thiếu; sau lời khai đã mất, các sự kiện bị hoãn được áp dụng; trước lời khai thì không.
18. [core] Tám tiến trình ghi liên tục trong lúc một lệnh đọc rồi ghi có điều kiện: lệnh đó thành công hoặc báo đúng điều kiện đã đổi, không hỏng vì "kho cứ đổi".
19. [core] Mỗi row ở §6 phần 11 có bằng chứng để đóng, hoặc có ghi phần còn lại.
20. [core] Không còn tên cũ trong code, cấu hình, mã lỗi, skill và tài liệu đang dùng, trừ các chỗ nêu ở §6 phần 12; project đang chạy bản cũ nâng lên không phải sửa tay.

**Chỉ giảm nhịp git sau khi** cầu đã chứng minh ổn định (`p-67622caw26`).

## 7. Danh mục hạng mục / task {#tasks}

### Đo từng phần trên máy chủ {#task-measure}
Tách thời gian mở một sổ theo bước; đo SQLite bằng code Rust trên bản sao dữ liệu thật, gồm tắt tiến trình giữa lúc ghi. Không đạt tiêu chí 1, 15 hay 16 thì dừng và hỏi owner, không tự đổi thư viện. Làm trước.

### Đổi tên thành Store {#task-rename}
Phần 12 của §6. Khoảng 350 file đang dùng (226 ở `packages`, `apps`, `domains`; 66 `docs`; 46 test, script, CI; 11 `core`), 48 mã lỗi. Cơ học, một commit riêng, trước mọi code mới.

### Một cửa đọc, ghi của kho {#task-one-door}
Phần 7 của §6: Y1, Y2, X2, X3, X4. Làm ngay sau khi đo, vì các phần sau đều xây trên cửa này.

Gồm cả việc bỏ phụ thuộc thẳng vào `config`, `identity` và đặt khoá, cầu, git sau cửa của kho, phần cắm ở crate riêng trong cùng component.

### Khoá riêng cho ref không phải của kho {#task-ref-locks}
Phần 7 của §6: X1. Thành phần: `git`, `work-item`, `mailbox`, `identity`. Rủi ro cao vì đổi thứ tự khoá. Làm song song được với cửa đọc, ghi.

### Khai sổ và chia lại sổ chung {#task-ledger-levels}
Phần 1 và 7 của §6: X5, X6, khai ba điều cho mỗi sổ và cửa ghi bền. Chốt contract trước các phần sau.

### Trạng thái giữ sẵn {#task-folded-state}
Phần 2 và 7 của §6: Y3. Các component đang đọc kho chuyển sang dùng trong cùng đợt, bỏ đường cũ.

### Mốc và đóng mã sổ: kiểm bằng mô hình {#task-floor}
Phần 3 và 6 của §6, kiểm bằng Stateright nếu nó mô phỏng được rơi, trùng và sai thứ tự gói; gồm đĩa khôi phục, cầu đứt, và mỗi máy đặt mốc một chỗ khác nhau. Trước `{#task-sync}` và `{#task-git-pace}`: kiểm mọi thứ tự sự kiện với ba máy bằng mô hình nhỏ trước khi viết code thật.

### Đồng bộ qua cầu và bắt kịp {#task-sync}
Phần 3, 5 và 10 của §6. Thành phần: `event-store`, một kênh mới của `message-bus`, mã bản clone trên phong bì và chia lượt theo project. Phần này rủi ro cao nhất.

### Nhịp git và dọn {#task-git-pace}
Phần 4 và 6 của §6. Sau `{#task-sync}`.

### Không thuộc việc này, đi theo row riêng
- `query ready` đọc mỗi nguồn một lần, không đọc lại mọi kế hoạch trên main: `p-razedv4um5`. Lệnh chỉ nhanh trọn vẹn khi có cả row này.
- Trả quyền giữ việc dở dang chạy lại được: `p-7a5iu2ferg` mục 4. Mục 1 tới 3 nằm trong việc này (§6 phần 11).
- Hai máy cùng sửa một việc: `p-yq5c3ffg3c`.
- Sổ danh tính của cả cụm, ghép máy không qua git: `p-ofj47ikhk4`.
- Hồ sơ quan sát (`.fgos/observe/records`, khoảng 38.800 file nhỏ theo `p-n6navlplnv`) là ứng viên đầu tiên cho sổ "chỉ ở máy này"; phải xét trước việc mỗi lần ghi chắc tốn khoảng 8 ms: `p-n6navlplnv`, `p-qpdplcfqzh`.
- File tạm còn sót của việc ghi file an toàn: `p-rbey23p7n3`.
- Chọn máy nhận việc, đọc tình trạng máy từ cầu: `p-6l2wynngvu`.
- Giành quyền giữ giữa các máy thành component riêng: `p-qbrx6up64v`. Việc này chỉ gỡ nó khỏi khoá của kho (X1).
