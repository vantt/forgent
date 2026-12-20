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

Ngày 2026-12-20 owner tách discussion này thành ba ("tách thành 3 shaper có phụ thuộc thứ tự"). Đây là **phần 2 trong 3**,
chạy song song với phần 1:

1. `ds-paus4buons-goal-chain-themes-and-goals`: chuỗi vision → mission → strategic theme → goal → work item (hàng
   `p-e6l64hhbvn`). Làm trước.
2. **`ds-h3mryszto4` (discussion này): đồ thị cạnh có kiểu, đề xuất từ pkm.** Không chờ phần 1.
3. `ds-sknrxghtdg-next-work-value-order`: một thứ tự giá trị (hàng `p-77sfl6uiyu`). Cần phần 1; dùng phần này khi có.

Phần goal và thứ tự giá trị đã chuyển đi; §5 giữ nguyên lịch sử trao đổi.

## 1. Trạng thái hiện tại

- Vòng 5 (2026-12-20). Tách ba phần theo lệnh owner. Discussion này giữ phần **đồ thị cạnh**: kiểu cạnh, trạng thái đề xuất,
  cửa duyệt, tín hiệu tất định, pkm làm tầng recall, không gian corpus rộng, bước phán xét, phép đo nền. Mục tiêu tối thượng,
  sáu tiêu chí, chuỗi goal chuyển sang `ds-paus4buons` và `ds-sknrxghtdg` (§3 điểm 13–32 cũ).
- Còn chờ owner: `q-pz74rkggf3` (Q1, kho cạnh và engine), `q-rkf62y32md` (Q2, ai duyệt cạnh chặn), `q-oi4vihujeg` (Q3, bước
  phán xét LLM). Mỗi câu ghi sẵn mặc định; mặc định chỉ ghi là tạm.
- Không chặn bởi câu hỏi: điểm 3, 4, 7 là việc đo của T0.
- Vai của đồ thị trong mục tiêu chung: điều kiện cần cho thứ tự giá trị (không chọn việc bị chặn, đếm đúng việc gỡ chặn,
  tiêu chí 4 của `ds-sknrxghtdg`). Hôm nay `backlog query order` trả 480 hàng ở tầng 0 và 3 hàng ở tầng 1: đồ thị gần như
  rỗng.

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

