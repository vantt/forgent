---
id: ds-h3mryszto4
title: "Backlog hiểu ý nghĩa: cạnh quan hệ có kiểu, đề xuất từ pkm, xếp hạng trên phụ thuộc thật"
status: open
source:
  - p-ma642qgxb6
created: 2026-12-20
---
# Backlog hiểu ý nghĩa: cạnh quan hệ có kiểu, đề xuất từ pkm, xếp hạng trên phụ thuộc thật

Bound row: `p-ma642qgxb6` (P2, area `work-item`). Nguồn: cuộc trao đổi owner với một phiên Claude, 2026-12-20.

## 1. Trạng thái hiện tại

- Vòng 0 (2026-12-20). Chưa có quyết định nào được owner chốt. Có một bộ **đề xuất** (mục 6) chờ owner xác nhận từng điểm.
- Đã làm: mở hàng `p-ma642qgxb6` chứa 17 use case; đọc code và spec để biết hiện trạng (mục 2 và mục 3).
- Đang mở: sáu điểm ở mục 3 (hàng đánh dấu "chưa rõ"). Chưa gửi câu hỏi nào vào kho câu hỏi: shaper gửi bằng `fgos questions ask` khi start.
- Owner muốn: gom **tất cả** use case vào **một plan lớn** (để `draft`; plan `ready` sẽ bị fg-server nhận ngay).

## 2. Mục tiêu và đề bài

