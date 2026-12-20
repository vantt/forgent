---
id: ds-sknrxghtdg
title: "Một thứ tự giá trị: chọn việc tiếp theo cho value và impact tốt nhất, có giải thích"
status: open
source:
  - p-77sfl6uiyu
created: 2026-12-20
---
# Một thứ tự giá trị: chọn việc tiếp theo cho value và impact tốt nhất, có giải thích

Tách từ `ds-h3mryszto4` ngày 2026-12-20 theo lệnh owner ("tách thành 3 shaper có phụ thuộc thứ tự"). Đây là **phần 3 trong
3**, làm sau cùng:

1. `ds-paus4buons-goal-chain-themes-and-goals`: chuỗi goal. **Phụ thuộc cứng**: không có goal thì tiêu chí 1 và 4 không có
   đầu vào. Hàng `p-77sfl6uiyu` mang `--depends-on p-e6l64hhbvn`.
2. `ds-h3mryszto4-backlog-meaning-graph`: đồ thị cạnh có kiểu từ pkm. **Phụ thuộc mềm**: tiêu chí 4 (gỡ chặn) và 5 (chi
   phí chờ) chạy được trên đồ thị hiện tại, mạnh lên khi phần 2 xong.
3. **`ds-sknrxghtdg` (discussion này): một thứ tự giá trị.**

Bound row: `p-77sfl6uiyu` (P1, `supervision`).

## 1. Trạng thái hiện tại

- Vòng 0 (2026-12-20). Nội dung chuyển từ `ds-h3mryszto4` §2 (mục tiêu tối thượng), §3 điểm 11, 13, 14, 15 (c, d) và tầng
  giá trị của §6. Owner đã đồng ý (chưa D-ID): mục tiêu tối thượng; sáu tiêu chí và thứ tự nặng nhẹ của chúng (tạm, phase
  đo kiểm lại).
- Đang mở: cách gộp sáu tiêu chí (điểm 3, prior art có sẵn); dạng của lời giải thích (điểm 5); cách đo tiêu chí 5 và 6
  (điểm 6). Chờ phần 1 chốt cách gắn hàng vào goal.
- Chưa có shaper nào nhận phần này; owner hoặc thư ký mở bằng `fgos session start shaper --name <tên>`.

## 2. Mục tiêu và đề bài

