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

- Vòng 1 (2026-12-20, shaper `goal-chain`). Scout điểm 7–11. Ba phát hiện đổi hình thiết kế:
  (a) gắn hàng theo component vượt quá xa: 13 hàng của goal 1 nằm ở 7 area, các area đó giữ ~120 file hàng;
  (b) `pull_order` không kéo hàng không có `ceiling`, nên một goal active có hàng không `ceiling` không làm gì chạy;
  (c) cửa `fgos backlog` không có cờ ghi trường `goal` của hàng (chỉ sửa tay rồi `import`).
- Đã rõ từ doctrine có sẵn (không hỏi): thư ký ghi danh sách goal và `ceiling` theo lệnh owner (`core/skills/fgos-secretary/SKILL.md` dòng 111–112);
  P1–P3 không còn là khoá xếp hạng (D-ADR0095, `docs/platform/supervision/spec.md` dòng 246).
- Đang chờ owner (bốn câu, gom một lần): **q-kysu2mefsr** chỗ ở theme (điểm 7), **q-dpax7yvggt** cách hàng gắn goal (điểm 8),
  **q-ejr74cyezo** goal mang `ceiling` (điểm 11), **q-ahlxx4jjtq** Done-when goal 1 (điểm 9). Mặc định nếu không trả lời trước
  2026-12-22 01:00 UTC: theo phương án A của mỗi câu.
- Điểm 10 (P1–P3): owner mở lại ở vòng 2 ("P1-P3 phải có tác động"); quyết định tạm "chỉ hiển thị" của vòng 1 bị bỏ. Đang hỏi owner trong chat P1–P3 vào chuỗi khoá ở đâu.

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
| 7 | Theme có cần máy đọc không | **Hỏi owner: q-kysu2mefsr** | Không gì trong code đọc theme; `pull_order` chỉ đọc goal theo `goalRank`. Theme hôm nay nằm trong các lệnh 12-04 → 12-07 của `plans/standing-orders.md`, lẫn với lệnh vận hành. Đề xuất A: một file văn xuôi dưới `plans/` thư ký giữ (hạng, trạng thái, ngày xem lại, lời owner); goal ghi theme trong `why`. B: theme thành item trong store, goal trỏ `parent`, có kiểm thứ hạng. Hàng `p-o3dux35b5f` |
| 8 | Ai ghi goal, hàng gắn goal thế nào | Ai ghi: **rõ** (thư ký, theo lệnh owner, `fgos-secretary` dòng 112). Cách gắn: **hỏi owner: q-dpax7yvggt** | Scout vòng 1: gắn tất định theo component vượt quá xa: 13 hàng của goal 1 nằm ở `supervision`, `session-host`, `runner`, `seat-binding`, `execution-core`, `packaging-distribution`, `session-rotation`; các area đó giữ ~120 file hàng; 120 file khác `area: unplaced`. `pull_order` đã đọc trường `goal` lưu trên hàng (`pull_order.rs` dòng 268), nhưng cửa không có cờ ghi nó (`backlog-door.v1.json`: không có `--goal`; chỉ `import` từ frontmatter). Đề xuất A: trường `goal` tường minh, ghi qua `fgos backlog set <row> --goal <id>`; component và pkm chỉ đề xuất ứng viên; thư ký ghi sau khi owner duyệt danh sách hàng của goal |
| 9 | Goal đầu tiên: "vòng đời seat và account ổn định" (GB) | Owner đồng ý goal; **Done-when hỏi owner: q-ahlxx4jjtq** | Đề xuất: (1) 7 ngày, lần bật session supervisor/keeper kết thúc `start-failed`/`start-refused` ≤ 2% số wake (`fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.outcome`; ngày 12-17 là 71 lỗi / 12 thành công, theo `p-7km3tedgez`); (2) mọi lần bật lỗi nêu nguyên nhân, không còn mã exit trần; (3) 13 hàng dưới đây `done` hoặc `wontfix` có lý do. Kho friction rỗng cho lỗi này, nên chỉ có metric wake. Component: `terminal-control`, `session-host` (gồm session-rotation), `seat-binding`, `derive-executor-facts`, `execution-doctor-judgments`, phần runner chuyển account. Hàng: `p-7km3tedgez`, `p-7r4yxkqx3e`, `p-73gjgsa63q`, `p-kijsxfuiy5`, `p-sozeraj6zq`, `p-v2x355vbgr`, `p-ufgicxjfij`, `p-455xuspko7`, `p-uykdzhkrp5`, `p-2otwq4fuc5`, `p-zyxiffe2kh`, `p-u7t6ws4ezy`, `p-kkkgpg6dzc` |
| 10 | Vai trò P1–P3 | **Mở lại theo owner (vòng 2): P1–P3 phải có tác động; đang hỏi vị trí** | Hôm nay: ra khỏi thứ tự kéo theo `ds-3in4yb5thk` D4/D5 (council 2026-11-26, owner chọn "B with C" 15:41) và D-ADR0095 (`docs/platform/supervision/spec.md` dòng 246); lý do lúc đó: công thức cũ ghi đè P của người bằng điểm agent tự chấm, và P bị dùng như tín hiệu kép; goal được coi là thay thế. Nhưng store có 0 goal, nên hôm nay ngoài P0 và việc gỡ tắc, thứ tự kéo thực chất là **theo tuổi**: P1 và P3 như nhau. Owner (vòng 2): "rõ ràng P1-P3 phải có tác động". Đổi D-ADR0095 là đổi quyết định đã duyệt; vị trí chính xác trong chuỗi khoá thuộc `ds-sknrxghtdg`. Bỏ quyết định tạm "chỉ để hiển thị" của vòng 1 |
| 11 | Ai đặt `ceiling` | Ai: **rõ** (thư ký, khi lệnh owner nói tới đâu, `fgos-secretary` dòng 111). Goal mang ceiling: **hỏi owner: q-ejr74cyezo** | Chỉ 7 hàng có `ceiling`; `pull_order` không kéo hàng không có `ceiling` (`supervision/spec.md` dòng 246), nên goal active mà hàng không `ceiling` thì không chạy gì. Đề xuất A: goal có `ceiling` riêng; hàng thuộc goal active dùng `ceiling` của goal nếu không có của chính nó. B: thư ký ghi `ceiling` từng hàng lúc gắn |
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

