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
- q-kysu2mefsr: owner trả lời A trong chat (vòng 4), kèm câu hỏi ai ghi; còn mở phần người ghi.
- q-yjcuoi2crm (vòng 10, thay q-ne7gn7t6pm, q-wtvlprct4y): component `project-direction` (core) sở hữu vision/mission/theme; goal ở lại `work-item`.
- Đang chờ owner (ba câu, gom một lần): **q-dpax7yvggt** cách hàng gắn goal (điểm 8),
  **q-ejr74cyezo** goal mang `ceiling` (điểm 11), **q-ahlxx4jjtq** Done-when goal 1 (điểm 9). Mặc định nếu không trả lời trước
  2026-12-22 01:00 UTC: theo phương án A của mỗi câu.
- Điểm 10 (P1–P3): owner nói phải có tác động (vòng 2); chuyển sang `ds-sknrxghtdg` (vòng 3). Điểm 14 mới: GA chưa có goal.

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
| 7 | Theme ở đâu, ai ghi | **Owner (vòng 4, chat): A, file văn xuôi; chưa gắn cứng vào thư ký**; chưa ghi được vào store (`answer-not-owner`) | Máy không đọc theme. Owner hỏi: gán người ghi có cơ chế flexible không; quản lý thuần prose hay cần verb. Cơ chế hôm nay: (a) chữ trong skill (bảng "life facts" của `fgos-secretary`): prose, đổi bằng sửa skill, không ai cưỡng chế; (b) `packages/session-host/contracts/head-permissions.v1.json`: persona → verb allow/ask/deny, biên dịch vào crate, chỉ đổi qua code đã land, cưỡng chế nhưng cứng, và chỉ theo verb, không theo file; (c) mọi ghi qua store mang danh tính người ghi. Một file prose không có quyền theo file: ai land được đường dẫn đó thì sửa được. Lưu ý: `plans/standing-orders.md` máy có đọc (nguồn `standing-orders` của keeper đọc mục có ngày mới nhất, `supervision/spec.md` dòng 103), nên theme phải ra khỏi file đó. Đề xuất shaper: không gán người ghi; quy tắc theo nội dung: theme chỉ đổi theo lời owner, mỗi lần đổi ghi ngày và nguồn lời owner; session nào owner đang nói chuyện thì ghi. Không verb mới. Hàng `p-o3dux35b5f` |
| 8 | Ai ghi goal, hàng gắn goal thế nào | Ai ghi: **rõ** (thư ký, theo lệnh owner, `fgos-secretary` dòng 112). Cách gắn: **hỏi owner: q-dpax7yvggt** | Scout vòng 1: gắn tất định theo component vượt quá xa: 13 hàng của goal 1 nằm ở `supervision`, `session-host`, `runner`, `seat-binding`, `execution-core`, `packaging-distribution`, `session-rotation`; các area đó giữ ~120 file hàng; 120 file khác `area: unplaced`. `pull_order` đã đọc trường `goal` lưu trên hàng (`pull_order.rs` dòng 268), nhưng cửa không có cờ ghi nó (`backlog-door.v1.json`: không có `--goal`; chỉ `import` từ frontmatter). Đề xuất A: trường `goal` tường minh, ghi qua `fgos backlog set <row> --goal <id>`; component và pkm chỉ đề xuất ứng viên; thư ký ghi sau khi owner duyệt danh sách hàng của goal |
| 9 | Goal đầu tiên: "vòng đời seat và account ổn định" (GB) | Owner đồng ý goal; **Done-when hỏi owner: q-ahlxx4jjtq** | Đề xuất: (1) 7 ngày, lần bật session supervisor/keeper kết thúc `start-failed`/`start-refused` ≤ 2% số wake (`fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.outcome`; ngày 12-17 là 71 lỗi / 12 thành công, theo `p-7km3tedgez`); (2) mọi lần bật lỗi nêu nguyên nhân, không còn mã exit trần; (3) 13 hàng dưới đây `done` hoặc `wontfix` có lý do. Kho friction rỗng cho lỗi này, nên chỉ có metric wake. Component: `terminal-control`, `session-host` (gồm session-rotation), `seat-binding`, `derive-executor-facts`, `execution-doctor-judgments`, phần runner chuyển account. Hàng: `p-7km3tedgez`, `p-7r4yxkqx3e`, `p-73gjgsa63q`, `p-kijsxfuiy5`, `p-sozeraj6zq`, `p-v2x355vbgr`, `p-ufgicxjfij`, `p-455xuspko7`, `p-uykdzhkrp5`, `p-2otwq4fuc5`, `p-zyxiffe2kh`, `p-u7t6ws4ezy`, `p-kkkgpg6dzc` |
| 10 | Vai trò P1–P3 | **Chuyển sang `ds-sknrxghtdg` (vòng 3)** | Owner: P1–P3 phải có tác động (vòng 2). Vị trí của P trong chuỗi khoá là việc gộp tiêu chí, tức đề bài của `ds-sknrxghtdg`; ở đó sáu tiêu chí chưa có P1–P3 và điểm 2 của nó ("không từ trường người điền tay") mâu thuẫn trực tiếp với P1–P3, nên phải giải ở đó. Dữ kiện mang sang: D-ADR0095 / `ds-3in4yb5thk` D4/D5 bỏ P1–P3 khỏi thứ tự kéo; 0 goal nên hôm nay kéo theo tuổi; ba phương án A (khoá phụ sau goal), B (khoá trên goal), C (giữ nguyên). Discussion này không giữ phần nào của P1–P3 |
| 11 | Ai đặt `ceiling` | Ai: **rõ** (thư ký, khi lệnh owner nói tới đâu, `fgos-secretary` dòng 111). Goal mang ceiling: **hỏi owner: q-ejr74cyezo** | Chỉ 7 hàng có `ceiling`; `pull_order` không kéo hàng không có `ceiling` (`supervision/spec.md` dòng 246), nên goal active mà hàng không `ceiling` thì không chạy gì. Đề xuất A: goal có `ceiling` riêng; hàng thuộc goal active dùng `ceiling` của goal nếu không có của chính nó. B: thư ký ghi `ceiling` từng hàng lúc gắn |
| 12 | Mission trong repo này | Owner làm rõ (`ds-h3mryszto4` vòng 4) | Mọi lane trong repo này là việc fgOS; project khác chạy ở folder riêng trên fgOS đã compile. Ranh giới mission đọc thành: thay đổi phục vụ project khác dùng fgOS (#1/#2) hay chỉ phục vụ fgOS tự-host (#3). Bước 3 của lệnh 12-04 12:20 dựa trên tiền đề sai, cần thư ký sửa (`p-rmyasec76q`) |
| 13 | Quét thô backlog theo theme | Đề xuất (`ds-h3mryszto4` vòng 3) | Theo từ khoá tiêu đề, 483 hàng `proposed`: GA ~127, GB ~38, GC ~85, GD ~109, GE ~25, GF ~8, không gắn được ~91. Thô; phần gắn đúng làm theo điểm 8. Phát hiện: backlog gần như toàn việc cho chính fgOS |
| 14 | Goal đầu tiên thuộc GB, nhưng GA xếp trên | Mở (owner hỏi vòng 2: "goal 1 nên hiểu là gì") | "Goal 1" chỉ là goal đầu tiên được ghi vào store, không phải goal quan trọng nhất. GA (thông + nhanh) chưa có goal nào; nếu chỉ ghi goal GB, nó đứng hạng 1 chỉ vì là goal active duy nhất. Đề xuất: đặt một goal cho GA cùng lúc, hạng trên goal GB |
| 15 | Một chủ sở hữu cho chuỗi hướng | **Owner nghiêng về component mới (vòng 6); chờ q-yjcuoi2crm để declare** | Owner: "hướng B hơn, vì như vậy thậm chí có thể giúp chuẩn hóa lại vision/mission/theme. goal vẫn thuộc work-item". Đề xuất row `direction`: owns vision, mission, strategic theme (hạng, trạng thái, ngày xem lại), quy tắc mỗi goal nêu một theme và hạng goal theo thứ tự theme, người ghi theme; paths: file theme, `core/instructions/mission-boundary.md`; spec `docs/platform/project-direction/spec.md`; mustNotOwn: bản ghi goal và cửa backlog (`work-item`), thứ tự kéo (`supervision`). Goal vẫn là item `workType: goal` của `work-item`. Hôm nay: vision ở `README.md`/`AGENTS.md` không chủ; mission D-ADR0035 ở `platform-foundations.md` (row `platform-foundations`) và `mission-boundary.md`; narrative D-ADR0035 ở chỗ đã mint, spec mới trỏ tới. Giới hạn: kiểm coverage không chạy trên `plans/` (`layers.yaml` dòng 132). Component mới cần câu hỏi owner đã trả lời (`authority declare --approved-by`) Vòng 7–8: shaper đề xuất chuyển nghĩa goal sang `direction`, giữ bản ghi ở `work-item`; owner bác: "sao phải chuyển nghĩa đi, như vậy một sự thật ở 2 nơi à". Đúng: nghĩa của goal gắn liền với các field của nó (`goal-rank`, `active`, `reviewed`, `ceiling`), tách ra là hai spec cùng mô tả goal và sẽ trôi lệch. Chốt hướng (vòng 8): **goal trọn vẹn ở `work-item`** (nghĩa, field, cửa, ai ghi, khi đóng). `direction` chỉ giữ vision, mission, theme và thứ tự theme; ranh giới giữa hai bên là một tham chiếu: goal nêu theme của nó, `direction` không nói gì về goal ngoài câu trỏ sang `work-item` |
| 16 | Ràng buộc goal ↔ theme: chắc hay tuỳ chọn | **Owner xác nhận lai (vòng 13): fact `strategic-theme` tuỳ chọn trên goal, có thì hợp lệ; hiện ra, không chặn** | Owner: "chổ ràng buộc goal-theme chưa vững chắc và là optional với goal và cũng đồng nghĩa theme (nếu có) để cho người hiểu và không tham gia vào cơ chế pick item order?". Đúng với thiết kế hiện tại: `pull_order` không đọc theme; theme chỉ vào thứ tự qua `goal-rank` do người ghi goal đặt; goal nêu theme trong `why` (prose), không ai kiểm. Phương án: A. giữ như vậy; B. goal mang fact `strategic-theme` bắt buộc (id GA…GF lấy từ file theme của `direction`), cửa từ chối goal không có theme hoặc theme không có trong danh sách; `query goals` nhóm theo theme (lộ ngay theme active không có goal, như GA ở điểm 14); hạng vẫn do người đặt, máy không kiểm thứ tự; C. như B, thêm cảnh báo khi `goal-rank` ngược thứ tự theme. Theme không bao giờ là khoá riêng trong `pull_order` (sẽ là tín hiệu kép với `goal-rank`). Shaper khuyến nghị B Hệ quả: file theme vẫn là prose (q-kysu2mefsr A) nhưng cần một danh sách id máy đọc được (id GA…GF, trạng thái) ở đầu file, như frontmatter; `project-direction` công bố danh sách đó như một contract, cửa của `work-item` đọc nó để kiểm. Hướng phụ thuộc `work-item` → contract của `project-direction` do `fgos coding authority check` phán khi declare Vòng 12, owner: "goal nên lai, không bắt buộc nhỉ, bắt buộc theme có vẻ cứng quá … một project phát triển đúng đắn thì phải có strategic theme nhỏ". Đề xuất lai của shaper: `theme` tuỳ chọn ở cửa; có thì phải hợp lệ (`strategic-theme-unknown` vẫn từ chối); `query goals` hiện hai nhóm để thấy thay vì chặn: goal không theme, theme active không goal. Lý do: một field bắt buộc bị điền cho qua (chọn đại một theme để qua cửa) là dữ liệu sai khó thấy; goal không vừa theme nào lại là tín hiệu có ích (danh sách theme thiếu, hoặc goal lệch hướng). Project nhỏ chưa có theme vẫn dùng goal được |
| 17 | Tên và tầng của component mới | **Owner đề xuất (vòng 10): `project-direction`, ở core; hỏi lại q-yjcuoi2crm** | `domain-scope` tính theo đường dẫn (`layers.yaml` dòng 108–127): mọi thứ ngoài `domains/<name>/` là core, nên spec `docs/platform/project-direction/` vốn là core; `domain: coding` trên các hàng là domain của việc xây, không phải tầng của component; `fgos coding authority` là verb của domain coding nhưng model là của cả project. Tên `project-direction` đúng hơn: core định nghĩa **hình** (vision, mission, theme, thứ tự, người ghi) mà mọi project dùng fgOS giữ, **nội dung** là của từng project, đặt ở đường dẫn lấy từ `fgos convention`, không hard-code `plans/` (phục vụ mission #1/#2). Alias `direction`, `định hướng dự án` |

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

- 2026-12-20 Vòng 3. Owner: "P1-P3 này có nên move qua cho ds-sknrxghtdg-next-work-value-order không". Shaper: nên; vị
  trí của P trong chuỗi khoá là việc gộp tiêu chí, và điểm 2 của `ds-sknrxghtdg` mâu thuẫn với P1–P3. Chuyển điểm 10 và
  bỏ hạng mục A4; báo shaper/thư ký của `ds-sknrxghtdg`. Owner hỏi "goal 1 nên hiểu là gì": ghi điểm 14.

- 2026-12-20 Vòng 4. Owner về q-kysu2mefsr: "A, nhưng khoan fix vào thư ký, việc gán cho ai đó có cơ chế nào đó flexibile
  không, và hệ quản lý này là thuần skill/instruction/prose hay phải cần verb riêng?". Shaper thử ghi câu trả lời qua
  `fgos questions answer`: bị từ chối `answer-not-owner` (chỉ owner ghi). Scout cơ chế gán vai: điểm 7.

- 2026-12-20 Vòng 5. Owner: "mặc dù là thuần prose nhưng liệu nên có 1 concept/component-authority nào để nhận trách nhiệm
  việc này, không thì knowledge về nhiệm vụ sẽ phân tán tự phát khắp nơi. authority có thể quản lý kiểu này chưa". Scout
  model authority: điểm 15.

- 2026-12-20 Vòng 6. Owner: "Anh hướng B hơn, vì như vậy thậm chí có thể giúp chuẩn hóa lại vision/mission/theme. goal vẫn
  thuộc work-item đúng không (nhớ là 1 goal là 1 work-item)". Shaper: đúng, goal ở lại `work-item`. Hỏi chính thức
  q-yjcuoi2crm (component mới cần câu trả lời owner để declare). §6 sinh lại phần chủ sở hữu.

- 2026-12-20 Vòng 7. Owner: "thế goal có nên move qua component mới không". Shaper: chuyển nghĩa và chính sách của goal,
  giữ bản ghi ở `work-item` (điểm 15).

- 2026-12-20 Vòng 8. Owner: "ủa vậy sao phải chuyển nghĩa đi. như vậy một sự thật ở 2 nơi à". Shaper nhận sai: bỏ đề xuất
  vòng 7; goal trọn vẹn ở `work-item`, `direction` không định nghĩa goal (điểm 15). Lưu ý: phương án A của q-ne7gn7t6pm
  có câu "quy tắc mỗi goal nêu một theme và hạng goal theo thứ tự theme" thuộc `direction`; khi declare, quy tắc đó nằm ở
  spec `work-item`, `direction` chỉ cung cấp thứ tự theme. Đã hỏi lại bằng q-wtvlprct4y (`--supersedes q-ne7gn7t6pm`), rồi q-yjcuoi2crm (`--supersedes q-wtvlprct4y`, vòng 10: tên `project-direction`).

- 2026-12-20 Vòng 9. Owner: "như vậy chổ ràng buộc goal-theme chưa vững chắc và là optional với goal và cũng đồng nghĩa
  theme (nếu có) để cho người hiểu và không tham gia vào cơ chế pick item order?". Shaper: đúng với thiết kế hiện tại; đề
  xuất làm chắc điểm nối (điểm 16).

- 2026-12-20 Vòng 10. Owner: "component mới có nên goại là project-direction và đặt ở core, không phải coding?". Shaper:
  đồng ý tên; component vốn là core theo đường dẫn; tách hình (core) khỏi nội dung (từng project). Hỏi lại q-yjcuoi2crm.

- 2026-12-20 Vòng 11. Owner: "Anh chọn B cho Câu hỏi: liên kết goal ↔ theme". Ghi điểm 16; §6 và hạng mục A1b.

- 2026-12-20 Vòng 12. Owner: "à, thật ra thì goal nên lai, không bắt buộc nhỉ, bắt buộc theme có vẻ cứng quá, em nghĩ sao?
  một project phát triển đúng đắn thì phải có strategic theme nhỏ". Shaper đồng ý; đề xuất lai (điểm 16), chờ owner xác nhận.

- 2026-12-20 Vòng 13. Owner: "ok, đồng ý, vẫn dùng fact cho theme đúng không? và em nên dùng strategic-theme không nên dùng
  theme dễ lộn." Owner xác nhận hướng lai (điểm 16). Shaper: đúng, là fact trên item goal; đổi tên fact, cờ và mã từ chối
  sang `strategic-theme`, chữ trong §6/§7 sang "strategic theme".

## 6. Thiết kế đề xuất `{#design}`

Đề xuất. Owner đã đồng ý điểm 1–5 ở §3 (chưa D-ID). Các phần đánh dấu (A) theo phương án khuyến nghị của câu hỏi đang chờ;
đổi nếu owner chọn khác.

**Chuỗi:** vision → mission → **strategic theme** (ưu tiên của giai đoạn, lời owner, vài tuần tới một quý) → **goal** (kết
quả cụ thể, phẳng, thuộc một strategic theme, Done-when đo được, thứ hạng, `ceiling`) → work item (trỏ một goal qua trường `goal`).

**Chủ sở hữu (điểm 15, q-yjcuoi2crm):** component mới `project-direction` (core) giữ vision, mission, strategic theme và thứ tự strategic theme, một spec `docs/platform/project-direction/spec.md` là chỗ duy nhất của tri thức đó (kể cả ai ghi strategic theme); skill chỉ trỏ tới.
Goal trọn vẹn ở `work-item` (nghĩa, field, cửa, ai ghi, khi đóng), một chỗ duy nhất. Goal có thể mang fact `strategic-theme`
(điểm 16, hướng lai, chờ xác nhận): tuỳ chọn; có thì phải là id trong danh sách của `project-direction`; `query goals` nhóm theo
strategic theme và hiện goal không strategic theme cùng strategic theme active không goal. Hạng goal do người đặt; máy không kiểm thứ tự; strategic theme không là
khoá của `pull_order`. `project-direction` chỉ giữ vision, mission,
strategic theme và thứ tự strategic theme; goal nêu strategic theme của nó, đó là điểm nối duy nhất. `supervision` chỉ tiêu thụ goal để kéo việc.

**Theme (owner chọn A):** một file văn xuôi thuộc `project-direction`: mỗi strategic theme có hạng, trạng thái, ngày xem lại, lời owner.
Người ghi do spec `project-direction` nêu, không gắn cứng (điểm 7): chỉ lời owner có ngày và nguồn, không verb mới. `standing-orders.md` chỉ giữ lệnh vận hành và trỏ tới file đó. Máy không đọc strategic theme; goal ghi strategic theme trong `why`; thư
ký đặt `--goal-rank` theo thứ tự strategic theme.

**Goal:** item `workType: goal` đã có (`--goal-rank`, `--reviewed`, `--active`). Thư ký ghi theo lệnh owner (doctrine có
sẵn). Mỗi goal mang Done-when đo được, strategic theme trong `why`, và (A, q-ejr74cyezo) một `ceiling` mà hàng của nó thừa hưởng nếu
hàng không có `ceiling` riêng. Goal đóng khi Done-when đạt; `fgos backlog query goal <id>` cho thấy hàng còn mở.

**Gắn hàng (A, q-dpax7yvggt):** trường `goal` tường minh trên hàng, ghi qua `fgos backlog set <row> --goal <id>` (một cờ mới
trên verb có sẵn, L10). Component sở hữu (`area`, `fgos coding authority locate`) và cụm pkm chỉ **đề xuất** hàng ứng viên
và goal ứng viên trong một báo cáo không ghi store; owner duyệt; thư ký ghi. Hàng sinh từ việc của goal (`discovered-from`)
được đề xuất vào goal đó.

**Chọn việc:** `pull_order` không đổi thứ tự khoá (P0, flow-blocker, một slot không goal, goal theo hạng, tuổi); chỉ đổi phép
kiểm `ceiling` để đọc `ceiling` của goal (A, q-ejr74cyezo).

**Goal đầu tiên:** "vòng đời seat và account ổn định", strategic theme GB, Done-when theo q-ahlxx4jjtq, 13 hàng ở §3 điểm 9 là danh
sách đầu.

```mermaid
flowchart TD
  V[vision: README] --> M[mission: D-ADR0035]
  subgraph pd [component project-direction, core]
    V
    M
    T[strategic theme: file văn xuôi, lời owner]
  end
  M --> T
  T -. thứ tự .-> G[goal = work item workType goal, thuộc work-item: Done-when, goal-rank, ceiling]
  C[component + cụm pkm] -. đề xuất .-> R[báo cáo ứng viên]
  R -->|owner duyệt, thư ký ghi --goal| W[work item: goal]
  G --> W
  W --> P[pull_order: ceiling hàng hoặc của goal]
```

## 7. Danh mục hạng mục `{#tasks}`

### A1. Chỗ ở của strategic theme `{#task-theme-home}`
Một file strategic theme dưới `plans/` (hạng, trạng thái, ngày xem lại, lời owner); `standing-orders.md` trỏ tới đó. Hàng
`p-o3dux35b5f`. Owner chọn A. Không code. Người ghi: chưa gắn cứng (điểm 7).
Verify: sáu strategic theme đọc được ở một chỗ; không lệnh vận hành nào trong file strategic theme; `standing-orders.md` không còn thứ tự strategic theme.

### A0. Component `project-direction` `{#task-project-direction-component}`
Declare row `project-direction` (`fgos coding authority declare --kind component --approved-by q-yjcuoi2crm`), viết
`docs/platform/project-direction/spec.md`: vision, mission (trỏ D-ADR0035), strategic theme và thứ tự, người ghi strategic theme, một câu trỏ goal sang `work-item`; chuẩn hoá
chữ "vision" (`p-6ghv7ioeae`). Chờ q-yjcuoi2crm.
Verify: `fgos coding authority locate "strategic themes and goals"` trả `project-direction` đầu tiên; `fgos coding authority render --check` sạch.

### A1b. Goal mang `strategic-theme` (tuỳ chọn, có thì hợp lệ) `{#task-goal-strategic-theme}`
Fact `strategic-theme` tuỳ chọn trên item `workType: goal`, ghi qua `fgos backlog set <goal> --strategic-theme <id>`; cửa từ chối id không có
trong danh sách của `project-direction` (`strategic-theme-unknown`); `query goals` nhóm theo strategic theme, hiện goal không strategic theme và strategic theme
active không có goal. File strategic theme có danh sách id máy đọc được ở đầu file. Cần A0. Điểm 16.
Verify: test cửa trong crate `packages/work-item/rust`: strategic theme lạ bị từ chối, goal không strategic theme được nhận; `query goals` trả
goal không strategic theme và strategic theme active không goal.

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

### A5. Ghi goal đầu tiên `{#task-first-goal}`
Thư ký ghi goal 1 (Done-when theo q-ahlxx4jjtq, strategic theme GB, hạng 1, `ceiling` theo q-ejr74cyezo), rồi gắn 13 hàng qua cửa A2.
Cần A2 xong. Việc của thư ký, không code.
Verify: `fgos backlog query goals` có goal 1 active; `fgos backlog query goal <id>` trả 13 hàng.

### A6. Sửa portfolio và tên `{#task-portfolio-fixes}`
`p-6ghv7ioeae` (chữ "vision" trùng tên), `p-rmyasec76q` (`p-7fdjwopmmw` lỗi thời, câu chữ lệnh 12-04). Việc của thư ký và
chủ doc. `p-28dd950c` (multi-focus): đã thoả bởi "nhiều goal active theo hạng" của `pull_order`; đề xuất đóng khi plan của
discussion này xong.

## Hand-off

Chưa đủ điều kiện chuyển planner: chờ q-kysu2mefsr, q-dpax7yvggt, q-ejr74cyezo, q-ahlxx4jjtq. Điểm 1–5 cần giữ ổn thêm một vòng
rồi mới mint D-ID.