Hôm nay mỗi hàng backlog có các cạnh `dependsOn` và `parent` do người hoặc agent ghi tay; hệ chỉ kiểm tra chu trình
(`packages/work-item/rust/src/model/checks.rs`). `fgos backlog query ready` và `top-unblock` vì vậy xếp hạng trên những cạnh
mà người ta nhớ viết: thiếu một cạnh thì blocker thật bị giấu; thừa một cạnh chặn thì một hàng biến khỏi `ready` mà không ai
biết. pkm chỉ được dùng ở một chỗ hẹp: không gian `rows` kiểm tra hàng mới có gần như trùng một hàng mở không (từ chối từ
0.956, khuyên từ 0.91; `docs/platform/agent-context-engine/spec.md`). Đo ở
`plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md` cho thấy điểm tương đồng
tìm được trùng lặp, nhưng không phân biệt được "liên quan" với "nhiễu" (dưới 0.90, 76–99% hàng mới nhận được gợi ý), bỏ sót
hai cặp trùng cùng nguyên nhân khác lời văn (0.876–0.890, hạng 3 đến 174), và vì đối xứng nên không nói được ai chặn ai.
Mục tiêu: backlog **hiểu ý nghĩa** của hàng (tìm hàng liên quan, trùng theo nguyên nhân, phụ thuộc thật) để thứ tự và impact dựa
trên một đồ thị ràng buộc đúng, theo nguyên tắc: **pkm sinh ứng viên; tín hiệu tất định và một bước phán xét gán kiểu, hướng,
bằng chứng; máy chỉ tự ghi cạnh không chặn; mọi cạnh chặn do người hoặc thư ký duyệt.** Phạm vi là một plan lớn gồm 17 use
case chia bốn nhóm (mục 7).

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Graph engine cho cạnh đã duyệt: `fgos-graph` hay graph của pkm | **Đề xuất: `fgos-graph`** | Chờ owner xác nhận. Lý do ở mục 6 |
| 2 | Kho cạnh (kể cả cạnh đề xuất) ở work-item, event store | Owner đã nói "đúng rồi" ở cuộc trao đổi | Cần ghi thành D-ID khi owner xác nhận lại trong discussion |
| 3 | Phép đo recall@k trên các cạnh `dependsOn` đã khai báo | Chưa làm | Quyết định pkm có đáng làm tầng recall cho phụ thuộc hay không |
| 4 | Không gian tìm kiếm cho corpus rộng (hàng đã `done`, plan) | Chưa rõ | `rows` chỉ chứa hàng mở và ngưỡng chỉ đo trên đó; spec cấm trộn corpus vào một index |
| 5 | Ai duyệt cạnh chặn: owner, thư ký, hay lead của plan chứa hàng | Chưa rõ | Cần owner chọn; ảnh hưởng chi phí chờ người |
| 6 | Bước phán xét kiểu và hướng: LLM nào, qua cửa nào, tốn bao nhiêu | Chưa rõ | Phải theo `executor dispatch`; chưa nghiên cứu |
| 7 | pkm có tool `related` (lai) và cạnh `mentions`, `replaces`, `amends`: xếp hạng ứng viên của nó có tốt hơn vector thuần không | Chưa kiểm tra | Phạm vi của phase đo |
| 8 | `semantic-search` hiện chỉ lộ `in_force` và `findings` của graph index; mọi tool đồ thị khác cần mở cửa mới | Rõ (đọc code) | Chỉ cần nếu #7 cho kết quả tốt |
| 9 | Use case 12 (khớp hàng với goal, soi trôi sang mission #3) | Giả thuyết | Chưa có phép đo nào; cần owner quyết có giữ trong plan không |

Prior art cần đọc trước khi thiết kế (RUL: before-touching-code): `git log -S` trên `relatesTo`, `discoveredFrom`,
`computeImpact`, triage STR21 (đã retired trước `468c61e7a6`), và mục "Lịch sử quyết định" của
`docs/platform/work-state/spec.md`. Spec work-state nói `intent` đã retired còn `priority` do discovery tính; chưa kiểm tra
phần `priority` còn sống hay không.

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| — | (chưa có; xem mục 6 cho các đề xuất chờ chốt) | — | — |

## 5. Q&A log

- 2026-12-20 00:49 Owner hỏi backlog đã dùng pkm và graph của pkm để tự gán phụ thuộc, xếp theo impact chưa. Trả lời (đã đọc code): chưa; pkm chỉ dùng kiểm trùng.
- 2026-12-20 00:5x Owner nhờ đánh giá cơ hội dùng pkm. Trả lời: pkm làm tầng ứng viên; điểm tương đồng nhiễu và đối xứng (bằng chứng ở mục 2).
- 2026-12-20 00:5x Owner nhờ liệt kê use case, rồi gom thành một plan lớn. Đã gom 17 use case (mục 7) và mở hàng `p-ma642qgxb6`.
- 2026-12-20 00:5x Owner hỏi nền tảng graph là của pkm hay `fgos-graph`, dặn "phải có quan điểm". Trả lời: `fgos-graph` (mục 6, điểm 1).
- 2026-12-20 01:01 Owner chọn tự mở shaper trên máy này (không qua thư ký hay supervisor), nhờ soạn sẵn DISCUSSION.md đầu tiên.

## 6. Thiết kế đề xuất `{#design}`

Toàn bộ mục này là **đề xuất**, chưa phải thiết kế đã chốt.

1. **Một graph engine, một nguồn sự thật.** Cạnh đã duyệt sống trong event store của work-item; `fgos-graph` (`packages/graph`)
   tính tầng, chu trình, đường tới hạn, nhóm độc lập. Lý do: (a) graph pkm dựng từ các note Markdown (`index build` ra
   `.kg/graph.db`) mà file hàng chỉ được render lúc `checkpoint`, nên graph đó trễ so với event store và không thấy cạnh vừa
   đề xuất; L3 nói truth ở JSONL, db là view, nên một view thứ hai cho cùng dữ kiện là phình ra; (b) `graph.v1.json` đã có
   kiểu cạnh `depends-on`, `parent-child`, `waits-for`, `related` (`related`: cùng nhóm, không xếp tầng) mà work-item chưa
   dùng hết; (c) 484 hàng mở, giới hạn engine là 20000 nút, tính trong bộ nhớ trên view hiện tại; (d) `fgos-graph` có xếp tầng,
   đường tới hạn, cặp loại trừ mà tôi chưa tìm thấy truy vấn tương ứng ở pkm (chưa xác minh là pkm thiếu hẳn). Graph pkm
   xứng đáng cho đồ thị tri thức của tài liệu (decision, spec, luật có ngày hiệu lực), không cho thứ tự công việc.
2. **Pkm là tầng recall.** Hàng xóm gần nghĩa qua `Ask::Note`, xếp theo **thứ hạng** chứ không theo ngưỡng điểm. Tín hiệu tất
   định đi kèm: id nhắc trong văn bản (`p-…`, plan dir, `D-ADR…`), component sở hữu (không gian `authority`), footprint chồng nhau.
3. **Cạnh có kiểu, có hướng, có bằng chứng, có trạng thái "đề xuất".** Máy chỉ tự ghi cạnh `related`. Cạnh chặn
   (`depends-on`, `waits-for`) luôn là đề xuất chờ duyệt, nên kiểm tra chu trình hiện có vẫn chạy trước khi nhận. Lý do bất
   đối xứng: thiếu một cạnh thì hàng chạy sớm và impact thấp (sửa được); thừa một cạnh chặn thì hàng biến khỏi `ready` âm thầm.
4. **Corpus rộng là một không gian mới**, có ngưỡng và phép đo riêng (không nhét vào `rows`): spec semantic-search nói điểm số
   chỉ so được trong không gian đã đo nó.
5. **Phase đo đi trước**: recall@k của các cạnh `dependsOn` đã khai báo trong top-k hàng xóm pkm; nếu thấp thì phase phụ thuộc
   chỉ dựa trên tín hiệu tất định.

```mermaid
flowchart LR
  A[hàng mới hoặc hàng đổi] --> B[pkm: top-k hàng xóm]
  A --> C[tín hiệu tất định: id, component, footprint]
  B --> D[bước phán xét: kiểu, hướng, bằng chứng]
  C --> D
  D -->|không chặn| E[tự ghi cạnh related]
  D -->|chặn| F[cạnh đề xuất]
  F -->|người duyệt| G[event store work-item]
  E --> G
  G --> H[fgos-graph: tầng, chu trình, impact]
```

## 7. Danh mục hạng mục `{#tasks}`

Tám hạng mục ứng viên cho một plan lớn; số trong ngoặc là use case của hàng `p-ma642qgxb6`.

### T0. Phép đo nền `{#task-measure}`
Recall@k của cạnh `dependsOn` đã khai báo; kiểm tra tool `related` của pkm; đo nhiễu trên corpus hiện tại. Chặn T4, T5.
Verify: một báo cáo đo trong `reports/` của plan, có bảng recall@1/3/5/10.

### T1. Kiểu cạnh, trạng thái đề xuất, cửa duyệt `{#task-edge-kinds}` (5, 16)
Mở rộng work-item door: kiểu `waits-for`, `related`, `duplicates`, `supersedes`; trạng thái "đề xuất"; verb duyệt; đánh dấu
cũ khi hàng hoặc cạnh đổi. Mở rộng cửa hiện có, không đắp cạnh bên (L10); đổi contract thì chuyển mọi caller cùng lúc.
Verify: `packages/work-item/contracts/backlog-door.v1.json` cập nhật và test của contract xanh.

### T2. Tín hiệu tất định `{#task-deterministic-signals}` (6, 7, 9)
Link ngầm từ văn bản, va chạm footprint và component, thiếu thứ tự giữa hàng con cùng cha. Làm trước pkm vì chắc nhất.
Verify: bộ nhãn từ cạnh đã khai cho thấy precision của từng tín hiệu.

### T3. Hàng liên quan lúc thêm hàng, gom cụm, area tự động `{#task-related-at-add}` (1, 3, 4)
Top-3 theo hạng với lý do một dòng, báo cáo cụm trên các hàng mở, gợi ý area cho hàng `unplaced` qua không gian `authority`.
Verify: `fgos backlog add` trả hàng liên quan; báo cáo cụm sinh ra mà không ghi gì.

### T4. Không gian corpus rộng `{#task-wide-space}` (2, 8, 14)
Một không gian mới trong `packages/semantic-search/spaces.v1.json` cho hàng `done` và plan, ngưỡng đo riêng; dùng cho trùng
theo nguyên nhân, kiểm tra cạnh đã khai, hàng cũ đã được làm. Chờ T0.
Verify: phép đo ngưỡng như `measure-advice-floor.md`.

### T5. Bước phán xét và đề xuất cạnh từ pkm `{#task-judge}` (5, 11)
Hàng xóm pkm giao với tín hiệu T2, bước phán xét gán kiểu, hướng, bằng chứng, ghi thành cạnh đề xuất. Chờ T0 và T1.
Verify: precision của đề xuất trên bộ nhãn; không cạnh chặn nào được ghi mà chưa duyệt.

### T6. Impact và giải thích thứ tự `{#task-impact}` (10, 11, 13)
`top-unblock` trên đồ thị có cạnh đã duyệt; phát hiện chặn ngầm; `backlog query order` giải thích vì sao A trước B, nêu cạnh
và bằng chứng. Đọc từ `fgos-graph` như hôm nay.
Verify: `fgos backlog query top-unblock` đổi thứ hạng khi thêm một cạnh đã duyệt (test cố định).

### T7. Sức khoẻ backlog và chỉ số `{#task-health}` (12, 15, 17)
Tách hoặc gộp hàng, chỉ số chất lượng đồ thị (tỉ lệ hàng không có cạnh, hàng `ready` có hàng xóm chưa xong), khớp goal nếu
owner giữ use case 12. Cuối plan, để đo xem hướng có hiệu quả không.
Verify: chỉ số in ra một lệnh đọc, đối chiếu trước và sau T1–T6.

Thứ tự gợi ý (không ràng buộc): T0 song song T1 và T2; T3 và T6 là giá trị nhanh; T4 và T5 sau T0; T7 cuối.
Mọi hạng mục đều là mở rộng QUA cửa hiện có (L10); plan phải ghi mục "Unattended run" khi lên `ready`.

## Hand-off

Chưa đủ điều kiện chuyển planner: owner chưa xác nhận các đề xuất ở mục 6 và chưa trả lời các điểm 5, 6, 9 ở mục 3.