**Mục tiêu tối thượng (owner):** "làm việc gì tiếp theo mà tạo ra outcome value và make impact tốt nhất (theo các tiêu
chí)". Hôm nay có **hai thứ tự** cho cùng câu hỏi: `packages/supervision/rust/src/pull_order.rs` xếp theo chuỗi khoá (P0,
việc chặn dòng chảy, một chỗ cho hàng không goal, goal theo hạng với hàng gỡ chặn đi trước, tuổi), còn
`packages/work-item/rust/src/query/ready.rs` xếp theo `created` rồi id, lệch spec work-state (dòng 52). Không thứ tự nào nói
được vì sao một việc đứng trước. Discussion này làm một thứ tự duy nhất, nối dài chuỗi khoá bằng sáu tiêu chí owner đã đồng
ý, không điểm số lưu lại, và kèm một dòng giải thích cho mỗi việc được chọn.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Sáu tiêu chí, thứ tự nặng → nhẹ | **Owner đồng ý (vòng 3 của `ds-h3mryszto4`), chưa D-ID** | (1) hàng thuộc goal active nào, hạng mấy; (2) mission: phục vụ project khác dùng fgOS (#1/#2) hay chỉ fgOS tự-host (#3); (3) bậc ưu tiên sản phẩm (Ship Faster > giải phóng người > DoD > polish); (4) đóng góp vào Done-when của goal đó và số hàng gỡ chặn trong goal; (5) chi phí chờ: người/agent đang đợi, từ friction và câu hỏi treo; (6) công sức và rủi ro. Tiêu chí 1 và 4 đọc lại theo vai của goal (`ds-h3mryszto4` §3 điểm 24–25) |
| 2 | Ràng buộc từ prior art | Rõ (git) | Công thức `priority-formula.mjs` xoá ở `ff458fddbb` (2026-12-16): đầu vào thưa, `urgent` vắng ở 98.8% hàng, 69% hàng dồn về giá trị tệ nhất (`docs/knowledge/work-item-priority-calculated-formula-and-intent-s-retiremen/`). Mỗi tiêu chí lấy từ tín hiệu hệ có hoặc tự suy, không từ trường người điền tay; đo độ phủ trước khi dùng |
| 3 | Cách gộp sáu tiêu chí | Chưa rõ; prior art mạnh | Chuỗi khoá theo bậc, không điểm số, không lưu thứ hạng (`ds-3in4yb5thk` D4) đã code ở `pull_order.rs` (`cd0f939f90`, proof `packages/supervision/rust/tests/pull_order.rs`). Gợi ý: nối dài chuỗi đó, không viết công thức mới; `product-priority-order` cũng là từng bậc ("bậc dưới không ghi đè bậc trên") |
| 4 | Một thứ tự duy nhất | Rõ (đọc code) | `ready.rs:11,34` xếp theo `created`; `pull_order.rs` theo chuỗi khoá. Đích: `backlog query ready` và pull của supervisor ra cùng thứ tự từ một hàm (nguyên tắc một authority) |
| 5 | Dạng lời giải thích | Chưa rõ | Mỗi việc được chọn kèm một dòng: goal nào, đóng góp gì vào Done-when, gỡ chặn bao nhiêu, ai đang chờ, tốn bao nhiêu. `pull_order` đã có `Why` (P0, flow-blocker, goal-less slot, goal) có thể mở rộng |
| 6 | Đo tiêu chí 5 và 6 | Chưa rõ | Chi phí chờ: friction (`fgos friction rank`), câu hỏi treo (`fgos questions`). Công sức và rủi ro: chưa có nguồn tự suy; không được quay lại trường người điền tay |
| 7 | Phụ thuộc vào đồ thị cạnh | Rõ | `backlog query order` hôm nay: 480 hàng tầng 0, 3 hàng tầng 1. Tiêu chí 4 phần "gỡ chặn" gần như rỗng cho tới khi `ds-h3mryszto4` xong; phần "đóng góp Done-when" không cần đồ thị |

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| — | (chưa có; điểm 1 chờ giữ ổn qua hơn một vòng) | — | — |

## 5. Q&A log

- 2026-12-20 Tách từ `ds-h3mryszto4` (lệnh owner: "tách thành 3 shaper có phụ thuộc thứ tự và cắt các nội dung thảo luận,
  backlog items của từng phần qua thảo luận riêng của nó"). Chuyển: §2 mục tiêu tối thượng, §3 điểm 11, 13, 14, 15 (c, d)
  và tầng giá trị của §6, hạng mục T8 của §7. Lời owner nguyên văn ở §5 của `ds-h3mryszto4` (mục 2026-12-20 "mục tiêu đúng:
  làm việc gì tiếp theo…" và "đúng."). Mở hàng `p-77sfl6uiyu`, nối `--depends-on p-e6l64hhbvn`.

## 6. Thiết kế đề xuất `{#design}`

Đề xuất; owner đã đồng ý mục tiêu và sáu tiêu chí (chưa D-ID).

Một hàm thứ tự duy nhất, nối dài `pull_order`: P0 → việc chặn dòng chảy → một chỗ cho hàng không goal → goal active theo
hạng; bên trong goal, theo các tiêu chí còn lại theo bậc (mission, bậc ưu tiên sản phẩm, đóng góp Done-when và gỡ chặn,
chi phí chờ, công sức và rủi ro) → tuổi. `backlog query ready` gọi cùng hàm đó. Không điểm số, không lưu thứ hạng: thứ tự
tính lúc hỏi trên view hiện tại. Mỗi việc được chọn kèm một dòng vì sao. Tiêu chí nào đo độ phủ thấp thì bị bỏ qua cho tới
khi phủ đủ.

```mermaid
flowchart LR
  G[goal active: phần 1] --> O[một hàm thứ tự]
  E[đồ thị cạnh: phần 2] -. mềm .-> O
  F[friction, câu hỏi treo] --> O
  O --> R[backlog query ready]
  O --> S[supervisor pull]
  O --> W[việc tiếp theo + vì sao]
```

## 7. Danh mục hạng mục `{#tasks}`

### C1. Một hàm thứ tự `{#task-one-order}`
`backlog query ready` và pull của supervisor dùng chung `pull_order`. Đổi contract thì chuyển mọi caller cùng lúc (L10).
Verify: test cố định: hai lối đọc cho cùng thứ tự trên cùng view.

### C2. Nối dài chuỗi khoá bằng sáu tiêu chí `{#task-criteria}`
Theo bậc, đo độ phủ từng tiêu chí trước khi bật.
Verify: đổi `goalRank` hoặc thêm một cạnh đã duyệt làm đổi thứ tự đúng như bậc nói; báo cáo so thứ tự mới với thứ tự hôm nay
trên backlog thật.

### C3. Lời giải thích `{#task-explain}`
Mỗi việc được chọn kèm một dòng vì sao.
Verify: mỗi mục của `ready` mang một lý do có tên tiêu chí.

## Hand-off

Chưa đủ điều kiện chuyển planner: chờ phần 1 chốt cách gắn hàng vào goal; điểm 3, 5, 6 còn mở.
