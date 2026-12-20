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

- Vòng 4 (2026-12-20). Owner đồng ý chuỗi **vision → mission → strategic theme → goal → work item**, tên *strategic theme*,
  GA–GE là theme, goal là kết quả cụ thể **phẳng** dưới một theme; goal đầu tiên "vòng đời seat và account ổn định" thuộc GB;
  goal là thước value/impact và làm việc tiếp theo cụ thể (mục 3, điểm 23–31). Rà chuỗi (điểm 28) cho thấy không tầng nào
  nối tầng trên bằng dữ kiện máy đọc được. Đang mở: chia phạm vi plan này với các hàng tách riêng (điểm 28); cách theme được
  quản lý (điểm 26). Mục 6 dựng lại.
- Vòng 3, cuối (2026-12-20). Owner đồng ý bộ goal xếp hạng **GA thông+nhanh > GB ổn định > GC tự chủ cho head > GD ranh
  giới component/harness không hardcode > GF phục vụ project khác > GE đa nền tảng** (mục 3, điểm 18, 19). Chưa có goal nào
  trong store; không có thư ký sống trong danh sách head (`fgos mailbox list`), đang hỏi owner ai ghi goal vào store.
- Vòng 3 (2026-12-20). Owner xác nhận ("đúng") bộ sáu tiêu chí giá trị ở mục 3 điểm 13, thứ tự 1→6 là thứ tự nặng nhẹ
  (tạm, phase đo kiểm lại). Use case 12 thành tiêu chí lõi nên `q-7n2k4mwrfr` (Q4) đã huỷ. Mục 6 và 7 dựng lại quanh
  **mô hình giá trị** (T8 mới). Còn chờ `q-pz74rkggf3`, `q-rkf62y32md`, `q-oi4vihujeg`. Đang mở: cách gộp sáu tiêu chí
  (điểm 14).
- Vòng 2 (2026-12-20). Owner nêu mục tiêu tối thượng: **chọn việc làm tiếp theo tạo ra outcome value và impact tốt nhất,
  theo các tiêu chí**. Đây đổi trọng tâm: đồ thị cạnh chỉ là một đầu vào (ràng buộc thứ tự và một thành phần impact), không
  phải đích. Đang mở: bộ tiêu chí đó là gì (mục 3, điểm 13). `q-7n2k4mwrfr` (Q4) có thể phải thay: khớp hàng với goal giờ
  có thể là một tiêu chí lõi chứ không phải phụ.
- Vòng 1 (2026-12-20, shaper). Chưa có quyết định nào được chốt. Bộ **đề xuất** ở mục 6 vẫn chờ owner.
- Vòng này: soát prior art (mục 3, hàng 10–12) và gửi bốn câu hỏi gộp vào kho câu hỏi:
  `q-pz74rkggf3` (Q1, điểm 1+2: kho cạnh và engine), `q-rkf62y32md` (Q2, điểm 5: ai duyệt cạnh chặn),
  `q-oi4vihujeg` (Q3, điểm 6: bước phán xét LLM), `q-7n2k4mwrfr` (Q4, điểm 9: giữ use case 12 không).
  Mỗi câu ghi sẵn mặc định nếu không có trả lời; mặc định chỉ được ghi là **tạm**, không thành D-ID.
- Phát hiện quan trọng: công thức `priority` tính tự động đã từng có và đã bị xoá 2026-12-16 (`ff458fddbb`), vì đầu vào
  thưa làm điểm suy biến (69% hàng ở giá trị tệ nhất). Đây thành ràng buộc cho T6/T7 (mục 3, hàng 11).
- Không chặn bởi câu hỏi: điểm 3, 4, 7 là việc đo của T0, để planner đặt vào phase đầu.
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

**Mục tiêu tối thượng (owner, vòng 2):** hệ trả lời được "làm việc gì tiếp theo" sao cho việc được chọn tạo ra outcome value
và impact tốt nhất theo một bộ tiêu chí. Hôm nay hệ không có khái niệm giá trị: `backlog query order` chỉ xếp tầng theo
phụ thuộc (`packages/work-item/rust/src/query/order.rs`), `top-unblock` đếm số hàng được gỡ chặn (`query/unblock.rs`), và goal
chỉ có `goalRank`. Đồ thị đúng là điều kiện cần (không chọn việc bị chặn, đếm đúng việc được gỡ), chưa phải điều kiện đủ.

