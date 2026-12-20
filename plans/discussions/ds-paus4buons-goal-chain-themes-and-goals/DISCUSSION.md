---
id: ds-paus4buons
title: "Chuỗi goal: strategic theme và goal cụ thể dẫn việc chọn việc tiếp theo"
status: open
source:
  - p-e6l64hhbvn
  - p-o3dux35b5f
  - p-6ghv7ioeae
  - p-rmyasec76q
  - p-28dd950c
created: 2026-12-20
---
# Chuỗi goal: strategic theme và goal cụ thể dẫn việc chọn việc tiếp theo

Tách từ `ds-h3mryszto4` ngày 2026-12-20 theo lệnh owner ("tách thành 3 shaper có phụ thuộc thứ tự"). Đây là **phần 1 trong
3**, làm trước:

1. **`ds-paus4buons` (discussion này): chuỗi goal.** Không chờ ai.
2. `ds-h3mryszto4-backlog-meaning-graph`: đồ thị cạnh có kiểu từ pkm. Chạy song song với phần 1.
3. `ds-sknrxghtdg-next-work-value-order`: một thứ tự giá trị. Cần phần 1 (cứng); dùng phần 2 khi có (mềm).

Bound row: `p-e6l64hhbvn` (P1, `work-item`). Hàng thuộc phần này: `p-o3dux35b5f` (chỗ ở của theme), `p-6ghv7ioeae` (chữ
"vision" trùng tên), `p-rmyasec76q` (sửa portfolio: `p-7fdjwopmmw` lỗi thời, câu chữ lệnh 12-04), `p-28dd950c`
(multi-focus, có trước D5 của `ds-3in4yb5thk`, cần xét lại theo chuỗi goal).

## 1. Trạng thái hiện tại

- Vòng 0 (2026-12-20). Nội dung chuyển nguyên từ `ds-h3mryszto4` §3 điểm 13, 15–31 và §6. Owner đã đồng ý (chưa D-ID):
  chuỗi **vision → mission → strategic theme → goal → work item**; tên *strategic theme*; sáu theme GA > GB > GC > GD > GF > GE;
  goal là kết quả cụ thể **phẳng** dưới một theme; goal đầu tiên "vòng đời seat và account ổn định" thuộc GB.
- Đang mở: theme có cần máy đọc không (điểm 7); ai ghi goal vào store và gắn hàng (điểm 8); Done-when cụ thể của goal đầu
  tiên (điểm 9); vai trò P1–P3 (điểm 10); ai đặt `ceiling` (điểm 11).
- Chưa có shaper nào nhận phần này; owner hoặc thư ký mở bằng `fgos session start shaper --name <tên>`.

## 2. Mục tiêu và đề bài

