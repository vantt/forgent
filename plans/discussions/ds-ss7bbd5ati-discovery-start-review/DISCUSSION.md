---
id: ds-ss7bbd5ati
title: "Review how discovery gets started in the coding pack, from a committed item to its owner question"
status: open
source:
  - p-o6ytmw2dfb
created: 2026-12-26
---

# Soát quy trình bật discover (coding pack)

"Discover" là lượt máy tự đọc một hàng backlog, tra mã, rồi kết luận hàng đó đã đủ rõ để lập kế hoạch hay cần người quyết.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-26): đã đọc mã, spec và các lượt chạy đã ghi. Bản mô tả quy trình hôm nay nằm ở §6.

- **Kết luận chính:** cách bật chạy đúng như thiết kế, nhưng không có gì hãm nó theo tốc độ lập kế hoạch. Trong khoảng hai ngày có 293 thảo luận discover; 178 cái đã đủ rõ mà chưa có kế hoạch nào nhận.
- **Đang chờ owner:** `q-3d6ojcvlhz` (Q1: hãm discover theo hàng chờ kế hoạch) và `q-nlrewdszs7` (Q2: việc đã lỗi thời thì ai đóng).
- **Chưa có quyết định nào được chốt.**

## 2. Mục tiêu & đề bài

Owner, 2026-12-26: "anh cần kiểm tra lại quy trình bật discover (coding pack)". Kết quả cần có, theo hàng `p-o6ytmw2dfb`: một bản mô tả đúng với mã và với các lượt chạy đã ghi về việc gì bật discover (điều kiện, giới hạn, chi phí, kết quả), và quyết định của owner về phần nào giữ, phần nào đổi. Bối cảnh: lúc 09:45 ngày 26/12 có 15 câu hỏi đang chờ owner, 11 câu đến từ discover, 7 trong 11 câu chỉ xin đóng việc mà không xây gì.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng và hướng |
|---|---|---|---|
| 1 | Discover chạy nhanh hơn lập kế hoạch rất nhiều | Chờ owner, Q1 `q-3d6ojcvlhz` | Giới hạn `supervisor.maxDiscoveries` = 2 chỉ đếm lượt đang chạy (owner chọn 2026-12-22, O2 của kế hoạch `261222-1720-keeper-opens-the-discover-case`). Planner thì dùng chung mức trần 2 với các lead đang chạy (`PLAN_CAP`, `packages/supervision/rust/src/standing_order_source.rs:25`; `apps/fgos/src/wiring/supervision.rs:4915`). Sổ của keeper: 177 bước lập kế hoạch đang bị giữ (98 `at-cap`, 79 `resource-held`). Owner đã yêu cầu "just in time" ngày 2026-11-26 (`ds-ipvis4jkpc`, §3 dòng 3); D16 ở đó không đặt mức trần cho hàng chờ và ghi chỉ xem lại khi có bằng chứng |
| 2 | Nhiều hàng đã lỗi thời, discover biết nhưng vẫn phải hỏi owner | Chờ owner, Q2 `q-nlrewdszs7` | 70 thảo luận không đủ rõ (51 mở, 19 tạm dừng). Ít nhất 23 cái tự đề nghị đóng hoặc bỏ hàng (đếm bằng mẫu chữ, số thật có thể cao hơn). 16 hàng đã được đóng `wontfix` |
| 3 | Kết luận tốt bị vứt vì một dòng phụ không khớp | Rõ, là lỗi, đã có hàng | Worker phải ghi độ lớn hai lần (size/rigor và dòng `value-facts`); lệch nhau thì cả lượt bị bỏ (`apps/fgos/src/wiring/item_discovery.rs:516`). Nhật ký keeper có 81 lần. Hai hàng trùng nhau: `p-gz2qpukixw`, `p-vyyysk5zw4`. Không cần owner quyết; đề nghị làm trước |
| 4 | Hai máy cùng discover một hàng | Rõ, đã có hàng | 44 hàng có từ hai thảo luận discover trở lên. `p-cqzv55d2w6` |
| 5 | Hết lượt vì lỗi của máy | Rõ, đã có hàng | 22 hàng đang dừng ở `round-cap`. `p-snxmbqhdd3` (đĩa đầy), `p-7l46do3egp` (lượt cuối còn đang ghi), `p-la6ia2vyvh` (không đọc được tài liệu ngoài) |
| 6 | Mỗi thảo luận là một commit trên main | Rõ, đã có hàng | 294 trong 1.384 commit từ 23/12. `p-r4hph2ip6z` |
| 7 | Ai được cam kết một hàng (đặt `ceiling`) | Còn hở, đã có hàng | Mẫu 13 hàng: cả 13 mang `ceiling: execute`. Mọi head đều đặt được (`p-dn7fygs5ae`), dù owner đã chọn thư ký đặt (`ds-paus4buons` D8). Chưa biết ai đã đặt cho các hàng này: kho sự kiện không đọc được từ phiên này |