**Vì sao goal phát sinh trong discussion này (vòng 4):** để đo được "value" và "impact" của một hàng phải có thước. Goal là
thước đó: **giá trị của một hàng = nó đẩy Done-when của goal nào, goal hạng mấy, đẩy bao nhiêu**; impact không chỉ là số hàng
gỡ chặn (`top-unblock`) mà là phần đóng góp vào Done-when của goal đang active. Goal cũng là đích để tầng hiểu nghĩa (pkm,
component) gắn hàng vào. Owner nói rõ hơn: **goal giúp chọn việc tiếp theo rõ ràng hơn, thậm chí cụ thể hơn**: goal càng cụ thể (phạm vi hẹp,
Done-when quan sát được) thì tập việc ứng viên càng rõ, không phải chấm điểm cả backlog.
Vì vậy discussion này chỉ cần goal ở mức thước đo phục vụ xếp hạng: Done-when đo được, thứ hạng,
cách gắn hàng; mọi chi tiết khác của mô hình goal nằm ngoài phạm vi.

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
| 9 | Use case 12 (khớp hàng với goal, soi trôi sang mission #3) | **Giữ, thành tiêu chí 1 và 2 của mô hình giá trị** (vòng 3); `q-7n2k4mwrfr` (Q4) {#Q4} đã huỷ | Vẫn cần phép đo độ chính xác khớp goal trước khi xếp hạng theo nó (ràng buộc hàng 11) |
| 10 | Quan hệ đã có trong work-item | Rõ (đọc contract) | `backlog link` đã có `--depends-on`, `--parent`, `--discovered-from`, `--merged-into`, `--source` (`packages/work-item/contracts/backlog-door.v1.json`). `merged-into` gần nghĩa `duplicates`: T1 phải mở rộng các cờ này, không thêm kiểu trùng nghĩa (L10) |
| 11 | Prior art điểm số tự tính | Rõ (git) | `priority-formula.mjs` (tsk-4y5, 2026-07-31) xoá trong `ff458fddbb` (2026-12-16) cùng `graphMetrics`, `computedSchedule`, không có kế nhiệm. Bài học (`docs/knowledge/work-item-priority-calculated-formula-and-intent-s-retiremen/`): trục `urgent` vắng ở 98.8% hàng, 69% hàng dồn về giá trị tệ nhất. Ràng buộc: T6/T7 đo độ phủ đầu vào trước khi xếp hạng theo nó |
| 13 | Bộ tiêu chí "outcome value và impact" để chọn việc tiếp theo | **Owner đồng ý (vòng 3), chưa D-ID** | Thứ tự nặng → nhẹ: (1) phục vụ goal nào, `goalRank` của goal đó, hàng chưa gắn goal thì pkm đoán; (2) mission #1/#2 trên #3; (3) bậc ưu tiên sản phẩm (Ship Faster > giải phóng người > DoD > polish); (4) impact đồ thị: số hàng gỡ chặn, nằm trên đường tới hạn của goal; (5) chi phí chờ: người/agent đang đợi, lấy từ friction và câu hỏi treo; (6) công sức và rủi ro: giá trị chia chi phí. Ràng buộc (hàng 11): mỗi tiêu chí lấy từ tín hiệu hệ có hoặc tự suy, không từ trường người điền tay; đo độ phủ trước khi dùng |
| 14 | Cách gộp sáu tiêu chí thành một thứ tự | Chưa rõ (vòng 3) | Thứ tự ưu tiên sản phẩm là từng bậc ("bậc dưới không ghi đè bậc trên"), gợi ý gộp theo bậc chứ không cộng điểm; công thức cộng điểm cũ đã suy biến |
| 15 | Hệ goal hiện có | Rõ (đọc spec, code, store; vòng 3) | **Cơ chế có, dữ liệu không, thứ tự chưa nối.** (a) Spec: goal là item `workType: goal`, `--goal-rank`, `reviewed`, tối đa N `active`, `ceiling` (`docs/platform/work-state/spec.md` dòng 50, 111). (b) `fgos backlog query goals` trên store thật trả `{"goals":[]}`: không có goal nào. (c) Spec dòng 52 nói `ready` xếp theo chuỗi khoá (một P0 expedite, thứ tự goal của owner, hàng gỡ chặn trong goal, tie-break), nhưng `packages/work-item/rust/src/query/ready.rs:11,34` chỉ xếp theo `created` rồi id: spec và code lệch. (d) Chuỗi khoá đó **đã được code**, nhưng ở supervision chứ không ở `ready`: `packages/supervision/rust/src/pull_order.rs` (`cd0f939f90`, 2026-12-17; proof `tests/pull_order.rs`): P0 của owner, flow-blocker từ đồ thị và incident (hoà thì theo `top_unblock`), một chỗ cho hàng không goal, thứ tự goal của owner với hàng gỡ chặn đi trước, rồi tuổi; không điểm số. Đây là prior art cho điểm 14: T8 nối dài `pull_order`, không viết công thức mới. (e) Owner nhớ là "đã có vài goal": không có item goal nào trong view, trong file hàng đã render, hay trong log sự kiện của máy này. Thứ gần goal nhất là **lệnh owner dạng văn xuôi** trong `plans/standing-orders.md` (vd. 2026-12-06: "ưu tiên giảm nghẽn, ổn định và cải thiện tốc độ trước"), các lane của program board, và các hàng hướng-goal cũ (`STR67` done, `p-28dd950c` multi-focus) |
| 16 | Goal đến từ đâu | **Owner chọn hướng hai (vòng 3), chưa D-ID** | pkm gom hàng mở thành cụm, đề xuất goal ứng viên kèm hàng thuộc mỗi cụm; owner duyệt, sửa, xếp hạng qua secretary (`fgos backlog set <goal-id> --goal-rank <n> --reviewed <date> --active`). Goal là lời owner, máy chỉ đề xuất. Đầu vào đề xuất nên gồm cả lệnh owner trong `standing-orders.md` và lane của program board, không chỉ cụm pkm |
| 17 | Goal dạng văn xuôi trong `plans/standing-orders.md` | Đã liệt kê (vòng 3), chờ owner xác nhận | Tách khỏi lệnh vận hành (thứ tự plan, trần hai plan, máy nào chạy gì). Năm hướng mang tính goal: **G1 giải toả tắc nghẽn** merge slot, land, release (12-07 10:40, 12-06 07:27); **G2 ổn định**: gom lỗi nhỏ rải rác sửa dứt điểm, và harness (component authority làm cổng sớm, verification eval engine) (12-07, 12-05 18:50); **G3 tăng tốc hệ thống**, tính năng chờ (12-06, 12-07); **G4 quay lại phục vụ project khác**, tối đa một lane cho chính fgOS (12-04 12:20, bước 3; D-ADR0035); **G5 dọn bước 5**: đóng plan draft cũ, viết lại doc kiến trúc khớp main, retire decision kinds, component authority cho project khác (12-04 12:20, bước 2). Thứ tự owner đã nói: tắc nghẽn → ổn định → tốc độ, tính năng chờ. Không goal nào có Done-when đo được. Lệnh 12-04 17:5x nói sau stabilizer thì dừng và mở một discussion "kế hoạch tiếp theo"; file ghi owner chưa mở |
| 18 | Bộ goal owner nêu (vòng 3), chưa D-ID | Owner nêu, shaper đang quét backlog để gắn hàng | **GA** giải toả tắc nghẽn + tăng tốc (gộp G1+G3). **GB** ổn định (G2). **GC** quyền và tự chủ hợp lý cho lead, head, Miu (secretary), supervisor: quy trình đơn giản hơn, bớt quan liêu, bớt cứng nhắc, bớt nhờ vả qua lại. **GD** phân chia component-authority rõ: core không hardcode domain; harness chỉ lo ổn định, đúng đắn, cung cấp tool; việc cần uyển chuyển, thông minh giao cho agent hoặc customize qua instruction/prose/doctrine; harness cung cấp cơ chế điền doctrine đi kèm công cụ tất định. G4 (phục vụ project khác) và G5 (dọn bước 5) owner không nhắc: chưa rõ bỏ hay giữ |
| 19 | Quét backlog gắn hàng vào goal (vòng 3) | **Owner đồng ý (vòng 3), chưa D-ID**: giữ GE, GF; thứ hạng GA > GB > GC > GD > GF > GE; Done-when như đề xuất ở phần trả lời vòng 3 (ghi ở mục 6) | Quét **thô theo từ khoá trên tiêu đề** 483 hàng `proposed` (không đọc nội dung hàng; T9 làm đúng cách): GA ~127 (P1 26), GB ~38, GC ~85 (P1 18), GD ~109 (P3 66, phần lớn là dời Node sang Rust và tách crate), Windows/macOS ~25, phục vụ project khác ~8, không gắn được ~91 (nhiều hàng `STR*` và P3 thời Node). Phân ranh GA/GB thô: hàng "trunk red" và "release red" rơi cả hai bên. Đề xuất thêm: **GE đa nền tảng** (có quyết định owner 2026-11-13 về Windows, `p-ffz65fjo6u`) và **GF phục vụ project khác** (mission #1/#2, D-ADR0035; chỉ ~8 hàng: `p-2lb5zjj7wq`, `p-susgoatxp3`, `p-3mncwkvnda`, `p-432hghaagj`, `STR52`, `p-j6xjp7vyzm`, `p-z3qsttp7zf`, `p-ghg7mjl3cb`). ~91 hàng không gắn: một lượt dọn (đóng, gộp), không phải goal. Phát hiện: backlog gần như toàn việc cho chính fgOS (mission #3) |
| 20 | Goal hạng 2 ("trọng tâm"): trong một goal, lúc này tập trung component nào; work item sinh ra khi làm goal hạng 2 vẫn chịu goal hạng 1 chi phối | Owner hỏi (vòng 4); shaper đề xuất, chưa chốt | **Prior art:** ds-3in4yb5thk D5 (2026-11-26, council row 17) bỏ hai tầng `mvp`/`milestone` vì chúng trộn độ quan trọng với tầm thời gian, không xếp được bên trong tầng, đặt một lần không sửa được; goal hiện phẳng: hàng trỏ `goal` thẳng tới goal, `pull_order.rs` chỉ xét `i.goal == goal` (dòng 268), một hàng trỏ tối đa một goal, tối thiểu `supervisor.goalListMinActive` goal active. **Đề xuất:** goal hạng 2 là một item goal có `--parent` trỏ goal hạng 1 (cạnh `parent` đã có), có Done-when riêng và **danh sách component trọng tâm** (tên hàng authority). Khác tầng cũ: lồng theo ý nghĩa, xếp hạng được bên trong cha, sửa được. Hệ quả: (a) `pull_order` xếp theo hạng cha rồi hạng con; (b) hàng thuộc component trọng tâm được **gắn goal tất định** qua component sở hữu (tín hiệu T2), không gắn tay; (c) hàng sinh từ việc của goal con (`discovered-from`) kế thừa goal con, nên vẫn dưới goal cha. **Ví dụ owner:** GB → "vòng đời seat và account ổn định": bật/đóng pane, bật seat, chọn account, rotate account, sức khoẻ account. Component (`fgos coding authority locate`): `terminal-control`, `session-host` (gồm session-rotation), `seat-binding`, `derive-executor-facts`, `execution-doctor-judgments`, runner (credential failover). Hàng mở khớp tiêu đề, ví dụ: `p-7km3tedgez` (P1, keeper start lỗi ~14 lần/ngày), `p-7r4yxkqx3e` (P1, lead idle không đánh thức được), `p-73gjgsa63q`, `p-kijsxfuiy5` (credential lỗi không chuyển account), `p-sozeraj6zq`, `p-v2x355vbgr` (seat binding chọn sai), `p-ufgicxjfij`, `p-455xuspko7`, `p-uykdzhkrp5` (quota quarantine), `p-2otwq4fuc5`, `p-zyxiffe2kh`, `p-u7t6ws4ezy`, `p-kkkgpg6dzc` |
| 21 | Một goal có bao nhiêu trọng tâm | Owner hỏi (vòng 4); shaper đề xuất | **Khai bao nhiêu cũng được; active cùng lúc thì ít.** Đề xuất: mỗi goal tối đa **1 trọng tâm active** (mặc định), toàn hệ tối đa bằng số lead chạy được (`supervisor.maxLeads`, hiện 4 trên máy này). Lý do: trọng tâm là chỗ dồn sức; hai trọng tâm active trong một goal là chia đôi sức; số plan chạy cùng lúc là trần thật nên trọng tâm active nhiều hơn số lead chỉ là nhãn. Trọng tâm khác của goal ở trạng thái chờ (`--inactive`), có thứ hạng, bật lên khi trọng tâm đang active đạt Done-when. Hàng trong goal mà ngoài trọng tâm active vẫn thuộc goal, xếp sau hàng của trọng tâm. Con số trần là key config mới (vào `core/config-standard`), không hardcode |
| 22 | Trọng tâm là item hay fact | Owner hỏi "1 goal 1 trọng tâm thì khác gì 1 goal?" (vòng 4); shaper đổi đề xuất | Khác biệt còn lại: thời gian sống (goal lâu dài, trọng tâm là lát ngắn có Done-when riêng), phạm vi (trọng tâm mang component để gắn hàng tự động), ai đổi (thứ tự goal của owner; lát đổi thường hơn). **Đề xuất mới, thay điểm 20–21:** trọng tâm là **một fact `focus` trên item goal** (danh sách component authority + Done-when của lát), không phải item lồng qua `parent`; đổi lát là đặt lại fact, event store giữ lịch sử; lát sau ghi văn xuôi trong notes của goal. `pull_order`: trong goal, hàng thuộc component trọng tâm đi trước. Mất: không tự bật lát kế tiếp; thư ký đề xuất, owner hoặc thư ký đặt |
| 23 | Mục tiêu của goal là gì | Owner hỏi (vòng 4); shaper trả lời và đề xuất đặt lại tên | **Goal để làm gì:** là lời owner nói một lần "kết quả nào đang đáng giá nhất", để máy chọn việc mà không phải hỏi; Done-when đo được để máy biết khi nào dừng và chuyển; thứ hạng giữa goal là phán xét giá trị của owner, làm một lần (ds-3in4yb5thk D5). Không có goal thì "giá trị" ở mục tiêu tối thượng không có định nghĩa, máy chỉ còn biết phụ thuộc. **Hệ quả:** GA–GE không có Done-when đo được (điểm 17, 19): chúng là **hướng** lâu dài, gần với tiêu chí 3 (bậc ưu tiên), không phải goal theo D5. Thứ đúng nghĩa goal là kết quả cụ thể như "vòng đời seat và account ổn định". **Đề xuất đặt lại:** hai tầng khác bản chất: *hướng* (GA–GE, owner xếp hạng, ít đổi, không cần Done-when) và *goal* (kết quả cụ thể, Done-when đo được, mỗi goal thuộc một hướng, ít goal active, máy chọn việc theo goal). Thay điểm 20–22: "trọng tâm" chính là goal; "goal hạng 1" là hướng |
| 24 | Goal sinh ra để làm gì trong discussion này | Owner chỉ ra shaper còn thiếu (vòng 4) | Goal là **thước đo value và impact** của mô hình chọn việc (mục 2): giá trị hàng = đóng góp vào Done-when của goal active, theo hạng goal. Shaper tự nhận đã trôi sang thiết kế mô hình goal (điểm 20–23) quá mức cần; chỉ giữ phần goal cần để làm thước: Done-when đo được, thứ hạng, cách gắn hàng |
| 25 | Goal phục vụ chọn việc thế nào | Owner (vòng 4): "goal giúp chọn việc tiếp theo được rõ ràng hơn, thậm chí cụ thể hơn" | Hệ quả: goal phải **cụ thể**: phạm vi nhận ra được (component, hàng), Done-when quan sát được; hướng rộng (GA–GE) không làm việc này được. Tiêu chí 1 đọc lại: "hàng thuộc goal active nào, hạng mấy"; tiêu chí 4 đọc lại: "đóng góp vào Done-when của goal đó, và số hàng gỡ chặn trong goal". Chờ owner xác nhận cách đặt "hướng + goal cụ thể" (điểm 23) |
| 26 | Hướng quản lý theo khái niệm nào; khác vision/mission ra sao | Owner đồng ý "hướng + goal cụ thể", goal đầu tiên "vòng đời seat và account ổn định" thuộc GB (vòng 4); hỏi tiếp về hướng | **Đã có:** vision = câu định vị trong `README.md` ("The Foundation for Generative Agents… platform layer"); mission = D-ADR0035 (`core/instructions/mission-boundary.md`: #1 phát triển project khác, #2 nền cho business workflow, #3 tự phát triển chỉ là dogfood); giá trị/thứ tự = `product-priority-order` (Ship Faster > giải phóng người > DoD > polish); hướng hiện hành = các lệnh owner trong `plans/standing-orders.md` (đó là nơi G1–G5 được đọc ra). **Khác nhau ở thời gian sống và ai đổi:** vision/mission là bản sắc, gần như không đổi, đổi phải supersede một D-ADR; hướng là **chủ đề chiến lược của giai đoạn** (trong OKR là objective, trong SAFe là strategic theme), đổi khi tình hình đổi (vd. 12-07: "tắc nghẽn trước, tính năng chờ"), vài tuần đến một quý; goal là kết quả cụ thể trong một hướng, đo được, xong được. Chuỗi: vision → mission → hướng → goal → hàng. **Đề xuất quản lý hướng:** không thêm thực thể mới vào store (RUL104); hướng là một mục có ngày trong `plans/standing-orders.md`, lời owner, có thứ tự; mỗi goal ghi trong `why` nó thuộc hướng nào; thứ hạng goal (`--goal-rank`) do owner/thư ký đặt theo thứ tự hướng. Máy chỉ đọc goal; hướng là lý do của thứ hạng goal, không phải khoá xếp hạng riêng |
| 27 | Tên chuyên môn của "hướng" | Owner hỏi (vòng 4); shaper đề xuất **strategic theme** (gọi tắt *theme*; tiếng Việt "chủ đề chiến lược") | Ứng viên đã cân: *Objective* (OKR) kéo theo kỳ vọng goal là chỉ số key result theo quý, trong khi goal ở đây là một phạm vi việc có Done-when; *Initiative* đã bị dùng: ds-3in4yb5thk D5 gọi goal là "initiative of kind goal"; *Pillar* hàm ý vĩnh viễn, trùng vai mission; *Focus area* mơ hồ và đụng `fgos goal focus` đã retire. *Theme* đúng nghĩa trong roadmap theo chủ đề và SAFe (strategic theme: ưu tiên của giai đoạn, nối chiến lược với việc), và chưa mang nghĩa nào trong spec của repo (`rg -w theme docs/platform`) |
| 28 | Rà toàn chuỗi vision → mission → strategic theme → goal → work item (owner đồng ý chuỗi và tên *strategic theme*, vòng 4) | Đã rà (vòng 4), chờ owner chọn phạm vi | **Vision:** câu định vị ở `README.md`/`AGENTS.md`; chữ "vision" còn được dùng cho tầm nhìn của một component (`docs/platform/packaging-distribution/vision.md`): trùng tên. **Mission:** đặt đúng chỗ (D-ADR0035, `core/instructions/mission-boundary.md`, luôn nạp) nhưng không máy nào đọc: không hàng nào mang mission; lệnh 12-04 "tối đa một lane cho chính fgOS" chưa thực thi. **Theme:** nằm trong `plans/standing-orders.md` lẫn với lệnh vận hành (thứ tự plan, trần, chia máy), 18 mục, không có trạng thái active/hết hạn hay ngày xem lại; thêm lane ở program board và `product-priority-order` cũng đóng vai theme; hàng `p-jfa2jsuhil` còn muốn đưa lệnh "làm tháng 11 trước" vào luật luôn nạp. **Goal:** cơ chế đủ (item `workType: goal`, rank, `reviewed`, `active`, `ceiling`, `pull_order`, nhắc goal-list theo `supervisor.goalListMinActive`=1) nhưng **0 goal**; kho câu hỏi không có câu goal-list nào đang mở; `backlog query ready` xếp theo `created` trong khi `pull_order` xếp theo chuỗi khoá: **hai thứ tự** cho cùng câu hỏi; gateway còn `goalTier` (`p-7fdjwopmmw`); `p-28dd950c` (multi-focus) có trước D5. **Work item:** `priority` P1–P3 bắt buộc trên 488 file hàng (74/233/181) nhưng D5(d) đã đưa nó ra khỏi xếp hạng: tín hiệu kép (chính shaper đã dùng P1 để chọn); chỉ 7 hàng có `ceiling` (6 `execute`, 1 `plan`), mà admission giữ mọi plan không có hàng `ceiling` ≥ `execute`: ai đặt `ceiling` chưa rõ; `backlog query order` trả 480 hàng ở tầng 0 và 3 ở tầng 1: **đồ thị phụ thuộc gần như rỗng**; 0 hàng có `goal`. **Hệ quả:** không tầng nào nối với tầng trên bằng dữ kiện máy đọc được; thứ tự nhận việc thực tế chỉ còn P0, flow-blocker và tuổi |
| 29 | Lệnh 12-04 "tối đa một lane cho chính fgOS" | Owner làm rõ (vòng 4) | Owner: không có trường hợp vừa làm fgOS vừa làm project khác trong cùng chỗ: project khác làm ở working folder khác, dùng fgOS đã compile; khó khăn chỉ ở chỗ fgOS dùng chính nó để cải thiện chính nó. **Hệ quả:** mọi lane trong repo này đều là việc fgOS; câu lệnh 12-04 bước 3 (bản thư ký ghi) không áp được như một trần lane và **bỏ khỏi danh sách cần thực thi** (điểm 28). Ranh giới mission trong repo này đọc lại thành: một thay đổi fgOS phục vụ việc project khác dùng fgOS (#1/#2), hay chỉ phục vụ việc fgOS tự-host (#3, ví dụ đau của tự build, land, release trên chính mình). Đó là cách đọc tiêu chí 2. Câu chữ bước 3 trong `standing-orders.md` cần thư ký sửa cho khớp |
| 30 | `goalTier` thật ra là gì | Đọc lại theo yêu cầu owner (vòng 4); shaper đã mô tả sai | **Hai vai:** (1) **mốc giao hàng có danh sách đích**: item đánh dấu `mvp` hoặc `milestone` mang mảng `targets` (các item phải xong), đóng khi mọi target xong (`docs/knowledge/how-to-close-out-a-goaltier-milestone-mvp-item-once-all-its/`); dùng làm lộ trình thật, ví dụ MVP `tsk-4bc` "install/setup/doctor ổn định" có target là bốn milestone `tsk-3nx`, `tsk-4c05`, `tsk-3uj`, `tsk-2jc` (`docs/platform/packaging-distribution/history/distribution-vision.md` §6); (2) **khoá sắp xếp** đầu tiên của `fgos triage`. Hội đồng D5 (ds-3in4yb5thk) chỉ cân vai (2) ("hai tầng trộn độ quan trọng với tầm thời gian") khi bỏ nó; vai (1) chính là "goal cụ thể có tập việc" owner muốn: nó sống tiếp một nửa qua trường `goal` (hàng trỏ goal, ngược chiều `targets`), mất tầng MVP chứa milestone và bước đóng khi đủ target. Bị xoá ở rc.24 (2026-12-14, CHANGELOG). **Gateway:** `apps/fgos-gateway/src` không còn `goal-tier` từ `0cc9002e66` (2026-12-16), nên hàng `p-7fdjwopmmw` (P1) đã lỗi thời; mục "bỏ goalTier khỏi gateway" ở điểm 28 rút lại |
| 31 | Goal phẳng hay lồng MVP → milestone | **Owner đồng ý: goal phẳng dưới theme (vòng 4), chưa D-ID** | Lý do: (a) mục đích goal ở đây là làm việc tiếp theo cụ thể; một goal phẳng cụ thể đã thu còn ~13 hàng; (b) thứ tự bên trong goal là việc của cạnh `depends-on` và số gỡ chặn (plan này dựng), không cần một tầng; mốc trong goal là phụ thuộc, không phải cấp; (c) lần lồng trước (`goalTier` MVP → milestone) công cụ không theo kịp: `fgos rollup` không đọc `targets`, phải theo dõi bằng tay (`distribution-vision.md` §6), chỉ vài lần dùng thật; (d) mỗi tầng thêm là thêm thứ owner phải đặt và xem lại (ưu tiên 2). Goal quá to thì tách thành hai goal cùng theme, xếp hạng. **Giữ lại phần đã mất đáng giá:** bước đóng goal: goal xong khi Done-when đạt, và `backlog query goal <id>` cho thấy hàng còn mở của nó. **Điều kiện xem lại:** một goal thường xuyên giữ quá ~20 hàng mở, hoặc có những chặng cần Done-when khác nhau: khi đó lồng goal qua cạnh `parent` đã có |
| 32 | Quy mô discussion: tách hay giữ | Owner hỏi (vòng 4); shaper khuyên tách hai | **Đếm:** 31 điểm ở mục 3, 10 hạng mục ở mục 7, 3 câu hỏi kho đang treo. Bốn phần: **(A) chuỗi goal**: theme, goal, gắn hàng theo component, đóng goal, vai P1–P3, ai đặt `ceiling`; gần chốt, ít code vì `pull_order` đã xử lý goal; **(B) đồ thị cạnh từ pkm**: kiểu cạnh, trạng thái đề xuất, duyệt (Q2), tín hiệu tất định, pkm, không gian rộng, bước phán xét (Q3), phép đo T0; còn treo Q1–Q3 và phải đo trước; **(C) thứ tự giá trị**: sáu tiêu chí nối vào `pull_order`, `ready` dùng chung, giải thích; cần A, dùng B khi có; **(D) dọn dẹp**: chỗ ở của theme, chữ "vision" trùng, `p-7fdjwopmmw` lỗi thời, câu chữ lệnh 12-04, ~91 hàng không gắn được. **Tiền lệ:** ds-3in4yb5thk tới 28 quyết định / 50 điểm thì owner hỏi "có quá to không" và tách thành ba bộ, bộ chốt trước đi trước (§3 điểm 51 của nó). **Khuyên:** A+C ở lại discussion này (mục tiêu tối thượng của owner nằm ở đây), chốt sớm, ra một plan; B tách sang discussion mới, mang hàng `p-ma642qgxb6` và Q1–Q3, cung cấp tín hiệu cho tiêu chí 4 và 5 khi xong; D thành hàng backlog. Đổi lại: owner từng muốn một plan lớn; tách vì A không phải chờ phép đo và câu hỏi của B (cost of waiting) |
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

## 6. Thiết kế đề xuất `{#design}`

Toàn bộ mục này là **đề xuất**; owner đã đồng ý (chưa D-ID): mục tiêu (mục 2), sáu tiêu chí (mục 3, điểm 13), chuỗi giá trị và goal phẳng (điểm 23–31).

**Đích:** một câu trả lời "làm gì tiếp theo" cụ thể và có giải thích: danh sách hàng `ready` xếp theo giá trị, mỗi hàng kèm vì
sao (goal nào, đóng góp gì vào Done-when, gỡ chặn bao nhiêu, ai đang chờ, tốn bao nhiêu).

**Chuỗi giá trị (owner đồng ý vòng 4):** vision (`README.md`) → mission (D-ADR0035) → **strategic theme** (ưu tiên của giai
đoạn, lời owner, hiện là GA–GE) → **goal** (kết quả cụ thể, phẳng, thuộc một theme, Done-when đo được, có thứ hạng; item
`workType: goal` đã có trong work-item) → work item (trỏ tới một goal qua trường `goal`). Goal là thước đo: giá trị một hàng
= đóng góp vào Done-when của goal active, theo hạng goal; goal cụ thể thu tập ứng viên lại, không phải chấm cả backlog. Goal
đóng khi Done-when đạt; `backlog query goal <id>` cho thấy hàng còn mở của nó.

Hệ gồm ba tầng, tầng dưới không biết tầng trên.

1. **Tầng ràng buộc: đồ thị cạnh đúng.** Cạnh đã duyệt sống trong event store của work-item; `fgos-graph` (`packages/graph`)
   tính tầng, chu trình, đường tới hạn, số hàng gỡ chặn (`q-pz74rkggf3`). Hôm nay đồ thị gần như rỗng (`backlog query order`:
   480 hàng tầng 0, 3 hàng tầng 1). Cạnh có kiểu, hướng, bằng chứng, trạng thái "đề xuất"; máy chỉ tự ghi cạnh không chặn;
   cạnh chặn chờ duyệt (`q-rkf62y32md`). Mở rộng các cờ đã có của `backlog link`, không thêm kiểu trùng nghĩa.
2. **Tầng tín hiệu: suy ra, không điền tay.** pkm sinh ứng viên theo thứ hạng (hàng xóm gần nghĩa, goal gần nhất); tín hiệu
   tất định (id nhắc trong văn bản, component sở hữu, footprint chồng nhau): **component sở hữu là cách chính để gắn hàng vào
   goal**, vì một goal cụ thể nêu được component của nó; friction và câu hỏi treo cho chi phí chờ; bước phán xét gán kiểu,
   hướng, bằng chứng trên ứng viên đã lọc (`q-oi4vihujeg`). Mỗi tín hiệu đi kèm độ phủ đo được.
3. **Tầng giá trị: một thứ tự duy nhất.** Nối dài chuỗi khoá đã có ở `packages/supervision/rust/src/pull_order.rs` (P0, việc
   chặn dòng chảy, một chỗ cho hàng không goal, goal theo hạng với hàng gỡ chặn trước, tuổi) bằng sáu tiêu chí; `backlog query
   ready` dùng cùng thứ tự đó (hôm nay nó xếp theo `created`, lệch spec). Không điểm số, không lưu thứ hạng. Tiêu chí 2
   (mission) trong repo này đọc là: thay đổi phục vụ project khác dùng fgOS (#1/#2) hay chỉ phục vụ fgOS tự-host (#3).

**Bộ theme (owner đồng ý vòng 3, đặt lại thành theme ở vòng 4, chưa D-ID), xếp hạng và hướng đo đề xuất:**

| Hạng | Theme | Hướng đo (goal cụ thể dưới theme sẽ mang Done-when thật) |
|---|---|---|
| 1 | GA thông + nhanh: land, merge slot, release, thời gian gate, đĩa/RAM | rc publish xanh liên tục; land chờ slot dưới X phút; 7 ngày không cạn đĩa hay RAM |
| 2 | GB ổn định: test chập chờn, trunk đỏ, mất dữ liệu | trunk xanh N ngày liên tiếp; không test chập chờn dưới tải |
| 3 | GC tự chủ cho lead/head/Miu/supervisor: bớt quan liêu, bớt nhờ vả | số `coordination-help` và câu hỏi owner trên mỗi plan giảm một nửa |
| 4 | GD ranh giới component rõ; core không hardcode domain; harness lo ổn định, đúng đắn, tool tất định, kèm cơ chế điền doctrine; việc cần uyển chuyển giao agent | authority check không exception; core không tên domain; quy trình sống trong doctrine |
| 5 | GF phục vụ project khác (mission #1/#2) | (chưa đề xuất số; cần một project ngoài dùng được) |
| 6 | GE đa nền tảng Windows/macOS | (theo quyết định owner 2026-11-13: Windows "installs and activates") |

X, N là chỗ trống. Goal cụ thể đầu tiên: **"vòng đời seat và account ổn định"** thuộc GB (bật/đóng pane, bật seat, chọn
account, rotate account, sức khoẻ account), component `terminal-control`, `session-host`, `seat-binding`,
`derive-executor-facts`, `execution-doctor-judgments`; Done-when chờ chốt.

Phase đo đi trước: recall@k của cạnh `dependsOn` đã khai, độ chính xác khớp goal, độ phủ từng tín hiệu. Tín hiệu nào phủ
thấp thì không được dùng để xếp hạng cho tới khi phủ đủ.

```mermaid
flowchart LR
  A[hàng mở] --> S1[pkm: hàng xóm, goal gần nhất]
  A --> S2[tín hiệu tất định: id, component, footprint]
  A --> S3[chi phí chờ: friction, câu hỏi treo]
  S1 --> J[bước phán xét: kiểu, hướng, bằng chứng]
  S2 --> J
  J -->|không chặn| E[cạnh related tự ghi]
  J -->|chặn| P[cạnh đề xuất] -->|duyệt| G[event store work-item]
  E --> G
  G --> F[fgos-graph: ready, tầng, gỡ chặn, đường tới hạn]
  F --> V[mô hình giá trị: 6 tiêu chí theo bậc]
  S1 --> V
  S3 --> V
  V --> O[việc tiếp theo + vì sao]
```

## 7. Danh mục hạng mục `{#tasks}`

Mười hạng mục ứng viên cho một plan lớn; số trong ngoặc là use case của hàng `p-ma642qgxb6`.

### T0. Phép đo nền `{#task-measure}`
Recall@k của cạnh `dependsOn` đã khai báo; kiểm tra tool `related` của pkm; đo nhiễu trên corpus hiện tại; độ chính xác
khớp hàng với goal; độ phủ của từng tín hiệu trong sáu tiêu chí. Chặn T4, T5, T8.
Verify: một báo cáo đo trong `reports/` của plan, có bảng recall@1/3/5/10 và bảng độ phủ theo tiêu chí.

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

### T7. Sức khoẻ backlog và chỉ số `{#task-health}` (15, 17)
Tách hoặc gộp hàng, chỉ số chất lượng đồ thị (tỉ lệ hàng không có cạnh, hàng `ready` có hàng xóm chưa xong). Cuối plan, để
đo xem hướng có hiệu quả không.
Verify: chỉ số in ra một lệnh đọc, đối chiếu trước và sau T1–T6, T8.

### T9. Goal ứng viên từ backlog `{#task-goal-candidates}` (12)
pkm gom hàng mở thành cụm; cộng lệnh owner trong `plans/standing-orders.md` và lane program board; đề xuất danh sách goal
ứng viên, mỗi goal có Done-when đo được và các hàng thuộc nó. Chỉ đề xuất: owner duyệt qua secretary, rồi gắn `goal` cho
hàng. Chờ T0 (độ chính xác khớp goal). Chặn tiêu chí 1 của T8.
Verify: báo cáo đề xuất sinh ra mà không ghi gì vào store; sau khi owner duyệt, `fgos backlog query goals` không rỗng.

### T8. Mô hình giá trị: chọn việc tiếp theo `{#task-value-model}` (12, 13)
Nối dài chuỗi khoá đã có ở `packages/supervision/rust/src/pull_order.rs` (mục 3, điểm 15d) bằng sáu tiêu chí (mục 3, điểm 13),
và cho `backlog query ready` dùng cùng thứ tự đó (hôm nay `ready` chỉ xếp theo `created`, lệch spec); một truy vấn đọc trên view hiện tại: hàng `ready` xếp theo giá trị, mỗi hàng kèm
vì sao. Khớp goal cho hàng chưa gắn goal (use case 12) và soi trôi sang mission #3 là tín hiệu của tiêu chí 1 và 2. Không
ghi trường điểm lên hàng. Mở rộng `backlog query` hiện có (L10). Chờ T0 (độ phủ), dùng T6 (impact).
Verify: test cố định: đổi `goalRank` hoặc thêm một cạnh đã duyệt làm đổi thứ tự đúng như bậc tiêu chí nói; báo cáo so thứ
tự mới với thứ tự `order`/`top-unblock` hôm nay trên backlog thật.

Thứ tự gợi ý (không ràng buộc): T0 song song T1 và T2; T3 và T6 là giá trị nhanh; T4, T5 sau T0; T9 sau T0; T8 sau T0, T6 và T9; T7 cuối.
Mọi hạng mục đều là mở rộng QUA cửa hiện có (L10); plan phải ghi mục "Unattended run" khi lên `ready`.

## Hand-off

Chưa đủ điều kiện chuyển planner: chờ trả lời `q-pz74rkggf3`, `q-rkf62y32md`, `q-oi4vihujeg` (mục 3, điểm 1, 2, 5, 6)
và cách gộp tiêu chí (điểm 14). Điểm 3, 4, 7 không chặn hand-off: chúng là phép đo của T0.