- 2026-12-20 Vòng 1 (shaper `goal-chain`). Scout điểm 7–11 (dẫn chứng trong §3). Hỏi owner bốn câu gom một lần:
  q-kysu2mefsr (điểm 7), q-dpax7yvggt (điểm 8), q-ejr74cyezo (điểm 11), q-ahlxx4jjtq (điểm 9); mặc định A nếu không trả lời
  trước 2026-12-22 01:00 UTC. Điểm 10 shaper tự quyết tạm (giữ P1–P3 để hiển thị). Đề xuất trước "gắn hàng tất định theo
  component" bị thay bằng "component chỉ đề xuất, `goal` ghi tường minh" vì vượt ~10 lần trên goal 1.

- 2026-12-20 Vòng 2. Owner: "P1–P3 không còn dùng để chọn việc (D-ADR0095) nghe có vẻ không đúng nhỉ, vậy cái gì sẽ ảnh
  hưởng? đã chốt rồi hay để làm sau. nhưng rõ ràng P1-P3 phải có tác động". Shaper: đã chốt (D-ADR0095, gốc `ds-3in4yb5thk`
  D4/D5), nhưng với 0 goal thì thứ tự kéo hôm nay thực chất theo tuổi. Bỏ quyết định tạm của vòng 1; hỏi owner vị trí của
  P1–P3 trong chuỗi khoá.

## 6. Thiết kế đề xuất `{#design}`

Đề xuất. Owner đã đồng ý điểm 1–5 ở §3 (chưa D-ID). Các phần đánh dấu (A) theo phương án khuyến nghị của câu hỏi đang chờ;
đổi nếu owner chọn khác.

**Chuỗi:** vision → mission → **strategic theme** (ưu tiên của giai đoạn, lời owner, vài tuần tới một quý) → **goal** (kết
quả cụ thể, phẳng, thuộc một theme, Done-when đo được, thứ hạng, `ceiling`) → work item (trỏ một goal qua trường `goal`).

**Theme (A, q-kysu2mefsr):** một file văn xuôi dưới `plans/`, thư ký giữ: mỗi theme có hạng, trạng thái, ngày xem lại, lời
owner. `standing-orders.md` chỉ giữ lệnh vận hành và trỏ tới file đó. Máy không đọc theme; goal ghi theme trong `why`; thư
ký đặt `--goal-rank` theo thứ tự theme.

**Goal:** item `workType: goal` đã có (`--goal-rank`, `--reviewed`, `--active`). Thư ký ghi theo lệnh owner (doctrine có
sẵn). Mỗi goal mang Done-when đo được, theme trong `why`, và (A, q-ejr74cyezo) một `ceiling` mà hàng của nó thừa hưởng nếu
hàng không có `ceiling` riêng. Goal đóng khi Done-when đạt; `fgos backlog query goal <id>` cho thấy hàng còn mở.

**Gắn hàng (A, q-dpax7yvggt):** trường `goal` tường minh trên hàng, ghi qua `fgos backlog set <row> --goal <id>` (một cờ mới
trên verb có sẵn, L10). Component sở hữu (`area`, `fgos coding authority locate`) và cụm pkm chỉ **đề xuất** hàng ứng viên
và goal ứng viên trong một báo cáo không ghi store; owner duyệt; thư ký ghi. Hàng sinh từ việc của goal (`discovered-from`)
được đề xuất vào goal đó.

