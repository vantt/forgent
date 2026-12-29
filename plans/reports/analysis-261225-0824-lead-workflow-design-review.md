# Soát thiết kế workflow và lead: lead điều phối, domain mang chuyên môn

Báo cáo gốc viết ngày 2026-12-25 (chỉ đọc), sau đó được cập nhật tới 2026-12-28 và được sắp lại thành file làm việc.
Nguồn của bản soát ban đầu: `docs/platform/workflow/spec.md`, `core/agents/lead.yaml`, `core/skills/fgos-workflow/`,
`domains/`, `packages/workflow`, `packages/execution`.

## 0. Vấn đề, ý của owner và cách dùng file này

### 0.1 Vấn đề

Quy trình trong fgOS đang rối. Quy trình nằm rải rác, người đang làm việc thiếu quyền cho chính các bước của mình và
phải nhờ người khác, và một số bước bị viết ngầm trong code.

### 0.2 Ý của owner

- Quy trình phải nằm gần người thực sự làm việc đó.
- Vì vậy ba mảng phải được làm cho cụ thể: (1) [workflow engine](#s-workflow); (2) [sandbox mặc định từ chối và quyền
  của agent](#s-sandbox); (3) [watcher, keeper, supervisor](#s-watch). Ba thành phần ở mảng (3) điều phối, phát hiện,
  gỡ kẹt và đẩy agent đi tiếp, và **không được can thiệp vào quy trình chi tiết của agent**.
- Agent phải làm được nhanh và gọn từ file này, không phải đi qua quy trình fgOS đang rối trước.
- Bộ cấp việc mới (work allocator) và Store mới đang được đưa vào từng phần, và đó là logic mới.

### 0.3 Nguyên tắc anh chốt ngày 2026-12-28

1. Quy trình nằm trong prose và doctrine. Binary và harness chỉ đưa công cụ tốt, ổn định, nhanh và hạ tầng đúng cho
   công cụ đó. Không encode quy trình trong code. Anh đã nói trước đó, hiện vẫn còn quá nhiều quy trình nằm trong code.
2. Quy trình của một việc tập trung ở người đang nắm chính việc đó, đọc một chỗ là đủ.
3. Người làm chính có đủ quyền cho mọi bước của việc mình. Không phải nhờ người khác, không có bước ẩn.
4. Ranh giới code và prose: kiểm một sự thật và làm một thao tác là công cụ; quyết bước tiếp theo là gì và ai làm là
   quy trình.
5. Sự thật nằm ở store, file markdown là bản in ra. Không ai phải chờ bản in (luật nền L3).

### 0.4 Nguyên tắc đã thống nhất ngày 2026-12-25, mọi việc trong file phải theo

- Lead là chủ việc, điều phối workflow, và không thuộc domain nào. Chuyên môn do domain nạp vào theo item.
- Mỗi chặng có người dẫn riêng (shaper, planner, lead), cùng chung tay nghề làm lead (phương án anh nghiêng về).
- Phân cấp: work-item, rồi nhiều phase, mỗi phase nhiều workflow, mỗi workflow nhiều step. Chữ "phase" trong
  `plan.md` là một mảnh việc, khác phase của work-item.
- Workflow cho khả năng, gợi ý và rào. Skill cho cách nghĩ, cách quyết, cách xoay xở; kỹ thuật tay nghề được, thứ tự
  vận hành thì không; không cấp và không thu quyền. Task-spec là nhận gì trả gì. Persona là góc đứng và giới hạn
  quyết định, không chứa kiến thức.
- Skill lead: một bản chung, mỗi domain 0 hoặc 1 bản mỏng. Không nhân theo từng workflow hay từng người dẫn.
- Nhiều model trong một việc là mong muốn thiết kế (model rẻ viết, model khác review).
- Rust chỉ giữ hợp đồng, không biết framework hay cách làm của từng dự án.
- Đo điểm nghẽn trước khi đề xuất đổi cấu trúc. Kiểm cơ chế đã có trước khi đề xuất cơ chế mới.
- **Việc giảm nghẽn làm trực tiếp bằng agent của phiên đang nói chuyện, không đưa qua dây chuyền tự động của fgOS
  (backlog, supervisor, lead), vì dây chuyền đó đang là chỗ nghẽn. Giảm nghẽn xong mới tự động hoá** (anh chốt
  2026-12-25).

### 0.5 Cách đọc và cách làm việc từ file này

- Đọc mục 0, [việc đang làm và làm tiếp](#s-now), rồi [bảng trạng thái](#s-status), rồi mục của mảng chứa việc mình nhận. Phụ lục nằm ở [file lịch sử](analysis-261225-0824-lead-workflow-design-review-history.md), chỉ đọc khi cần lịch sử,
  số đo hoặc lý do của một quyết định.
- **Trạng thái hiện hành chỉ nằm ở bảng mục 1.** Mọi chữ "đang làm", "chưa làm", "đã xong" trong [phụ lục](analysis-261225-0824-lead-workflow-design-review-history.md) là ảnh chụp
  tại thời điểm ghi và không còn là trạng thái hiện hành.
- Người nhận một việc: đọc mục chi tiết của việc đó; khi nhận, khi xong hoặc khi kẹt thì sửa đúng dòng của mình ở bảng
  mục 1 (cột "Ai" và "Trạng thái", kèm ngày, commit hoặc row làm bằng chứng). Chi tiết mới ghi vào mục của mảng. Ghi chép
  theo thời gian ghi thêm vào cuối [phụ lục A](analysis-261225-0824-lead-workflow-design-review-history.md).
- Ô ghi "chưa rõ" nghĩa là nguồn không nói. Đừng tự điền; hãy kiểm trong code hoặc hỏi.
- "Đã release" chưa có nghĩa đã thử thật.
- Row `p-…` và trạng thái plan vẫn là dữ kiện trong store (`fgos backlog show <id>`); file này không thay store.

<a id="s-now"></a>

## Đang làm và làm tiếp

Hướng của owner (28/12): việc đang chậm và kẹt; ưu tiên nhanh và đúng hơn an toàn; test và land là nút cổ chai.
Danh sách chọn từ [bảng mục 1](#s-status); trạng thái chỉ ghi ở bảng.

1. Release bản chứa land `56da2de5b5`: tới lúc đó quyền mới, lệnh giữ phiên và các bản sửa land, verify chưa chạy trên `fgos` đang dùng. Sau release thử thật [T5](#t-t5) và [M1](#t-m1).
2. TICK-MEM (đã giao agent khác): tick ngốn bộ nhớ.
3. [LAND-VERIFY](#t-landverify) (bên store): test Rust chiếm khoảng hai phần ba giờ verify; thử bật nextest bằng cấu hình trước.
4. [R3](#t-r3): test chập chờn bắt chạy lại cả cổng trước land.
5. [T3](#t-t3) (T1 đã xong): một mục hỏng hay một lần tính lâu không được chặn land của người khác.
6. [C1](#t-c1): lead nằm chờ là khối giờ lớn nhất đã đo; cần đo lại sau khi cửa `lifts` đã siết.
7. [T12](#t-t12): thư nhờ supervisor đọc ra rỗng làm việc chốt sổ đứng im.
8. [T11](#t-t11): giới hạn 60 giây và trả lời quá lớn là trở ngại lặp nhiều nhất trong sổ friction.
9. [T10](#t-t10) (chờ anh chọn người nhận): làm được ngay, để cảnh báo kẹt tới được ai đó.

<a id="s-status"></a>

## 1. Bảng trạng thái và việc (nơi duy nhất ghi trạng thái hiện hành)

Trạng thái lấy từ ghi nhận mới nhất (tới 2026-12-28). Lượt kiểm chiều 2026-12-28 đối chiếu các dòng "chưa rõ" hoặc cũ với
code và lịch sử git của main tại `3cae22344b` (chỉ đọc, không chạy thử trên hệ thật); ô có chữ "Kiểm 28/12" hoặc bằng
chứng commit là từ lượt đó.
Mảng: W = workflow engine, S = sandbox và quyền, K = watcher/keeper/supervisor, C = chốt sổ và checkpoint,
G = cổng kiểm, release, tốc độ, B = lời giao worker và chỉ dẫn. Cột "Mã" là link tới chi tiết.

### 1.1 Việc còn mở (kể cả việc đã giao code nhưng còn nợ)

| Mã | Việc | Mảng | Xong khi | Phụ thuộc | Ai | Trạng thái |
|---|---|---|---|---|---|---|
| [LAND-VERIFY](#t-landverify) | Rút ngắn verify trước land (`p-ly3lpnt4xk`) | G | verify xong trong vài phút, main đổi không chạy lại cả bộ | T1 | bên store | chưa làm; giao sau T1. Thử trước: bật nextest bằng cấu hình |
| [T2](#t-t2) | Nội dung row nằm trong store | C | máy khác ghi ra được row chưa từng thấy | - | bên store (`p-e5hfbk7yuj`) | chưa làm |
| [T3](#t-t3) | Mục hỏng không chặn mục khác; giữ slot merge chỉ lúc publish | C | mục sai được bỏ qua và nêu tên; land khác không đợi | T1 | `p-e5hfbk7yuj` | chưa làm |
| [T4](#t-t4) | Đóng row dựa vào store | C | `backlog set done` chạy ngay sau khi plan `done` | - | `p-e5hfbk7yuj` | chưa làm |
| [T5](#t-t5) | Head tự chốt sổ | C, S | planner đóng việc trọn vẹn không cần supervisor/Miu | T1 | phiên `lead:SUPERVISOR` | đã vào main (`f57137c2a6`, `ca7be69b50`, land `56da2de5b5`, 28/12): shaper, planner, lead chạy `backlog checkpoint` và sửa nội dung row. Chưa release, chưa thử thật |
| [T7](#t-t7) | Một tài liệu kết thúc cho mỗi vai | C | đọc một chỗ đủ mọi bước | T5, T6 | chưa rõ (chưa có row) | một phần: có bảng shaper, planner; chưa có lead, worker |
| [T8](#t-t8) | Gỡ mâu thuẫn persona và skill supervisor | K | ba tài liệu nói cùng một điều | - | `p-zhrxtog5j2` | đã sửa trên nhánh `fix/role-doctrine-contradictions` (`94b4ebf74a`, 28/12), **chưa land**: keeper khởi động lead mới, supervisor chỉ khởi động lại lead đã mất; persona lead, shaper cho phép ghi row; `deliver.yaml` bỏ câu verify sau merge. Còn sửa câu "ý định ban đầu là cứu hộ" trong `p-zhrxtog5j2` |
| [T9](#t-t9) | Xem lại toàn bộ giám sát | K | thiết kế được anh duyệt | - | `p-zhrxtog5j2`; đề nghị mở shaper | chưa làm. 28/12: thêm vào `p-zhrxtog5j2` hai điểm thiết kế phải quyết, lead rảnh và xoay phiên khi release (`b4b8724af8`, chưa land). `ds-2codhmcri4` đã vào main (`94f7c879e1`); đối chiếu code ở [phụ lục B.3](analysis-261225-0824-lead-workflow-design-review-history.md#h-t9) |
| [T10](#t-t10) | Đặt `watcher.notifyTo` | K | tin chỉ để biết thôi vào hàng đợi supervisor; cảnh báo kẹt tới được ai đó | - | owner chọn người nhận | chờ anh. Kiểm 28/12: `.fgos/config.yaml` chưa có `notifyTo` |
| [T11](#t-t11) | Trả lời phân trang, lệnh lâu trả vé | S | hai loại friction thôi tăng | - | chưa rõ | chưa làm |
| [T12](#t-t12) | Thư `lead:SUPERVISOR` đọc ra rỗng | K | tìm ra nguyên nhân | - | chưa rõ | chưa làm |
| [SCHED-CFG](#t-schedcfg) | Luật xếp lượt đang là hằng số trong code (`p-pqeesr7ufk`) | K | trần planner và lead mỗi máy đọc từ config; mỗi luật xếp lượt còn lại đọc từ config hoặc ghi lý do ở lại code | plan `261226-1826` land | chưa rõ | row mở 28/12, chưa làm |
| [SPLIT](#t-obs-261228) | Shaper tách vấn đề lớn, tự tạo discussion, router nhận ý định owner, discover tự hỏi nghi ngờ (`p-oeoxkrbqg6`) | W | plan được duyệt và giao xong | - | lead `261228-2356-shaper-self` | discussion `ds-67wbywrx4h-split-large-topics` đã `settled` sau 10 vòng (D1 đến D19; D8 cho phép sửa code); plan `261228-2356-shaper-self-serve-and-intent-router` đã `ready`, lead bật tay lúc 00:09 ngày 29/12 |
| [SEAT-WT](#t-obs-261228) | `npm run build:skills` còn hỏng trong worktree do phiên head tạo vì từ chối ghi qua link `.fgos/installation` (`p-vgwtkzgdbn`) | G | build chạy được trong worktree đó | - | chưa rõ | chưa làm; phần test đỏ (`p-dhkx4z27le`) đã xong, land `619fa58e62` ngày 29/12 |
| [HAND-START](#t-obs-261228) | Bật tay một phiên còn vướng | K | owner hay phiên đang nói chuyện bật được shaper, planner, lead bằng một đường đã ghi trong tài liệu | SPLIT (phần shaper) | chưa rõ | chưa có row |
| [WF-SCHEMA](#t-obs-261228) | File workflow có định nghĩa khoá được máy kiểm, và agent biết đủ bộ từ vựng khi viết (`p-ebe6voxj72`) | W | khoá lạ bị từ chối ở mọi cấp; tài liệu agent đọc sinh từ hoặc bị kiểm theo cùng định nghĩa | SPLIT (thêm `onIntent`) | chưa rõ | chưa làm; hiện là validator viết tay và tài liệu `definition-syntax.md` viết tay |
| [M1](#t-m1) | Hook ghi câu trả lời, giữ thảo luận khi xoay phiên | K | thử hoãn xoay thật; đóng row | - | chưa rõ | đã release phần hoãn xoay tự đoán. Thêm lệnh head tự giữ và nhả phiên, đã vào main (`b6c7bf77a0`, land `56da2de5b5`), chưa release; chưa thử thật; row `p-jdgpyuidop` mở |
| [M2](#t-m2) | Keeper chạy release theo yêu cầu | K | một release qua đường mới; đóng plan, row | - | chưa rõ | đã release; chưa thấy release nào qua đường keeper; row mở; plan còn draft (26/12) |
| [M3](#t-m3) | Bấm trả lời tại phiên đang hỏi | K, S | thử thật; đóng row | - | `p-gc4lxrcpm2` (hẹn 29/12) | land, release, plan `done`; chưa thử thật; chưa đóng row |
| [M4](#t-m4) | Keeper tự đóng sự kiện thừa | K | thử thật; đo 24 giờ | `watcher.notifyTo` (T10) | `p-47pu2chrur` | land, release, plan `done`; chưa thử thật; row giữ mở |
| [M5](#t-m5) | Keeper đánh thức người hỏi, chăm lead, bật lại phiên chết | K | chưa rõ | - | chưa rõ | một phần. Kiểm 28/12: đã có: watcher gửi thư cho lead dừng khi còn việc (`82b0c70d7e`), ticket xong thì đánh thức head (`626d2197a1`), hết điều kiện park thì đánh thức (`2e6dc1a5bc`). Thiếu bằng chứng: đánh thức người hỏi khi câu hỏi có trả lời, bật lại phiên chết ngoài lead |
| [M6](#t-m6) | Thiết kế lại Miu và supervisor | K | chưa rõ | - | chưa rõ | chưa làm; `asc/ambient` gác |
| [M10](#t-m10) | Giới hạn số planner | K | chưa rõ | - | chưa rõ | đề xuất, chưa làm. Kiểm 28/12: không thấy khoá `maxPlanner…` nào trong code |
| [ROT](#t-m4b) | Release không xoay phiên | K | chưa rõ | - | chưa rõ | chưa làm. Kiểm 28/12: `run_release_rotations` vẫn còn (`packages/supervision/rust/src/keeper.rs`) |
| [PARK](#t-parked) | Lệnh ngưng của owner được nhớ | K | đóng `p-qduhhgkhuq` | - | chưa rõ | code xong (`3b2f9f249a`). Kiểm 28/12: row `p-qduhhgkhuq` còn `proposed` |
| [C1](#t-c1) | Phase park nằm chờ, không ai được đánh thức | K | không còn lần chờ quá 2 giờ không người gỡ | M5 (phần đánh thức) | chưa rõ | một phần. `speed/wake` (`2e6dc1a5bc`, `12566fff34`). Kiểm 28/12: cửa ghi đã từ chối `lifts` chữ tự do (`20b6bca076`, `lifts-not-checkable`); thiếu: số đo lại thời gian chờ |
| [C5](#t-c5) | Supervisor thức vô ích | K | chưa rõ | - | chưa rõ | một phần (`speed/wake`); phần còn lại chưa lên plan |
| [M7](#t-m7) | Plan fast không có lead (persona `doer`) | W | chưa rõ | FAST (đã land) | chưa rõ | đã quyết cách A, chưa làm. Kiểm 28/12: chưa có persona `doer` trong `core/agents`, `domains` |
| [M8](#t-m8) | Lead kiểm plan một lần | W | đo trên lead thật | - | chưa rõ | đã release; chưa đo; row mở |
| [M9](#t-m9) | Ghim plan và đòi bằng chứng cho plan rủi ro | W | quyết có siết không | plan lớn để quan sát | chưa rõ | đã release; ít khi chạy, đang chờ xem |
| [CHECKS](#t-checks) | Hướng "checks và moments" | W, G | chưa rõ | - | `p-6ql7xbzfcl` | code đã gộp vào main (`15e3771667`, `bb0f874ab0`). Kiểm 28/12: row `p-6ql7xbzfcl` còn mở và chưa đủ: `DEFER_OVER_SECONDS = 20.0` vẫn là hằng trong `domains/coding/rust/src/test/select.rs` |
| [OWNER-Q](#t-ownerq) | Câu hỏi và việc treo chờ owner | K | chưa rõ | - | owner | khoảng 18 câu (26/12). Chưa đếm lại được: phiên kiểm 28/12 không có request socket cho `fgos questions` |
| [DS](#t-deepseek) | Deepseek viết ở fast lane | W | test thật, đúng model | owner duyệt | chưa rõ | đề xuất, chờ owner |
| [A1](#t-a1) | Khoá `unitVerify` | W, G | test `core_loops.rs`, test quyền | - | chưa rõ | đã release, đã khai; chưa đo tác dụng |
| [A5](#t-a5) | Hai skill lead | W | 16 file test nặng xanh ở cổng đóng | - | chưa rõ | đã vào main và release; kết quả 16 file: chưa rõ |
| [A9](#t-a9) | `leading-a-plan.md` chỉ giữ tra cứu | W | không câu nào mất chỗ | - | chưa rõ | chưa làm (để sau). Kiểm 28/12: không thấy commit nào gọt `leading-a-plan.md` (còn 172 dòng) |
| [A10](#t-a10) | `implement-item`, `review-item` theo plan/phase | W | đọc task-spec | - | chưa rõ | chưa làm (để sau). Kiểm 28/12: `domains/coding/task-specs/review-item.md` vẫn nói `awaiting-approval` |
| [A11](#t-a11) | Ghép, changelog, cổng đóng | W | `noNewRed` | A1 đến A10 | chưa rõ | một phần: code A đã vào main và release. Kiểm 28/12: plan `261225-0948-coding-deliver-uses-the-design` còn `draft`; thiếu bằng chứng cổng đóng `noNewRed` |
| [A12](#t-a12) | Chứng minh trên 5 plan thật | W, G | báo cáo số | release | secretary | chưa làm (để sau) |
| [B3](#t-b3) | Gộp duyệt frame vào duyệt plan | W | chưa rõ | - | chưa rõ | xong trên `bottleneck/frame`, đã ghép (nhánh đã vào main); nợ: trần theo từng case, chưa chạy plan thật |
| [E3](#t-e3) | Git là một adapter | W | chưa rõ | E6 | chưa rõ | chưa làm. Kiểm 28/12: RUL-WF-27 (`docs/platform/workflow/spec.md`) vẫn buộc case vào worktree git |
| [E4](#t-e4) | Tài liệu, persona chung hết giả định coding | W | chưa rõ | - | chưa rõ | một phần: `626132d25d` đã đưa giả định coding khỏi tài liệu và persona chung. Kiểm 28/12: `leading-a-plan.md` vẫn nói plan-branch worktree và phase worktree |
| [E6](#t-e6) | Domain thứ hai cho lead | W | một workflow có route thật | thương hiệu, chủ đề marketing | chưa rõ | chưa làm (để sau). Kiểm 28/12: `domains/marketing`, `domains/council` vẫn không có `registry.yaml` |
| [D3](#t-d3) | Kiến thức test của dự án tới worker | W, B | chưa rõ | D1 | chưa rõ | một phần: code `verify-contract` đã land; Kiểm 28/12: `core/instructions/worker-project-tools.md` dặn worker theo testing rules của dự án. Thiếu bằng chứng: kiến thức test của một dự án tới được worker |
| [D4](#t-d4) | Công cụ theo dự án tới worker | W, B | worker biết dùng | - | chưa rõ | đã làm (`da5423b0f4`), gộp đợt ba. Kiểm 28/12: brief của worker chạy 28/12 (`unit-run-1798438285046-4b49db0e`) có mục "Project commands and tools" với công cụ nhưng không liệt kê lệnh verify; thiếu bằng chứng worker biết dùng |
| [S3](#t-s3) | Shaper phán lại domain | W | chưa rõ | - | chưa rõ | xong, còn nợ cửa ghi domain. Kiểm 28/12: `backlog set` vẫn không có cờ `--domain` (`backlog-door.v1.json`) |
| [S4](#t-s4) | Workflow `shape` và lớp phủ cho marketing | W | chưa rõ | E6 | chưa rõ | chưa làm (để sau). Kiểm 28/12: `domains/marketing/workflows` chỉ có `content-publish.yaml` |
| [W3](#t-w3) | Lát marketing đầu | W | chạy bài thật, chuyên gia duyệt | - | chưa rõ | đã ghép (`marketing-port/slice1` đã vào main); chưa chạy bài thật, chưa duyệt. Phần doctor trial binding tách thành [W7](#t-w7) |
| [W7](#t-w7) | Doctor trial binding chịu được unit có `verify` (mã cũ: W3, trùng với lát marketing) | W | doctor chạy đúng với unit có `verify` | - | chưa rõ | chưa đóng được. Nhánh `marketing-port/slice1` đã vào main và ghi nhận 25/12 nói đã làm, nhưng kiểm 28/12 không tìm được commit hay symbol của phần sửa |
| [W4](#t-w4) | `--context-ref` và capability `marketing:*` | W | chưa rõ | - | chưa rõ | chưa làm. Kiểm 28/12: `packages/workflow/rust/src/definition/seats.rs` vẫn chỉ đưa context ref vào step không phụ thuộc step khác; chưa thấy `marketing:*` được khai capability trong `.fgos/config.yaml` |
| [W5](#t-w5) | Workflow gọi tên skill lead của domain | W | chưa rõ | W1, W2 | chưa rõ | chưa làm. Kiểm 28/12: không workflow nào gọi tên `fgos-coding-leading`; skill shaping, planning vẫn dặn bằng dòng viết tay |
| [W6](#t-w6) | Task-spec, skill, persona được gọi tên tới worker | W | chưa rõ | - | chưa rõ | một phần: task-spec, skill đã giao (`0210faa4cc`); Kiểm 28/12: 5 persona (`advisor`, `panelist`, `synthesizer`, `critic`, `brand-guardian`) nay đã có file. Thiếu bằng chứng: ghế tổng hợp đã nhận |
| [F4](#t-f4) | Chọn pattern, ghế theo rủi ro | W | chưa rõ | - | chưa rõ | một phần: `ddac4dd24f` cho ghế kiểm theo `rigor` (nhỏ: một review; từ high thêm red-team). Thiếu: panel trước khi viết khi thiết kế mơ hồ |
| [F6](#t-f6) | Rà thứ tự và lệnh trong skill step | W | chưa rõ | - | chưa rõ | một phần; phần còn lại để sau |
| [G1](#t-g1) | Skill soạn việc | W | chưa rõ | A chạy thật | chưa rõ | một phần (bảng "câu nào đặt đâu") |
| [G3](#t-g3) | Khảo sát trước khi nói "độc nhất" | W | chưa rõ | - | chưa rõ | chưa rõ |
| [C4](#t-c4) | Một việc bị kiểm, ghi sổ nhiều lần | C | chưa rõ | - | chưa rõ | chưa lên plan (review: A8; kiểm plan: M8). Kiểm 28/12: plan kiểm một lần (`7793aaebe0`), fast lane một review (`82b37374ae`); thiếu: gom bằng chứng test và để máy tự ghi sổ |
| [C6](#t-fast) | Fast lane còn gần đủ nghi thức | W | đo lại rồi đề xuất | FAST, M7 | chưa rõ | được thay bằng quyết định Fast; đo lại chưa thấy ghi |
| [C7](#t-c7) | Commit sổ sách làm main bận | C | chưa rõ | - | chưa rõ | chưa lên plan. Kiểm 28/12: P1 đã xong (`f04964a699`); chưa đo lại tỉ lệ commit sổ sách |
| [ĐÓNG](#t-close) | Đóng plan và row của việc đã giao | C | row đóng, plan `done` | T1 | chưa rõ | chưa làm. Kiểm 28/12: các row vẫn `proposed`, các plan `261226-1505`, `261226-1514`, `261226-1700` còn `draft` |
| [DIRTY](#t-dirty) | Plan sửa dở trong main checkout | C | land hoặc khôi phục | - | chưa rõ | chưa đụng. Kiểm 28/12: file vẫn sửa dở trong main checkout (3 dòng thêm, 1 dòng bớt) |
| [H1](#t-h1) | Che `~/.ssh`, `~/.config/gh` | S | chưa rõ | kiểm đường push | chưa rõ | mới kiểm; còn đọc được |
| [H2](#t-h2) | Verb chưa có dòng quyền | S | chưa rõ | - | chưa rõ | chưa lên plan. Kiểm 28/12: `head-permissions.v1.json`: verb không có dòng quyền vẫn thành `ask` |
| [H3](#t-h3) | Verify chạy code nhánh ngoài cage | S | chưa rõ | - | chưa rõ | ghi nhận, chưa có phương án |
| [HIDE](#t-hidelogins) | Che kho đăng nhập CLI | S | thử thật | - | chưa rõ | land, release; chưa thử thật |
| [RELDOOR](#t-reldoor) | Cửa release cho owner từ phiên mở tay | S | chưa rõ | M2 | chưa rõ | chưa làm. Kiểm 28/12: đã có `supervisor raise --kind release-requested` (`168fba8beb`) nhưng chưa thấy bằng chứng phiên mở tay dùng được |
| [C2](#t-c2) | `release check` chậm và đỏ giả | G | đỏ giả gần 0, trung vị giảm | R1 đến R6 | chưa rõ | một phần |
| [R3](#t-r3) | Test chập chờn, tiến trình sót, đỏ trunk | G | chưa rõ | - | `speed/tests` | một phần (`ffa4dac90e`, `f65a504648`). Handoff 28/12 vẫn nêu bốn chỗ chập chờn: `supervision_verbs`, `backlog_add`, `questions_head`, `fgos-mailbox` |
| [R4](#t-r4) | Rút ngắn pha rust | G | chưa rõ | - | `speed/tests` | một phần: runner nextest khai được (`1a1f98fdb0`); project chưa đặt khoá (handoff 28/12), chưa đo |
| [C3](#t-c3) | Unit không đạt | G | mọi lượt được phân loại, loại lớn nhất đã sửa | - | chưa rõ | một phần (U1 đến U6); ứng viên sửa nhỏ: chưa rõ. Kiểm 28/12: vòng sửa nay nhận finding của ghế kiểm (`d39be2ae98`), merge `--sync` tính là bằng chứng (`8a4f43696a`); thiếu: phân loại 114 ticket, các ứng viên còn lại |
| [U4](#t-u4) | Timeout | G | chưa rõ | - | chưa rõ | theo dõi |
| [PROPOSE](#t-propose) | Cửa `workflow propose` hỏng | G | chưa rõ | - | chưa rõ | một phần: hạn riêng cho `propose` (`head_request.rs`), bỏ test scan (`51318cd7c1`). Row `p-nozjvg2be3`, `p-l7tqnmzss3` còn `proposed`, chưa thấy lần chạy thật |
| [SKIPWT](#t-sw) | `--sync` bị chặn vì skip-worktree | G | chưa rõ | - | `p-e3arjew7jh` | một phần: `a0fcdddafc` cho sync qua file ẩn bị ghi lại cùng nội dung. File bị sửa hoặc xoá: row `p-e3arjew7jh` còn `proposed` |
| [ĐO-unitVerify](#t-unitm) | Đo tác dụng `unitVerify` | G | có số đo | vài plan chạy | chưa rõ | chưa đo |
| [ZERO](#t-zero) | 0 test phải là đỏ | G | 0 test là đỏ | D1 | chưa rõ | một phần: `54a5e2d99a` làm verify của unit và cổng không xanh khi báo 0 test (`with_report`, `unit_run/verify.rs`). Thiếu bằng chứng cho chính `fgos coding verify`; lệnh không báo số vẫn xét theo exit code |
| [VERIFY-KHAI](#t-debug) | `code:debug` và moment `land` | G | chưa rõ | - | chưa rõ | còn mở. Kiểm 28/12: `.fgos/config.yaml` vẫn không có `code:debug` |
| [REL-MOMENT](#t-relmoment) | Release dùng moment `release`? | G | owner quyết | - | owner | chưa quyết |
| [TMP](#t-tmp) | Test dọn `/tmp` | G | chưa rõ | - | `speed/tests` | một phần: `ffa4dac90e` làm fixture Rust tự xoá. Thiếu: test Node tự dọn, cổng báo đỏ hạ tầng khi hết inode |
| [DISK](#t-disk) | Đo đĩa theo từng ổ | G | thử hai ổ thật; đóng row | - | `p-4rx4bdlmka` | land, release, plan `done`; chưa thử; row mở |
| [DỌN](#t-clean) | Dọn build, worktree còn sót | G | đã dọn | - | chưa rõ | còn mở. Kiểm 28/12: vẫn còn worktree `keeper-closes-noise`, 9 worktree `verify-base-*`, `/home/vantt/fgos-build/disk-floor-per-filesystem` |
| [WB-WT](#t-wrongwt) | Worktree chờ "đề sai" bị xoá thì kẹt | G | chưa rõ | K3 | chưa rõ | còn mở |
| [CONV](#t-conv) | Convention | G | chưa rõ | - | `p-aq3eeqr7wp` | còn mở. Kiểm 28/12: discussion của `p-aq3eeqr7wp` đã land (`220e5edece`), round 5 ghi là đang chờ duyệt (`c946c3fe9c`) |
| [I1 đến I5](#t-i) | Lỗi và việc lẻ | G | chưa rõ | - | chưa rõ | chưa làm (để sau); I3 lần đó tự hết |
| [K3](#t-k3) | Trường "đề sai" | B | thử agent thật | - | chưa rõ | đã release (`ff60688783`); chưa thử thật |
| [K5](#t-k5) | Persona ghi quyền tự quyết | B | chưa rõ | - | chưa rõ | một phần. Kiểm 28/12: 21 persona trong `core/agents` đều có `can_decide`/`must_escalate`; chưa kiểm persona của domain và nội dung từng cái |
| [X2](#t-x2) | Khai cách tắt từng nguồn | B | chưa rõ | X1 | `asc/ambient` | gác |
| [X3](#t-x3) | Đo `claudeMdExcludes` | B | có số đo | - | `asc/ambient` | gác. Kiểm 28/12: không có `claudeMdExcludes` nào trong code, chưa có số đo |
| [X4](#t-x4) | Tắt connector, skill claude.ai | B, K | chưa rõ | owner, M6 | `asc/ambient` | gác |
| [X5](#t-x5) | Đo omp, codex, agy nạp gì | B | có số đo | - | chưa rõ | chưa rõ |
| [N1 đến N5](#t-n) | `friction` thành `lesson` | B | chưa rõ | - | chưa rõ | chưa làm. Kiểm 28/12: không có verb hay contract `lesson` |
| TICK-MEM | `fgos watcher tick` ngốn bộ nhớ (đo 28/12: một lượt 82 giây, đỉnh 3,45 GB, nạp khoảng 109.000 bản ghi và đọc 5 lần) | K | tick chỉ nạp loại bản ghi được hỏi; đo lại RAM | - | agent khác (anh giao 28/12) | đã điều tra; kết quả sửa: chưa rõ |
| LAND-COST | Giảm fsync và chi phí cây ứng viên khi land (`p-itlgrtnm4n`) | G | đạt mục tiêu số fsync của plan `261226-1516` | - | chưa rõ | một phần (`2e831bbf6c`, `c6620b6d3e`): cây ứng viên 2,0 xuống 0,8 giây; mục tiêu fsync không đạt; row mở |
| REVIEW-EARLY | `review-item` được gọi khi chưa có diff (`p-lhy2h66e5n`) | W | không còn lượt soát luôn `blocked` | - | chưa rõ | chưa làm: cần sửa bộ chặn Rust, hoặc bỏ một luật bắt buộc (nới lỏng, cần anh duyệt) |
| TRUNK-PORTFOLIO | Test `portfolio::every_contract_plan_of_this_repo_reads` đỏ trên trunk (`p-o6lw2ypfia`) | G | test xanh trên main | - | secretary | chưa làm |
| FINDING-ROW | Tự tạo row từ phát hiện của worker có chuyển sang doctrine không (`p-7kgz5fn235`) | W, C | một quyết định đã chốt | - | chờ anh bàn | chưa làm |
| PERM-FILES | Quyền head viết thành file project rồi biên dịch (`p-bhevsxwwn6`) | S, W | row | - | chưa rõ | chưa làm |
| OUTSIDE-TEXT | Kiểm tra không báo khi chữ riêng trong `AGENTS.md`, `CLAUDE.md` đổi (`p-bfs6bbdkcj`) | B | row | - | chưa rõ | chưa làm |
| HELP-FLAGS | `--help` của lệnh con không liệt kê tham số tuỳ chọn (`p-54h4x7m6pv`) | S | row | - | chưa rõ | chưa làm |

### 1.2 Việc đã xong hoặc đã đóng

| Mã | Việc | Mảng | Xong khi | Phụ thuộc | Ai | Trạng thái |
|---|---|---|---|---|---|---|
| [A2](#t-a2) | `propose` thôi in `--verify` | W | `tests/propose.rs` | - | `engine` | đã vào main (`a0b88d736e`), release |
| [A3](#t-a3) | Persona activity tới worker | W | test `unit_run.rs` | - | `engine` | đã vào main, release |
| [A4](#t-a4) | `compile` từ chối khoá lạ | W | `tests/compile.rs` | - | `engine` | đã vào main, release |
| [A6](#t-a6) | Khai skill lead cho persona người dẫn | W | persona nạp đúng | A5 | chưa rõ | xong (kiểm 26/12) |
| [A7](#t-a7) | Persona `investigator`, `red-team` | W | `workflow show`, `compile --check` | A3 | chưa rõ | xong (kiểm 26/12) |
| [A8](#t-a8) | Skill delivering | W | đọc `SKILL.md` | engine | chưa rõ | xong (kiểm 26/12) |
| [E1](#t-e1) | Bỏ capability gắn cứng khỏi lõi | W | chưa rõ | - | chưa rõ | xong (kiểm 26/12) |
| [E2](#t-e2) | Bỏ test scan khỏi lõi | W | chưa rõ | - | chưa rõ | xong (kiểm 26/12) |
| [F1](#t-f1) | Tên chặng cũ trong task-spec | W | chưa rõ | - | chưa rõ | xong (kiểm 26/12) |
| [F2](#t-f2) | `approve-merge.md` | W | chưa rõ | B1 | chưa rõ | xong (kiểm 26/12) |
| [F3](#t-f3) | Bảng Collaboration lặp workflow | W | chưa rõ | - | chưa rõ | xong (kiểm 26/12) |
| [W1](#t-w1) | Task-spec của step tới worker | W | chưa rõ | - | `engine` | đã vào main, release |
| [W2](#t-w2) | Skill của step tới worker | W | chưa rõ | - | `engine` | đã vào main, release |
| [R1](#t-r1) | Chỉ chạy lại test đỏ ở điểm rẽ | G | chưa rõ | - | `bottleneck/gate` | đã vào main, release; một phần test Rust chưa chạy |
| [R2](#t-r2) | Chạy lại test rust đỏ một mình | G | chưa rõ | - | `bottleneck/gate` | đã vào main, release |
| [R5](#t-r5) | Vá báo xanh sai | G | chưa rõ | - | `bottleneck/gate` | đã vào main, release |
| [R6](#t-r6) | Ghế gate theo thứ tự đến | G | chưa rõ | - | `speed/runs` | đã vào main, release |
| [U1a, U1b](#t-u1) | Giữ tên test đỏ; chạy test bị ảnh hưởng | G | chưa rõ | A1 | `bottleneck/small` | đã vào main, release |
| [U2](#t-u2) | Producer `blocked` | G | chưa rõ | - | `speed/runs` | đã vào main, release |
| [U3](#t-u3) | Hết quota bị ghi sai | G | chưa rõ | - | `bottleneck/small` | đã vào main, release |
| [U5](#t-u5) | "Không có gì phải sửa" tính là hỏng | G | merge `--sync` là bằng chứng | - | `speed/runs` | đã vào main, release |
| [U6](#t-u6) | Mã lỗi ticket đúng | G | lý do ghế đầu không đạt | - | `bottleneck/small` | đã vào main, release |
| [B1](#t-b1) | Bỏ mốc `approved`, ghi chú vào commit merge | W, C | chưa rõ | - | chưa rõ | xong: bỏ mốc `approved` (`11f40f9558`), `land` nhận ghi chú (`0015ab09fb`) |
| [B2](#t-b2) | Lead tự sửa việc nhỏ | W, S | chưa rõ | - | chưa rõ | xong: `6e758ceded`; `core/agents/lead.yaml` `can_decide` (tối đa 20 dòng, một file, model khác review) |
| [E5](#t-e5) | Cổng cuối khai trên activity integrate | W, G | chưa rõ | - | `p-bii76twi4s` | xong: `9b5aa9f330`; activity `integrate` trong `coding/deliver.yaml` khai `verify`; RUL-WF-32/35. Row `p-bii76twi4s` chưa đóng |
| [FAST](#t-fast) | Workflow `coding/fix-fast` | W | chưa rõ | - | chưa rõ | xong: `60a8579fee`; `domains/coding/workflows/fix-fast.yaml`, route `plan:ready` trong `domains/coding/registry.yaml`. Đổi người làm là [M7](#t-m7) |
| [FAST-rigor](#t-rigor) | Head đọc `rigor` từ workflow/persona | W | chưa rõ | - | chưa rõ | xong: `60a8579fee`; `runner_rigor` trong `apps/fgos/src/wiring/head_session/start.rs` |
| [FAST-quyền](#t-leadwrite) | Lead ghi được trên nhánh của nó | W, S | chưa rõ | - | chưa rõ | xong theo code: `60a8579fee` (lead ghi nhánh plan của nó; fix-fast không case). Chưa thấy ghi nhận thử thật |
| [SYNC](#t-sync) | Prose và kiểm trước cho luồng nhánh ghép | W | chưa rõ | - | chưa rõ | xong: `d9bb8ef621` (lead bị cage sync được, lượt sync không worker trả lại khung); `fgos-coding-delivering` cấm rebase và có mục sync, "Land point" cho land cuối wave; `domains/coding/AGENTS.md` dùng merge |
| [S1](#t-s1) | Shaper, planner chung đọc `fgos-leading` | W | chưa rõ | - | chưa rõ | xong: `core/agents/{shaper,planner}.yaml` khai `fgos-leading`; skill `fgos-shaping`, `fgos-coding-planning`, `fgos-coding-shaping` dặn nạp |
| [S2](#t-s2) | Tách tay nghề khỏi luật vận hành trong `fgos-shaping` | W | chưa rõ | - | chưa rõ | xong: `2022cc7d71` (`fgos-shaping` tách dẫn thảo luận khỏi file, save, land) |
| [F5](#t-f5) | Persona cho workflow còn lại | W | chưa rõ | - | chưa rõ | xong: `c1ff30ca66` (persona trên mọi activity của worker) |
| [G2](#t-g2) | Cưỡng chế trong `compile` | W | chưa rõ | A4 | chưa rõ | xong: `bbbfdb7de0`, `0210faa4cc` (`workflow compile` từ chối task-spec, skill, persona không có và điều kiện đóng không đạt được) |
| [D1](#t-d1) | Hợp đồng verify | W, G | chạy 0 test không xanh | - | chưa rõ | xong: `54a5e2d99a` (điểm rẽ, file đổi, số test; test `a_verify_command_reports_its_test_count_and_zero_tests_is_never_green`). Lệnh không báo số vẫn xét theo exit code; xem [ZERO](#t-zero) |
| [D2](#t-d2) | Node và Cargo thành adapter | W, G | dự án không khai gì bị báo rõ | D1 | chưa rõ | xong: `54a5e2d99a`, `1a1f98fdb0`; dự án không khai test bị từ chối `no-tests-declared` (`domains/coding/rust/src/test/run.rs`) |
| [P1, P3](#t-p) | Bỏ bắt land `Parked:`; fast lane một review | C | chưa rõ | nhóm tốc độ | chưa rõ | xong: `f04964a699` (park chỉ nằm trong store, không còn dòng `Parked:`), `82b37374ae` (fast lane một review) |
| [K1](#t-k1) | Đơn vị chỉ dẫn cho worker | B | chưa rõ | - | `asc/worker-brief` | xong: `d8f4d458f5` trên main; đơn vị `core/instructions/worker-*.md` |
| [K2](#t-k2) | Engine chỉ tìm, chép, kiểm, rẽ | B | chưa rõ | - | `asc/worker-brief` | xong: `d8f4d458f5`; `assignment/builder.rs` chỉ giữ dữ liệu, không giữ câu cư xử |
| [K4](#t-k4) | Câu viết cứng ra file | B | chưa rõ | - | `asc/worker-brief` | xong: `d8f4d458f5`, `470f7cedc2`; câu cư xử đã thành đơn vị chỉ dẫn (builder còn vài dòng dữ liệu về runner commit) |
| [X1](#t-x1) | Lời giao worker qua ASC | B | khởi động worker thật | - | `asc/worker-brief` | xong: `d8f4d458f5` (mọi brief qua ASC); worker thật đã khởi động bằng brief đó (`unit-run-1798438285046-4b49db0e`, 28/12). Ghi nhận cũ về 3 test ASC đỏ chưa kiểm lại |
| [T1](#t-t1) | Checkpoint thôi duyệt cả lịch sử | C | dưới 60 giây, số tiến trình git có chặn | - | bên store (`p-tzxd6f6fde`) | xong (Kiểm 28/12 13:31): `087ff888e2` trong release `3b0b59ede1d4`; một lần `backlog checkpoint` 15 giây, máy tải 32. Row `p-tzxd6f6fde` chưa đóng |
| [T6](#t-t6) | Bỏ luật bắt nhờ khi đã có quyền | S | không còn bước "nhờ" cho việc đã có quyền | - | phiên `lead:SUPERVISOR` | xong: `620484b74d`, land `56da2de5b5` (28/12): lead tự mở row nợ, live-proof và trunk đỏ. Không có row |
| RULE-CODE | Luật "quy trình nằm ngoài code" thành đơn vị luật | B | luật có trong bộ biên dịch | - | phiên `lead:SUPERVISOR` | xong: `ae815a354e`, land `56da2de5b5`; `core/instructions/process-outside-code.md`. Project khác nhận sau release |
| LAND-FIX | Verify trong worktree không có `.fgos`; ignore link installation; land thư mục đổi thành file; checkpoint xét nới phạm vi | G, C | test sở hữu, code trên main | - | phiên `lead:SUPERVISOR` | xong: land `56da2de5b5`, đóng bằng `903dd5d949` (`p-o7hhd7t7ty`, `p-kbt7sccrmj`, `p-fwlte3jfoo`, `p-zw7wpf3wxo`). Chưa release |
| SMALL-CLOSE | Keeper gọi lặp check-plan; `events export` không giới hạn | K, G | test sở hữu | - | phiên `lead:SUPERVISOR` | xong: `b3abbeb4e9`, `e801d8343c`; row `p-vnxp2iq4k3`, `p-v7kgptar2o` đã đóng |

### 1.3 Đang tạm, phải nhớ gỡ

- `supervisor.maxDiscoveries: 0` (`23cd45d1a0`): không mở việc tìm hiểu mới. Anh chưa bảo bật lại.
- `supervisor.fastLaneLeads: 0` (`237a1bffdd`): không mở lead fast-lane mới. Anh chưa bảo bật lại.
- 7 planner đã đóng; trả lời câu duyệt plan nào thì planner đó mở lại.
- Khoá `runner.capabilities.code:implement.unitVerify: fgos coding test run` (`38079d03e4`) phải gỡ trước khi kích hoạt
  một bản release cũ hơn bản đạt ngày 2026-12-25 17:51.

### 1.4 Thứ tự đề xuất hiện hành

Cho nhóm chốt sổ và supervisor (2026-12-28): T1, rồi T5 và T6 (gỡ chỗ đau nhất, việc nhỏ), rồi T2, T3, T4 (hạ tầng
checkpoint), rồi T7, T8, T9. T10 làm được ngay. T11 và T12 chen khi rảnh. Thứ tự các đợt ngày 26/12 (đợt 0 đến 3) và
các thứ tự cũ hơn nằm ở [phụ lục A](analysis-261225-0824-lead-workflow-design-review-history.md). Việc làm trước được liệt kê ở [Đang làm và làm tiếp](#s-now).

<a id="s-workflow"></a>

## 2. Workflow engine (workflow, task-spec, skill, lead, domain)

### 2.1 Hôm nay sai ở đâu, có bằng chứng

Phần này là bản soát ngày 2026-12-25. Một số điểm đã được sửa sau đó; xem trạng thái của A, E, F, S, W ở mục 1.

#### Kết luận của bản soát

Thiết kế trên giấy đúng với ý "lead trung lập, domain mang chuyên môn". Cách cài đặt lệch ở chỗ kiến thức coding
nằm trong lõi và trong tài liệu chung của lead, còn kiến thức domain đã soạn (lệnh kiểm hẹp theo mảnh) bị rơi mất
trên đường tới worker. Chưa domain thứ hai nào từng được lead giao việc theo plan, nên tính trung lập chưa được thử.

#### 3. Chỗ lệch, có bằng chứng

##### 3.1 Lệnh kiểm hẹp của mảnh bị thay bằng cả bộ test

1. `propose` bắt mỗi mảnh ghi khai một `verify` hẹp (`fgos-cook/references/propose.md`).
2. Lead bị cage không được truyền `--verify` vì lệnh shell đó sẽ chạy ngoài cage
   (`leading-a-plan.md`, "drop it from the printed line"; spec mục 17, "Accepted remainder").
3. Unit không có `verify` riêng thì lấy `capabilities.<capability>.verify`
   (`packages/execution/rust/src/loops/verify.rs`).
4. `.fgos/config.yaml` đặt `code:implement.verify: cargo test --workspace`.

Hệ quả: unit của lead chạy cả workspace, kể cả khi mảnh chỉ đụng một crate. Số đo 24/12: verify của unit qua 5/51.
Phần đã xác minh là bốn điều trên. Phần suy ra là nối chúng thành nguyên nhân của tỷ lệ 5/51.
RUL-WF-32 chủ ý chạy kiểm cả cây ở **cổng cuối**; nó không nói mọi unit cũng phải chạy như vậy.

Chưa rõ: tài liệu lead nói `--verify` sẽ chạy ngoài cage, báo cáo lead nói harness chạy verify trong sandbox.

##### 3.2 Lõi workflow biết việc coding

- `packages/workflow/rust/src/propose/mod.rs` gắn cứng capability `code:implement` cho cổng cuối, và đòi khai
  `verify` cho nó với mọi domain có ghi file.
- Cùng chỗ đó gắn cứng capability `review` và `advise` cho hai lượt đọc.
- `propose` tự dò file test chạm code đổi và thêm vào phạm vi (`expansions`, `test-scan-too-wide`). Đây là chuyên môn
  coding nằm trong component trung lập. Ghi chú park của lead từng chờ lỗi ở đúng phần này (test scan, đầu ra bị cắt).
- Binding của case là một git worktree (RUL-WF-27), nên domain không dùng git chưa có chỗ đứng.

##### 3.3 Tài liệu chung của lead là tài liệu coding

`core/skills/fgos-workflow/references/leading-a-plan.md` nói bằng worktree, nhánh phase, plan branch, footprint, widen,
land, "implement, test or edit". Phần giao việc coding đã tách sang `fgos-coding-delivering`, nhưng phần chung vẫn
giả định git. Persona `lead.yaml` cũng nói worktree và land.

##### 3.4 Chưa có domain thứ hai

`domains/marketing` và `domains/council` không có `registry.yaml`, tức không có route `plan:ready`. Marketing chỉ có
một playbook do proposer chạy, không có task-spec, skill hay slice-kinds. Lead chưa từng dẫn việc ngoài coding.
Supervision spec mục 5.0 cũng tự ghi mã orchestrator còn biết tên chặng (row `p-ccrjnfiha7`).

##### 3.5 Bước thêm bằng văn xuôi

`fgos-coding-delivering` bắt lead gọi thêm một `code-reviewer` cho diff của phase, trong khi `implement-item` đã chạy
pattern `reviewed`. `deliver.yaml` khai `review-item` là route `mayInstead`, không bắt buộc.

#### Chưa soát

`fgos-routing`, shaping và planning dưới góc trung lập; engine admission và khung; lịch sử quyết định đầy đủ của spec
(mới đọc các mục liên quan tới lead).

Ngoài ra, ngày 2026-12-28 anh nói vẫn còn quá nhiều quy trình nằm trong code.

### 2.2 Trạng thái đích

#### Thiết kế đã chốt (spec)

- Workflow mang hướng dẫn (vai, mốc, sản phẩm, khi nào hỏi, thế nào là xong) và ràng buộc (MUST, SHOULD, MAY).
- Agent điều phối chọn thứ tự; harness chỉ kiểm lúc admission và tại điểm gây hiệu ứng (RUL-WF-1, RUL-WF-2).
- MUST chỉ có khi có guard máy hoặc người đánh giá có tên; không DSL (RUL-WF-6, RUL-WF-25).
- Ai làm, model, persona, confinement thuộc Execution Core; workflow không bao giờ sở hữu (mục 5.2).
- Phán đoán chia mảnh và `verify` hẹp của từng mảnh thuộc conductor; tính toán thuộc mã (mục 7.8).

| Lớp | Chứa gì | Ai sở hữu |
|---|---|---|
| Lõi | case, admission, khung, mốc, hai cửa chạy | platform |
| Domain | route table, workflow, task-spec, skill, persona, slice-kinds, plan check, doctrine kiểm | domain pack |
| Cấu hình project | pool provider, tier, lệnh kiểm theo capability | project |
| Lead | chọn thứ tự, chia việc, xử lý góp ý | phiên |

#### Hướng sửa: trả về đúng thiết kế

Mục 1 của thứ tự đề xuất dưới đây (harness đọc `verify` hẹp từ slice list) **đã bị bỏ**, vì đưa lệnh do lead viết ra
ngoài cage; xem [danh sách đã rút](analysis-261225-0824-lead-workflow-design-review-history.md#h-rut).

Domain pack cung cấp một bộ câu trả lời; lõi và lead chỉ hỏi, không tự biết.

| Lõi hỏi | Domain trả lời | Hiện có |
|---|---|---|
| Đi workflow nào | route table | coding |
| Chia mảnh, mức rủi ro | slice-kinds | coding |
| Plan còn đúng không | plan check của pack | coding |
| Mảnh này kiểm thế nào | kiểm có tên, harness chạy | thiếu; đang rơi về config |
| Cả cây kiểm thế nào | kiểm có tên, harness chạy | gắn cứng `code:implement` |
| Phạm vi ghi có kéo theo gì | hàm mở rộng của domain | nằm trong lõi |
| Nơi làm việc và cách giao | adapter (git cho coding) | gắn cứng git |

Thứ tự đề xuất, mỗi việc độc lập:

1. Đưa `verify` hẹp của mảnh tới được unit mà không mở đường chạy shell tuỳ ý: harness đọc từ slice list đã ghi trong
   case, hoặc domain cung cấp một verb "test bị ảnh hưởng". Đây là việc có lợi ích đo được.
2. Bỏ `code:implement`, `review`, `advise` và test scan khỏi lõi, chuyển vào khai báo của pack.
3. Tách phần git khỏi `leading-a-plan.md` sang skill coding.
4. Thử một domain thứ hai cho lead bằng một workflow có route thật, trước khi trừu tượng hoá thêm (worktree, land).

#### Người dẫn hai tầng (anh nêu 2026-12-25 11:18)

Shaper (và planner) là lead của chặng: tầng chung không thuộc domain, nhận vấn đề, phán domain, rồi nạp phần thảo luận
và chuyên môn của domain đó. Đã có: `fgos-shaping` (không thuộc domain) và lớp phủ `fgos-coding-shaping`;
`fgos-clarifying` phán domain lúc tiếp nhận.

#### Fast là gì và cách chạy (owner chốt 2026-12-25 khoảng 23h; 2026-12-26 sửa phần "ai làm")

**Fast là việc owner không cần nhìn trước khi nó được làm.** Một việc vào fast khi làm sai thì revert được và không đổi
điều gì thuộc quyền owner quyết (không thêm lệnh, contract, khoá cấu hình, quyền hay luật mới; không chờ câu trả lời
nào). Fast không có shaper, không có planner, không có duyệt.

Vì không có owner ở đầu, giữ ba thứ:
1. Model khác review trước khi land; reviewer được hỏi thêm "việc này còn là fast không".
2. Test trước khi land.
3. Gặp điều ngoài khung thì dừng, chuyển đường thường.

Owner xem lại sau qua ghi chú trong commit merge (`git log --first-parent main`).

##### Cách chạy: workflow riêng `coding/fix-fast` (owner đồng ý 2026-12-25)

- Fast là một workflow, không phải các ngoại lệ "nếu plan fast thì…" trong skill giao hàng và trong code.
- Hai bước: lead tự làm (khai `rigor` thấp), rồi một lượt review (khai `rigor` cao hơn, hỏi thêm "việc này còn là
  fast không"). Sau đó test và land. Không worker, không case điều phối, không kiểm plan riêng, không nhánh phase.
- Model quyết bởi loại việc: `rigor` và capability khai trên bước việc trong workflow, không thì của persona. Plan
  không chọn model.
- Lead tự làm trong giới hạn sẵn có của fast lane, không phải "20 dòng, một file" (giới hạn đó giữ cho đường thường).

Quyết định mới hơn (2026-12-26): **plan fast không có lead**, người làm (worker/doer) nắm phiên; chọn **cách A** (workflow
khai persona giữ plan, quyền `holds: plan`, persona mới `doer`). Vì vậy câu "lead tự làm" ở trên là thiết kế cũ hơn của
bước làm; `coding/fix-fast` được land theo hình hiện tại trước, M7 đổi người làm sau.

### 2.3 Việc và chi tiết

#### A: để coding delivering dùng đúng thiết kế

Plan `plans/261225-0948-coding-deliver-uses-the-design`, dòng backlog `p-fpnoqe7x3q`. Đường lui của A: kích hoạt lại
release trước, rồi revert commit merge, rồi mở lại case bị ảnh hưởng. "Done when" của dòng backlog còn ghi "unit verify
từ workflow", cần sửa thành "từ cấu hình dự án" (chưa rõ đã sửa chưa).

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-a1"></a>A1 | Khoá `capabilities.<cap>.unitVerify`; thứ tự: verify của unit, rồi `unitVerify`, rồi `verify` | `packages/execution/rust/src/loops/verify.rs`, config-schema, config-standard; repo này khai `fgos coding test run` cho `code:implement` | test trong `core_loops.rs` và test quyền | head không patch được khoá; cổng cuối vẫn dùng `verify` |
| <a id="t-a2"></a>A2 | `propose` thôi in `--verify` cho guide do head chạy, thôi bắt `verify` ở mảnh | `packages/workflow/rust/src/propose/mod.rs` (cả hai chỗ `slice-verify-missing`) | `tests/propose.rs` | lý do: lead bị cage bị từ chối cờ này |
| <a id="t-a3"></a>A3 | Persona của activity tới được worker; `unit.persona` chỉ gán cho ghế người viết, ghế kiểm lấy persona của activity review, giữ qua `--resume` và `--unit` | `activity_unit_of`, `bind.rs`, `unit_run/start.rs` | test trong `engine/tests/unit_run.rs` | không thêm `persona` trên operation |
| <a id="t-a4"></a>A4 | `compile` từ chối khoá không được đọc ở operation, activity, `unit` của activity | cho phép `pattern, params, persona, capability, kind, step, units, seats, roleTasks`; cập nhật `definition-syntax.md` và lịch sử quyết định của spec | `tests/compile.rs`; mọi workflow đóng gói qua | chỉ siết ở compile, không siết lúc nạp file đã compile |
| <a id="t-a5"></a>A5 | Hai skill lead (commit `08f7703c06`) | `core/skills/fgos-leading`, `domains/coding/skills/fgos-coding-leading`; shaping và planning bảo người dẫn đọc cả hai | 16 file test nặng còn hoãn phải xanh ở cổng đóng | chưa rõ |
| <a id="t-a6"></a>A6 | Khai skill lead cho persona người dẫn | `core/agents` (lead, planner, shaper) | persona lead, planner, shaper nạp đúng | đề xuất: persona lõi chỉ khai `fgos-leading`, không đưa skill coding vào persona lõi |
| <a id="t-a7"></a>A7 | Hai persona mới `investigator`, `red-team` (nội dung trong bản nháp persona) và gắn vào workflow | `deliver.yaml`: check-plan và review-item dùng `code-reviewer`, implement-item và scoped-subtask `fullstack-developer`, fix-verify-red `debugger`, scout và resolve `researcher`; `investigate.yaml`, `shape.yaml`: investigate-cause `investigator` | `fgos workflow show`; `compile --check` | compile bằng `npm run fgos:dev` |
| <a id="t-a8"></a>A8 | Skill delivering bỏ thứ tự đã có trong `deliver.yaml`; mảnh thường một review, mảnh high hoặc critical thêm một người đọc `red-team`; thêm dòng đọc hai skill lead | `SKILL.md` của `fgos-coding-delivering` | đọc `SKILL.md` | không tạo activity red-team (`propose` từ chối hai activity review); ra cùng release với engine |
| <a id="t-a9"></a>A9 | `leading-a-plan.md` chỉ giữ phần tra cứu (lệnh, mã từ chối) | `core/skills/fgos-workflow/references/leading-a-plan.md`; mỗi câu bị bỏ được ghi chỗ mới trong `reports/` | không câu nào mất chỗ | tiêu chí `debt-ok` |
| <a id="t-a10"></a>A10 | `implement-item`, `review-item` nói theo plan và phase thay vì item, `awaiting-approval`; bảng Collaboration chỉ giữ phần workflow chưa nói | task-spec `implement-item`, `review-item` | đọc task-spec | chưa rõ |
| <a id="t-a11"></a>A11 | Ghép, changelog, cổng đóng | `npm run build:skills`, `fgos coding authority render`, `changelog.d/`, `fgos release check --worktree` | `noNewRed`, xanh so với điểm rẽ | sau D-ADR0104, lệnh trước land là `fgos coding verify` |
| <a id="t-a12"></a>A12 | Chứng minh trên việc thật: 5 plan sau release. So với mốc 24/12: unit đạt 19/122, unit verify đạt 5/51, `ready` tới `done` trung vị 10,7 giờ; thêm số lần park và hỏi owner | - | báo cáo số | người làm: secretary |

#### B1, B2, B3: ba câu đã hỏi owner

| Mã | Câu hỏi và trả lời | Chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-b1"></a>B1 | `coding/deliver` có giữ mốc `approved` không. Trả lời 15:5x: **bỏ mốc**; `fgos land` nhận ghi chú và đặt vào thân commit merge (vì sao, đã bỏ cách nào, chỗ còn ngờ, bài học) để owner đọc bằng `git log --merges` | `coding/deliver`, `fgos land` | chưa rõ | bài học cho lead sau vẫn ghi bằng verb bài học |
| <a id="t-b2"></a>B2 | Lead được tự sửa việc nhỏ không. Trả lời: **A, được** (đề xuất tối đa 20 dòng và một file) | chưa rõ | chưa rõ | vẫn qua test và review của model khác, không tự review |
| <a id="t-b3"></a>B3 | Lead không phải fast còn hỏi duyệt frame không. Chốt 11:09: **gộp frame vào lần duyệt plan** (`p-kkvgkh4roi`) | nhánh `bottleneck/frame`; plan check từ chối nếu thiếu frame | chưa rõ | còn nợ: trần theo từng case |

#### E: trả domain về đúng chỗ

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-e1"></a>E1 | Bỏ capability gắn cứng `code:implement`, `review`, `advise` khỏi lõi, chuyển vào khai báo của pack | `packages/workflow/rust/src/propose/mod.rs` | chưa rõ | chỉ chuyển phần khai lệnh kiểm sang pack, không thiết kế giao kèo mới (việc của D1) |
| <a id="t-e2"></a>E2 | Bỏ test scan khỏi lõi (`expansions`, `test-scan-too-wide`); xem thêm row `p-pcen5sar2j` | `propose` | chưa rõ | chưa rõ |
| <a id="t-e3"></a>E3 | Git là một adapter; case đang buộc vào git worktree (RUL-WF-27) | chưa rõ | chưa rõ | domain không dùng git phải có chỗ đứng |
| <a id="t-e4"></a>E4 | Tài liệu và persona chung hết giả định coding | `leading-a-plan.md`, `core/agents/lead.yaml`, `core/agents/researcher.yaml` | chưa rõ | chưa rõ |
| <a id="t-e5"></a>E5 | Cổng cuối khai trên activity integrate (row `p-bii76twi4s`). Owner trả lời A: khai lệnh kiểm cuối trên bước integrate | bước integrate; thay RUL-WF-32 và RUL-WF-35 | chưa rõ | chỉ đọc từ bản đã đăng ký; đổi một luật khoá |
| <a id="t-e6"></a>E6 | Cho lead dẫn một domain thứ hai; marketing và council không có `registry.yaml` | `domains/marketing`, `domains/council` | một workflow có route thật | làm trước khi trừu tượng hoá E1 đến E4 quá xa; cần thương hiệu và chủ đề marketing |

#### D: kiểm thử và kiến thức theo từng dự án

Mỗi dự án có framework, tool, cách test khác nhau; phải tuỳ biến được, tới được worker, không hardcode trong Rust. A1 mới
giải phần "lệnh". Anh nêu 2026-12-25; lúc đó chưa mở dòng backlog theo ý anh. Nhánh: `project/verify-contract` (D1 đến D4),
`project/worker-project-tools` (D4).

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-d1"></a>D1 | Hợp đồng verify: harness đưa cho lệnh của dự án điểm rẽ nhánh và danh sách file đổi; lệnh trả đạt hay không **và số test đã chạy** | chưa rõ | chạy 0 test không được tính là xanh | dự án tự chọn test bằng script của mình |
| <a id="t-d2"></a>D2 | Node và Cargo thành hai adapter của hợp đồng D1 | `domains/coding/rust/src/test/` (`fgos coding test`) | dự án không khai gì bị báo rõ, không xanh rỗng | không thêm ngôn ngữ vào Rust |
| <a id="t-d3"></a>D3 | Kiến thức test của dự án (framework, fixture, bẫy) tới worker qua skill hoặc hướng dẫn của dự án | `fgos/agents`, project workflow, instruction unit theo `when` | chưa rõ | cần kiểm trước cửa nào để dự án thêm vào ngữ cảnh worker mà không chép đè cả workflow |
| <a id="t-d4"></a>D4 | Công cụ theo dự án: capability và provider trong cấu hình; worker được giao lệnh verify và công cụ của dự án (`da5423b0f4`, sửa cả đường dẫn `<domain>` chưa thay trong lời giao head) | cấu hình dự án, lời giao | worker biết dùng | chưa chạy thử với worker thật |

#### S, W: người dẫn hai tầng và những gì tới được worker

**Luật owner 2026-12-25:** workflow là cửa vào của mảnh việc; mọi thứ nó gọi tên phải được engine nạp, giao, và biết vận
hành; gọi tên thứ không có thì compile từ chối.

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-s1"></a>S1 | Shaper và planner chung cũng đọc `fgos-leading` (nhánh `lead-skills` lúc đầu chỉ dặn skill shaping, planning của coding) | skill shaping, planning | chưa rõ | chưa rõ |
| <a id="t-s2"></a>S2 | Tách tay nghề dẫn thảo luận khỏi luật vận hành (file, save, land) | `fgos-shaping` | chưa rõ | chưa rõ |
| <a id="t-s3"></a>S3 | Shaper được phán lại domain; chủ đề chạm hai domain thì nạp cả hai, mỗi quyết định ghi thuộc domain nào | `fgos-shaping`, `DISCUSSION.md` | chưa rõ | nợ: `fgos backlog set` không có `--domain`, planner vẫn đọc domain của dòng backlog; cần cửa ghi domain (việc riêng) |
| <a id="t-s4"></a>S4 | Marketing chưa có workflow `shape` và lớp phủ thảo luận | `domains/marketing` | chưa rõ | chỉ viết khi có chỗ khác thật so với bản chung |
| <a id="t-w1"></a>W1 | Task-spec của step tới worker (`unit_fields_of_template` làm rơi `taskSpec`, đúng cho mọi domain) | engine | chưa rõ | chưa rõ |
| <a id="t-w2"></a>W2 | Skill của step tới worker trên đường unit (đường `discovery` thì có sẵn) | engine | chưa rõ | theo luật owner ở trên |
| <a id="t-w3"></a>W3 | Lát marketing đầu (skill lead, `brand-guardian`, task-spec, cổng brand, chốt đăng) | `marketing-port/slice1` | chạy bài thật, chuyên gia duyệt | chưa rõ |
| <a id="t-w7"></a>W7 (mã cũ W3) | Doctor trial binding không chịu được unit có `verify` | doctor | doctor chạy đúng | ghi trong [phụ lục C.3](analysis-261225-0824-lead-workflow-design-review-history.md#h-c3) dưới mã W3 |
| <a id="t-w4"></a>W4 | `--context-ref` chỉ tới step đầu; `marketing:*` chưa đăng ký capability | chưa rõ | chưa rõ | chưa rõ |
| <a id="t-w5"></a>W5 | Workflow gọi tên skill lead của domain cho người chạy nó (`runner`), thay dòng viết tay trong skill shaping/planning/delivering | workflow | chưa rõ | sau W1, W2 |
| <a id="t-w6"></a>W6 | Giao task-spec, skill (`0210faa4cc`); worker không được nhận skill của người dẫn; 5 persona được gọi tên mà không tồn tại (`advisor`, `panelist`, `synthesizer`, `critic`, `brand-guardian`); 4 persona council | engine | chưa rõ | ghế tổng hợp chưa nhận |

#### F, G: dọn workflow, task-spec và công cụ soạn mảnh việc

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-f1"></a>F1 | Task-spec còn tên chặng cũ (`discovery`, `executing`, `planning`) | task-spec | chưa rõ | chưa rõ |
| <a id="t-f2"></a>F2 | `approve-merge.md` không workflow coding nào nêu; kiểm người dùng ngoài workflow rồi xoá hoặc nối lại | `approve-merge.md` | chưa rõ | liên quan B1 |
| <a id="t-f3"></a>F3 | Bảng Collaboration của mọi task-spec lặp workflow; chuyển "ai gọi ai, lúc nào" về workflow | task-spec, workflow | chưa rõ | chưa rõ |
| <a id="t-f4"></a>F4 | `implement-item` nói rủi ro không quyết việc review, `deliver` gắn cố định `reviewed`; chốt một cách, chọn pattern và ghế theo rủi ro (nhỏ: một viết một review; contract, khoá, git, quyền: thêm red-team; thiết kế mơ hồ: panel trước khi viết) | `implement-item`, `deliver` | chưa rõ | chưa rõ |
| <a id="t-f5"></a>F5 | Persona cho workflow còn lại: discover (`researcher`), plan (`code-reviewer` cho validate, `researcher` cho scout), review, retro (`docs-manager`) | bảng đề xuất ở bản nháp persona | chưa rõ | chưa rõ |
| <a id="t-f6"></a>F6 | Skill step (shaping, planning, delivering) còn chứa thứ tự và lệnh: rà theo ranh giới ở mục 0.4 | skill step | chưa rõ | chưa rõ |
| <a id="t-g1"></a>G1 | Skill soạn việc: việc này sợ gì, bằng chứng là gì, rào nào thật cần, câu này thuộc workflow, task-spec, skill hay persona | xây trên `core/skills/fgos-workflow/references/quality-standard.md` | chưa rõ | không viết bộ mới; làm sau khi A đã chạy thật |
| <a id="t-g2"></a>G2 | Cưỡng chế trong `compile` (ngoài A4): mỗi việc trỏ tới task-spec, skill, persona có thật và được dùng thật; điều kiện đóng phải đạt được | `compile` | chưa rõ | chưa rõ |
| <a id="t-g3"></a>G3 | Chứng minh trước khi nói "độc nhất" (chưa khảo sát hệ khác) | - | chưa rõ | chưa rõ |

#### Fast lane và lead

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-fast"></a>FAST (không mã gốc) | Workflow `coding/fix-fast`: lead tự làm (`rigor` thấp), một lượt review (`rigor` cao hơn, hỏi "việc này còn là fast không"), test, land; `fgos supervisor fast-lane` chọn nó (route table của coding). Thay fast lane kiểu nhánh phase (`fast-lane.md` bước 2 và 3, nhánh `speed/sync-merge`) | `coding/fix-fast`, route table | chưa rõ | không worker, không case điều phối, không kiểm plan riêng, không nhánh phase; model theo `rigor` và capability của bước, không thì của persona; persona thắng thứ tự ưu tiên; lead fast tạm chạy opus |
| <a id="t-rigor"></a>FAST-rigor | Khởi động head đọc `rigor` từ workflow, không có thì từ persona | `apps/fgos/src/wiring/head_session/start.rs` (đang viết cứng `"standard"`, không đọc `lead.yaml`) | chưa rõ | chưa rõ |
| <a id="t-leadwrite"></a>FAST-quyền | Lead ghi được: worktree có sẵn lúc khởi động, quyền ghi, quyền `session save`, thư mục build chung; kiểm cửa land có đòi case cho việc lead tự làm không, workflow một bước có cần case không | persona/bảng quyền | chưa rõ | khai bằng dữ liệu, không thêm nhánh `if persona == ...` |
| <a id="t-sync"></a>SYNC (không mã gốc) | [Luồng nhánh ghép](analysis-261225-0824-lead-workflow-design-review-history.md#h-sync): sửa prose chống lại luồng (`fgos-coding-delivering` "Never" và bước 4; `domains/coding/AGENTS.md` ưu tiên rebase; mốc land mặc định cuối plan) | các file vừa nêu | chưa rõ | phải kiểm trước: `fgos run --sync` từ lead cần case và activity nào (`lead-run-outside-case`); unit chỉ sync có trừ `dispatches`/`mutatingDispatches` (`frame-over-approved`); sync sạch thì lead gọi kiểm bằng ticket, đo thời gian |
| <a id="t-m7"></a>M7 | Plan fast không có lead, cách A (persona `doer`, `holds: plan`); làm thành plan riêng | workflow, persona, bảng quyền | chưa rõ | thay cho ý lead chạy fix-fast và persona `fixer` |
| <a id="t-m8"></a>M8 | Lead kiểm plan một lần khi nhận, không kiểm lại mỗi case (trung vị khoảng 86 giây mỗi lần); row `p-ayyx5yr4lw` | `workflow start --plan`, plan ghi trên `case.opened`, khoá `scope: plan`, digest bỏ trạng thái và bảng phase do cửa ghi, thừa hưởng theo plan và nội dung | đo trên lead thật | chưa rõ |
| <a id="t-checks"></a>CHECKS (không mã gốc) | Hướng "checks và moments" (`p-6ql7xbzfcl`), owner bảo đưa vào luôn ngày 26/12 | `project/check-moments` (`15e3771667`), chồng lên `land/batch-three` | chưa rõ | ngoài phạm vi: gộp release check vào coding verify, `release.checks` và CI, ngưỡng chọn test |
| <a id="t-ownerq"></a>OWNER-Q (không mã gốc) | Khoảng 18 câu hỏi đang chờ owner (26/12 09:37, đếm từ đầu phiên, chưa đếm lại); một số việc treo chỉ nằm trong file, chưa vào kho câu hỏi | kho câu hỏi (`fgos questions`) | chưa rõ | chưa rõ |
| <a id="t-m9"></a>M9 | Luật ghim plan và đòi bằng chứng cho plan rủi ro (RUL-WF-43/44) đọc đúng đường dẫn plan | engine | xem plan lớn rồi quyết có siết không | 84/93 lượt validate-plan không ghi plan; bảng rủi ro thiếu cột mức độ không được nhận ra |
| <a id="t-deepseek"></a>DS | Deepseek làm người viết ở fast lane | cấu hình | test thật, kiểm đúng model đã chạy | đề xuất, chờ owner; xem `analysis-261225-2335-cheap-model-fast-lane-trial.md` |

<a id="s-sandbox"></a>

## 3. Sandbox mặc định từ chối và quyền của agent

### 3.1 Hôm nay sai ở đâu

- Người làm thiếu quyền cho chính bước của mình và phải nhờ người khác. Ví dụ: ghi trạng thái ra file và backlog
  (`backlog checkpoint`) chỉ supervisor và Miu được chạy (trước land `56da2de5b5` ngày 28/12; nay shaper, planner, lead cũng chạy được sau release) (xem [mục 5](#s-close)); `fgos release run` chỉ nhận từ request
  socket của head (supervisor, secretary), nên phiên mở tay đã được owner cho quyền vẫn không chạy được.
- Có quyền mà vẫn bắt đi nhờ: luật `ready-plan-runs-unattended` bảo lead nhờ Miu mở row cho phần nợ, trong khi mọi head
  đã có quyền `backlog add`.
- Giới hạn sandbox là trở ngại lặp nhiều (sổ friction, tính đến 28/12): `reply-too-large` 54, `verb-timeout` 45,
  `session-list-reply-too-large` 14.
- Trong cage mạng mở, `~/.ssh` và `~/.config/gh` đọc được.
- Lead bị cage không được truyền `--verify` (xem mục 2.1); verify của unit chạy trên host, ngoài cage.
- M3: agent bị nhốt quyền vẫn có thể tự giả một lần bấm duyệt, kể cả duyệt land.

### 3.2 Trạng thái đích

Nguyên tắc 3 (mục 0.3): người làm chính có đủ quyền cho mọi bước của việc mình, không phải nhờ người khác, không có bước
ẩn. Thiết kế chi tiết của deny-by-default sau khi áp nguyên tắc này: chưa rõ.

### 3.3 Việc và chi tiết

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-t6"></a>T6 | Sửa luật bắt nhờ khi đã có quyền (mở row, và rà chỗ tương tự) | `core/instructions/` | không còn bước "nhờ" cho việc đã có quyền | chưa có row |
| <a id="t-t11"></a>T11 | Bớt giới hạn sandbox: trả lời phân trang, lệnh lâu trả vé | chưa rõ | hai loại friction `reply-too-large`, `verb-timeout` thôi tăng | rà row sẵn có trước khi mở mới |
| <a id="t-h1"></a>H1 | Che `~/.ssh` và `~/.config/gh` trong cage mạng mở (`p-jqecyf6na2`, `p-x4qeqdvfl5`) | cage | chưa rõ | kiểm việc push đi đường nào trước; owner 25/12 23:5x: chỉ kiểm, chưa đổi |
| <a id="t-h2"></a>H2 | Verb chưa có dòng quyền đang thành câu hỏi cho owner | bảng quyền | chưa rõ | nên chạy trong cage hoặc từ chối kèm lý do, chỉ `ask` cho việc không đảo được |
| <a id="t-h3"></a>H3 | Verify chạy code của nhánh (test, build script) ngoài cage | - | chưa rõ | đã đúng từ trước với `cargo test`; ghi nhận, chưa có phương án |
| <a id="t-hidelogins"></a>HIDE (không mã gốc) | Che kho đăng nhập CLI khỏi worker và head bị nhốt | nhánh `safety/hide-logins`, `d048557e50`; kèm sửa fixture test (socket herdr giả phải nằm trong thư mục riêng) | thử thật | owner duyệt `q-4n5e7uxtby` |
| <a id="t-reldoor"></a>RELDOOR (không mã gốc) | Cho owner một cửa chạy release từ phiên mở tay, hoặc thư yêu cầu release đánh thức được người chạy | chưa rõ | chưa rõ | liên quan M2 |

Việc quyền liên quan ở mảng khác: [T5](#t-t5) (quyền `backlog checkpoint` cho head), [FAST-quyền](#t-leadwrite),
[M3](#t-m3), [X1 đến X5](#s-brief).

<a id="s-watch"></a>

## 4. Watcher, keeper, supervisor

Ba thành phần này điều phối, phát hiện, gỡ kẹt và đẩy agent; chúng không can thiệp vào quy trình chi tiết của agent.

### 4.1 Hôm nay sai ở đâu, có bằng chứng

Sứ mệnh của supervisor. Thiết kế chốt 18/11 (`shaping-261118-1045-supervisor-owner-questions.md`): thay người ngồi canh
và điều phối kế hoạch, năm việc: nhận plan vào chạy, khởi động lead, xử lý lead chết hoặc kẹt, đóng plan, mở planner.
Cứu hộ chỉ là một trong năm. Ngày 24/11 mở rộng thành trông mọi agent không có lead. Hiện code và keeper đã nhận việc
1, 2, 5; supervisor còn giữ việc 3 và một nửa việc 4. Gọi nó là "agent cứu hộ" là định nghĩa mới, hợp lý, chưa được
viết thành thiết kế (câu "ý định ban đầu là cứu hộ" trong `p-zhrxtog5j2` cần sửa theo đây).

Chồng vai: keeper (đóng sự kiện, khởi động lead, planner), Miu (mọi quyền của supervisor, chủ ý dự phòng), lead
(`widen`, `parked`), coach (tự chấm lần đánh thức), phiên `lead:SUPERVISOR` (làm tay phần cứu hộ).

Tài liệu tự mâu thuẫn: persona supervisor nói nó khởi động lead; skill ghi "không bao giờ start a plan's lead"; tài
liệu kèm bảo nó khởi động lại lead đã chết.

Có quyền mà vẫn bắt đi nhờ: luật `ready-plan-runs-unattended` bảo lead nhờ Miu mở row cho phần nợ, trong khi mọi head
đã có quyền `backlog add`.

**Lead nằm chờ mà không ai được đánh thức (đo 2026-12-25).**

Không ai được đánh thức vì: `lifts:` chỉ là chữ, không có event "điều kiện gỡ đã thoả" trong
`core/watcher/definitions/`; phase `parked` bị bỏ qua khi kiểm lead đứng yên (`watcher.rs:540`, `sources.rs:55`); hàng
đợi supervisor còn khoảng 139 event chưa xử. Sửa: một định nghĩa phát hiện "điều kiện gỡ đã thoả" (câu hỏi đã trả
lời, plan hoặc row đã `done`).

Đang chờ lúc đo: `261223-2330` (main vượt ba lần, chờ `q-frwbb3kw7i`), `261224-0738` (xếp sau 2330); trên fg-server
`q-g37sbnq2g7`, `q-cgjykctmht`.

**Các ghi nhận khác.** Supervisor thức vô ích 919 trên 1150 wake (xem đính chính ở [phụ lục B](analysis-261225-0824-lead-workflow-design-review-history.md): đó là verdict theo sự kiện,
không phải theo wake). Ngày 26/12, một phiên supervisor (13:32 đến 14:24) phần lớn làm việc máy làm được; thiết kế Miu +
supervisor rối, supervisor bận cả ngày. Bảng sự kiện → keeper: `research-261226-1455-keeper-event-action-map.md` (7 ngày:
supervisor tự ghi chỉ 21% lần được xét là cần làm). Đối chiếu discussion `ds-2codhmcri4` với code: [phụ lục B.3](analysis-261225-0824-lead-workflow-design-review-history.md#h-t9).

### 4.2 Trạng thái đích

Nguyên tắc 1 và 4 (mục 0.3): quyết bước tiếp theo là gì và ai làm là quy trình, nằm trong prose; code chỉ cung cấp công cụ.
Gọi supervisor là "agent cứu hộ" là định nghĩa mới, hợp lý, chưa được viết thành thiết kế. "Nhắc mấy lần rồi đưa lên
supervisor" là quy trình, nên viết trong prose; code chỉ cung cấp lệnh gõ vào phiên và kiểm phiên có rảnh không. Thiết kế
đầy đủ là việc T9, chưa có.

Bảng quyền của thảo luận `ds-2codhmcri4` khuyên không cấp thêm `checkpoint` cho lead. Nguyên tắc chốt 28/12 và việc T5
ngược lại, nên dòng đó phải sửa.

### 4.3 Việc và chi tiết

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-t8"></a>T8 | Gỡ mâu thuẫn về khởi động lead: persona nói supervisor khởi động lead, skill ghi "không bao giờ start a plan's lead", tài liệu kèm bảo nó khởi động lại lead đã chết; sửa cả câu "ý định ban đầu là cứu hộ" trong `p-zhrxtog5j2` | persona supervisor, skill `fgos-supervisor`, tài liệu kèm | ba tài liệu nói cùng một điều | row `p-zhrxtog5j2` |
| <a id="t-t9"></a>T9 | Xem lại toàn bộ giám sát; phần keeper đang quyết bước tiếp theo thì xét đưa ra prose | discussion `ds-2codhmcri4` (chưa commit) | thiết kế được anh duyệt | row `p-zhrxtog5j2`; đề nghị mở shaper |
| <a id="t-schedcfg"></a>SCHED-CFG (`p-pqeesr7ufk`) | `PLAN_CAP = 2` (trần planner và lead mỗi máy, đã trên main); trên nhánh allocator: plan fast đi trước, hai loại việc vượt giới hạn hàng đợi, `PLACE_REQUEST_SECS = 1800`. Phần chặn hai máy làm trùng ở lại code | `packages/supervision/rust/src/standing_order_source.rs`, `allocator/` | số và thứ tự owner chỉnh đọc từ config, mặc định như hôm nay | làm sau khi plan allocator land; chưa kiểm "chính sách mặc định" đã thay được bằng config chưa |
| <a id="t-t10"></a>T10 | Đặt `watcher.notifyTo` | cấu hình | tin chỉ để biết thôi vào hàng đợi supervisor; cảnh báo supervisor kẹt tới được ai đó | chờ anh chọn người nhận (đề xuất Miu) |
| <a id="t-t12"></a>T12 | Thư gửi `lead:SUPERVISOR` không tới: báo có thư mà đọc ra rỗng | chưa rõ | tìm ra nguyên nhân | friction `mailbox-wake-typed-inbox-empty` |
| <a id="t-c1"></a>C1 | Phase bị park rồi nằm chờ: lập danh sách từng lần park với nguyên nhân, kiểm lỗi còn sống, lỗi đang chặn phase được sửa trước và có người gỡ có tên, park có hạn và tự đánh thức đúng người; định nghĩa phát hiện "điều kiện gỡ đã thoả"; phase `parked` không bị bỏ qua; xử hàng đợi supervisor | `core/watcher/definitions/`, `watcher.rs:540`, `sources.rs:55` | không còn lần chờ quá 2 giờ mà không ai biết mình phải gỡ | đề xuất: cửa ghi buộc `lifts` trỏ tới mã câu hỏi, plan hoặc row, từ chối chữ tự do (chiếm khoảng 1732/1966 giờ-phase) |
| <a id="t-c5"></a>C5 | Supervisor thức vô ích: theo dõi, khởi động lại, xếp lượt là việc của chương trình; lệnh đọc hoặc bị từ chối không đánh thức; model chỉ được gọi khi cần phán đoán | watcher, keeper | chưa rõ | xem nguyên tắc 1 về quy trình trong code |
| <a id="t-m1"></a>M1 | Hook ghi câu trả lời (`p-cyozl74xji`, `912a27c883`) và giữ thảo luận khi xoay phiên (`p-jdgpyuidop`, `b05a79f0fa`) | keeper, hook | thử một lần hoãn xoay thật; đóng hai row | release `1e3fa5dc1e` |
| <a id="t-m2"></a>M2 | Keeper chạy release theo yêu cầu (`p-ssgqqhpsah`, `p-p5bxw6kxfy`, `p-7ucuarysia`; plan `261226-1700-keeper-release-on-request`) | `supervisor raise --kind release-requested`; `940419752a` | một release chạy qua đường mới; đóng plan và row | owner duyệt `q-wsuvcqdeq6` |
| <a id="t-m3"></a>M3 | Bấm trả lời ngay tại phiên đang hỏi (`p-woywttax5c`, plan `261226-2245-click-in-asking-session`); thay `p-j4flc6ls6b` (chưa đóng) | máy chủ ghi hộ, `via hook:claude-forwarded` | thử thật (`p-gc4lxrcpm2`, hẹn 29/12); đóng row | phiên đang sống phải khởi động lại sau release; chưa có review độc lập; agent bị nhốt có thể giả click |
| <a id="t-m4"></a>M4 | Keeper tự đóng sự kiện thừa và "phiên không có kết quả" (`p-47pu2chrur`, plan `261226-2242-keeper-closes-noise`) | keeper | thử thật; lần đo 24 giờ; các nguyên nhân còn lại | chỉ ẩn phát hiện dọn dẹp khi `watcher.notifyTo` có người nhận (hiện chưa đặt); chưa có row cho việc thử; chưa có review độc lập |
| <a id="t-m5"></a>M5 | Keeper đánh thức người hỏi khi câu hỏi có trả lời, chăm lead (nhắc lead: `lead-turn-ended` vẫn thành việc của supervisor); bật lại phiên chết ngoài lead | keeper | chưa rõ | xem 4.2 về quy trình trong prose |
| <a id="t-m6"></a>M6 | Thiết kế lại Miu và supervisor (gồm `asc/ambient`, X4) | chưa rõ | chưa rõ | ambient gác |
| <a id="t-m10"></a>M10 | Giới hạn số planner (chặn cả đường thảo luận đã chốt; `planner-ds-oeexio66vo` vẫn tự mở) | keeper, cấu hình | chưa rõ | đề xuất |
| <a id="t-m4b"></a>ROT (không mã gốc) | Release không xoay phiên (thứ tự 3 của `ds-2codhmcri4`) | `rule_release_rotations` | chưa rõ | hiện trừ lead có mọi plan đã `parked`; xoay không còn cắt cuộc nói chuyện đang dở (`6188b37351`) |
| <a id="t-parked"></a>PARK (không mã gốc) | Lệnh ngưng của owner được nhớ (thứ tự 2 của `ds-2codhmcri4`, `3b2f9f249a`) | keeper | đóng row `p-qduhhgkhuq` | phase đặt `parked`, release không bật lại lead |

<a id="s-close"></a>

## 5. Chốt sổ, checkpoint và kết thúc việc

### 5.1 Hôm nay sai ở đâu, có bằng chứng

Chốt sổ kẹt dây chuyền (28/12). Head land nhánh và ghi trạng thái được. Ghi ra file và backlog (`backlog checkpoint`)
chỉ supervisor và Miu được chạy. Supervisor bị cắt ở 60 giây, gửi thư nhờ phiên `lead:SUPERVISOR`; phiên đó nhiều lần
thấy hộp thư rỗng. Không ai chốt (báo cáo `supervisor-261228-*`). Không có owner thì chuỗi dừng.

Cơ chế checkpoint sai ở năm chỗ (p-e5hfbk7yuj):

1. Nội dung một row mới chỉ là file chờ trên máy tạo ra nó, store không giữ; máy khác không ghi ra được.
2. Một lô chung: một mục hỏng chặn mọi head.
3. Giữ slot merge của main trong lúc duyệt lịch sử, nên mọi land phải đợi (p-tzxd6f6fde).
4. Đóng một row `done` đọc file plan của main checkout, nên phải đợi bản in.
5. Chỉ supervisor và Miu được chạy, lại bị cắt ở 60 giây (p-b2gs5epuy2; p-xyznocwbz2 là file dở do bị cắt).

**Tình hình kẹt ghi lúc 2026-12-28 11:30.** `fgos backlog checkpoint` chạy hàng chục phút và giữ slot merge của main
(`p-tzxd6f6fde`; liên quan `p-b2gs5epuy2`, `p-xyznocwbz2`), mô tả ở `handoff-261228-1120-slow-backlog-checkpoint.md`.
Frontmatter ba plan vẫn hiện `draft` và các row chưa đóng. Lỗi `unknown-source` do row `p-bxrrowpwra` đã được gỡ sau đó
(`ad27d4f68c`).

#### Kết thúc của shaper và planner hiện nay

| Bước | Ai làm được | Ghi ở đâu | Vấn đề | Sau khi sửa |
|---|---|---|---|---|
| Shaper: save, land nhánh thảo luận | shaper | `fgos-shaping` SKILL và `references/exits.md` | không | giữ |
| Shaper: ghi effort/risk lên row nguồn | shaper (`backlog set`) | `_shared/value-facts.md` | nằm ở file thứ ba | dẫn trong tài liệu kết thúc |
| Planner: land thư mục plan | planner (`land --paths`) | `fgos-coding-planning` | không | giữ |
| Planner: phản biện kế hoạch | agent con; không có thì nhờ supervisor | `fgos-coding-planning`, `-validating` | phải nhờ | planner luôn tự mở được người đọc |
| Hỏi owner Approve, ack | chính head | exits.md, planning | không | giữ |
| Đặt `settled` / `ready` | chính head, qua `backlog set` | exits.md, planning | `ready` đánh thức supervisor | cửa nhận plan là code, không cần phiên supervisor |
| Ghi trạng thái ra file, backlog | chỉ supervisor, Miu (`checkpoint`) | AGENTS.md "Writes to Main", "Work-item door" | nút kẹt chính | head tự chạy |
| `session finish` | chính head; kiểm trạng thái từ store | exits.md, planning, spec session-host | verb lạ hoặc không có plan thì nhờ supervisor | từ chối phải nêu được bước tự xử lý |
| Mở planner sau khi `settled` | keeper | supervision spec §1.2 | quy trình nằm trong code | xét trong T9 |
| Dọn worktree, build | host và keeper | AGENTS.md, spec session-host | không | giữ (công cụ) |

Quy trình "đóng một việc" đang nằm ở: `AGENTS.md` (nhiều luật), skill từng vai, tài liệu tham khảo của supervisor, bảng
quyền `head-permissions.v1.json`, code keeper.

### 5.2 Trạng thái đích

Nguyên tắc 2, 3 và 5 (mục 0.3). Mỗi vai có một tài liệu kết thúc đọc một chỗ là đủ, head tự chốt sổ, sự thật nằm ở store
và không ai phải chờ bản in.

### 5.3 Việc và chi tiết

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-t1"></a>T1 | Checkpoint thôi duyệt cả lịch sử | `fgos backlog checkpoint`; `handoff-261228-1120-slow-backlog-checkpoint.md` | xong dưới 60 giây, số tiến trình git có chặn | `p-tzxd6f6fde`, bên store |
| <a id="t-t2"></a>T2 | Nội dung row nằm trong store | store | máy khác ghi ra được row nó chưa từng thấy | `p-e5hfbk7yuj`, bên store |
| <a id="t-t3"></a>T3 | Mục hỏng không chặn mục khác; chỉ giữ slot merge lúc publish | checkpoint | mục sai được bỏ qua và nêu tên; land khác không đợi phần tính | `p-e5hfbk7yuj`; sau T1 |
| <a id="t-t4"></a>T4 | Đóng row dựa vào store, không đợi file plan | `backlog set done` | chạy ngay sau khi plan `done` | `p-e5hfbk7yuj` |
| <a id="t-t5"></a>T5 | Head tự chốt sổ: quyền `backlog checkpoint` cho shaper, planner, lead; thêm bước vào skill; lệnh lâu chạy kiểu vé | `head-permissions.v1.json`, skill | planner đóng việc trọn vẹn khi không có supervisor hay Miu | `p-e5hfbk7yuj`; sau T1 (chưa nhanh thì càng nhiều người kẹt) |
| <a id="t-t7"></a>T7 | Một tài liệu kết thúc cho mỗi vai: shaper, planner trước, rồi lead, worker | đầu vào: bảng ở 5.1 | đọc một chỗ đủ mọi bước | sau T5, T6; đã có bảng shaper, planner, chưa có lead, worker; chưa có row |
| <a id="t-c4"></a>C4 | Một việc bị kiểm và ghi sổ nhiều lần: planner rồi lead kiểm plan (lead chỉ kiểm lại khi main đổi đúng file plan nêu); test trong unit, cuối phase, sau mỗi wave, trước land, cổng cuối (chốt mỗi loại bằng chứng một chỗ); sổ sách (propose, mở case, xin mở rộng file, hỏi ticket, ghi trạng thái) để máy tự ghi khi lead chạy lệnh | chưa rõ | chưa rõ | A8 chỉ xử phần review; xem M8 |
| <a id="t-c7"></a>C7 | Commit sổ sách làm main bận (284 trên 405 lần land là plan và backlog, số này không dựng lại được; khoảng hai phần ba commit 7 ngày không phải code) | chưa rõ | chưa rõ | P1 (bỏ bắt land dòng `Parked:`) làm sau nhóm tốc độ |
| <a id="t-p"></a>P1, P3 | P1: bỏ bắt land dòng `Parked:`; P3: fast lane một lượt review (`analysis-261225-1335-process-overhead-proposals.md`) | chưa rõ | chưa rõ | anh chốt 25/12 13:49; P2 chờ xác nhận discovery còn chạy đều; P4 bỏ |
| <a id="t-close"></a>ĐÓNG (không mã gốc) | Đóng các plan và row của việc đã giao: `p-cyozl74xji`, `p-jdgpyuidop`, `p-ssgqqhpsah`, `p-p5bxw6kxfy`, `p-7ucuarysia`, `p-ayyx5yr4lw`, `p-woywttax5c`, `p-4rx4bdlmka` | `fgos backlog` | row đóng, plan `done` | vướng checkpoint (T1) |
| <a id="t-dirty"></a>DIRTY (không mã gốc) | `plans/261226-1648-fast-p-elpp5kv3nx/plan.md` đang sửa dở trong main checkout, chưa đụng | main checkout | land hoặc khôi phục | chưa rõ |

<a id="s-gate"></a>

## 6. Cổng kiểm, release, tốc độ và dọn dẹp

### 6.1 Hôm nay sai ở đâu, có bằng chứng

Khối giờ lớn nhất đo ngày 2026-12-25 (chi tiết ở [phụ lục B.1](analysis-261225-0824-lead-workflow-design-review-history.md#h-do)): lead nằm chờ 148 giờ-lead (24 khoảng hơn 2 giờ,
19 giờ là chủ ý); `fgos release check` 50 giờ (42 lần, trung vị 57 phút, lâu nhất 250); unit không đạt 46 đến 54 giờ.
`fgos land` **không** phải điểm nghẽn. Mốc so: chờ ghế khoảng 20 giờ/42 lần (suy ra), unit verify đạt 5/51. Release từ
tối 25 tới 26/12 16:45: 15 lần, khoảng 8,7 giờ, 8 lần thành công và 7 lần hỏng.

### 6.2 Trạng thái đích

Một lệnh trước land (`fgos coding verify`, so với điểm rẽ nhánh, `--moment` mặc định land; D-ADR0104); kiểm lúc release
giữ nguyên. Không xanh rỗng. "Đỏ mới" giả gần bằng 0 và trung vị giảm rõ.

### 6.3 Việc và chi tiết

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-c2"></a>C2 | `release check`: nêu tên và sửa test chập chờn, chạy lại riêng test đỏ, giao chủ cho đỏ sẵn trên trunk, đo phần chờ ghế, chỉ sau đó mới xét tăng ghế | xem R1 đến R6 | "đỏ mới" giả gần bằng 0, trung vị giảm rõ | chưa rõ |
| <a id="t-landverify"></a>LAND-VERIFY | Verify trước land nhanh và không chạy lại cả bộ khi main đổi (`p-ly3lpnt4xk`). Theo thứ tự: bật `verify.tests.rust.run`, `results: junit`, `report` (nextest, không sửa code) và đo trước sau; chỉ chạy lại phần bị ảnh hưởng; sửa test chập chờn | `.fgos/config.yaml`; `handoff-261228-1310-faster-pre-land-verify.md` (trên main) | xong trong vài phút | bên store, sau T1; chạy song song có thể lộ test dùng chung trạng thái, tốn thêm bộ nhớ |
| <a id="t-r1"></a>R1 | Chỉ chạy lại test đỏ ở điểm rẽ nhánh (lợi ước 6 đến 7 giờ, thêm khoảng 4 giờ hàng đợi) | `session-host/rust/src/release.rs:1212-1300`, `domains/coding/rust/src/test/` | chưa rõ | chưa rõ |
| <a id="t-r2"></a>R2 | Test rust đỏ được thử lại một mình, qua thì ghi là flaky (5 đến 10 giờ, suy ra) | `test/run.rs` | chưa rõ | đổi điều cổng chứng nhận; anh chốt có |
| <a id="t-r3"></a>R3 | Sửa test chập chờn (`two_adds`, `p-ln6kvsltgm`), lỗ tiến trình còn sót, giao chủ cho đỏ trunk (vài giờ) | nhánh `speed/tests` | chưa rõ | chưa rõ |
| <a id="t-r4"></a>R4 | Rút ngắn pha rust (`worktree.rs` 139 giây; tới 5 giờ, chưa đo) | nhánh `speed/tests` | chưa rõ | chưa rõ |
| <a id="t-r5"></a>R5 | Lỗi đúng sai: đỏ không nêu tên test vẫn được trả `noNewRed: true` | `release.rs:1281` | chưa rõ | chưa rõ |
| <a id="t-r6"></a>R6 | Ghế gate theo thứ tự đến (`p-2luzfkxkgd`; chống chờ 220 phút) | `head_request.rs:3104-3200` | chưa rõ | chưa thêm ghế |
| <a id="t-c3"></a>C3 | Unit không đạt: phân loại 114 ticket còn lại (lỗi chạy, verify đỏ, từ chối policy, đĩa thấp), xác minh "unit verify 5/51" đo gì. Sửa nhỏ ứng viên, kiểm còn xảy ra không rồi mới làm: "không có gì phải sửa" không tính là thất bại; vòng 2 nhận đủ finding và tên test đỏ (20 trên 40 brief vòng 2 trống finding); seat có thư mục build và `/var/tmp` riêng ghi được; `fgos coding test run` trong cage không ghi được file khoá; lead tự chạy `cargo test --workspace` trong cage đỏ 67 test y như main nên `child-verified` không đạt được | chưa rõ | mọi lượt không đạt được phân loại, biết loại tốn nhiều giờ nhất và đã sửa | chưa rõ |
| <a id="t-u1"></a>U1a, U1b | Verify đỏ (46 lượt, 19 giờ). U1a: giữ tên test đỏ và ghi vào `unit-summary.json`. U1b: chỉ chạy test bị ảnh hưởng (A1) | `unit_run/verify.rs` (chỉ giữ 20 dòng cuối) | chưa rõ | nghi thư mục build chung giữa worktree (chưa chứng minh) |
| <a id="t-u2"></a>U2 | Producer báo `blocked` (7 giờ), phần lớn thiếu quyền hoặc ngoài phạm vi ghi | brief | chưa rõ | brief đừng giao việc chỉ host làm được |
| <a id="t-u3"></a>U3 | Hết quota OpenAI bị ghi là "không báo cáo" (7 giờ) | `agent-protocol/rust/src/direct/mod.rs:199` (nhãn `codex error`) | chưa rõ | chưa rõ |
| <a id="t-u4"></a>U4 | Timeout (8 giờ), phần lớn ngày 18/12 | chưa rõ | chưa rõ | để theo dõi |
| <a id="t-u5"></a>U5 | Không có gì phải sửa bị tính là hỏng (1,4 đến 3 giờ) | `settlement/evidence.rs:285` | tính merge `--sync` là bằng chứng | chưa rõ |
| <a id="t-u6"></a>U6 | Mã lỗi ticket đánh lừa | `head_ticket.rs` | lấy lý do của ghế đầu tiên không đạt | chưa rõ |
| <a id="t-propose"></a>PROPOSE (không mã gốc) | Cửa `workflow propose` hỏng (bị cắt 60 giây, trả lời quá lớn, test scan, thiếu lệnh cổng; 64 giờ): hạn riêng cho propose (`p-nozjvg2be3`); `supervisor plans` và `questions` mặc định chỉ việc đang mở (`p-3zmm5jihmg`, `p-sjjghrvsnu`); `p-l7tqnmzss3` đã sửa, đóng sau một lần chạy thật | `VERB_TIMEOUT` ở `run-supervisor/rust/src/head_request.rs:44`, `session-host/rust/src/forwarder.rs:581` | chưa rõ | chưa rõ |
| <a id="t-sw"></a>SKIPWT (không mã gốc) | `--sync` bị chặn vì file skip-worktree (11,5 giờ), `p-e3arjew7jh` | chưa rõ | chưa rõ | chưa kiểm |
| <a id="t-unitm"></a>ĐO-unitVerify | Đo tác dụng `unitVerify`: khai `verify` cho `code:test` và `docs:write`; đo lại so với mốc 57 phút, 20 giờ/42 lượt, 5/51. `6e95c4e882` đã áp `unitVerify` và `verify` cho `code:test`, `code:refactor`, `coding:implement`, `fgos-coding-implement` | `.fgos/config.yaml` | có số đo sau vài plan chạy | `docs:write`: chưa rõ |
| <a id="t-zero"></a>ZERO | Chạy 0 test chưa bị coi là đỏ (xem D1) | `coding verify` | 0 test là đỏ | chưa rõ |
| <a id="t-debug"></a>VERIFY-KHAI | `code:debug` chưa khai verify (không khai thành capability, 16 lượt dùng trong 3 ngày); `execute` là chung, không phải code; `verify.moments.land` không chạy check/clippy/build | `.fgos/config.yaml` | chưa rõ | chưa rõ |
| <a id="t-relmoment"></a>REL-MOMENT | Release có dùng moment `release` hay không | release | owner quyết | chưa quyết |
| <a id="t-tmp"></a>TMP | Test để lại rác làm cạn inode `/tmp` (tmpfs 1 triệu inode, còn 94; sau dọn còn khoảng 11.000 mục `fgos-*`): sửa test tự dọn (nhiều nhất `fgos-gt-gate`, `fgos-doctor-supervisor`, `fgos-transport-round`, `fgos-head-req`), cổng kiểm báo đỏ hạ tầng khi hết inode | test, cổng kiểm | chưa rõ | làm trên `speed/tests` |
| <a id="t-disk"></a>DISK | Đo đĩa theo từng ổ, khai thư mục build trong convention (`p-4rx4bdlmka`, plan `261227-1520-disk-floor-per-filesystem` ghi `done`) | convention | thử trên hai ổ thật; đóng row | chưa có review độc lập |
| <a id="t-clean"></a>DỌN | Thư mục build agent tự tạo ngoài chỗ đã khai chưa được dọn tự động. Dọn tay còn lại: worktree `keeper-closes-noise` (công cụ từ chối vì có repo lồng bị ignore), `/home/vantt/fgos-build/disk-floor-per-filesystem` (40 GB, cargo từ chối), các worktree `verify-base-*` | host | đã dọn | chưa rõ |
| <a id="t-wrongwt"></a>WB-WT | Worktree của unit đang chờ trả lời "đề sai" bị xoá thì việc kẹt | keeper, host | chưa rõ | chưa rõ |
| <a id="t-conv"></a>CONV | Convention: `p-aq3eeqr7wp`; bằng chứng `research-261227-1449-convention-data-audit.md` | chưa rõ | chưa rõ | chưa rõ |
| <a id="t-i"></a>I1 đến I5 | I1: truy vấn đo thời gian land hỏng (friction `observe-definition-undeclared-attr`). I2: `fgos events export` bị kill, chưa rõ nguyên nhân. I3: plan trỏ tới dòng backlog chưa lên main thì mọi checkpoint bị từ chối (`p-xq3shspjlt`), lần đó tự hết nhờ checkpoint `1e6966f782`. I4: đo chất lượng từng model trước khi giao model rẻ (Deepseek 85/375, Gemini 265/601, lẫn lỗi hạ tầng và hết quota); đo Gemini sau 2026-12-29, phải dựng lại bộ đề. I5: việc lead chọn người làm, row `p-56oslt7ejt` | chưa rõ | chưa rõ | chưa rõ |

<a id="s-brief"></a>

## 7. Lời giao worker và chỉ dẫn

### 7.1 Hôm nay sai ở đâu

Doctrine của worker nằm ngoài engine chưa trọn (câu viết cứng trong `assignment/builder.rs`); worker tự nạp nguồn ngoài
dự án (`analysis-261225-1214-worker-ambient-instructions.md`); phát hiện hay của lead chưa có chỗ ghi tới được coach
(`friction record` chỉ có loại trở ngại bug, instability, missing, awkward, doc; coach đọc friction, observe, câu trả lời
của owner và một số transcript; `fgos-coding-knowledge` chỉ chạy ở bước retrospective và không nhận báo cáo đóng plan).

### 7.2 Trạng thái đích

**Toàn bộ lời giao worker đi qua ASC** (anh chốt 2026-12-25): một cửa ASC cho mọi lời giao; luật worker của fgOS đi theo
**bộ luật lõi đã biên dịch trong release**, ASC ghép với bộ của dự án (phương án A). Engine nói tình huống và tên được gọi,
không nắm doctrine; engine không đưa rule vào code, chỉ chép, và giữ việc tất định. Khuôn có sẵn: `contractTemplate` dựng
lời giao từ mẫu ngoài code. Để sau: ACE lập mục lục task-spec, persona, skill; thêm dữ kiện `lượt thứ mấy` và `loại ghế`
(chưa chốt).

**Worker chỉ nạp thứ của fgOS** (anh chốt 2026-12-25: A):

**Anh chốt 2026-12-25: A** — đảo nửa sau của D10 (`ds-2la64d7syu`): không sửa file thư mục cha, nhưng agent do fgOS mở
không nạp nó. Phiên mở tay giữ nguyên. Thứ tự bắt buộc:

| # | Việc |
|---|---|
| X1 | Đường worker gọi `compose` của ASC (spec nói có, code không) |
| X2 | `instruction-readers.v1` khai cách tắt từng nguồn; ASC trả phần loại trừ, launcher chỉ áp dụng |
| X3 | Đo thật `claudeMdExcludes` cho thư mục cha trước khi tin |
| X4 | Tắt connector và skill của tài khoản claude.ai ở worker và head |
| X5 | Đo omp, codex, agy thực nạp gì; kiểm worker có đọc được login ở `~/.claude`, `~/.codex`, `~/.pi/accounts` |

**Nguyên tắc anh chốt 2026-12-25 12:3x:** thứ gì CLI tự nạp thì **chặn và học** (ACE giữ, dán nhãn; ASC đưa mảnh
liên quan); skill, agent của hệ khác thì **porting** vào fgOS, không nạp nguyên. Còn mở để bàn: cỡ mảnh (cắt theo mục
thay vì cả file; 8 mảnh AgentKit hiện không có điều kiện `when:`), chọn theo khoá cứng trước hay theo ngữ nghĩa.

**Nguyên tắc anh chốt 2026-12-25 12:46: fgOS giữ tay lái, đồ của dự án là đồ nghề.** (Thay câu "skill, agent của hệ
khác thì porting" ở đoạn trên.) Phép thử cho một skill: nó có quyết việc đi tiếp thế nào không?

| Loại | Ví dụ | Xử lý |
|---|---|---|
| Điều hành công việc (lập plan, gọi bước kế, tự review, tự ship) | `ak:cook`, `ak:plan`, `ak:ship` | tách: fgOS làm chủ, cái hay thì porting |
| Công cụ (làm ra một thứ rồi trả về) | diagram, media, PDF, deploy | dùng chung |
| Kiến thức nghề (framework, công nghệ) | Shopify, React, database | dùng chung, như skill tay nghề dưới workflow của fgOS |

Skill dùng chung là đồ của dự án: dự án khai skill nào được dùng, ASC đưa một dòng chỉ đường cho đúng việc, luật riêng
kèm theo skill mà chọi thì luật fgOS thắng. Skill nửa công cụ nửa quy trình xếp vào điều hành (đề xuất của em).
Skill không được dự án khai và nguồn ngoài dự án thì chặn.

Còn chờ anh: cỡ mảnh chỉ dẫn, khoá `when:` mới cho engine.

### 7.3 Việc và chi tiết

| Mã | Phạm vi | File, chỗ sửa | Xong khi | Ràng buộc |
|---|---|---|---|---|
| <a id="t-k1"></a>K1 | Đơn vị chỉ dẫn cho worker: tự quyết gì, trả lên gì, khi nào nói đề sai | cơ chế instruction units có sẵn (`core/instructions`, `domains/<d>/instructions`, `.fgos/instructions`) | chưa rõ | không thêm loại file mới; chưa kiểm cơ chế ghép có hỗ trợ người nhận là worker |
| <a id="t-k2"></a>K2 | Engine chỉ tìm, chép vào lời giao, kiểm dạng kết quả, rẽ đường theo trường | engine | chưa rõ | chưa rõ |
| <a id="t-k3"></a>K3 | Trường "đề sai" trong kết quả: dừng mảnh, đưa lên lead, không tính là hỏng; lead phải trả lời (`worker/wrong-brief`) | engine | thử với agent thật | release `ff60688783` |
| <a id="t-k4"></a>K4 | Chuyển câu viết cứng (không commit, `needsWrites`, không gọi verb vòng đời) ra file, xoá bản trong code | `assignment/builder.rs` | chưa rõ | nhánh `asc/worker-brief`, tách commit trộn code và luật |
| <a id="t-k5"></a>K5 | Persona ghi rõ tự quyết gì, trả lên gì | persona | chưa rõ | chưa rõ |
| <a id="t-x1"></a>X1 | Đường worker gọi `compose` của ASC (spec nói có, code không); toàn bộ lời giao qua ASC | `asc/worker-brief` (`d8f4d458f5`) | khởi động worker thật | lúc làm xong trên nhánh: 3 test ASC đỏ (có vẻ có sẵn) |
| <a id="t-x2"></a>X2 | `instruction-readers.v1` khai cách tắt từng nguồn; ASC trả phần loại trừ, launcher chỉ áp dụng | `asc/ambient` | chưa rõ | không sửa file thư mục cha; phiên mở tay giữ nguyên (đảo nửa sau của D10, `ds-2la64d7syu`) |
| <a id="t-x3"></a>X3 | Đo thật `claudeMdExcludes` cho thư mục cha trước khi tin | `asc/ambient` | có số đo | chưa rõ |
| <a id="t-x4"></a>X4 | Tắt connector và skill của tài khoản claude.ai ở worker và head | `asc/ambient` | chưa rõ | phải hỏi owner: giữ Gmail, Drive, meetings cho Miu không; owner 26/12 sẽ nhờ Miu tra Drive/lịch nên gác |
| <a id="t-x5"></a>X5 | Đo omp, codex, agy thực nạp gì; kiểm worker đọc được login ở `~/.claude`, `~/.codex`, `~/.pi/accounts` | - | có số đo | chưa rõ |
| <a id="t-n"></a>N1 đến N5 | Đổi `friction` thành `lesson`, một verb. N1: verb, contract, code, skill, instruction, test đổi, xoá tên cũ, không alias. N2: `--kind` thêm một giá trị cho điều hay (đề xuất `practice`). N3: bản ghi đã lưu (`fgos.friction.*`, hơn 2.800 dòng) không sửa, đọc nhận cả hai tên, `frictions` trong result claim của run đang dở vẫn nhận. N4: coach tách điều hay khỏi trở ngại khi xếp hạng. N5: mục "Coach while you lead" của `fgos-leading` ghi rõ cách ghi | verb `friction`, `fgos-leading` (`87554f5a4b`) | chưa rõ | anh chốt 2026-12-25 |

---

Phụ lục (lịch sử, ảnh chụp trạng thái cũ, quyết định, số đo, bảng nguyên văn) ở [file lịch sử](analysis-261225-0824-lead-workflow-design-review-history.md).

<a id="t-obs-261228"></a>

## Quan sát plan thử, tối 2026-12-28

**Đường fast, plan `261228-2217-fast-p-54h4x7m6pv` (`p-54h4x7m6pv`): xong, land `20dcb281f8`.** Khoảng 1 giờ 40 phút từ
lúc bật lead tới lúc đóng.

- Lead tự làm trọn, một model khác (gpt-6.1-sol) review không có lỗi chặn. Sửa cả lớp lỗi: help của mọi lệnh con.
- Một lượt verify hỏng 43 phút vì `p-dhkx4z27le`.
- Còn sót: `--stream` chưa có mô tả và chưa có row; một test hook câu hỏi đỏ vì đường dẫn socket quá dài, chưa ghi vào
  `p-hhhbys4pzz`; hai nhánh local đã land còn lại, chờ keeper dọn.
- Lead chạy Opus 5.6 trong khi `fix-fast` khai bước viết code `rigor: low`. Chưa kiểm đó có đúng thiết kế không.

**Shaper `ds-67wbywrx4h`:** 10 vòng trong khoảng 75 phút, phạm vi nở từ một việc thành bốn, đều do owner chốt. Planner
tự mở sau khi discussion `settled`.

**Bật tay (HAND-START):**

- `supervisor fast-lane` tạo plan nhưng giữ vì hết chỗ lead; phải claim, đặt `running`, rồi `session start`.
- Bị từ chối `deviation-why-required` (nhảy thứ tự mà không nêu lý do) và `grant-invalid` (tên lead phải là tiền tố
  của thư mục plan).
- Shaper không mở được khi chưa có thư mục discussion (`discussion-not-found`), trong khi skill secretary dặn bật
  shaper rồi mới gửi mã row. Không thấy lệnh cấp mã discussion.

**Khác:** hook cảnh báo "Agent behavior linter" của máy owner chạy cả trong phiên head, chèn sau mỗi lượt; chưa đo ảnh
hưởng. `fgos-coding-shaping` trỏ tới mục "split-list" của `fgos-coding-planning` mà tìm nhanh không thấy.

**Đường fast, plan `261229-0005-fast-p-dhkx4z27le`: xong, land `619fa58e62`, khoảng 22 phút** (verify trước land 8 phút 24 giây).
Review bằng model khác bắt được một lỗ chặn thật (thư mục lồng cũng được miễn kiểm), lead sửa rồi mới land. Vướng gặp
phải: plan được đặt `done` trước khi xác nhận land (đọc nhầm ref local cũ); `fgos plan-branch-push` từ chối vì tưởng
nhánh là main; rào chặn xoá không cho dọn clone nháp; một hook hai lần chặn lệnh chỉ nhắc chữ `.git`.


Phase 04 của plan `261228-2356` bị timeout (29/12, 00:15 tới 00:50): seat producer bị `SIGTERM` đúng giới hạn
`runner.timeoutMs` 35 phút; lượt chạy lại xong trong 14 phút trên phần việc còn lại trong worktree. Trong 33,5 phút của lượt
đầu, khoảng 22 phút là lệnh build và test: `cargo test -p fgos` không link được vì seat không có `ORT_LIB_LOCATION`
(`scripts/ort-static.mjs` đặt biến này cho `run-tests.mjs` và CI), seat tự mò cách vá bằng rustflags và build vào target
riêng `/tmp/p04-target` (build nguội), trên máy tải khoảng 30. Nên sửa môi trường của seat trước khi nới giờ. Chưa có row.

`/tmp` đầy (29/12, 01:12 tới 06:50): 14 GB là 17 thư mục `/tmp/mb-*` của test hộp thư bị cắt giữa chừng; đã xoá, còn 5,2 GB. Plan `261228-2356` phải dừng chờ trong khoảng đó. Ghi trong `p-54ilseqmjr`.

## Danh sách vấn đề phát hiện khi quan sát (28 và 29/12)

Chặn hoặc làm đứng việc:

1. Một lượt chạy bị chặn, mở lại thì `seat-continuity-unavailable`: model chỗ ngồi giữ không còn (hai lượt ngày 29/12). Nguyên nhân chưa rõ. Row `p-ucomzh3ugx`.
2. Phiên bị giới hạn không gửi được `fgos run --resume --reason`, phải nhờ owner dán lệnh (`p-uakc3mczcz`).
3. Người chạy lệnh giúp xong không có gì báo lại lead; lead ngồi chờ tiếp. Row `p-izxxegvpuq`.
4. `/tmp` hết hạn mức 01:12 tới 06:50, không báo trước, lỗi che mất nguyên nhân (`p-54ilseqmjr`; 14 GB là rác test hộp thư, test không dọn phần sót của lượt đã chết).
5. Thư gửi `lead:SUPERVISOR` nằm chưa đọc nhiều giờ. Chưa có row.

Verify và môi trường seat:

6. Máy không kham nổi nhiều plan cùng verify: tải 30 tới 35, một lượt chờ 48 phút.
7. Verify phase 1 đỏ nhầm sau 54 phút (ticket `c-34227-1798508642751`): target Cargo release dùng chung giữ crate của nhánh phase 2; không test nào của phase 1 chạy. Đã kiểm trên log. Row `p-7uqio5zlge`, seat có cùng lỗi ở `p-7eksvudkbk`.
8. Seat thiếu `ORT_LIB_LOCATION`, mò cách vá rồi bị cắt ở 35 phút. Chưa có row.
9. Worktree do phiên head tạo: test instruction projection đỏ (`p-dhkx4z27le`, đã sửa); `build:skills` còn hỏng (`p-vgwtkzgdbn`).
10. Một test hook câu hỏi đỏ vì đường dẫn socket quá dài (`p-hhhbys4pzz`, chưa ghi test này vào row).

Cửa, giấy tờ và đề bài:

11. Bật tay lead, shaper, fast-lane bị từ chối bốn kiểu; skill secretary dặn sai thứ tự mở shaper; không thấy lệnh cấp mã discussion. Chưa có row.
12. Đề bài giao phản biện sai: nhầm commit, trỏ file không track nên worktree không có. Chưa có row.
13. Dòng backlog do agent tạo ghi `area` mà đường fast không nhận; `backlog set` không sửa được `area`. Chưa có row.
14. Từ vựng workflow viết tay, không gì buộc khớp bộ kiểm (`p-ebe6voxj72`).
15. `fgos events export --stream` chưa có mô tả. Chưa có row.

Thói quen của agent:

16. Lead đặt plan `done` trước khi xác nhận đã land.
17. `fgos plan-branch-push` từ chối vì tưởng nhánh là main; rào chặn xoá không cho dọn clone nháp; hook chặn lệnh chỉ nhắc chữ `.git` hay dấu in đậm; hook linter chèn sau mỗi lượt trong phiên head.
18. Phiên quan sát (chính tôi) chỉ nhìn đuôi màn hình ở vài thời điểm nên sót seat timeout, sót hai giờ không canh, và báo sai là lead không mở câu hỏi.

Observer theo yêu cầu: row `p-xtoff5w3za`, discussion `ds-avdi52hegu` (mở ngày 29/12, owner đã chốt chỉ chạy khi được gọi).

Đo verify (29/12 13:20, từ ticket từ 27/12): 19 lượt, 14,1 giờ, 11 đỏ; khoảng 5,4 giờ (38%) chỉ có ở lượt đỏ, nhiều khả năng là chạy lại ở điểm rẽ nhánh. Đỏ lặp lại: `alpha`/`beta` không phải test (`p-ytwruswjbk`), test click hỏng vì đường dẫn socket (`p-dsitfzygc6`, `p-hhhbys4pzz`), một test theo giờ. Cửa land không tốn (68 lần, 0,4 giờ). Release chưa đo. Số đo ghi ở `p-ly3lpnt4xk`.

Land queue: row `p-cafuievjnm`, discussion `ds-manamp7ukt` (mở ngày 29/12, làm sau khi hết đỏ giả và mỗi worktree có thư mục build riêng).
