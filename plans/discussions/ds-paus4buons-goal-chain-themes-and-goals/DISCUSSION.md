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

- **Settled** (vòng 24, 2026-12-20). Mọi câu hỏi owner đã trả lời và ack (q-kysu2mefsr A, q-dpax7yvggt A, q-ejr74cyezo B,
  q-yjcuoi2crm A, q-g2dy462ael A). Quyết định D1–D11 ở §4; hand-off ở cuối file.
- Mở ngoài phạm vi: vai trò P1–P3 (`ds-sknrxghtdg`), chọn máy qua mọi phase (`p-6l2wynngvu`), account tươi (`p-4k3gshaewa`)
  và output bị cắt (`p-23sgjfdke6`) là hàng của goal 1.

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
| 7 | Theme ở đâu, ai ghi | **Owner trả lời q-kysu2mefsr = A (ghi vào store vòng 16)**: file văn xuôi; người ghi không gắn cứng vào thư ký | Máy không đọc theme. Owner hỏi: gán người ghi có cơ chế flexible không; quản lý thuần prose hay cần verb. Cơ chế hôm nay: (a) chữ trong skill (bảng "life facts" của `fgos-secretary`): prose, đổi bằng sửa skill, không ai cưỡng chế; (b) `packages/session-host/contracts/head-permissions.v1.json`: persona → verb allow/ask/deny, biên dịch vào crate, chỉ đổi qua code đã land, cưỡng chế nhưng cứng, và chỉ theo verb, không theo file; (c) mọi ghi qua store mang danh tính người ghi. Một file prose không có quyền theo file: ai land được đường dẫn đó thì sửa được. Lưu ý: `plans/standing-orders.md` máy có đọc (nguồn `standing-orders` của keeper đọc mục có ngày mới nhất, `supervision/spec.md` dòng 103), nên theme phải ra khỏi file đó. Đề xuất shaper: không gán người ghi; quy tắc theo nội dung: theme chỉ đổi theo lời owner, mỗi lần đổi ghi ngày và nguồn lời owner; session nào owner đang nói chuyện thì ghi. Không verb mới. Hàng `p-o3dux35b5f` |
| 8 | Ai ghi goal, hàng gắn goal thế nào | Ai ghi: **rõ** (thư ký, theo lệnh owner, `fgos-secretary` dòng 112). Cách gắn: **owner trả lời q-dpax7yvggt = A (vòng 21)**: trường `goal` tường minh, máy đề xuất, owner duyệt, thư ký ghi | Scout vòng 1: gắn tất định theo component vượt quá xa: 13 hàng của goal 1 nằm ở `supervision`, `session-host`, `runner`, `seat-binding`, `execution-core`, `packaging-distribution`, `session-rotation`; các area đó giữ ~120 file hàng; 120 file khác `area: unplaced`. `pull_order` đã đọc trường `goal` lưu trên hàng (`pull_order.rs` dòng 268), nhưng cửa không có cờ ghi nó (`backlog-door.v1.json`: không có `--goal`; chỉ `import` từ frontmatter). Đề xuất A: trường `goal` tường minh, ghi qua `fgos backlog set <row> --goal <id>`; component và pkm chỉ đề xuất ứng viên; thư ký ghi sau khi owner duyệt danh sách hàng của goal |
| 9 | Goal đầu tiên: "vòng đời seat và account ổn định" (GB) | Owner đồng ý goal; **Done-when: owner đồng ý 6 mặt trong chat (vòng 22); hỏi lại q-g2dy462ael (thay q-ahlxx4jjtq) để ghi vào store** | Sửa vòng 1: kho friction **không** rỗng; vòng 1 đọc snapshot rời của worktree (thiếu `--dir`). Friction thật (`fgos friction rank --dir <main>`) gần như toàn land/merge/disk (GA); về seat/account chỉ `head-session-cancelled-at-start` (3), nên friction không làm thước được cho goal này. Metric `fgos.supervisor.wake` shaper không được chạy (không có row quyền; cửa sổ quyền tự hỏi owner q-cjvp47arlr, q-pnzhcfezlz, shaper đã huỷ); thư ký/supervisor chạy được. Quét backlog (tiêu đề seat/account/credential/quota/session/keeper/login, trạng thái mở) thêm 7 hàng: `p-yb3bs5bfdc` (P1, hook agy hỏng khi wrapper account đặt HOME), `p-cl3rqf4sdb` (P1, seat claude dự phòng bị từ chối mọi verb đọc), `p-pyzphtk4ru` (P1, review kẹt trên seat claude), `p-ucnc6j52qk` (bật shaper từ chối topic mới), `p-yvrredtequ` (wake mở handoff cũ), `p-gfpohkjss2` (mask login-store không tới confinement), `p-7r4yxkqx3e` đã có. Đề xuất bỏ `p-kkkgpg6dzc` (chuyển Node→Rust là GD, không phải ổn định). Done-when đề xuất, 4 mặt, mỗi mặt nhóm hàng của nó: (1) **bật session**: mọi lần bật head/keeper thành công hoặc từ chối nêu nguyên nhân, không mã trần; 7 ngày `start-failed`+`start-refused` ≤ 2% số wake (`p-7km3tedgez`, `p-u7t6ws4ezy`, `p-ucnc6j52qk`, `p-yvrredtequ`); (2) **chọn seat**: seat binding và `decide` cho cùng một đáp án; head nhận đúng seat owner cấu hình; seat dự phòng claude không bị từ chối verb đọc (`p-sozeraj6zq`, `p-v2x355vbgr`, `p-cl3rqf4sdb`, `p-pyzphtk4ru`); (3) **account**: credential lỗi thì chuyển account kế trong cùng run, không gắn lại account vừa lỗi; quarantine quota hết hạn không chặn cài; agy có probe để gỡ quarantine (`p-73gjgsa63q`, `p-kijsxfuiy5`, `p-zyxiffe2kh`, `p-455xuspko7`, `p-uykdzhkrp5`, `p-ufgicxjfij`, `p-gfpohkjss2`); (4) **pane sống**: lead idle đánh thức được; dòng not-logged-in tạm của agy không bị đọc thành login chết; hook chạy dưới wrapper account (`p-7r4yxkqx3e`, `p-2otwq4fuc5`, `p-yb3bs5bfdc`). Goal đạt khi cả các mặt có bằng chứng (test + một live proof mỗi mặt) và mọi hàng trong danh sách `done`/`wontfix` có lý do Vòng 18, owner thêm hai mặt: (5) **seat làm tới xong**: seat chạy tới khi xong việc, không fail, không chết hay bị cắt giữa chừng, không hỏng vì nền tảng; đo bằng kết cục run (`parked`/`halted` có lý do nền tảng, `work-state/spec.md` O4) và friction `execution-timeout`, `resource-recovery-required`; hàng `p-hiuuaescu3` (P1, review hằng giờ gắn gemini và chết trước khi tới model), `p-7svdtjfsij` (P1, /tmp của head trong RAM đầy, cạn bộ nhớ máy), `p-gu5u2zrj35` (head pi/omp bị `session type` từ chối), `p-siwamt2owf` (head đổi tên giữa chừng mất câu hỏi của mình); (6) **account tươi và rotate đúng**: mỗi provider luôn còn ít nhất một account login tươi; login sắp hết hạn được làm mới hoặc rotate trước khi seat gắn; seat không bao giờ gắn account hết hạn hoặc đang quarantine; hôm nay login hết hạn chỉ thấy sau khi xảy ra (`supervision/spec.md`, Expired login is not live); không hàng mở nào giữ account tươi trước hạn, shaper mở `p-4k3gshaewa` (P1); thêm `p-hajxjxbhzu`, giữ lại `p-kkkgpg6dzc` (use case rotation, nay thuộc mặt 6). Tổng 26 hàng Vòng 19, owner: mặt 5 gồm cả "hay bị cắt giữa chừng, output truncate". Không hàng mở nào và không lớp friction nào nói tới output bị cắt; shaper mở `p-23sgjfdke6` (P1). Điều kiện thêm cho mặt 5: mỗi chỗ cắt output được gọi tên kèm nguyên nhân; kết quả bị cắt được ghi là bị cắt, không bị đọc như đã xong. Tổng 27 hàng Vòng 20, owner: "thực chất deepseek luôn bị truncate, nên các task mà có output dài luôn bị cắt". Scout: deepseek chạy qua pi trên thehive (`deepseek-v4.1-flash`, `.fgos/config.yaml` executors.deepseek); ba hàng trước cùng nguyên nhân đã đóng `done`: `p-3jtwwzchjl` (giới hạn output đếm mọi sự kiện thinking của pi), `p-n7k252st2o`, `p-2gucjbaqev`, rồi `p-atqxw6gly4` (2026-12-04: unit đọc 35 phút, 28 MB thinking, 0 edit; sau fix vẫn 3 brief dài timeout; deepseek settle 5 ok / 63 từ 2026-12-05). Hàng đóng mà lỗi còn: lặp lại lần thứ tư. Hôm nay chỉ `code:implement` để claude trước; `execute`, `fgos-coding-implement`, `coding:implement`, `code:test`, `code:refactor` vẫn thử gemini rồi deepseek. Đề xuất cho mặt 5: Done-when gồm "một brief dài chạy tới xong trên mỗi executor còn trong route, hoặc executor đó ra khỏi route của việc có output dài"; `p-23sgjfdke6` mang bằng chứng này Vòng 22: đếm lại, danh sách là **26 hàng** (vòng 19 ghi 27 là đếm sai): mặt 1: 4, mặt 2: 4, mặt 3: 7, mặt 4: 3, mặt 5: 5, mặt 6: 3 |
| 10 | Vai trò P1–P3 | **Chuyển sang `ds-sknrxghtdg` (vòng 3)** | Owner: P1–P3 phải có tác động (vòng 2). Vị trí của P trong chuỗi khoá là việc gộp tiêu chí, tức đề bài của `ds-sknrxghtdg`; ở đó sáu tiêu chí chưa có P1–P3 và điểm 2 của nó ("không từ trường người điền tay") mâu thuẫn trực tiếp với P1–P3, nên phải giải ở đó. Dữ kiện mang sang: D-ADR0095 / `ds-3in4yb5thk` D4/D5 bỏ P1–P3 khỏi thứ tự kéo; 0 goal nên hôm nay kéo theo tuổi; ba phương án A (khoá phụ sau goal), B (khoá trên goal), C (giữ nguyên). Discussion này không giữ phần nào của P1–P3 |
| 11 | Ai đặt `ceiling`; goal có mang ceiling không | **Owner trả lời q-ejr74cyezo = B (ghi vào store vòng 16)**: thư ký đặt `ceiling` từng hàng, goal không mang ceiling; `pull_order` không đổi | Owner: "B, thật ra cần thảo luận một quy trình tự động tốt hơn, vì việc chọn hiện tại có liên quan đến máy nào và ưu tiên cho máy nào sẽ làm item đó (trong tất cả phase của nó từ planner tới execution và các bước sau)". Hôm nay đặt máy chỉ ở mức plan: trường `host` trong `plan.md`, ai admit trước thì giữ (`supervision/spec.md` mục Placement, `ds-izibwo45vm`); shaper và planner chạy ở máy nào bật nó; không key nào chọn máy. Phần "tự động tốt hơn" và chọn máy qua mọi phase nằm ngoài discussion này: mở hàng `p-6l2wynngvu` (P1, supervision); cần một discussion riêng (thư ký mở) |
| 12 | Mission trong repo này | Owner làm rõ (`ds-h3mryszto4` vòng 4) | Mọi lane trong repo này là việc fgOS; project khác chạy ở folder riêng trên fgOS đã compile. Ranh giới mission đọc thành: thay đổi phục vụ project khác dùng fgOS (#1/#2) hay chỉ phục vụ fgOS tự-host (#3). Bước 3 của lệnh 12-04 12:20 dựa trên tiền đề sai, cần thư ký sửa (`p-rmyasec76q`) |
| 13 | Quét thô backlog theo theme | Đề xuất (`ds-h3mryszto4` vòng 3) | Theo từ khoá tiêu đề, 483 hàng `proposed`: GA ~127, GB ~38, GC ~85, GD ~109, GE ~25, GF ~8, không gắn được ~91. Thô; phần gắn đúng làm theo điểm 8. Phát hiện: backlog gần như toàn việc cho chính fgOS |
| 14 | Goal đầu tiên thuộc GB, nhưng GA xếp trên | Mở (owner hỏi vòng 2: "goal 1 nên hiểu là gì") | "Goal 1" chỉ là goal đầu tiên được ghi vào store, không phải goal quan trọng nhất. GA (thông + nhanh) chưa có goal nào; nếu chỉ ghi goal GB, nó đứng hạng 1 chỉ vì là goal active duy nhất. Đề xuất: đặt một goal cho GA cùng lúc, hạng trên goal GB Vòng 14, owner chưa hiểu câu hỏi. Giải thích: `pull_order` xếp goal theo `goal-rank`; nếu chỉ goal GB tồn tại, nó đứng đầu, nên việc ổn định seat/account được kéo trước mọi việc GA (thông + nhanh: land, merge slot, release, disk) dù owner xếp GA trên GB; việc GA chỉ còn đi qua slot "không goal" (một slot) hoặc tuổi. Friction thật cho thấy GA đang đau nhất (land-gate-failed 25, git-timeout 13, merge 16, disk 3). Câu hỏi thật: có đặt goal GA ngay cùng lúc, xếp trên goal GB không Vòng 22, owner: "anh tưởng ngay từ đầu em sẽ nói là có phase duyệt lại các backlog chưa xong và xác định goal/theme cho từng item?". Điểm 14 gộp vào phase rà backlog (điểm 18): goal GA, nếu cần, ra từ cụm hàng GA trong phase đó, cùng thứ hạng mọi goal |
| 15 | Một chủ sở hữu cho chuỗi hướng | **Owner trả lời q-yjcuoi2crm = A (vòng 16)**: component mới core `project-direction`; goal trọn vẹn ở `work-item`. Declare là việc của plan (hạng mục A0, `--approved-by q-yjcuoi2crm`); shaper không ghi ngoài `plans/discussions` | Owner: "hướng B hơn, vì như vậy thậm chí có thể giúp chuẩn hóa lại vision/mission/theme. goal vẫn thuộc work-item". Đề xuất row `direction`: owns vision, mission, strategic theme (hạng, trạng thái, ngày xem lại), quy tắc mỗi goal nêu một theme và hạng goal theo thứ tự theme, người ghi theme; paths: file theme, `core/instructions/mission-boundary.md`; spec `docs/platform/project-direction/spec.md`; mustNotOwn: bản ghi goal và cửa backlog (`work-item`), thứ tự kéo (`supervision`). Goal vẫn là item `workType: goal` của `work-item`. Hôm nay: vision ở `README.md`/`AGENTS.md` không chủ; mission D-ADR0035 ở `platform-foundations.md` (row `platform-foundations`) và `mission-boundary.md`; narrative D-ADR0035 ở chỗ đã mint, spec mới trỏ tới. Giới hạn: kiểm coverage không chạy trên `plans/` (`layers.yaml` dòng 132). Component mới cần câu hỏi owner đã trả lời (`authority declare --approved-by`) Vòng 7–8: shaper đề xuất chuyển nghĩa goal sang `direction`, giữ bản ghi ở `work-item`; owner bác: "sao phải chuyển nghĩa đi, như vậy một sự thật ở 2 nơi à". Đúng: nghĩa của goal gắn liền với các field của nó (`goal-rank`, `active`, `reviewed`, `ceiling`), tách ra là hai spec cùng mô tả goal và sẽ trôi lệch. Chốt hướng (vòng 8): **goal trọn vẹn ở `work-item`** (nghĩa, field, cửa, ai ghi, khi đóng). `direction` chỉ giữ vision, mission, theme và thứ tự theme; ranh giới giữa hai bên là một tham chiếu: goal nêu theme của nó, `direction` không nói gì về goal ngoài câu trỏ sang `work-item` |
| 16 | Ràng buộc goal ↔ theme: chắc hay tuỳ chọn | **Owner xác nhận lai (vòng 13): fact `strategic-theme` tuỳ chọn trên goal, có thì hợp lệ; hiện ra, không chặn** | Owner: "chổ ràng buộc goal-theme chưa vững chắc và là optional với goal và cũng đồng nghĩa theme (nếu có) để cho người hiểu và không tham gia vào cơ chế pick item order?". Đúng với thiết kế hiện tại: `pull_order` không đọc theme; theme chỉ vào thứ tự qua `goal-rank` do người ghi goal đặt; goal nêu theme trong `why` (prose), không ai kiểm. Phương án: A. giữ như vậy; B. goal mang fact `strategic-theme` bắt buộc (id GA…GF lấy từ file theme của `direction`), cửa từ chối goal không có theme hoặc theme không có trong danh sách; `query goals` nhóm theo theme (lộ ngay theme active không có goal, như GA ở điểm 14); hạng vẫn do người đặt, máy không kiểm thứ tự; C. như B, thêm cảnh báo khi `goal-rank` ngược thứ tự theme. Theme không bao giờ là khoá riêng trong `pull_order` (sẽ là tín hiệu kép với `goal-rank`). Shaper khuyến nghị B Hệ quả: file theme vẫn là prose (q-kysu2mefsr A) nhưng cần một danh sách id máy đọc được (id GA…GF, trạng thái) ở đầu file, như frontmatter; `project-direction` công bố danh sách đó như một contract, cửa của `work-item` đọc nó để kiểm. Hướng phụ thuộc `work-item` → contract của `project-direction` do `fgos coding authority check` phán khi declare Vòng 12, owner: "goal nên lai, không bắt buộc nhỉ, bắt buộc theme có vẻ cứng quá … một project phát triển đúng đắn thì phải có strategic theme nhỏ". Đề xuất lai của shaper: `theme` tuỳ chọn ở cửa; có thì phải hợp lệ (`strategic-theme-unknown` vẫn từ chối); `query goals` hiện hai nhóm để thấy thay vì chặn: goal không theme, theme active không goal. Lý do: một field bắt buộc bị điền cho qua (chọn đại một theme để qua cửa) là dữ liệu sai khó thấy; goal không vừa theme nào lại là tín hiệu có ích (danh sách theme thiếu, hoặc goal lệch hướng). Project nhỏ chưa có theme vẫn dùng goal được |
| 17 | Tên và tầng của component mới | **Owner trả lời q-yjcuoi2crm = A (vòng 16)** | `domain-scope` tính theo đường dẫn (`layers.yaml` dòng 108–127): mọi thứ ngoài `domains/<name>/` là core, nên spec `docs/platform/project-direction/` vốn là core; `domain: coding` trên các hàng là domain của việc xây, không phải tầng của component; `fgos coding authority` là verb của domain coding nhưng model là của cả project. Tên `project-direction` đúng hơn: core định nghĩa **hình** (vision, mission, theme, thứ tự, người ghi) mà mọi project dùng fgOS giữ, **nội dung** là của từng project, đặt ở đường dẫn lấy từ `fgos convention`, không hard-code `plans/` (phục vụ mission #1/#2). Alias `direction`, `định hướng dự án` |
| 18 | Phase rà toàn bộ backlog mở | **Owner đồng ý (vòng 23)**: phase rà toàn bộ backlog mở; strategic theme của hàng không goal chỉ nằm trong báo cáo, không thành fact | Owner muốn một phase rà mọi hàng chưa xong và xác định goal/strategic theme cho từng hàng. Shaper thiếu điều này: A3 cũ chỉ đề xuất hàng cho goal đã active. Prior art: council `ds-3in4yb5thk` (2026-11-26) dặn "never hand-tag 356 rows; tag proposed by an agent at shaping, only for a row about to be pulled", vì gắn tay tốn và phồng goal. Phase mới tránh điều đó: máy đề xuất cho cả ~480 hàng mở (area, cụm pkm, tiêu đề, friction), owner duyệt theo lô theo strategic theme, thư ký ghi. Mỗi hàng ra một trong: gắn goal có sẵn; thuộc goal ứng viên mới (sinh goal, kể cả goal GA của điểm 14); không goal nhưng ghi strategic theme đề xuất; trùng/lỗi thời → đề xuất `wontfix`/merge. Chỗ ghi strategic theme của hàng không goal: đề xuất chỉ ở báo cáo, **không** thành fact trên hàng (strategic theme của hàng suy từ goal của nó, một sự thật một chỗ); đổi nếu owner muốn hàng mang theme riêng. Đầu vào có sẵn: quét thô vòng 3 của `ds-h3mryszto4` (GA ~127, GB ~38, GC ~85, GD ~109, GE ~25, GF ~8, không gắn ~91) |

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| D1 | Chuỗi giá trị: vision → mission → **strategic theme** → **goal** → work item. Tên tầng hướng là "strategic theme"; tên kỹ thuật `strategic-theme`, không dùng chữ "theme" trơn | 2026-12-20 | §3 điểm 1–2; owner `ds-h3mryszto4` vòng 3, giữ qua 23 vòng; tên kỹ thuật owner vòng 13 |
| D2 | Sáu strategic theme theo thứ tự: GA thông + nhanh > GB ổn định > GC tự chủ > GD ranh giới component > GF phục vụ project khác > GE đa nền tảng | 2026-12-20 | §3 điểm 3; lệnh owner 12-04 → 12-07, owner vòng 3 của `ds-h3mryszto4` |
| D3 | Goal là kết quả cụ thể, **phẳng** (không lồng), Done-when quan sát được, là thước value/impact và thu hẹp việc tiếp theo; giữ bước đóng goal | 2026-12-20 | §3 điểm 4–5 |
| D4 | Strategic theme ở **một file prose**, đầu file có danh sách id máy đọc được (id, hạng, trạng thái, ngày xem lại); người ghi không gắn cứng vào vai nào: chỉ ghi lời owner, có ngày và nguồn; không verb mới; `plans/standing-orders.md` chỉ giữ lệnh vận hành và trỏ tới file đó | 2026-12-20 | §3 điểm 7; q-kysu2mefsr = A; owner vòng 4 |
| D5 | Component mới **core** `project-direction` sở hữu vision, mission, strategic theme và thứ tự của chúng, người ghi strategic theme; định nghĩa khuôn chung cho mọi project dùng fgOS, nội dung mỗi project ở đường dẫn lấy từ `fgos convention`. **Goal trọn vẹn ở `work-item`** (nghĩa, field, cửa, ai ghi, khi đóng); spec `project-direction` không định nghĩa goal | 2026-12-20 | §3 điểm 15, 17; q-yjcuoi2crm = A; owner vòng 6, 8, 10 |
| D6 | Goal mang fact `strategic-theme` **tuỳ chọn**; có thì phải là id trong danh sách của `project-direction` (`strategic-theme-unknown`); `query goals` nhóm theo strategic theme, hiện goal không strategic theme và strategic theme active không có goal; strategic theme không bao giờ là khoá của `pull_order` | 2026-12-20 | §3 điểm 16; owner vòng 11 → 13 |
| D7 | Hàng gắn goal bằng trường `goal` **tường minh**, ghi qua `fgos backlog set <row> --goal <id>` (cờ mới trên verb có sẵn); component và cụm pkm chỉ đề xuất; owner duyệt; thư ký ghi. Hàng không goal vẫn chạy qua P0, flow-blocker, slot không goal, tuổi | 2026-12-20 | §3 điểm 8; q-dpax7yvggt = A |
| D8 | Thư ký đặt `ceiling` **từng hàng** lúc gắn goal; goal không mang `ceiling`; `pull_order` không đổi | 2026-12-20 | §3 điểm 11; q-ejr74cyezo = B |
| D9 | Một **phase rà toàn bộ backlog mở**: máy đề xuất cho mỗi hàng đúng một kết cục (goal có sẵn, goal ứng viên mới, strategic theme khi không goal, hoặc `wontfix`/merge); owner duyệt theo lô từng strategic theme; thư ký ghi. Sinh goal mới (gồm goal GA, điểm 14) và thứ hạng mọi goal. Strategic theme của hàng không goal chỉ nằm trong báo cáo, không thành fact | 2026-12-20 | §3 điểm 14, 18; owner vòng 22–23 |
| D10 | Goal đầu tiên "vòng đời seat và account ổn định", strategic theme GB, Done-when 6 mặt (bật session; chọn seat; account; pane sống; seat làm tới xong, không cắt/truncate, executor không xong brief dài thì ra khỏi route; account tươi và rotate đúng), 26 hàng; đạt khi mỗi mặt có test và một live proof và mọi hàng `done`/`wontfix` có lý do | 2026-12-20 | §3 điểm 9; q-g2dy462ael = A |
| D11 | Ngoài phạm vi, đã chuyển: vai trò P1–P3 → `ds-sknrxghtdg`; chọn máy cho item qua mọi phase → hàng `p-6l2wynngvu` | 2026-12-20 | §3 điểm 10, 11 |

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

- 2026-12-20 Vòng 14. Owner: "chưa hiểu: q-ejr74cyezo; q-ahlxx4jjtq: quét baclog và friction rồi đề nghị điều kiện giúp anh;
  q-ahlxx4jjtq: advise cho anh. chưa hiểu câu hỏi chổ Điểm 14". Shaper quét friction (sửa: kho không rỗng) và backlog; đề
  xuất Done-when 4 mặt (điểm 9); giải thích q-ejr74cyezo và điểm 14 (điểm 14). Lệnh `fgos metrics query` của shaper bị cửa
  sổ quyền biến thành hai câu hỏi owner; shaper huỷ cả hai.

- 2026-12-20 Vòng 15. Owner: "q-ejr74cyezo: B, thật ra cần thảo luận một quy trình tự động tốt hơn, vì việc chọn hiện tại có
  liên quan đến máy nào và ưu tiên cho máy nào sẽ làm item đó (trong tất cả phase của nó từ planner tới execution và các bước
  sau)." Ghi điểm 11; §6, A2, A5 sửa theo B. Mở hàng `p-6l2wynngvu` (chọn máy qua mọi phase) vì nằm ngoài discussion này.

- 2026-12-20 Vòng 16. Owner ghi vào store: q-kysu2mefsr = A (một file strategic theme, prose), q-ejr74cyezo = B (thư ký ghi
  `ceiling` từng hàng), q-yjcuoi2crm = A (component mới core `project-direction`). Shaper ghi lại vào điểm 7, 11, 15, 17 và ack.

- 2026-12-20 Vòng 17. Owner: "1. q-dpax7yvggt: có case một work-item không thuộc goal nào thì sao; 2. em liệt kê lại các
  tiêu chí cho anh. giải thích điểm 14." Shaper: hàng không goal vẫn chạy qua P0, flow-blocker, một slot không goal (hàng cũ
  nhất) và tuổi (`supervision/spec.md` dòng 246, D-ADR0095), miễn có `ceiling`; liệt kê lại Done-when 4 mặt; giải thích
  điểm 14 bằng ví dụ thứ tự kéo.

- 2026-12-20 Vòng 18. Owner: "thêm các tiêu chí: các seat làm việc khoàn tất cho tới khi xong, không bị fail, không chết hoặc
  bị cắt giữa chừng, không bị hỏng vì nền tảng; luôn giữ được account freshness, rotate account đúng đắn để các loại
  provider luôn sống trong hệ thống. câu hỏi ngoài: keeper sao vẫn bật nhỉ, chỉ bật các lead/head/supervisor/miu,
  keeper/watcher là lớp nền bên dưới?" và "GA là gì vậy". Shaper: thêm mặt 5 và 6 (điểm 9), mở `p-4k3gshaewa`; keeper là
  hàm quyết định trong watcher, không phải session (`supervision/spec.md` mục Keeper), "keeper session starts" của
  `p-7km3tedgez` là các lần bật session do keeper quyết.

- 2026-12-20 Vòng 19. Owner: "Seat làm tới xong: hay bị cắt giữa chừng, outpt truncate." Shaper: mở hàng cho output bị
  cắt (điểm 9); hỏi owner thấy ở đâu.

- 2026-12-20 Vòng 20. Owner: "thực chất deepseek luôn bị truncate, nên các task mà có ouput dài luôn bị cắt." Shaper: tìm thấy
  bốn hàng trước cùng nguyên nhân đã đóng mà lỗi còn (điểm 9).

- 2026-12-20 Vòng 21. Owner trả lời q-dpax7yvggt = A (trường `goal` tường minh, máy đề xuất, owner duyệt). Ghi điểm 8, §6, A2;
  ack.

- 2026-12-20 Vòng 22. Owner: "1. đồng ý; 2. anh tưởng ngay từ đầu em sẽ nói là có phase duyệt lại các backlog chưa xong và xác
  định goal/theme cho từng item?". Shaper: hỏi lại q-g2dy462ael (thay q-ahlxx4jjtq); sửa số hàng thành 26; thêm điểm 18 và
  viết lại A3 thành phase rà backlog; điểm 14 gộp vào đó.

- 2026-12-20 Vòng 23. Owner: "ok đồng ý" (phase rà backlog; strategic theme của hàng không goal chỉ trong báo cáo). Ghi
  điểm 18.

- 2026-12-20 Vòng 24. Owner ghi q-g2dy462ael = A (Done-when goal 1, 6 mặt, 26 hàng); ack. Mint D1–D11 (§4), viết hand-off,
  settle.

## 6. Thiết kế đã chốt `{#design}`

Đã chốt: D1–D11 (§4).

**Chuỗi:** vision → mission → **strategic theme** (ưu tiên của giai đoạn, lời owner, vài tuần tới một quý) → **goal** (kết
quả cụ thể, phẳng, Done-when đo được, hạng, có thể nêu một strategic theme) → work item (trỏ một goal qua trường `goal`).

**Hai component, mỗi sự thật một chỗ.**
- `project-direction` (mới, core; owner duyệt q-yjcuoi2crm): định nghĩa khuôn mọi project dùng fgOS giữ: vision, mission,
  strategic theme (id, hạng, trạng thái, ngày xem lại, lời owner) và ai ghi strategic theme. Spec
  `docs/platform/project-direction/spec.md` là chỗ duy nhất; nó không định nghĩa goal, chỉ trỏ sang `work-item`. Nội dung là
  của từng project, ở đường dẫn lấy từ `fgos convention`; của fgOS là một file prose, đầu file có danh sách id máy đọc được
  (contract của `project-direction`). `standing-orders.md` chỉ giữ lệnh vận hành và trỏ tới đó. Người ghi không gắn cứng:
  chỉ lời owner, có ngày và nguồn; không verb mới.
- `work-item`: goal trọn vẹn (nghĩa, field, cửa `fgos backlog`, ai ghi, khi đóng). Goal là item `workType: goal` với
  `--goal-rank`, `--reviewed`, `--active`, Done-when đo được, và fact
  `strategic-theme` **tuỳ chọn** (điểm 16): có thì phải là id trong danh sách (`strategic-theme-unknown`). `query goals` nhóm
  theo strategic theme và hiện goal không strategic theme cùng strategic theme active không có goal. Thư ký ghi goal theo
  lệnh owner (doctrine có sẵn). Goal đóng khi Done-when đạt.

**Gắn hàng (owner chọn A, q-dpax7yvggt):** trường `goal` tường minh trên hàng, ghi qua `fgos backlog set <row> --goal <id>` (cờ mới trên
verb có sẵn, L10). Component sở hữu và cụm pkm chỉ **đề xuất** ứng viên trong báo cáo không ghi store; owner duyệt; thư ký ghi,
và đặt `ceiling` cho từng hàng cùng lúc (owner chọn B, điểm 11).

**Chọn việc:** `pull_order` không đổi: chuỗi khoá (P0, flow-blocker, một slot không goal, goal theo hạng, tuổi) và phép kiểm
`ceiling` của từng hàng. Strategic theme không là khoá, chỉ vào thứ tự qua `goal-rank` người đặt. Chọn máy cho item qua mọi
phase là việc riêng (`p-6l2wynngvu`). Vai P1–P3 chuyển sang `ds-sknrxghtdg` (điểm 10).

**Rà backlog (điểm 18):** một phase máy đề xuất goal hoặc strategic theme cho từng hàng mở (~480), owner duyệt theo lô,
thư ký ghi; sinh goal mới (kể cả GA) và thứ hạng goal. Strategic theme của hàng suy từ goal, không lưu trên hàng.

**Goal đầu tiên:** "vòng đời seat và account ổn định", strategic theme GB, Done-when 6 mặt, 26 hàng (điểm 9, q-g2dy462ael).

```mermaid
flowchart TD
  subgraph pd [project-direction, core]
    V[vision] --> M[mission: D-ADR0035]
    M --> T[strategic theme: id, hạng, lời owner]
  end
  subgraph wi [work-item]
    G[goal: Done-when, goal-rank, ceiling, strategic-theme tuỳ chọn]
    W[work item: trường goal]
  end
  T -. id, tuỳ chọn .-> G
  C[component + cụm pkm] -. đề xuất .-> R[báo cáo ứng viên]
  R -->|owner duyệt, ghi --goal| W
  G --> W
  W --> P[supervision pull_order: ceiling của hàng]
```

## 7. Danh mục hạng mục `{#tasks}`

### A1. Chỗ ở của strategic theme `{#task-theme-home}`
Một file strategic theme dưới `plans/` (hạng, trạng thái, ngày xem lại, lời owner); `standing-orders.md` trỏ tới đó. Hàng
`p-o3dux35b5f`. Owner chọn A. Không code. Người ghi: chưa gắn cứng (điểm 7).
Verify: sáu strategic theme đọc được ở một chỗ; không lệnh vận hành nào trong file strategic theme; `standing-orders.md` không còn thứ tự strategic theme.

### A0. Component `project-direction` `{#task-project-direction-component}`
Declare row `project-direction` (`fgos coding authority declare --kind component --approved-by q-yjcuoi2crm`), viết
`docs/platform/project-direction/spec.md`: vision, mission (trỏ D-ADR0035), strategic theme và thứ tự, người ghi strategic theme, một câu trỏ goal sang `work-item`; chuẩn hoá
chữ "vision" (`p-6ghv7ioeae`). Owner duyệt q-yjcuoi2crm (D5).
Verify: `fgos coding authority locate "strategic themes and goals"` trả `project-direction` đầu tiên; `fgos coding authority render --check` sạch.

### A1b. Goal mang `strategic-theme` (tuỳ chọn, có thì hợp lệ) `{#task-goal-strategic-theme}`
Fact `strategic-theme` tuỳ chọn trên item `workType: goal`, ghi qua `fgos backlog set <goal> --strategic-theme <id>`; cửa từ chối id không có
trong danh sách của `project-direction` (`strategic-theme-unknown`); `query goals` nhóm theo strategic theme, hiện goal không strategic theme và strategic theme
active không có goal. File strategic theme có danh sách id máy đọc được ở đầu file. Cần A0. Điểm 16.
Verify: test cửa trong crate `packages/work-item/rust`: strategic theme lạ bị từ chối, goal không strategic theme được nhận; `query goals` trả
goal không strategic theme và strategic theme active không goal.

### A2. Ghi `goal` của hàng qua cửa `{#task-goal-attach}`
Thêm `--goal <id>` (và `--goal` rỗng để gỡ) vào `fgos backlog set`; từ chối khi id không phải item `workType: goal`. Thư ký
đặt `ceiling` từng hàng lúc gắn (điểm 11, B); `pull_order` không đổi. Hàng `p-e6l64hhbvn`. Owner chọn A (q-dpax7yvggt). Component:
`work-item`.
Verify: test cửa trong `packages/work-item/rust`: `set --goal` tới item không phải goal bị từ chối; hàng có `goal` và
`ceiling: execute` được `pull_order` xếp vào goal đó (test sẵn có trong `packages/supervision/rust/tests/pull_order.rs`).

### A3. Phase rà backlog: goal và strategic theme cho từng hàng mở `{#task-backlog-review}`
Máy đề xuất cho mọi hàng mở (~480): goal có sẵn, goal ứng viên mới, strategic theme khi không có goal, hoặc `wontfix`/merge khi
trùng hay lỗi thời; đầu vào: `area`, cụm pkm (dùng chung với `ds-h3mryszto4`), tiêu đề, friction. Báo cáo không ghi store;
owner duyệt theo lô từng strategic theme; thư ký ghi `goal` và `ceiling` qua cửa A2 và ghi goal mới. Sinh luôn goal GA nếu
cụm GA đủ (điểm 14) và thứ hạng mọi goal. Cần A0, A1b, A2. Điểm 18.
Verify: báo cáo phủ 100% hàng mở, mỗi hàng đúng một kết cục; trên goal 1 báo cáo chứa đủ 26 hàng đã biết; store không đổi
trước khi owner duyệt; sau duyệt, `fgos backlog query goals` liệt kê các goal với hàng của chúng.

### A5. Ghi goal đầu tiên `{#task-first-goal}`
Thư ký ghi goal 1 (Done-when D10, q-g2dy462ael; strategic theme GB), rồi gắn 26 hàng qua cửa A2 và đặt `ceiling` từng hàng.
Cần A2 xong. Việc của thư ký, không code.
Verify: `fgos backlog query goals` có goal 1 active; `fgos backlog query goal <id>` trả 26 hàng.

### A6. Sửa portfolio và tên `{#task-portfolio-fixes}`
`p-6ghv7ioeae` (chữ "vision" trùng tên), `p-rmyasec76q` (`p-7fdjwopmmw` lỗi thời, câu chữ lệnh 12-04). Việc của thư ký và
chủ doc. `p-28dd950c` (multi-focus): đã thoả bởi "nhiều goal active theo hạng" của `pull_order`; đề xuất đóng khi plan của
discussion này xong.

## Hand-off

discussion: settled

- **Outcome.** Chuỗi vision → mission → strategic theme → goal → work item được nối bằng dữ kiện máy đọc được: một component
  core `project-direction` giữ vision, mission và strategic theme; goal ở `work-item` có thể nêu strategic theme của nó; mỗi hàng
  ghi rõ goal của nó; một phase rà toàn bộ backlog mở cho mỗi hàng một kết cục; goal đầu tiên được ghi với 26 hàng. Hệ chọn
  việc tiếp theo theo goal mà owner xếp hạng, thay vì theo tuổi như hôm nay (0 goal).
- **Constraints.**
  - Một sự thật một chỗ: goal (nghĩa, field, cửa) chỉ ở `work-item` (`docs/platform/work-state/spec.md`); vision, mission,
    strategic theme chỉ ở spec `project-direction`. Chỗ cũ (`work-state/spec.md` dòng 50, 111; bảng "life facts" của
    `core/skills/fgos-secretary/SKILL.md`) chỉ trỏ, không viết lại.
  - Declare component: `fgos coding authority declare --kind component --approved-by q-yjcuoi2crm`; `domain-scope` core.
  - Mở rộng cửa có sẵn (L10, RUL104): cờ `--goal` và `--strategic-theme` trên `fgos backlog set`; không verb mới, không
    store mới; `pull_order` không đổi.
  - Đường dẫn file strategic theme lấy từ `fgos convention`, không hard-code `plans/`.
  - Danh sách id strategic theme là contract của `project-direction` mà cửa `work-item` đọc; hướng phụ thuộc do
    `fgos coding authority check` phán.
  - Phase rà không ghi store trước khi owner duyệt; owner duyệt theo lô từng strategic theme.
  - Một proof cho mỗi hành vi (design principle 8): mở rộng test sở hữu trong `packages/work-item/rust` và
    `packages/supervision/rust/tests/pull_order.rs`.
  - Thay đổi người dùng thấy: một file `changelog.d/`.
- **Non-goals.**
  - Cách gộp các tiêu chí thành một thứ tự, và vai trò P1–P3 (`ds-sknrxghtdg`).
  - Đồ thị cạnh có kiểu từ pkm (`ds-h3mryszto4`); phase rà chỉ dùng chung đầu vào cụm.
  - Chọn máy cho item qua mọi phase (`p-6l2wynngvu`).
  - Strategic theme làm khoá xếp hạng; kiểm máy rằng hạng goal theo thứ tự strategic theme.
  - Gắn hàng tự động theo component; goal lồng nhau; gắn tay từng hàng không qua báo cáo đề xuất.
  - Sửa chính các hàng của goal 1 (đó là việc của goal, sau khi ghi).
- **Acceptance criteria** (mark đề xuất; chưa đánh dấu tính là `core`).
  1. `[core]` `fgos coding authority locate "strategic themes, vision and mission"` trả `project-direction` đầu tiên;
     `docs/platform/project-direction/spec.md` tồn tại; `fgos coding authority render --check` sạch. (A0)
  2. `[core]` File strategic theme của fgOS ở đường dẫn convention, có danh sách id GA…GF ở đầu; `standing-orders.md` không
     còn thứ tự strategic theme. (A1)
  3. `[core]` `fgos backlog set <goal> --strategic-theme <id>` nhận id có trong danh sách, từ chối id lạ
     `strategic-theme-unknown`; goal không strategic theme được nhận; `query goals` nhóm theo strategic theme và liệt kê
     goal không strategic theme, strategic theme active không goal. Test trong crate `packages/work-item/rust`. (A1b)
  4. `[core]` `fgos backlog set <row> --goal <id>` từ chối id không phải item `workType: goal`; hàng có `goal` và `ceiling`
     được `pull_order` xếp theo goal (test sở hữu sẵn có). (A2)
  5. `[core]` Báo cáo rà phủ 100% hàng mở, mỗi hàng đúng một kết cục, chứa đủ 26 hàng của goal 1, store không đổi trước khi
     owner duyệt. (A3)
  6. `[core][live-proof: secretary]` Goal 1 được ghi (Done-when D10, strategic theme GB), 26 hàng gắn `goal` và có `ceiling`;
     `fgos backlog query goal <id>` trả 26 hàng. (A5)
  7. `[debt-ok]` Chữ "vision" trùng tên được chuẩn hoá (`p-6ghv7ioeae`); hàng lỗi thời `p-7fdjwopmmw` và câu chữ lệnh 12-04
     được sửa (`p-rmyasec76q`); `p-28dd950c` (multi-focus) đóng vì nhiều goal active theo hạng đã có. (A6)
- **Open points that block only some parts.** Không. Owner cần đánh dấu `core`/`debt-ok` cho tiêu chí nếu khác đề xuất.
- **Sources.** `p-e6l64hhbvn` (bound), `p-o3dux35b5f`, `p-6ghv7ioeae`, `p-rmyasec76q`, `p-28dd950c`; hàng mở trong lúc
  shape: `p-6l2wynngvu`, `p-4k3gshaewa`, `p-23sgjfdke6`.