**Chọn việc:** `pull_order` không đổi thứ tự khoá (P0, flow-blocker, một slot không goal, goal theo hạng, tuổi); chỉ đổi phép
kiểm `ceiling` để đọc `ceiling` của goal (A, q-ejr74cyezo).

**P1–P3:** có tác động lên thứ tự kéo (owner, vòng 2); vị trí đang hỏi (điểm 10). P0 vẫn là khoá expedite, chỉ owner đặt.

**Goal đầu tiên:** "vòng đời seat và account ổn định", theme GB, Done-when theo q-ahlxx4jjtq, 13 hàng ở §3 điểm 9 là danh
sách đầu.

```mermaid
flowchart TD
  V[vision: README] --> M[mission: D-ADR0035]
  M --> T[strategic theme: file văn xuôi, thư ký giữ]
  T -. thứ tự .-> G[goal: Done-when, goal-rank, ceiling]
  C[component + cụm pkm] -. đề xuất .-> R[báo cáo ứng viên]
  R -->|owner duyệt, thư ký ghi --goal| W[work item: goal]
  G --> W
  W --> P[pull_order: ceiling hàng hoặc của goal]
```

## 7. Danh mục hạng mục `{#tasks}`

### A1. Chỗ ở của theme `{#task-theme-home}`
Một file theme dưới `plans/` (hạng, trạng thái, ngày xem lại, lời owner); `standing-orders.md` trỏ tới đó. Hàng
`p-o3dux35b5f`. Chờ q-kysu2mefsr. Không code (A). Việc của thư ký (portfolio file).
Verify: sáu theme đọc được ở một chỗ; không lệnh vận hành nào trong file theme; `standing-orders.md` không còn thứ tự theme.

### A2. Ghi `goal` của hàng qua cửa, goal mang `ceiling` `{#task-goal-attach}`
Thêm `--goal <id>` (và `--goal` rỗng để gỡ) vào `fgos backlog set`; từ chối khi id không phải item `workType: goal`. Phép kiểm
`ceiling` của `pull_order` đọc `ceiling` của goal active khi hàng không có của riêng nó. Hàng `p-e6l64hhbvn`. Chờ
q-dpax7yvggt, q-ejr74cyezo. Component: `work-item` (cửa), `supervision` (`pull_order`).
Verify: test trong `packages/supervision/rust/tests/pull_order.rs`: hàng không `ceiling`, gắn goal active có `ceiling:
execute`, được kéo ở stage `execute`; test cửa: `set --goal` tới item không phải goal bị từ chối.

### A3. Báo cáo goal và hàng ứng viên `{#task-goal-candidates}`
Từ `area`/component và cụm pkm, sinh báo cáo đề xuất (goal ứng viên, hàng cho mỗi goal active), không ghi store. Owner duyệt,
thư ký ghi. Có thể dùng chung đầu vào với `ds-h3mryszto4` (đồ thị cạnh). Cần phép đo độ khớp: trên goal 1, tỉ lệ ứng viên
đúng so với 13 hàng đã biết.
Verify: báo cáo sinh ra mà store không đổi; trên goal 1, báo cáo chứa đủ 13 hàng đã biết.

### A4. P1–P3 có tác động `{#task-priority}`
Đưa P1–P3 vào chuỗi khoá của `pull_order` ở vị trí owner chọn (điểm 10); thay D-ADR0095 bằng một D-ADR mới, không sửa tại chỗ.
Chờ câu trả lời điểm 10; có thể chuyển cho `ds-sknrxghtdg` nếu owner muốn gộp vào thứ tự giá trị.
Verify: test trong `packages/supervision/rust/tests/pull_order.rs`: hai hàng cùng goal, cùng số việc gỡ được, P1 được kéo trước P3.

### A5. Ghi goal đầu tiên `{#task-first-goal}`
Thư ký ghi goal 1 (Done-when theo q-ahlxx4jjtq, theme GB, hạng 1, `ceiling` theo q-ejr74cyezo), rồi gắn 13 hàng qua cửa A2.
Cần A2 xong. Việc của thư ký, không code.
Verify: `fgos backlog query goals` có goal 1 active; `fgos backlog query goal <id>` trả 13 hàng.

### A6. Sửa portfolio và tên `{#task-portfolio-fixes}`
`p-6ghv7ioeae` (chữ "vision" trùng tên), `p-rmyasec76q` (`p-7fdjwopmmw` lỗi thời, câu chữ lệnh 12-04). Việc của thư ký và
chủ doc. `p-28dd950c` (multi-focus): đã thoả bởi "nhiều goal active theo hạng" của `pull_order`; đề xuất đóng khi plan của
discussion này xong.

## Hand-off

Chưa đủ điều kiện chuyển planner: chờ q-kysu2mefsr, q-dpax7yvggt, q-ejr74cyezo, q-ahlxx4jjtq. Điểm 1–5 cần giữ ổn thêm một vòng
rồi mới mint D-ID.