**Chưa kiểm:** các lượt chạy trên fg-server (chi phí và lượt lỗi chỉ đo từ sổ của máy này); trong 178 thảo luận đang chờ có bao nhiêu cái đã cũ so với mã.

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-26, vòng 1. Owner (qua thư ký): "anh cần kiểm tra lại quy trình bật discover (coding pack)". Shaper đọc mã, spec, 231 case và 294 thư mục thảo luận; ghi §3, §6; gửi Q1 (`q-3d6ojcvlhz`) và Q2 (`q-nlrewdszs7`).

## 6. Thiết kế đã chốt {#design}

Chưa chốt thiết kế. Dưới đây là quy trình **hôm nay**, đã đối chiếu với mã.

1. **Cái gì bật.** Bộ chạy nền (keeper) tự bật, không cần người. Điều kiện: hàng còn mở, `ceiling` từ `plan` trở lên, chưa có kế hoạch nháp, sẵn sàng hay đang chạy, và chưa có thảo luận nào (`preparation`, `packages/supervision/rust/src/pull_order.rs`). Hàng loại bug đi `coding/investigate` thay cho `coding/discover`.
2. **Thứ tự.** Theo thứ tự kéo việc chung của backlog.
3. **Giới hạn.** Tối đa 2 lượt cùng lúc; mỗi hàng tối đa 3 lượt bật, sau đó báo `round-cap` cho supervisor. Không có giới hạn theo ngày, theo token hay theo số thảo luận đang chờ.
4. **Chạy gì.** Lệnh `fgos workflow start <workflow> --item <hàng>`; một worker chỉ đọc, tự tra mã rồi trả kết luận. Host ghi thảo luận lên main.
5. **Kết quả.** Đủ rõ: thảo luận `settled`, chờ planner. Không đủ: thảo luận `open`, một shaper được bật và shaper hỏi owner. Lỗi: case để mở, lần sau chạy tiếp. Discover không bao giờ tự đóng một hàng.

```mermaid
flowchart TD
  A[Hàng backlog có ceiling từ plan trở lên] --> K{Keeper: đang chạy dưới 2 lượt?}
  K -- chưa tới lượt --> A
  K -- có --> D[Discover: worker chỉ đọc]
  D -- đủ rõ: 223 --> S[settled]
  D -- không đủ: 70 --> O[open: shaper hỏi owner]
  D -- lỗi --> K
  S --> P{Lead và planner đang chạy dưới 2?}
  P -- không: 177 đang chờ --> S
  P -- có --> PL[Planner]
```

**Chi phí đo được trên máy này (23 đến 25/12).** 231 case, 270 lượt chạy worker, 185 case đóng được; khoảng 85 lượt không cho ra kết quả. Trung bình 119.000 token không cache mỗi lượt, tổng khoảng 32 triệu (269 lượt có số đo), nên phần không ra kết quả ước khoảng 10 triệu. Trung vị một case 1 phút 39 giây.

## 7. Danh mục hạng mục / task {#tasks}

Chưa lập; chờ Q1 và Q2.