**Đặt trong mục tiêu chung (owner, vòng 2):** hệ chọn việc tiếp theo cho value và impact tốt nhất (`ds-sknrxghtdg`), với goal
là thước đo (`ds-paus4buons`). Đồ thị cạnh đúng là điều kiện cần của thứ tự đó, chưa phải điều kiện đủ; discussion này chỉ
lo cho đồ thị đúng.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Graph engine cho cạnh đã duyệt: `fgos-graph` hay graph của pkm | **Đề xuất: `fgos-graph`**; hỏi `q-pz74rkggf3` (Q1) {#Q1} | `fgos coding authority locate` trả component `graph` (kernel, core) làm chủ cạnh có kiểu |
| 2 | Kho cạnh (kể cả cạnh đề xuất) ở work-item, event store | Owner đã nói "đúng rồi" ở cuộc trao đổi; xác nhận lại trong Q1 | D-ID chỉ khi giữ ổn qua hơn một vòng |
| 3 | Phép đo recall@k trên các cạnh `dependsOn` đã khai báo | Chưa làm | Quyết định pkm có đáng làm tầng recall cho phụ thuộc hay không |
| 4 | Không gian tìm kiếm cho corpus rộng (hàng đã `done`, plan) | Chưa rõ | `rows` chỉ chứa hàng mở và ngưỡng chỉ đo trên đó; spec cấm trộn corpus vào một index |
| 5 | Ai duyệt cạnh chặn: owner, thư ký, hay lead của plan chứa hàng | Hỏi `q-rkf62y32md` (Q2) {#Q2}; đề xuất: thư ký duyệt theo lô, owner chỉ thấy cạnh tranh chấp | Ảnh hưởng chi phí chờ người (ưu tiên 2) |
| 6 | Bước phán xét kiểu và hướng: LLM nào, qua cửa nào, tốn bao nhiêu | Hỏi `q-oi4vihujeg` (Q3) {#Q3}; đề xuất: LLM chỉ trên ứng viên đã lọc, có ngân sách | `fgos dispatch decide --for judge` hôm nay trả `unavailable` (không executor), nên chạy inline nếu plan không đăng ký capability; plan không được pin model |
| 7 | pkm có tool `related` (lai) và cạnh `mentions`, `replaces`, `amends`: xếp hạng ứng viên của nó có tốt hơn vector thuần không | Chưa kiểm tra | Phạm vi của phase đo |
| 8 | `semantic-search` hiện chỉ lộ `in_force` và `findings` của graph index; mọi tool đồ thị khác cần mở cửa mới | Rõ (đọc code) | Chỉ cần nếu #7 cho kết quả tốt |
| 9 | Use case 12 (khớp hàng với goal, soi trôi sang mission #3) | **Chuyển sang `ds-paus4buons`** (goal ứng viên, gắn hàng) và `ds-sknrxghtdg` (tiêu chí 1, 2); `q-7n2k4mwrfr` (Q4) {#Q4} đã huỷ | — |
| 10 | Quan hệ đã có trong work-item | Rõ (đọc contract) | `backlog link` đã có `--depends-on`, `--parent`, `--discovered-from`, `--merged-into`, `--source` (`packages/work-item/contracts/backlog-door.v1.json`). `merged-into` gần nghĩa `duplicates`: T1 phải mở rộng các cờ này, không thêm kiểu trùng nghĩa (L10) |
| 11 | Prior art điểm số tự tính | Rõ (git) | `priority-formula.mjs` (tsk-4y5, 2026-07-31) xoá trong `ff458fddbb` (2026-12-16) cùng `graphMetrics`, `computedSchedule`, không có kế nhiệm. Bài học (`docs/knowledge/work-item-priority-calculated-formula-and-intent-s-retiremen/`): trục `urgent` vắng ở 98.8% hàng, 69% hàng dồn về giá trị tệ nhất. Ràng buộc: T6/T7 đo độ phủ đầu vào trước khi xếp hạng theo nó |
| 14 | Q2 làm rõ: "duyệt" hôm nay chưa tồn tại | Rõ (đọc contract) | Mọi head và coach được chạy `backlog link` (`head-permissions.v1.json`); cửa chỉ kiểm tra chu trình, cạnh có hiệu lực ngay. "Duyệt" chỉ là bước mới cho cạnh chặn do **máy** đề xuất (T5), trước khi cạnh đó tác động `ready`/`pull_order`. Cạnh agent hay người tự ghi giữ như cũ |
| 15 | Q1 làm rõ: pkm đã có đúng "hỏi 2 bước" | Rõ (đọc code pkm) | `search` lai (BM25 + vector + tiêu đề, trộn RRF) gieo hạt giống, `related` lan PageRank cá nhân hoá trên graph có loại, cạnh mang lớp `accepted`/`proposed`/`superseded` (trọng số 1.0/0.5/0.3); `neighbors`/`reach` đi cạnh có loại. Đây là tầng **hỏi** tốt, không phải kho sự thật: graph pkm dựng lại từ Markdown. Hướng: kho ở work-item, `fgos-graph` tính thứ tự; pkm index hàng và cạnh (gồm cạnh đề xuất) để hỏi. Một nguồn, hai cách đọc |
| 16 | `fgos-graph` lặp việc | Rõ (đọc code) | `top_unblock` và `goal_scope` (`packages/work-item/rust/src/query/unblock.rs`) tự đi bao đóng phụ thuộc, chỉ theo `depends_on` (bỏ `parent`, `waits-for`). Cải thiện: thêm truy vấn bao đóng (tổ tiên/hậu duệ, số hàng gỡ chặn), kiểm "cạnh này có tạo chu trình không" trước khi nhận, cạnh thừa (rút gọn bắc cầu); chuyển các chỗ tự đi sang đó (L10) |
| 13 | Điểm 13–32 cũ (tiêu chí giá trị, hệ goal, theme, chuỗi vision → work item, `goalTier`, quy mô) | **Đã chuyển** (vòng 5) | Sang `ds-paus4buons` (chuỗi goal) và `ds-sknrxghtdg` (thứ tự giá trị); lịch sử ở §5 |
| 12 | Prior art đồ thị cạnh có kiểu | Rõ (git) | Plan `work-graph-intelligence` (2026-07-17/18, `033ec6acbb`..`84a71355a5`): cycle guard ở cửa ghi duy nhất, đồ thị cạnh có kiểu gộp deps+parent, `discoveredFrom` do runner báo qua kênh report-not-write. Planner đọc lại trước khi thiết kế T1/T5: kênh report-not-write là mẫu sẵn cho "máy đề xuất, không tự ghi" |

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
- 2026-12-20 11:37 Shaper (vòng 1) soát prior art (mục 3, hàng 10–12) và gửi bốn câu hỏi gộp: `q-pz74rkggf3` (Q1), `q-rkf62y32md` (Q2), `q-oi4vihujeg` (Q3), `q-7n2k4mwrfr` (Q4). Chờ owner.
- 2026-12-20 Owner hỏi shaper có hiểu mục tiêu tối thượng không. Shaper trả lời: thứ tự nhận việc đúng để máy tự vận hành, hỏi lại đích là thứ tự cho máy hay để owner hiểu backlog. Owner: "mục tiêu đúng: làm việc gì tiếp theo mà tạo ra outcome value và make impact tốt nhất (theo các tiêu chí)".
- 2026-12-20 Shaper đề xuất sáu tiêu chí (goal/`goalRank`, mission, bậc ưu tiên sản phẩm, impact đồ thị, chi phí chờ, công sức và rủi ro), ràng buộc "suy ra, không điền tay", hỏi đúng chưa và cái nào nặng nhất. Owner: "đúng." Shaper huỷ `q-7n2k4mwrfr` (use case 12 giờ là tiêu chí lõi).
- 2026-12-20 Owner hỏi "hệ goal có rồi đúng không". Shaper đọc spec, code, store: có cơ chế, chưa có goal nào, `ready` chưa xếp theo goal như spec nói (mục 3, điểm 15).
- 2026-12-20 Shaper hỏi goal đến từ đâu (owner tự khai, hay pkm đề xuất cụm để owner duyệt). Owner: "anh chọn hướng hai. tuy nhiên trước khi làm hình như chúng ta đang có vài goal rồi". Shaper tìm: không có item goal nào trong store; thứ tự theo goal đã code ở `pull_order.rs`; goal dạng văn xuôi nằm trong `standing-orders.md` (mục 3, điểm 15d, 15e, 16).
- 2026-12-20 Owner: "ừ liệt kê goals trong standing-orders". Shaper liệt kê năm hướng G1–G5 (mục 3, điểm 17).
- 2026-12-20 Owner: "G1+G3 làm 1 goal; G2; quyền và tự chủ hợp lý cho các lead/head/miu/supervisor làm quy trình đơn giản hơn, bớt quan liêu, bớt cứng nhắc, bớt phải nhờ vả qua lại liên tục; phân chia component-authority rõ ràng, core thì không hardcode domain, harness chỉ đảm bảo tính ổn định, tính đúng đắn, cung cấp tool và công cụ, không hardcode các quy trình hoặc những sự việc đòi hỏi tính uyển chuyển thông minh cần giao cho agents hoặc được customize thông qua instruction/prose/doctrine, harness cung cấp cơ chế điền doctrine đi kèm các công cụ mang tính tất định của harness. rồi em quét backlog và đề nghị goal luôn." (mục 3, điểm 18)
- 2026-12-20 Shaper quét thô 483 hàng mở theo tiêu đề, đề xuất GE (đa nền tảng), GF (phục vụ project khác), một lượt dọn ~91 hàng không gắn, và Done-when cho từng goal (mục 3, điểm 19).
- 2026-12-20 Shaper đề xuất thứ hạng GA > GB > GC > GD > GF > GE. Owner: "đồng ý".
- 2026-12-20 Shaper hỏi ai ghi goal vào store (A tự tạo, B mail thư ký, C tạo và gắn ~20 hàng P1); chưa có trả lời. Owner hỏi: "có cần một khái niệm goal hạng 2 không, ví dụ lúc này thì các component nào nên tập trung, các goal hạng 2 khi làm tạo ra các work-items cũng sẽ bị chi phối bởi goal hạng 1. như lúc này anh cần đảm bảo việc bật đóng pane bạt seat, chọn account, rotate account và account health luôn ổn định" (mục 3, điểm 20).
- 2026-12-20 Shaper đề xuất trọng tâm lồng qua `parent`, mang danh sách component, hàng tự gắn theo component. Owner hỏi: "vậy 1 goal có bao nhiêu trọng tâm" (mục 3, điểm 21).
- 2026-12-20 Shaper đề xuất 1 trọng tâm active mỗi goal, tổng không quá `maxLeads`. Owner: "1 goal 1 trọng tâm thì khác gì 1 goal?". Shaper đổi đề xuất: trọng tâm là fact `focus` trên goal (mục 3, điểm 22).
- 2026-12-20 Owner hỏi: "mục tiêu của goal là gì?" (mục 3, điểm 23).
- 2026-12-20 Owner: "em còn thiếu 1 mục tiêu của goal khi sinh ra là để làm gì. chat này thảo luận việc gì và tại sao phát sinh goal trong đây" (mục 2, mục 3 điểm 24).
- 2026-12-20 Owner: "goal giúp chọn việc tiếp theo được rõ ràng hơn, thậm chí cụ thể hơn." (mục 3, điểm 25)
- 2026-12-20 Shaper hỏi đồng ý "hướng (GA–GE) + goal cụ thể" và goal đầu tiên "vòng đời seat và account ổn định" thuộc GB. Owner: "đồng ý, nhưng quản lý hướng theo khái niệm nào, hướng khác gì vision/mission (hình như chúng ta cũng có)" (mục 3, điểm 26).
- 2026-12-20 Owner hỏi: "từ chuyên môn của hướng nên gọi là gì" (mục 3, điểm 27).
- 2026-12-20 Owner: "ok đồng ý: vision → mission → strategic theme → goal → work item; vậy nhìn lại một cách tổng quát cơ chế đang quản lý những thứ này hiện nay xem có gì chệch choạc và chưa thống nhất không" (mục 3, điểm 28).
- 2026-12-20 Owner: ""tối đa một lane cho chính fgOS" chưa hiểu. nếu anh hiểu thì sẽ không có case vừa làm fgos và vừa làm project khác. project khác nếu làm sẽ được làm ở working folder khác và sử dụng fgos đã compile sẵn, chỉ khó khăn ở chổ fgos sử dụng chính nó để cải thiện chính nó." (mục 3, điểm 29)
- 2026-12-20 Owner: "goalTier hình như có mục đích khác, đang dùng sai keyword/concept, đọc lại chi tiết" (mục 3, điểm 30).
- 2026-12-20 Shaper hỏi goal cần tầng lồng MVP → milestone hay phẳng. Owner: "advise đi". Shaper khuyên phẳng, có điều kiện xem lại (mục 3, điểm 31).
- 2026-12-20 Owner: "đồng ý: goal phẳng dưới theme".
- 2026-12-20 Owner: "cần xem lại quy mô của thảo luận này có tách nhỏ tiếp không hay giữ nguyên" (mục 3, điểm 32).
- 2026-12-20 Shaper khuyên tách hai (A+C ở lại, B tách). Owner: "tách thành 3 shaper có phụ thuộc thứ tự và cắt các nội dung thảo luận, backlog items của từng phần qua thảo luận riêng của nó". Shaper tạo `ds-paus4buons` (chuỗi goal, hàng `p-e6l64hhbvn`, `p-o3dux35b5f`, `p-6ghv7ioeae`, `p-rmyasec76q`, nối `p-28dd950c`) và `ds-sknrxghtdg` (thứ tự giá trị, hàng `p-77sfl6uiyu` phụ thuộc `p-e6l64hhbvn`); discussion này giữ đồ thị cạnh và hàng `p-ma642qgxb6`.
- 2026-12-20 Vòng 6. Owner hỏi lại ba câu: Q2 "ai duyệt là sao, đang áp dụng chỗ nào, lúc nào"; Q1 "suy nghĩ kỹ", `fgos-graph` có nên cải thiện chỗ nào, "pkm là một dạng trả lời câu hỏi, một câu có thể query 2 bước kết hợp semantic và graph"; Q3 "pkm đủ để phán xét mà không dùng LLM không, nếu không đủ thì nên dùng pkm cho việc gì để tiết kiệm". Shaper đọc code pkm v0.9.0 và `fgos-graph`; kết quả ở mục 3, điểm 14–16.

## 6. Thiết kế đề xuất `{#design}`

Toàn bộ mục này là **đề xuất**, chờ `q-pz74rkggf3`, `q-rkf62y32md`, `q-oi4vihujeg`.

1. **Một kho, một engine.** Cạnh đã duyệt sống trong event store của work-item; `fgos-graph` (`packages/graph`) tính tầng,
   chu trình, đường tới hạn, số hàng gỡ chặn. Lý do không dùng graph pkm: dựng từ Markdown render lúc `checkpoint` nên trễ
   và không thấy cạnh đề xuất; hai kho cho cùng dữ kiện trái L3; `graph.v1.json` đã có `depends-on`, `waits-for`,
   `related`; 484 hàng mở trong giới hạn 20000 nút.
2. **Cạnh có kiểu, hướng, bằng chứng, trạng thái "đề xuất".** Mở rộng các cờ đã có của `backlog link` (`--depends-on`,
   `--parent`, `--discovered-from`, `--merged-into`), không thêm kiểu trùng nghĩa (L10). Máy chỉ tự ghi cạnh không chặn
   (`related`); cạnh chặn (`depends-on`, `waits-for`) là đề xuất chờ duyệt, kiểm tra chu trình chạy trước khi nhận. Lý do bất
   đối xứng: thiếu cạnh thì hàng chạy sớm (sửa được), thừa cạnh chặn thì hàng biến khỏi `ready` âm thầm. Mẫu sẵn: kênh
   report-not-write của `discoveredFrom` (plan `work-graph-intelligence`, 2026-07).
3. **Tín hiệu tất định trước pkm.** Id nhắc trong văn bản (`p-…`, plan dir, `D-ADR…`), footprint chồng nhau, thiếu thứ tự giữa
   hàng con cùng cha. Gắn hàng vào goal theo component sở hữu là việc của `ds-paus4buons`.
4. **pkm là tầng recall**, xếp theo thứ hạng chứ không theo ngưỡng điểm (điểm tương đồng nhiễu dưới 0.90 và đối xứng).
   Corpus rộng (hàng `done`, plan) là một không gian semantic-search mới, ngưỡng đo riêng.
5. **Bước phán xét** gán kiểu, hướng, bằng chứng trên ứng viên đã lọc, qua `fgos dispatch decide`; không pin model.
6. **Phép đo đi trước:** recall@k của cạnh `dependsOn` đã khai trong top-k hàng xóm pkm; nếu thấp thì đề xuất cạnh chỉ dựa
   trên tín hiệu tất định.

```mermaid
flowchart LR
  A[hàng mới hoặc hàng đổi] --> B[pkm: top-k hàng xóm]
  A --> C[tín hiệu tất định: id, footprint, cùng cha]
  B --> D[bước phán xét: kiểu, hướng, bằng chứng]
  C --> D
  D -->|không chặn| E[tự ghi cạnh related]
  D -->|chặn| F[cạnh đề xuất]
  F -->|duyệt| G[event store work-item]
  E --> G
  G --> H[fgos-graph: tầng, chu trình, gỡ chặn]
  H --> I[ds-sknrxghtdg: thứ tự giá trị]
```

## 7. Danh mục hạng mục `{#tasks}`

Tám hạng mục ứng viên; số trong ngoặc là use case của hàng `p-ma642qgxb6`.

### T0. Phép đo nền `{#task-measure}`
Recall@k của cạnh `dependsOn` đã khai báo; kiểm tra tool `related` của pkm; đo nhiễu trên corpus hiện tại; độ chính xác
khớp hàng với goal (phục vụ `ds-paus4buons`); độ phủ của từng tín hiệu. Chặn T4, T5.
Verify: một báo cáo đo trong `reports/` của plan, có bảng recall@1/3/5/10 và bảng độ phủ.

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
`top-unblock` trên đồ thị có cạnh đã duyệt; phát hiện chặn ngầm; mỗi cạnh mang bằng chứng để `ds-sknrxghtdg` giải thích thứ
tự. Đọc từ `fgos-graph` như hôm nay.
Verify: `fgos backlog query top-unblock` đổi thứ hạng khi thêm một cạnh đã duyệt (test cố định).

### T7. Sức khoẻ backlog và chỉ số `{#task-health}` (15, 17)
Tách hoặc gộp hàng, chỉ số chất lượng đồ thị (tỉ lệ hàng không có cạnh, hàng `ready` có hàng xóm chưa xong). Cuối plan, để
đo xem hướng có hiệu quả không.
Verify: chỉ số in ra một lệnh đọc, đối chiếu trước và sau T1–T6.

Thứ tự gợi ý (không ràng buộc): T0 song song T1 và T2; T3 và T6 là giá trị nhanh; T4, T5 sau T0; T7 cuối.
Mọi hạng mục đều là mở rộng QUA cửa hiện có (L10); plan phải ghi mục "Unattended run" khi lên `ready`.
T8 (mô hình giá trị) và T9 (goal ứng viên) đã chuyển sang `ds-sknrxghtdg` và `ds-paus4buons`.

## Hand-off

Chưa đủ điều kiện chuyển planner: chờ trả lời `q-pz74rkggf3`, `q-rkf62y32md`, `q-oi4vihujeg` (mục 3, điểm 1, 2, 5, 6). Điểm 3, 4, 7 không chặn hand-off: chúng là phép đo của T0.
