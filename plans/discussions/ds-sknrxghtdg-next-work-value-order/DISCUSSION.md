---
id: ds-sknrxghtdg
title: "Một thứ tự giá trị: chọn việc tiếp theo cho value và impact tốt nhất, có giải thích"
status: settled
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

- **Settled lần hai 2026-12-20, vòng 16.** Mở lại ở vòng 14 theo lệnh owner (sửa tại chỗ thay vì discussion nối tiếp), lúc
  chưa planner nào claim và chưa plan nào cite. Vòng 14–16 thêm VO-D12…VO-D15: judge phân loại qua component `decide`
  (`p-ufct7fpugf`, thiết kế ở discussion riêng; hàng này phụ thuộc nó), fact "mặt Done-when", chi phí chờ theo bậc,
  projection nghe ba stream. Điểm 26 giao planner tự quyết.
- Không điểm nào còn mở. Phụ thuộc: plan phần 1 (`p-e6l64hhbvn`) land trước; C4 chờ component `decide`.
- Diễn tiến từng vòng ở §5.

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
| 3 | Cách gộp sáu tiêu chí | **Sửa ở vòng 2 (owner hỏi lại), tạm**: mỗi hàng có một **vector điểm** (giá trị từng tiêu chí), so theo bậc; không cộng có trọng số; vector là dữ liệu suy ra, không ai sửa tay. Xem điểm 11 | Chuỗi khoá theo bậc, không điểm số, không lưu thứ hạng (`ds-3in4yb5thk` D4) đã code ở `pull_order.rs` (`cd0f939f90`, proof `packages/supervision/rust/tests/pull_order.rs`). Gợi ý: nối dài chuỗi đó, không viết công thức mới; `product-priority-order` cũng là từng bậc ("bậc dưới không ghi đè bậc trên") |
| 4 | Một thứ tự duy nhất | **Agent quyết (vòng 1), tạm** | `ready.rs:11,34` xếp theo `created`; `pull_order.rs` theo chuỗi khoá. Đích: `backlog query ready`, `backlog query order` và pull của supervisor ra cùng thứ tự từ một hàm (nguyên tắc một authority). Vị trí: điểm 9; tập hàng: điểm 8 |
| 5 | Dạng lời giải thích | **Agent quyết (vòng 1), tạm**: mở rộng `Why` thành danh sách lý do, mỗi lý do mang mã tiêu chí (`goal`, `mission`, `tier`, `done-when`, `unblocks`, `waiting`, `effort-risk`, `age`) và giá trị của nó; in một dòng | Mỗi việc được chọn kèm một dòng: goal nào, đóng góp gì vào Done-when, gỡ chặn bao nhiêu, ai đang chờ, tốn bao nhiêu. `pull_order` đã có `Why` (P0, flow-blocker, goal-less slot, goal) có thể mở rộng |
| 6 | Đo tiêu chí 5 và 6 | Tiêu chí 5: **agent quyết (vòng 1), tạm**. Tiêu chí 6: **owner chọn A (vòng 8)**: fact do judge ghi | Đo 2026-12-20 trên store chung: friction 1007 bản ghi, 98 có `--ref`, trong đó 28 `backlog:` (22 hàng khác nhau) và 64 `plan:` (về hàng qua `source` của plan); 14 câu hỏi owner mở, đều ref `plan:` hoặc `discussion:`, về hàng qua `source`. Nên tiêu chí 5 = số friction chưa settle + câu hỏi mở chạm hàng, trực tiếp hoặc qua plan/discussion có `source` là hàng. Tiêu chí 6: không có nguồn tự suy nào trên hàng chưa có plan |
| 7 | Phụ thuộc vào đồ thị cạnh | Rõ; đo lại vòng 1: 3/210 hàng mở có `dependsOn` | `backlog query order` hôm nay: 480 hàng tầng 0, 3 hàng tầng 1. Tiêu chí 4 phần "gỡ chặn" gần như rỗng cho tới khi `ds-h3mryszto4` xong; phần "đóng góp Done-when" không cần đồ thị |
| 8 | Tập hàng được xếp | **Agent quyết (vòng 1), tạm** | Đo 2026-12-20: 210 hàng mở, cả 210 ở status `backlog`; `ready` lọc `todo` + phụ thuộc xong → 1 hàng (`p-szbeke5db4`); `pull_order` lọc `ceiling` chạm stage → 5 hàng (4 `execute`, 1 `plan`). Câu owner hỏi ("làm gì tiếp theo") là về 210 hàng đó, thứ tự nào hôm nay cũng không trả lời. Quyết: hàm xếp **mọi hàng mở không phải goal**; độ sẵn sàng (`todo`, phụ thuộc xong, `notBefore`) và `ceiling` là bộ lọc của từng lối đọc, không phải khoá thứ tự |
| 9 | Hàm nằm ở đâu | **Agent quyết (vòng 1), tạm** | `fgos-supervision` import `fgos_work_item::query` (`pull_order.rs:17-19`); `backlog query ready` chạy trong `work-item` (`apps/fgos/src/wiring/backlog_door.rs:887`). `backlog query` gọi `supervision` sẽ đảo tầng (design principle 2). `fgos coding authority locate` trả `work-item`. Quyết: hàm thứ tự chuyển xuống `packages/work-item/rust/src/query/`; dữ kiện của supervisor (flow targets, incidents) và của friction/câu hỏi đi vào như tham số dữ liệu; `pull_order.rs` thành lối gọi mỏng, xoá thân cũ cùng đợt (L10) |
| 10 | Độ phủ từng tiêu chí, đo 2026-12-20 | Rõ (đo); nguồn cho 2, 3, 6: **owner chọn A (vòng 8)**, judge phân loại | (1) goal: 0/210; (2) mission: không trường nào; (3) bậc ưu tiên sản phẩm: không trường nào; (4) Done-when goal: 0 (không goal), gỡ chặn: 3/210; (5) chờ: điểm 6; (6) công sức, rủi ro: không trường nào. `priority` P1 31, P2 103, P3 76 (phủ 100% nhưng người đặt lúc add; vai trò của nó là điểm 10 của `ds-paus4buons`). Quy tắc giữ: tiêu chí chỉ vào chuỗi khi đo độ phủ đạt ngưỡng; ngưỡng do planner đặt, có báo cáo đo |
| 11 | "Không chấm điểm" và tốc độ pull | **Agent đồng ý với owner (vòng 2), tạm** | Owner: "về nguyên tắc luôn có điểm đúng không", và tính mỗi lần pull có thể chậm. Đúng: một khoá sắp xếp chính là điểm, dạng vector; xếp theo bậc là điểm có trọng số cách nhau vô hạn. D4 của `ds-3in4yb5thk` (2026-11-26, `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md:204`) thật ra cấm hai thứ: (a) tổng có trọng số để bậc dưới bù bậc trên (lỗi của `priority-formula.mjs`); (b) một con số lưu lại mà người/agent sửa tay. Tốc độ: `pull_order.rs:256-262` gọi `what_if` cho mỗi hàng trong goal, mỗi lần tính `ready` hai lần trên cả view, nên khoảng O(n²); bench có sẵn (`packages/work-item/rust/benches/query.rs`, 1000 hàng) không đo `pull_order`. Hướng: tính vector một lần cho mỗi phiên bản view, giữ như một projection suy ra (L3: truth ở JSONL, db là view), pull và query chỉ đọc + lọc + sắp. Tiêu chí đắt (fact do judge phân loại, `q-55qektrffz`) đã được ghi lúc add nên không tính lại khi pull |
| 12 | Hai đường: pull thuần và query chủ động | **Owner đề xuất (vòng 2); hình dạng tạm do agent viết; một câu đang hỏi** | Owner: "sẽ có 2 đường, 1 đường pull thuần và 1 đường khác query chủ động theo tiêu chí riêng của từng agent". Hình dạng: cả hai đọc cùng vector điểm (một nguồn giá trị). **Pull** = lăng kính của owner (sáu tiêu chí theo thứ tự đã đồng ý) + bộ lọc `ceiling`; là cửa duy nhất giao việc. **Query** = lăng kính do agent chọn: bộ lọc (area, component, domain, stage) và thứ tự tiêu chí riêng (ví dụ coach xếp theo chi phí chờ trước); chỉ đọc. Lăng kính owner là một lăng kính có tên của cùng query, nên không thành hai thứ tự lệch nhau như hôm nay. **Owner trả lời (vòng 3):** "chỉ được xem; muốn nhận vẫn phải qua pull hoặc qua pick … query/pull cho biết nên làm gì tiếp theo chứ không phải strictly pick cái đó, chọn làm cái nào thì pick và claim". Thứ tự là lời khuyên; chọn và nhận là việc riêng |
| 13 | Query không chỉ để chọn việc | **Owner (vòng 3)** | "việc query cung cấp năng lực để làm các việc khác như đánh giá, tổng hợp, không chỉ là pick work". Hệ quả hình dạng: query trả từng hàng kèm cả vector và lý do, không chỉ danh sách id, để thư ký (báo cáo portfolio), coach (hàng có chi phí chờ cao), owner (goal nào đứng yên) dùng lại. Gom nhóm (theo goal, area, tiêu chí) là việc của bên dùng; chưa thêm verb tổng hợp nào cho tới khi có người dùng thật (RUL104) |
| 14 | Cửa nhận việc hôm nay | Rõ (git) | `fgos pick`/`take` đã xoá ở `6943966d04` (2026-12-15, "delete Work, port none"); nhận việc hôm nay: supervisor duyệt theo pull, và `fgos backlog claim <plan:dir|discussion:id>`. Discussion này không dựng lại `pick`: thứ tự chỉ khuyên, cửa nhận việc nằm ngoài phạm vi. Nếu cần một cửa nhận một hàng lẻ, đó là hàng backlog riêng |
| 15 | Ghi lại khi chọn khác lời khuyên | **Owner đồng ý (vòng 5), chưa D-ID** | Đề xuất: khi supervisor hay agent nhận một việc không phải mục đầu của lăng kính owner, cửa nhận ghi một fact nhẹ (lời khuyên đầu là gì, đã chọn gì, một dòng vì sao). Lợi: là dữ liệu duy nhất để kiểm thứ tự bậc của sáu tiêu chí, việc owner đã đồng ý "phase đo kiểm lại". Hại: thêm một fact ở cửa nhận (RUL104 cần owner chọn) |
| 16 | Agent tự claim sau khi có vector và lời khuyên? | Rõ (đọc contract), một lỗ hổng chuyển phần 1 | Owner hỏi vòng 4. `backlog claim` cho phép persona `head` và mọi persona kế thừa (lead, planner, shaper; coach bị cấm; `packages/session-host/contracts/head-permissions.v1.json`), nhưng chỉ claim `plan:<dir>` hoặc `discussion:<id>`, không claim một hàng (`backlog-door.v1.json:64-79`). Claim là khoá "ai đang giữ", không phải cam kết làm. Cam kết là `ceiling` (D7 của `ds-3in4yb5thk`: đặt ceiling là owner nâng hàng); admission giữ plan `held-no-ceiling` khi hàng nó trả lời chưa có ceiling ≥ `execute` (`docs/platform/supervision/spec.md:75`); fast-lane chỉ supervisor và thư ký. **Lỗ hổng:** `backlog set --ceiling` hôm nay mọi head gọi được, không có guard owner-only, trái D7. "Ai đặt ceiling" là điểm 11 của `ds-paus4buons` (phần 1), chuyển sang đó, không quyết ở đây; lỗ hổng mở thành hàng `p-dn7fygs5ae` |
| 17 | Tính lại vector: lan truyền thế nào, dừng ở đâu | **VO-D7** | Owner hỏi vòng 6. (a) **Vector chỉ chứa giá trị nội tại, không chứa hạng**: hạng goal, thứ tự bậc của lăng kính, ngưỡng bật tiêu chí áp lúc sắp, nên đổi chúng chỉ sắp lại, không tính lại gì; thêm một hàng mới không đổi giá trị của hàng cũ, trừ khi nó thêm cạnh. (b) Theo nguồn, mỗi thành phần có một vùng ảnh hưởng: *fact của chính hàng* (mission, tier, effort/risk do judge ghi lúc add, `created`, goal gắn) → chỉ hàng đó; *chờ* (friction, câu hỏi) → các hàng mà event đó trỏ tới, trực tiếp hoặc qua `source`; *đồ thị* (gỡ chặn, chặn dòng chảy) → đi ngược cạnh `dependsOn` từ chỗ đổi, dừng khi giá trị không đổi (cắt sớm) hoặc tới gốc; đồ thị là DAG vì cửa ghi từ chối `cycle` (`model/refusal.rs:15`), nên mỗi hàng đi qua nhiều nhất một lần và luôn dừng; *thời gian* (tuổi) giữ `created` thô nên thứ tự không bao giờ đổi theo giờ. Judge đổi cách chấm → một lượt backfill tường minh, không tự lan. (c) **Sửa ở vòng 7 theo owner ("sao không làm đúng đắn ngay từ đầu luôn"): làm tăng dần ngay từ đầu, một cơ chế duy nhất.** Projection vector được gấp từ event như `View::fold` (`model/view.rs:28`): mỗi event đi qua một hàm `apply` đánh dấu vùng bẩn theo (b) rồi lan theo đồ thị tới khi giá trị không đổi hoặc tới gốc. Khởi động lạnh hay đổi dạng projection = cùng `apply` chạy lại trên mọi event từ đầu, không có đường "tính toàn bộ" thứ hai. Gỡ chặn đếm trên đồ thị ngược (không còn `what_if` từng hàng, O(n²)). Proof: sau mọi chuỗi event, projection gấp tăng dần bằng projection gấp lại từ zero trên cùng `sequence` (`model/view.rs:23`) |
| 18 | Hàng không goal | **VO-D8** | Hôm nay 210/210 hàng mở không goal; `pull_order` cho hàng không goal một chỗ (`ds-3in4yb5thk` D6) rồi xếp phần còn lại theo tuổi (`pull_order.rs:302-305`), nên sáu tiêu chí gần như không chạm tới backlog thật cho tới khi phần 1 xong. Quyết: giữ quy tắc một chỗ; phần đuôi không goal xếp theo tiêu chí 2–6 (mission, tier, gỡ chặn, chờ, công sức và rủi ro) rồi mới tới tuổi |
| 19 | Vai trò P1–P3 | **VO-D10** | Chuyển từ `ds-paus4buons` D11. Hôm nay: D4 của `ds-3in4yb5thk` (2026-11-26) đã đưa P1–P3 ra khỏi thứ hạng, admission không xếp theo P1–P3 (`docs/platform/supervision/spec.md:75`); nhưng `backlog add` vẫn bắt buộc P1–P3 (`backlog-door.v1.json`), độ phủ 100% (P1 31, P2 103, P3 76), và `docs/platform/work-state/spec.md` dòng 171 (#25 `priority`), 173 (#26 `intent`), 1083 (thứ tự `ready` v2) còn tả công thức cũ đã xoá. P1–P3 là trường người điền tay, trùng nghĩa với tier (tiêu chí 3) mà judge sẽ ghi (VO-D… điểm 6, `q-55qektrffz` = A). P0 (expedite của owner, thư ký ghi) không đổi **Vấn đề hiện tại (đo vòng 10):** (a) một thứ tự thứ ba ẩn: `plans/backlog.md` render xếp theo P0→P3 rồi `created` (`packages/work-item/rust/src/render/index.rs:63-68`), lệch thứ tự giá trị; (b) người đặt không chung thước: trong 210 hàng mở, người tạo là agent 92, supervisor 35, lead 24, thư ký 12, shaper 4, không rõ 41; (c) dồn giữa: P2 = 103/210 (49%); (d) chép vào tiêu đề ("priority high", ví dụ `p-ffz65fjo6u`), hai chỗ lệch được; (e) plan bắt buộc `priority` (`packages/supervision/rust/src/portfolio.rs:354`, `plan-priority-unknown`), fast-lane chép từ hàng (`fast_lane.rs:270`), nhưng admission không đọc (`pull_order.rs:427`); wake còn kiểu đánh thức `plan-priority-changed` (`wake.rs:20`); spec supervision dòng 79 còn nói "same priority"; (f) spec work-state #25, #26, dòng 1083 tả công thức đã xoá; (g) khi judge ghi tier, P và tier là hai câu trả lời cho cùng một câu hỏi. Thêm phương án D: giữ cột P trên `backlog.md` nhưng render từ tier của judge, không ai điền tay |
| 20 | Đầu vào từ phần 1 đã settled | Rõ (đọc `ds-paus4buons` §4, hand-off) | Tiêu chí 1 đọc trường `goal` (D7) và `goalRank` của goal active; tiêu chí 4 "đóng góp Done-when" đọc Done-when của goal (D3, D10). `ceiling` do thư ký đặt lúc gắn goal (D8), nên lỗ hổng guard ở `p-dn7fygs5ae` có quy tắc rõ: chỉ thư ký (theo lời owner). Phần 1 giữ "`pull_order` không đổi"; plan của discussion này đổi nó sau, nên thứ tự land: plan phần 1 trước. Strategic theme không là khoá (D6), nên tiêu chí 2 (mission) do judge chấm riêng, không suy từ theme GF |
| 21 | Con người chỉ định ưu tiên bằng gì khi không còn P1–P3 | **VO-D11** | Owner: "nếu bỏ p1-p3 cũng không sao, nhưng làm sao con người chỉ định priority?". Cần gạt đã có hoặc đã chốt, từ mạnh tới nhẹ: (1) **P0** = expedite, đứng trước mọi thứ, chỉ thư ký ghi theo lời owner (`priority-owner-only`; `pull_order.rs:183`); (2) **hạng goal**: owner xếp goal, hàng theo goal (`goalRank`; `ds-paus4buons` D7, D9); (3) **gắn hàng vào goal** (owner duyệt, thư ký ghi; D7); (4) **`ceiling`**: không có thì không chạy (D8); (5) **sửa fact của judge** (mission, tier, effort/risk) qua `backlog set` khi judge chấm sai (VO-D9); (6) **cạnh `dependsOn`**: "A trước B"; (7) người nhận chọn khác lời khuyên, có lý do (VO-D5). Khoảng trống có thể có: "đẩy một hàng lên sớm hơn" mà không phải P0, không thuộc goal nào. Agent nghiêng: không thêm gạt mới; dùng (3) hoặc (5), vì một gạt "đẩy lên" tay chính là P1–P3 quay lại **Cách của agent (vòng 12), tạm:** không thêm trường hay nút mới. Owner nói bằng lời thường ("đẩy X lên"), thư ký hỏi một câu nếu chưa rõ ý rồi map vào đúng một gạt có sẵn theo **ý của người nói**, và báo lại gạt nào đã dùng: "làm ngay, trước mọi thứ" → P0 (tối đa một lúc, `ds-3in4yb5thk` D4); "quan trọng vì phục vụ mục tiêu Y" → gắn goal hoặc đổi hạng goal; "hệ thống chấm sai" → sửa fact tier/mission/effort kèm lý do; "làm cái này tiếp theo" → thư ký đặt `ceiling` và nhận thẳng (fast-lane hoặc claim), ghi lệch lời khuyên với lý do "lệnh owner" (VO-D5); "sớm hơn, không gấp, không goal nào hợp" → tín hiệu thiếu goal: thư ký đề xuất goal mới hoặc goal gần nhất, owner từ chối thì dùng sửa tier. Vòng phản hồi: nhiều lệnh owner ngoài goal → bộ goal thiếu; nhiều lần sửa tier → rubric judge sai; cả hai đọc từ fact VO-D5 và lịch sử `backlog set` |
| 22 | Judge phân loại đi qua đâu | **VO-D12** | Owner: "judge này cảm giác phải có năng lực tổng quát hơn", "judge này có dùng jev chưa?". Chưa: không chỗ nào dùng Jev. `fgos dispatch decide --for judge` trả `unavailable` (`selector.unregistered`, `capability.unknown`); `backlog add` là cửa Rust, không tự gọi model, nên "judge lúc add" trên thực tế thành agent thêm hàng tự điền, lặp lại bệnh P1–P3. Prior art: `ds-2d55ty37zz` P12 (owner 2026-11-22: một component cho mọi quyết định "System One", `decide(kind, options, state) -> {choice, confidence, source}`, adapter rẻ trước: luật, session sống, LLM nano schema chặt, sau là Jev hoặc Clef trên Cloudflare; fork `vantt/multica` patch 0007 đã chạy: p ≥ 0.6, fail-open, log mỗi lần gọi); hàng `p-ufct7fpugf` (proposed, P2, chưa ai shape). Phần 2 (`ds-h3mryszto4` D4, plan `261220-1731` phase 08) phán kiểu cạnh inline trong lượt rà của supervisor. Phân biệt: judge System One (chọn nhanh trong tập cố định) khác vai `judge` của Unit (phán quyết sau điều tra, mẫu `debate`). Đề xuất: phân loại mission, tier, effort/risk và kiểu cạnh của phần 2 là hai `kind` đầu tiên của component `p-ufct7fpugf`; adapter đầu là session sống trong lượt rà; mỗi quyết định ghi log để đổi adapter theo độ khớp đo được; `p-77sfl6uiyu` phụ thuộc `p-ufct7fpugf`. Owner vòng 15: "tách thiết kế component decide qua một thảo luận khác". Đã làm: `fgos backlog link p-77sfl6uiyu --depends-on p-ufct7fpugf`; nhờ supervisor/thư ký mở shaper cho `p-ufct7fpugf` (`supervisor raise` id `f9d457cc6b919475`, lúc đó không head thư ký/supervisor nào sống). Discussion này chỉ giữ: hai kind đầu (phân loại hàng; kiểu cạnh của phần 2) và việc tiêu chí 2, 3, 6 tắt cho tới khi component trả quyết định đủ độ phủ |
| 23 | Tín hiệu "đóng góp Done-when" (nửa đầu tiêu chí 4) | **VO-D13** | Store không ghi hàng nào phục vụ mặt nào của Done-when: goal 1 có 6 mặt, 26 hàng, chỉ ở văn bản (`ds-paus4buons` §3 điểm 9, D10); `packages/work-item/rust/src/query/goals.rs` không có Done-when. Đề xuất: một fact "mặt Done-when" trên hàng, ghi cùng lúc gắn goal (thư ký, `ds-paus4buons` D7; phase rà D9 đã chia hàng theo mặt). Giá trị tiêu chí: hàng thuộc mặt còn nhiều hàng mở nhất đi trước |
| 24 | Chi phí chờ gộp thế nào | **VO-D14** | Cộng số câu hỏi treo với số friction là tổng có trọng số trá hình (trái VO-D1). Đề xuất theo bậc: người đang chờ (câu hỏi owner mở chạm hàng) trước, agent đang vướng (friction chưa settle) sau |
| 25 | Projection nghe stream nào | **VO-D15** | VO-D7 gấp event work-item; friction và câu hỏi ở stream khác, nên chi phí chờ sẽ đứng yên. Đề xuất: projection nghe ba stream (work-item, friction, questions); mỗi event friction hay câu hỏi làm bẩn đúng các hàng nó trỏ tới (trực tiếp hoặc qua `source`), cùng một hàm `apply`; khởi động lạnh chạy lại cả ba |
| 26 | Ba chỗ planner tự quyết | Rõ: giao planner, ghi trong plan | (a) chỗ cho hàng không goal lấy hàng **đứng đầu phần đuôi theo vector**, không phải hàng cũ nhất, cho khớp VO-D8; (b) trong tiêu chí 6: công sức trước, rủi ro sau (rủi ro chỉ hãm); (c) con số ngưỡng độ phủ để bật một tiêu chí, kèm số đo |

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| VO-D1 | Mỗi hàng mở có một vector giá trị nội tại theo từng tiêu chí, so theo bậc; không cộng có trọng số, không lưu một con số người/agent sửa tay; thứ hạng không lưu, áp lúc sắp | 2026-12-20 | §3 điểm 3, 11; owner vòng 2, giữ tới vòng 8 |
| VO-D2 | Một hàm thứ tự trong `work-item` (`query/`) xếp mọi hàng mở không phải goal; `ready`, pull của supervisor và `order` chỉ lọc trên kết quả; dữ kiện của supervision, friction, câu hỏi vào như tham số dữ liệu; thân cũ ở `ready.rs` và `pull_order.rs` xoá cùng đợt (L10) | 2026-12-20 | §3 điểm 4, 8, 9; vòng 1, giữ tới vòng 8 |
| VO-D3 | Hai đường trên cùng vector: pull = lăng kính owner; query = lăng kính agent chọn (bộ lọc, thứ tự tiêu chí), chỉ đọc, trả vector và lý do để đánh giá, tổng hợp, không chỉ chọn việc | 2026-12-20 | §3 điểm 12, 13; owner vòng 2–3 |
| VO-D4 | Thứ tự chỉ khuyên, không nhận việc. Nhận việc qua admission của supervisor hoặc `backlog claim`; claim là khoá; cam kết làm là `ceiling` | 2026-12-20 | §3 điểm 12, 14, 16; owner vòng 3–4 |
| VO-D5 | Người nhận chọn khác mục đầu của lăng kính owner thì cửa nhận ghi một dòng: lời khuyên đầu, việc đã chọn, vì sao | 2026-12-20 | §3 điểm 15; owner vòng 5 |
| VO-D7 | Vector là projection gấp từ event như `View::fold`: mỗi event đánh dấu đúng giá trị nó làm bẩn, lan ngược cạnh `dependsOn`, dừng khi giá trị không đổi hoặc tới gốc của DAG; khởi động lạnh là cùng hàm chạy lại từ event đầu; một cơ chế, làm đúng ngay từ đầu | 2026-12-20 | §3 điểm 17; owner vòng 7, giữ vòng 8–9 |
| VO-D8 | Hàng không goal: giữ một chỗ cho hàng không goal cũ nhất; phần đuôi không goal xếp theo tiêu chí 2–6 rồi mới tới tuổi | 2026-12-20 | §3 điểm 18; owner vòng 8, giữ vòng 9 |
| VO-D9 | Tiêu chí 2, 3, 6 lấy từ fact do judge ghi một lần cho mỗi hàng, kèm một dòng bằng chứng, và một lượt cho hàng mở; sửa được qua `backlog set`; không bao giờ là trường người điền tay. (Đường đi của judge: VO-D12) | 2026-12-20 | `q-55qektrffz` = A (owner ghi vào store vòng 9) |
| VO-D10 | P1–P3 rút khỏi hệ: `backlog add` không nhận P1–P3; `priority` của plan không còn bắt buộc, fast-lane thôi chép, bỏ kiểu đánh thức `plan-priority-changed`; giá trị cũ giữ trong lịch sử event. P0 giữ nguyên (expedite, chỉ thư ký ghi theo lời owner). Cột P trên `plans/backlog.md` render P0 hoặc tier do judge ghi, không ai điền tay; bảng xếp theo thứ tự giá trị | 2026-12-20 | §3 điểm 19; owner vòng 11 ("bỏ p1-p3 cũng không sao") và vòng 13 ("đồng ý") |
| VO-D11 | Người chỉ định ưu tiên chỉ qua bảy gạt có sẵn: P0, hạng goal, gắn goal, `ceiling`, sửa fact của judge, cạnh `dependsOn`, chọn khác lời khuyên có lý do. Không có trường hay nút "đẩy lên". Owner nói bằng lời thường; thư ký map theo ý người nói vào đúng một gạt và báo lại gạt đã dùng (bảng ở §6) | 2026-12-20 | §3 điểm 21; owner vòng 11–13 |
| VO-D12 | Phân loại mission, tier, effort/risk (và kiểu cạnh của `ds-h3mryszto4`) là các `kind` của một component quyết định chung `decide(kind, options, state) -> {choice, confidence, source}` (`p-ufct7fpugf`); thiết kế component ở discussion riêng; `p-77sfl6uiyu` phụ thuộc `p-ufct7fpugf`; tiêu chí 2, 3, 6 tắt cho tới khi component trả quyết định đủ độ phủ. Thay phần "judge lúc `backlog add`" của VO-D9 | 2026-12-20 | §3 điểm 22; owner vòng 14–15 |
| VO-D13 | "Đóng góp Done-when" (nửa đầu tiêu chí 4) đọc một fact "mặt Done-when" trên hàng, thư ký ghi cùng lúc gắn goal; hàng thuộc mặt còn nhiều hàng mở nhất đi trước | 2026-12-20 | §3 điểm 23; owner vòng 16 |
| VO-D14 | Chi phí chờ theo bậc: câu hỏi owner mở chạm hàng trước, friction chưa settle sau; không cộng hai số | 2026-12-20 | §3 điểm 24; owner vòng 16 |
| VO-D15 | Projection vector nghe ba stream (work-item, friction, questions) qua một hàm `apply`; event friction hay câu hỏi làm bẩn đúng các hàng nó trỏ tới, trực tiếp hoặc qua `source`; khởi động lạnh chạy lại cả ba. Mở rộng VO-D7 | 2026-12-20 | §3 điểm 25; owner vòng 16 |
| VO-D6 | Lời giải thích là danh sách lý do có mã tiêu chí và giá trị, in một dòng; tiêu chí tắt được nói là tắt | 2026-12-20 | §3 điểm 5; vòng 1, giữ tới vòng 8 |

## 5. Q&A log

- 2026-12-20 Tách từ `ds-h3mryszto4` (lệnh owner: "tách thành 3 shaper có phụ thuộc thứ tự và cắt các nội dung thảo luận,
  backlog items của từng phần qua thảo luận riêng của nó"). Chuyển: §2 mục tiêu tối thượng, §3 điểm 11, 13, 14, 15 (c, d)
  và tầng giá trị của §6, hạng mục T8 của §7. Lời owner nguyên văn ở §5 của `ds-h3mryszto4` (mục 2026-12-20 "mục tiêu đúng:
  làm việc gì tiếp theo…" và "đúng."). Mở hàng `p-77sfl6uiyu`, nối `--depends-on p-e6l64hhbvn`.
- 2026-12-20 Vòng 2, owner trong chat, nguyên văn: "Không chấm điểm:có thể sẽ làm chậm mỗi lần pull, mà thật sự về nguyên
  tắc luôn có điểm đúng không? Có nên thảo luạn về hình dạng của query và pull. theo anh thấy sẽ có 2 đường, 1 đường pull
  thuần và 1 đường khác query chủ động theo tiêu chí riêng của từng agent." Agent trả lời: đồng ý luôn có điểm (vector theo
  bậc); D4 cấm tổng có trọng số và số lưu sửa tay, không cấm vector suy ra; đề xuất tính vector một lần mỗi phiên bản view;
  đồng ý hai đường dùng chung vector. Hỏi lại trong chat về quyền nhận việc qua query (điểm 12).
- 2026-12-20 Vòng 16, owner trong chat, nguyên văn: "đồng ý cả ba]" (điểm 23, 24, 25). Mint VO-D12…VO-D15; viết lại §6,
  §7, hand-off; settle lần hai.
- 2026-12-20 Vòng 15, owner trong chat, nguyên văn: "tách thiết kế component decide qua một thảo luận khác". Ghi điểm 22;
  link `p-77sfl6uiyu` depends-on `p-ufct7fpugf`; raise `f9d457cc6b919475` nhờ mở shaper. Hỏi lại điểm 23–25.
- 2026-12-20 Vòng 14, owner trong chat, nguyên văn (theo thứ tự): "còn điểm gì cần bàn không"; "nói rõ hơn số 3"; "như vậy
  judge này là một việc khác?"; "judge này cảm giác phải có năng lực tổng quat hơn là đơn thuần quyết và phân loại item đơn
  thuần nhỉ"; "judge này có dùng jev chưa?"; "ngoài việc nói ở trên thì thảo luận này còn việc gì khác còn cần làm rõ"; "tôi
  không muốn tách lắt nhắt như vậy, luật này quá chặt, có cách nào fix vào discussion hiện tại không?". Agent kiểm: chưa
  claim, chưa plan nào cite; đặt `open` qua cửa; thêm điểm 22–26.
- 2026-12-20 Vòng 13, owner trong chat, nguyên văn: "đồng ý" (với: bỏ P1–P3, cột P render từ tier, bảy gạt là toàn bộ
  đường chỉ định ưu tiên). Mint VO-D10, VO-D11; viết lại §6; thêm C6, C7; hand-off settled.
- 2026-12-20 Vòng 12, owner trong chat, nguyên văn: "hệ thống khi đó đơn thuần dùng vector để chọn?" và "vậy làm rõ vấn đề
  về đẩy một hàng lên sớm đi. cách của em là gì". Agent: tầng trên do người quyết, vector chỉ xếp trong goal và đuôi không
  goal; cách đẩy lên ở điểm 21.
- 2026-12-20 Vòng 11, owner trong chat, nguyên văn: "vậy nếu bỏ p1-p3 cũng khoogn sao, nhưng làm sao con người chỉ định
  priority?" Agent liệt kê bảy gạt (điểm 21), hỏi có cần gạt "đẩy lên" riêng không.
- 2026-12-20 Vòng 10, owner trong chat, nguyên văn: "giữ lại thì có hại gì, hãy kể vấn đề hiện tại". Agent đo và kể (điểm 19
  a–g), thêm phương án D (cột P render từ tier).
- 2026-12-20 Vòng 9, owner trong chat: "đã ghi câu hỏi, tiếp tục đi em". Hook báo `q-55qektrffz` = A; agent ack. Đọc phần 1
  đã settled (`ds-paus4buons` §4 D1–D11, hand-off). Mint VO-D7, VO-D8, VO-D9; thêm điểm 19, 20; hỏi P1–P3 trong chat.
- 2026-12-20 Vòng 8, owner trong chat, nguyên văn: "1A; 2 đồng ý;" (1 = `q-55qektrffz` chọn A; 2 = hàng không goal xếp theo
  tiêu chí 2–6). `fgos questions answer q-55qektrffz --option A` từ shaper bị từ chối `answer-not-owner`; friction đã ghi.
  Mint VO-D1…VO-D6.
- 2026-12-20 Vòng 7, owner trong chat, nguyên văn: "chưa hiểu, nếu vector không chứa thứ hạng thì sao cần phải tính lại?"
  (agent giải thích: chỉ giá trị phụ thuộc hàng khác, gỡ chặn, chặn dòng chảy, chờ, mới tính lại) rồi "sao không làm đúng
  đắn ngay từ đầu luôn. kinh nghiệm anh thấy việc để lại của em cứ chồng chất liên tục". Sửa điểm 17 (c): tăng dần ngay từ
  đầu, một cơ chế; soát lại mọi chỗ "để sau" của discussion (§1).
- 2026-12-20 Vòng 6, owner trong chat, nguyên văn: "một khi vector đã được tính, cũng sẽ phát sinh nhu cầu tính lại điểm
  của vector (vì các backlog item mới hoặc do lý do gì đó), vậy cơ chế tính toán lại điểm của các items cũ sẽ lan truyền
  theo kiểu gì và tới khi nào thì dừng." Agent trả lời bằng điểm 17 (quyết tạm, báo lại, không hỏi).
- 2026-12-20 Vòng 5, owner trong chat, nguyên văn: "có. khi người nhận chọn khác lời khuyên, có ghi lại một dòng (lời
  khuyên đầu là gì, đã chọn gì, vì sao)". Ghi điểm 15 = owner đồng ý; thêm C5.
- 2026-12-20 Vòng 4, owner trong chat, nguyên văn: "như vậy nếu không pick thì sau khi có (1) và (2) thì agent có tự claim
  được không?" Agent trả lời từ contract (điểm 16): claim được plan/discussion có sẵn, không claim hàng; claim không phải cam
  kết; cam kết là ceiling; ghi lỗ hổng guard ceiling, chuyển phần 1. Điểm 15 vẫn chờ owner.
- 2026-12-20 Vòng 3, owner trong chat, nguyên văn: "chỉ được xem; muốn nhận vẫn phải qua pull hoặc qua pick. cái này em
  advise, thực chất là query/pull cho biết nên làm gì tiếp theo chứ không phải strictly pick cái đó, chọn làm cái nào thì pick
  và claim. việc query cung cấp năng lực để làm các việc khác như đánh giá, tổng hợp, không chỉ là pick work". Agent ghi điểm
  12 (trả lời), 13, 14; hỏi điểm 15 trong chat.
- 2026-12-20 07:10 Vòng 1 (shaper `ds-sknrxghtdg`). Scout: `ready.rs`, `pull_order.rs`, callers (`backlog_door.rs:887`,
  `wake.rs:640,843`), authority locate (→ `work-item`), độ phủ trên 210 hàng mở, friction và câu hỏi trên store chung. Agent
  quyết tạm điểm 3, 4, 5, 8, 9 và nguồn tiêu chí 5 (lý do ở §3). Hỏi owner `q-55qektrffz` (nguồn tín hiệu tiêu chí 2, 3, 6;
  khuyến nghị A: judge phân loại mỗi hàng một lần lúc add và backfill một lần; mặc định nếu không trả lời trước khi phần 1
  chốt: ghi A tạm, B làm dự phòng). Chưa mint D-ID: mọi điểm mới giữ một vòng.

## 6. Thiết kế đã chốt `{#design}`

**Đề bài.** "Làm việc gì tiếp theo mà tạo ra outcome value và impact tốt nhất" (owner). Hôm nay có ba thứ tự lệch nhau
(`ready` theo ngày tạo, `pull_order` theo chuỗi khoá, `backlog.md` theo P1–P3) và cả ba gần như không chạm tới 210 hàng
mở thật. Thiết kế thay bằng một thứ tự, có giải thích.

**Một vector, một tầng (VO-D1, VO-D2, VO-D7).** Mỗi hàng mở không phải goal có một vector giá trị nội tại theo từng tiêu chí.
Vector là projection gấp từ event của ba stream (work-item, friction, câu hỏi owner; VO-D15)
trong `work-item` (`query/`), cùng kiểu `View::fold`: mỗi event đánh dấu đúng giá trị nó
làm bẩn, lan ngược cạnh `dependsOn`, dừng khi giá trị không đổi hoặc tới gốc của DAG; khởi động lạnh là cùng hàm chạy lại
từ đầu. Thứ hạng không lưu, sắp lúc đọc. Dữ kiện ngoài view (plan ready/running, incident, friction, câu hỏi owner mở)
vào như tham số dữ liệu do host đọc, nên `work-item` không biết tầng trên.

**Lăng kính owner: tầng người quyết trước, vector sau (VO-D8, VO-D11).**
P0 và phụ thuộc → việc chặn dòng chảy → một chỗ cho hàng không goal cũ nhất → goal active theo hạng → phần đuôi không goal.
Trong mỗi goal và trong phần đuôi: mission (#1/#2 trước #3) → tier sản phẩm → đóng góp Done-when và gỡ chặn → chi phí chờ →
công sức và rủi ro (nhẹ trước; rủi ro chỉ hãm) → tuổi, rồi id. Tiêu chí dưới ngưỡng độ phủ thì tắt (coi như hoà) và lời
giải thích nói nó tắt.

**Nguồn tín hiệu (VO-D9).** Tiêu chí 1: trường `goal`, `goalRank` (`ds-paus4buons` D7). Tiêu chí 4: fact
"mặt Done-when" thư ký ghi lúc gắn goal, hàng thuộc mặt còn nhiều hàng mở nhất trước (VO-D13), rồi số hàng gỡ chặn. Tiêu chí
2, 3, 6: các `kind` của component quyết định chung `decide` (`p-ufct7fpugf`, VO-D12), ghi thành fact kèm bằng chứng, sửa được
qua `backlog set`; tắt cho tới khi đủ độ phủ. Tiêu chí 5, theo bậc (VO-D14): câu hỏi owner mở chạm hàng trước, friction chưa
settle sau; cả hai trỏ tới hàng trực tiếp hoặc qua `source` của plan/discussion.

**Hai đường, chỉ khuyên (VO-D3, VO-D4, VO-D5).** *Pull* = lăng kính owner + lọc `ceiling`, supervisor dùng để duyệt. *Query*
= lăng kính agent chọn (bộ lọc, thứ tự tiêu chí), chỉ đọc, trả vector và lý do để đánh giá, tổng hợp. `ready` = lọc `todo`,
phụ thuộc xong, `notBefore`. `backlog.md` render theo lăng kính owner. Thứ tự không nhận việc: nhận qua admission hoặc
`backlog claim`; claim là khoá, cam kết là `ceiling` (thư ký đặt, `ds-paus4buons` D8). Nhận khác mục đầu thì ghi một dòng:
lời khuyên đầu, việc đã chọn, vì sao.

**Lời giải thích (VO-D6).** Một dòng gồm các lý do có mã tiêu chí, ví dụ
`goal g-x (hạng 1) · mission #1 · tier ship-faster · gỡ chặn 3 · 2 câu hỏi chờ · effort S`.

**P1–P3 và cách người chỉ định ưu tiên (VO-D10, VO-D11).** P1–P3 rút khỏi đầu vào và plan; P0 giữ. Cột P của `backlog.md`
hiện P0 hoặc tier. Người nói bằng lời thường, thư ký map:

| Ý người nói | Gạt |
|---|---|
| Làm ngay, trước mọi thứ | P0 (tối đa một lúc) |
| Quan trọng vì phục vụ mục tiêu Y | gắn goal Y, hoặc đổi hạng goal |
| Hệ thống chấm sai | sửa fact tier, mission hoặc effort, kèm lý do |
| Làm cái này tiếp theo | đặt `ceiling`, nhận thẳng (fast-lane hoặc claim), ghi lệch lời khuyên "lệnh owner" |
| Sớm hơn, không gấp, không goal hợp | đề xuất goal mới hoặc gần nhất; owner từ chối thì sửa tier |

Nhiều lệnh ngoài goal báo bộ goal thiếu; nhiều lần sửa tier báo rubric judge sai.

```mermaid
flowchart LR
  EV[event work-item] --> V["vector: projection gấp tăng dần (work-item/query)"]
  G[goal, goalRank: phần 1] --> V
  J["decide (p-ufct7fpugf): mission, tier, effort"] --> V
  DW[fact mặt Done-when] --> V
  F[friction, câu hỏi mở] --> V
  SV[plan ready/running, incident] --> V
  E[đồ thị cạnh: phần 2] -. mềm .-> V
  V --> L[lăng kính owner]
  V --> Q[query: lăng kính agent, chỉ đọc]
  L --> P[supervisor pull: lọc ceiling]
  L --> R[ready: lọc todo + phụ thuộc xong]
  L --> B[backlog.md: cột P = P0 hoặc tier]
  P --> T[nhận việc: admission / claim]
  T -. khác mục đầu .-> D[fact: lời khuyên, đã chọn, vì sao]
```

## 7. Danh mục hạng mục `{#tasks}`

### C1. Một hàm thứ tự ở `work-item` `{#task-one-order}`
Chuyển thân `pull_order` xuống `packages/work-item/rust/src/query/`, xếp mọi hàng mở không phải goal; `ready`, pull của
supervisor và lối đọc toàn bộ đều lọc trên cùng kết quả; xoá thứ tự `created` của `ready.rs` và thân cũ ở `supervision` cùng
đợt (L10). §6 "Một hàm, một tầng"; §3 điểm 4, 8, 9.
Verify: test cố định ở `work-item`: ba lối đọc cho cùng thứ tự tương đối trên cùng view; `packages/supervision/rust/tests/pull_order.rs`
chuyển theo, không yếu đi; `fgos coding authority check` xanh.

### C2. Nối dài chuỗi khoá bằng sáu tiêu chí `{#task-criteria}`
Theo bậc §6; mỗi tiêu chí có một nguồn, đo độ phủ trước khi bật. Tiêu chí 2, 3, 6 lấy từ C4; tiêu chí 1, 4 chờ phần 1. Phần đuôi không goal xếp theo tiêu chí 2–6 (điểm 18).
Phụ thuộc: C1.
Verify: đổi `goalRank`, thêm một cạnh đã duyệt hoặc một câu hỏi mở làm đổi thứ tự đúng như bậc nói; báo cáo so thứ tự mới
với thứ tự hôm nay trên backlog thật, kèm độ phủ từng tiêu chí.

### C3. Lời giải thích `{#task-explain}`
`Why` thành danh sách lý do có mã tiêu chí; tiêu chí tắt được nói là tắt. Phụ thuộc: C1; lớn dần cùng C2.
Verify: mỗi mục của `ready`, `order` và pull mang ít nhất một lý do có tên tiêu chí.

### C4. Tiêu chí 2, 3, 6 qua component `decide` `{#task-signal}`
Khai báo hai `kind` (phân loại hàng: mission, tier, effort/risk; cùng kiểu cạnh của `ds-h3mryszto4` nếu plan đó chưa làm) trên
component `decide` của `p-ufct7fpugf`; ghi kết quả thành fact kèm bằng chứng; một lượt cho hàng mở. Phụ thuộc:
`p-ufct7fpugf` (component), C1. VO-D9, VO-D12.
Verify: fact ghi qua `decide` với adapter giả trong test; sau lượt thật, độ phủ mỗi tiêu chí ≥ ngưỡng.

### C8. Fact "mặt Done-when" `{#task-facet}`
Một fact trên hàng nêu mặt Done-when của goal mà nó phục vụ; thư ký ghi qua `backlog set` lúc gắn goal; tiêu chí 4 đọc nó.
VO-D13. Phụ thuộc: C1; plan phần 1 (trường `goal`).
Verify: test: hàng thuộc mặt còn nhiều hàng mở hơn đứng trước trong cùng goal.

### C5. Ghi khi chọn khác lời khuyên `{#task-deviation}`
Ở cửa nhận việc (admission của supervisor, `backlog claim`), khi việc được nhận không phải mục đầu của lăng kính owner trong
cùng bộ lọc, ghi một fact: lời khuyên đầu, việc đã chọn, một dòng vì sao. Nơi ghi (event của work-item hay supervision) do
planner chọn theo authority. Phụ thuộc: C1. §3 điểm 15.
Verify: nhận đúng mục đầu không ghi gì; nhận mục khác ghi đúng một fact có đủ ba phần; một báo cáo đọc lại được các fact đó.

### C6. Rút P1–P3 `{#task-retire-p1-p3}`
`backlog add` không nhận P1–P3; plan thôi bắt buộc `priority` (`portfolio.rs:354`), fast-lane thôi chép (`fast_lane.rs:270`),
bỏ `plan-priority-changed` (`wake.rs:20`); render `backlog.md` (`render/index.rs:63-68`) xếp theo lăng kính owner, cột P hiện
P0 hoặc tier. Sửa spec work-state #25, #26, dòng 1083 và supervision dòng 79. Xoá đường cũ cùng đợt (L10). VO-D10.
Phụ thuộc: C1, C4. Verify: test render và test door; `rg` không còn chỗ đọc P1–P3.

### C7. Thư ký map lời owner vào gạt `{#task-levers}`
Bảng §6 vào skill `fgos-secretary` (nguồn `core/skills/`, render lại bằng `npm run build:skills`). VO-D11.
Verify: skill chứa bảng; `npm run build:skills` sạch.

## Hand-off

discussion: settled

- **Outcome.** Một thứ tự giá trị duy nhất, có giải thích, trả lời "làm gì tiếp theo" trên mọi hàng mở: vector theo tiêu chí
  gấp tăng dần từ ba stream trong `work-item`; lăng kính owner (người quyết trước, vector sau); query theo lăng kính agent;
  mọi lối đọc (`ready`, `order`, pull của supervisor, `backlog.md`) dùng chung; phân loại mission, tier, effort/risk qua
  component `decide`; fact "mặt Done-when"; P1–P3 rút khỏi hệ; người chỉ định ưu tiên qua bảy gạt có sẵn.
- **Constraints.**
  - Một authority: hàm và projection ở `packages/work-item/rust/src/query/` (`fgos coding authority locate` → `work-item`);
    `supervision` chỉ gọi; `fgos coding authority check` xanh. Thân cũ (`ready.rs` theo `created`, thân `pull_order`, sort
    P1–P3 của render) xoá cùng đợt (L10).
  - Không điểm cộng trọng số, không con số lưu sửa tay, không lưu thứ hạng (VO-D1). Projection dựng lại được từ event (L3).
  - Tính lại tăng dần làm đúng ngay từ đầu, một hàm `apply` cho ba stream (VO-D7, VO-D15); không có đường "tính toàn bộ"
    thứ hai.
  - Phân loại chỉ qua component `decide` (`p-ufct7fpugf`); không dựng bước judge riêng; không pin executor; text hàng là dữ
    liệu không tin cậy.
  - Tiêu chí chỉ bật khi đo độ phủ đạt ngưỡng; planner đặt ngưỡng và ghi số đo. Planner tự quyết và ghi: §3 điểm 26.
  - Thứ tự land: plan phần 1 (`p-e6l64hhbvn`) trước; C4 sau component `decide`. Các hạng mục khác không chờ `decide`.
  - Một proof cho mỗi hành vi; chuyển `packages/supervision/rust/tests/pull_order.rs` sang crate sở hữu, không yếu đi.
  - Thay đổi người dùng thấy (`backlog.md`, `backlog add`): một file `changelog.d/`.
  - Quyết định chốt ghi vào "Lịch sử quyết định" của spec work-state và supervision.
- **Non-goals.** Thiết kế component `decide` (discussion của `p-ufct7fpugf`); cửa nhận một hàng lẻ (`pick` đã xoá ở
  `6943966d04`); đồ thị cạnh có kiểu (`ds-h3mryszto4`); guard `ceiling` (`p-dn7fygs5ae`); trường hay nút "đẩy lên"; verb
  tổng hợp trên query; strategic theme làm khoá (`ds-paus4buons` D6).
- **Acceptance criteria** (mark đề xuất; owner đánh dấu lại nếu khác).
  1. `[core]` `backlog query ready`, `backlog query order`, pull của supervisor và render `backlog.md` cho cùng thứ tự tương
     đối trên cùng view; test cố định trong `packages/work-item/rust`. (C1)
  2. `[core]` Sau mọi chuỗi event của ba stream trong test, projection gấp tăng dần bằng projection gấp lại từ zero. (C1,
     VO-D7, VO-D15)
  3. `[core]` Mỗi bậc của lăng kính owner đổi thứ tự đúng như §6 (P0, flow-blocker, slot không goal, hạng goal, đuôi không
     goal, từng tiêu chí trong goal, chi phí chờ theo bậc); tiêu chí dưới ngưỡng bị tắt và lời giải thích nói tắt. (C2)
  4. `[core]` Mỗi mục của `ready`, `order` và pull mang ít nhất một lý do có mã tiêu chí. (C3)
  5. `[core]` Query nhận bộ lọc và thứ tự tiêu chí, chỉ đọc; lăng kính owner là mặc định có tên. (VO-D3)
  6. `[core]` Fact mission, tier, effort/risk ghi qua component `decide` (adapter giả trong test), sửa được qua `backlog set`. (C4)
  7. `[core][live-proof: secretary]` Một lượt phân loại trên hàng mở thật qua `decide`; độ phủ từng tiêu chí đạt ngưỡng, có
     số đo. (C4)
  8. `[core]` Nhận việc không phải mục đầu ghi đúng một fact (lời khuyên đầu, đã chọn, vì sao); nhận đúng mục đầu không ghi. (C5)
  9. `[core]` `backlog add` không nhận P1–P3, plan không bắt buộc `priority`, không còn `plan-priority-changed`; cột P của
     `backlog.md` hiện P0 hoặc tier; spec work-state #25, #26, dòng 1083 và supervision dòng 79 khớp code. (C6)
  10. `[core]` Skill `fgos-secretary` mang bảng map lời owner vào gạt. (C7)
  11. `[core]` Fact "mặt Done-when" ghi qua `backlog set`; trong cùng goal, hàng thuộc mặt còn nhiều hàng mở hơn đứng trước. (C8)
  12. `[debt-ok]` Báo cáo so thứ tự mới với thứ tự hôm nay trên backlog thật, kèm độ phủ từng tiêu chí. (C2)
- **Open points that block only some parts.** Không điểm mở. C4 và tiêu chí 6, 7 chờ component `decide` (`p-ufct7fpugf`).
- **Sources.** `p-77sfl6uiyu` (bound). Phụ thuộc: `p-e6l64hhbvn`, `p-ufct7fpugf`. Liên quan, không đóng bởi plan này:
  `p-dn7fygs5ae`.