Mục tiêu tối thượng (owner, `ds-h3mryszto4` vòng 2): hệ trả lời được "làm việc gì tiếp theo" sao cho việc được chọn tạo ra
outcome value và impact tốt nhất. Goal sinh ra để phục vụ việc đó: goal là **thước đo value và impact** (giá trị một hàng =
đóng góp vào Done-when của goal active, theo hạng goal) và **làm việc tiếp theo rõ ràng, cụ thể hơn** (owner): goal cụ thể thu
tập ứng viên lại, không phải chấm cả backlog. Hôm nay chuỗi vision → mission → strategic theme → goal → work item không được
nối bằng một dữ kiện máy đọc được nào: 0 goal trong store, theme nằm lẫn trong `plans/standing-orders.md`, 0 hàng có `goal`,
P1–P3 bắt buộc trên mọi hàng nhưng đã ra khỏi xếp hạng, chỉ 7 hàng có `ceiling`. Phạm vi của discussion này: chỉ phần goal
cần để làm thước (Done-when đo được, thứ hạng, cách gắn hàng, bước đóng goal), chỗ ở của theme, và các sửa portfolio đi kèm.
Cách gộp các tiêu chí thành một thứ tự là việc của `ds-sknrxghtdg`.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Chuỗi giá trị | **Owner đồng ý, chưa D-ID** | vision (`README.md`, `AGENTS.md`) → mission (D-ADR0035, `core/instructions/mission-boundary.md`) → strategic theme → goal → work item (`ds-h3mryszto4` §3 điểm 26–28) |
| 2 | Tên của tầng "hướng" | **Owner đồng ý: strategic theme** | Đã cân Objective, Initiative (đã dùng trong `ds-3in4yb5thk` D5), Pillar, Focus area (`ds-h3mryszto4` §3 điểm 27) |
| 3 | Bộ theme và thứ hạng | **Owner đồng ý, chưa D-ID** | GA thông + nhanh (land, merge slot, release, gate, đĩa/RAM) > GB ổn định > GC tự chủ cho lead/head/Miu/supervisor, bớt quan liêu và nhờ vả > GD ranh giới component rõ, core không hardcode domain, harness lo ổn định, đúng đắn, tool tất định kèm cơ chế điền doctrine > GF phục vụ project khác > GE đa nền tảng. Nguồn: lệnh owner trong `plans/standing-orders.md` (12-04 → 12-07) và lời owner vòng 3 |
| 4 | Goal để làm gì | **Owner nói rõ** | Thước đo value/impact; làm việc tiếp theo cụ thể. Theme không có Done-when nên không làm thước được; goal phải cụ thể: phạm vi nhận ra được (component, hàng), Done-when quan sát được (`ds-h3mryszto4` §3 điểm 23–25) |
| 5 | Goal phẳng hay lồng | **Owner đồng ý: phẳng dưới theme** | `goalTier` cũ có hai vai: mốc có `targets` (MVP → milestone) và khoá sắp xếp của `triage`; D5 của `ds-3in4yb5thk` chỉ cân vai sau khi bỏ nó. Phẳng vì thứ tự trong goal là việc của cạnh phụ thuộc; lần lồng trước công cụ không theo kịp (`fgos rollup` không đọc `targets`). Giữ lại bước đóng goal. Xem lại khi một goal thường giữ quá ~20 hàng mở hoặc có chặng cần Done-when khác nhau (`ds-h3mryszto4` §3 điểm 30–31) |
| 6 | Hệ goal hiện có | Rõ (đọc spec, code, store) | Goal là item `workType: goal`, `--goal-rank`, `reviewed`, `active`, `ceiling` (`docs/platform/work-state/spec.md` dòng 50, 111). `fgos backlog query goals` trả rỗng. `packages/supervision/rust/src/pull_order.rs` đã xếp theo goal (hàng trỏ `goal` thẳng tới goal, dòng 268). Nhắc goal-list theo `supervisor.goalListMinActive`=1 nhưng kho câu hỏi không có câu goal-list nào |
| 7 | Theme có cần máy đọc không | **Chưa rõ, hỏi owner** | Đề xuất: theme là một mục có ngày, lời owner, có thứ hạng, trạng thái và ngày xem lại, ở một chỗ thư ký giữ; mỗi goal ghi theme của nó trong `why`; máy chỉ đọc goal; thứ hạng goal đặt theo thứ tự theme. Mất: máy không tự kiểm thứ hạng goal khớp thứ tự theme. Hàng `p-o3dux35b5f` |
| 8 | Ai ghi goal vào store, ai gắn hàng | **Chưa rõ** | Theo vai, danh sách goal là của thư ký ("from the owner's order"); lúc hỏi (vòng 3 của `ds-h3mryszto4`) không có thư ký sống. Hàng gắn vào goal **theo component sở hữu**: goal cụ thể nêu danh sách component (tên hàng authority), hàng thuộc component đó gắn tất định, không gắn tay; hàng sinh từ việc của goal (`discovered-from`) nằm dưới goal đó. pkm đề xuất goal ứng viên từ cụm hàng (owner chọn hướng này, vòng 3); owner duyệt |
| 9 | Goal đầu tiên: "vòng đời seat và account ổn định" (GB) | Owner đồng ý goal; **Done-when chưa chốt** | Bật/đóng pane, bật seat, chọn account, rotate account, sức khoẻ account. Component (`fgos coding authority locate`): `terminal-control`, `session-host` (gồm session-rotation), `seat-binding`, `derive-executor-facts`, `execution-doctor-judgments`, phần runner chuyển account khi credential lỗi. Hàng mở khớp tiêu đề: `p-7km3tedgez` (P1), `p-7r4yxkqx3e` (P1), `p-73gjgsa63q`, `p-kijsxfuiy5`, `p-sozeraj6zq`, `p-v2x355vbgr`, `p-ufgicxjfij`, `p-455xuspko7`, `p-uykdzhkrp5`, `p-2otwq4fuc5`, `p-zyxiffe2kh`, `p-u7t6ws4ezy`, `p-kkkgpg6dzc` |
| 10 | Vai trò P1–P3 | Chưa rõ | Bắt buộc trên 488 file hàng (74/233/181) nhưng `ds-3in4yb5thk` D5(d) đưa nó ra khỏi xếp hạng: tín hiệu kép (chính shaper đã dùng P1 để chọn). Bỏ, giữ để hiển thị, hay thay bằng goal |
| 11 | Ai đặt `ceiling` | Chưa rõ | Chỉ 7 hàng có `ceiling` (6 `execute`, 1 `plan`); admission giữ mọi plan không có hàng nào `ceiling` ≥ `execute` (`docs/platform/supervision/spec.md` §1.2) |
| 12 | Mission trong repo này | Owner làm rõ (`ds-h3mryszto4` vòng 4) | Mọi lane trong repo này là việc fgOS; project khác chạy ở folder riêng trên fgOS đã compile. Ranh giới mission đọc thành: thay đổi phục vụ project khác dùng fgOS (#1/#2) hay chỉ phục vụ fgOS tự-host (#3). Bước 3 của lệnh 12-04 12:20 dựa trên tiền đề sai, cần thư ký sửa (`p-rmyasec76q`) |
| 13 | Quét thô backlog theo theme | Đề xuất (`ds-h3mryszto4` vòng 3) | Theo từ khoá tiêu đề, 483 hàng `proposed`: GA ~127, GB ~38, GC ~85, GD ~109, GE ~25, GF ~8, không gắn được ~91. Thô; phần gắn đúng làm theo điểm 8. Phát hiện: backlog gần như toàn việc cho chính fgOS |

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| — | (chưa có; các điểm owner đồng ý ở mục 3 chờ giữ ổn qua hơn một vòng) | — | — |

## 5. Q&A log

- 2026-12-20 Tách từ `ds-h3mryszto4` (lệnh owner: "tách thành 3 shaper có phụ thuộc thứ tự và cắt các nội dung thảo luận,
  backlog items của từng phần qua thảo luận riêng của nó"). Chuyển: `ds-h3mryszto4` §3 điểm 13, 15–31 và phần chuỗi giá trị
  của §6; lời owner nguyên văn nằm ở §5 của `ds-h3mryszto4` (các mục 2026-12-20 từ "hệ goal có rồi đúng không" tới
  "đồng ý: goal phẳng dưới theme"). Mở hàng `p-e6l64hhbvn`, `p-o3dux35b5f`, `p-6ghv7ioeae`, `p-rmyasec76q`; nối `p-28dd950c`.

## 6. Thiết kế đề xuất `{#design}`

Đề xuất; owner đã đồng ý các điểm 1–5 ở mục 3 (chưa D-ID).

**Chuỗi:** vision → mission → **strategic theme** (ưu tiên của giai đoạn, lời owner, vài tuần tới một quý) → **goal** (kết
quả cụ thể, phẳng, thuộc một theme, Done-when đo được, thứ hạng, danh sách component) → work item (trỏ một goal qua `goal`).

**Theme:** một chỗ ở duy nhất, mỗi theme có thứ hạng, trạng thái và ngày xem lại; `standing-orders.md` chỉ giữ lệnh vận hành
và trỏ tới đó (điểm 7).

**Goal:** item `workType: goal` đã có. Mỗi goal mang: Done-when đo được, `--goal-rank` theo thứ tự theme, `reviewed`,
`active`, theme nó thuộc, **danh sách component**. Hàng gắn vào goal tất định theo component sở hữu; pkm đề xuất goal ứng
viên và hàng cho goal; owner duyệt. Goal đóng khi Done-when đạt; `backlog query goal <id>` cho thấy hàng còn mở.

**Bỏ hoặc làm rõ:** vai P1–P3 (điểm 10), người đặt `ceiling` (điểm 11), chữ "vision" trùng tên (`p-6ghv7ioeae`), hàng lỗi
thời `p-7fdjwopmmw` và câu chữ lệnh 12-04 (`p-rmyasec76q`).

```mermaid
flowchart TD
  V[vision: README] --> M[mission: D-ADR0035]
  M --> T[strategic theme: GA..GE, owner xếp hạng]
  T --> G[goal cụ thể: Done-when, hạng, component]
  G --> W[work item: trỏ goal, gắn theo component]
  W --> P[pull_order: chọn việc]
```

## 7. Danh mục hạng mục `{#tasks}`

### A1. Chỗ ở của theme `{#task-theme-home}`
Theme có một chỗ ở, thứ hạng, trạng thái, ngày xem lại; `standing-orders.md` trỏ tới đó. Hàng `p-o3dux35b5f`.
Verify: mỗi theme active đọc được ở một chỗ; không lệnh vận hành nào trong file theme.

### A2. Goal mang component và bước đóng `{#task-goal-components}`
Goal mang danh sách component; hàng gắn tất định theo component sở hữu; goal đóng khi Done-when đạt. Mở rộng cửa
`fgos backlog` hiện có (L10). Hàng `p-e6l64hhbvn`.
Verify: test cố định: một hàng thuộc component của goal active được `pull_order` xếp vào goal đó.

### A3. Goal ứng viên `{#task-goal-candidates}`
pkm gom hàng mở thành cụm, cộng theme đã có, đề xuất goal và hàng của nó; owner duyệt. Cần phép đo độ chính xác khớp goal.
Verify: báo cáo đề xuất sinh ra mà không ghi gì vào store; sau khi duyệt, `fgos backlog query goals` không rỗng.

### A4. Làm rõ P1–P3 và `ceiling` `{#task-priority-ceiling}`
Một câu trong work-item spec cho mỗi thứ: ai đặt, máy đọc làm gì.
Verify: spec work-item nêu rõ; `plans/backlog.md` không còn hiển thị một tín hiệu xếp hạng mà máy không dùng, hoặc ghi rõ nó chỉ để xem.

### A5. Sửa portfolio và tên `{#task-portfolio-fixes}`
`p-6ghv7ioeae`, `p-rmyasec76q`. Việc của thư ký và chủ doc.

## Hand-off

Chưa đủ điều kiện chuyển planner: điểm 7–11 còn mở.
