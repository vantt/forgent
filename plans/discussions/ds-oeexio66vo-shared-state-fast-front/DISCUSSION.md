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

Vòng 1 (2026-12-25): đã đo, chưa chốt gì. Số đo cho thấy việc ghi sự kiện vào Event Store không phải chỗ chậm đã thấy; chỗ chậm là các
lệnh **giữ khoá trong lúc chờ git**, các lượt chạy nền đọc lại quá nhiều, và việc đưa chữ lên main. Hướng shaper đề xuất: không dựng thêm
một lớp mới, mà làm cho Event Store thật sự là lớp nhanh đó.

Đang mở: hướng đi (Q1), ý kiến cố vấn về ba tầng (Q2), nghĩa của "không mất" (Q3).

## 2. Mục tiêu & đề bài

Owner (2026-12-22, `ds-wp7ibx6xtx` vòng 9): git vẫn là sự thật, nhưng dùng nó làm đường chính thì nghẽn thấy rõ vì khoá và vì lag. Cần một
lớp phía trước để đọc và ghi nhanh nhất có thể, dữ liệu xuống git chậm hơn ở phía sau, không mất và không xung đột. Vòng 16: owner muốn cố
vấn đánh giá ba tầng (origin, sổ theo project, bus) có nhanh thật không, vì lượt chạm origin phải gom nhóm và ít nhất có thể. Thảo luận này
phải trả lời bốn điều: thời gian đi đâu cho từng loại ghi; loại dữ liệu nào được ghi trước rồi xuống git sau, loại nào phải có trọng tài
trước; "không mất" nghĩa là gì; và chọn cơ chế, dùng lại Event Store ở chỗ hợp.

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
| F3 | Đọc một ref claim tốn hai lượt tới origin (hỏi, rồi tải), đẩy claim thêm một lượt. Ba lượt là khoảng 2-3 giây, trong khi khoá bị giữ 7-22 giây | `read_doc`, `publish_doc` trong `apps/fgos/src/wiring/backlog_door.rs` | số lượt: đọc code. Phần còn lại đi đâu: chưa biết |
| F4 | `query ready` chậm hơn `show` khoảng 10 lần, nên phần thêm không nằm ở việc đọc kho mà ở dữ kiện gom thêm để xếp thứ tự | hai lệnh đọc cùng một view | suy luận, chưa tách |
| F5 | Tranh nhau một việc không phải chỗ nghẽn: không thấy ca nào hai máy cùng thắng; nhiều nhất 14 claim còn thấy trong một ngày | `ds-dewrrfsb7k` §3 | đã đo ở đó, là số tối thiểu |
| F6 | Kế hoạch `261224-2100` (done) đặt tiêu chí khoá `work-item-record` giữ dưới 1 giây; hồ sơ hôm nay có 106 trên 251 lần vượt | hồ sơ khoá | đã đo; chưa rõ bao nhiêu lần thuộc bản trước bản sửa |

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
| Q1 | Hướng: hoàn thiện Event Store làm lớp nhanh (đề xuất), hay dựng thêm sổ giành việc giữa các máy ngay bây giờ? | sẽ hỏi owner sau khi có ý kiến cố vấn |
| Q2 | Ba tầng có nhanh thật không? | đang hỏi cố vấn độc lập, chỉ đưa số đo, không đưa kết luận của shaper |
| Q3 | "Không mất": đề xuất giữ như nay. Trả lời khi đã ghi chắc xuống đĩa của máy này; sống qua tiến trình chết và máy tắt đột ngột; **không** sống qua hỏng ổ đĩa trước lần đẩy kế tiếp lên origin. Bắt chờ máy thứ hai giữ bản sao thì mỗi lần ghi thêm ít nhất một lượt mạng | giả định, chờ owner xác nhận cùng Q1 |

### Đã có chỗ khác lo, không bàn lại ở đây

| Phần | Ở đâu |
|---|---|
| Lượt watcher và keeper xong trong vài giây | `p-n6navlplnv`, kế hoạch nháp `261224-2247` |
| Đọc mọi claim bằng một lượt tới origin | `p-kmxllnn47a` |
| Có bao nhiêu loại sổ ghi, giữ hay bỏ, tự dọn | `p-7ixrgeamjh` |
| Tin báo nhanh giữa các máy | `ds-tavwapf4xk` (settled), kế hoạch `261224-2212` |
| Máy nào nhận việc nào | `ds-v3czqvjstq`, đang chờ owner duyệt |
| Tiến trình sống lâu của máy | `ds-dewrrfsb7k` (settled) |

Còn trống, chưa ai lo: luật chung "không giữ khoá trong lúc chờ git hay mạng" cho mọi cửa ghi, và chữ sinh ra từ dữ kiện không phải lên main theo từng
lần đổi.

## 4. Quyết định đã chốt

| ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|

## 5. Q&A log

- 2026-12-25 (vòng 1) — Phiên mở từ row `p-visehu5hoy`. Supervisor báo qua thư: owner hỏi về tốc độ của Event Store; dặn đo trước khi chọn cơ
  chế và đọc các row, thảo luận liên quan. Shaper đo và ghi §3; nhờ cố vấn độc lập đánh giá ba tầng.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
