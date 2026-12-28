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

- Đọc mục 0, rồi [bảng trạng thái](#s-status), rồi mục của mảng chứa việc mình nhận. Phụ lục chỉ đọc khi cần lịch sử,
  số đo hoặc lý do của một quyết định.
- **Trạng thái hiện hành chỉ nằm ở bảng mục 1.** Mọi chữ "đang làm", "chưa làm", "đã xong" trong phụ lục là ảnh chụp
  tại thời điểm ghi và không còn là trạng thái hiện hành.
- Người nhận một việc: đọc mục chi tiết của việc đó; khi nhận, khi xong hoặc khi kẹt thì sửa đúng dòng của mình ở bảng
  mục 1 (cột "Ai" và "Trạng thái", kèm ngày, commit hoặc row làm bằng chứng). Chi tiết mới ghi vào mục của mảng. Ghi chép
  theo thời gian ghi thêm vào cuối phụ lục A.
- Ô ghi "chưa rõ" nghĩa là nguồn không nói. Đừng tự điền; hãy kiểm trong code hoặc hỏi.
- "Đã release" chưa có nghĩa đã thử thật.
- Row `p-…` và trạng thái plan vẫn là dữ kiện trong store (`fgos backlog show <id>`); file này không thay store.

<a id="s-status"></a>

## 1. Bảng trạng thái và việc (nơi duy nhất ghi trạng thái hiện hành)

Trạng thái lấy từ ghi nhận mới nhất trong file (tới 2026-12-28); không việc nào được kiểm lại khi sắp xếp file.
Mảng: W = workflow engine, S = sandbox và quyền, K = watcher/keeper/supervisor, C = chốt sổ và checkpoint,
G = cổng kiểm, release, tốc độ, B = lời giao worker và chỉ dẫn. Cột "Mã" là link tới chi tiết.

### 1.1 Việc còn mở (kể cả việc đã giao code nhưng còn nợ)

| Mã | Việc | Mảng | Xong khi | Phụ thuộc | Ai | Trạng thái |
|---|---|---|---|---|---|---|
| [T1](#t-t1) | Checkpoint thôi duyệt cả lịch sử | C | dưới 60 giây, số tiến trình git có chặn | - | bên store (`p-tzxd6f6fde`) | anh đã giao (28/12) |
| [T2](#t-t2) | Nội dung row nằm trong store | C | máy khác ghi ra được row chưa từng thấy | - | bên store (`p-e5hfbk7yuj`) | chưa làm |
| [T3](#t-t3) | Mục hỏng không chặn mục khác; giữ slot merge chỉ lúc publish | C | mục sai được bỏ qua và nêu tên; land khác không đợi | T1 | `p-e5hfbk7yuj` | chưa làm |
| [T4](#t-t4) | Đóng row dựa vào store | C | `backlog set done` chạy ngay sau khi plan `done` | - | `p-e5hfbk7yuj` | chưa làm |
| [T5](#t-t5) | Head tự chốt sổ | C, S | planner đóng việc trọn vẹn không cần supervisor/Miu | T1 | `p-e5hfbk7yuj` | chưa làm |
| [T6](#t-t6) | Bỏ luật bắt nhờ khi đã có quyền | S | không còn bước "nhờ" cho việc đã có quyền | - | chưa rõ (chưa có row) | chưa làm |
| [T7](#t-t7) | Một tài liệu kết thúc cho mỗi vai | C | đọc một chỗ đủ mọi bước | T5, T6 | chưa rõ (chưa có row) | một phần: có bảng shaper, planner; chưa có lead, worker |
| [T8](#t-t8) | Gỡ mâu thuẫn persona và skill supervisor | K | ba tài liệu nói cùng một điều | - | `p-zhrxtog5j2` | chưa làm |
| [T9](#t-t9) | Xem lại toàn bộ giám sát | K | thiết kế được anh duyệt | - | `p-zhrxtog5j2`; đề nghị mở shaper | chưa làm |
| [T10](#t-t10) | Đặt `watcher.notifyTo` | K | tin chỉ để biết thôi vào hàng đợi supervisor; cảnh báo kẹt tới được ai đó | - | owner chọn người nhận | chờ anh |
| [T11](#t-t11) | Trả lời phân trang, lệnh lâu trả vé | S | hai loại friction thôi tăng | - | chưa rõ | chưa làm |
| [T12](#t-t12) | Thư `lead:SUPERVISOR` đọc ra rỗng | K | tìm ra nguyên nhân | - | chưa rõ | chưa làm |
| [M1](#t-m1) | Hook ghi câu trả lời, giữ thảo luận khi xoay phiên | K | thử hoãn xoay thật; đóng row | - | chưa rõ | đã release; chưa thử hoãn xoay thật; row mở |
| [M2](#t-m2) | Keeper chạy release theo yêu cầu | K | một release qua đường mới; đóng plan, row | - | chưa rõ | đã release; chưa thấy release nào qua đường keeper; row mở; plan còn draft (26/12) |
| [M3](#t-m3) | Bấm trả lời tại phiên đang hỏi | K, S | thử thật; đóng row | - | `p-gc4lxrcpm2` (hẹn 29/12) | land, release, plan `done`; chưa thử thật; chưa đóng row |
| [M4](#t-m4) | Keeper tự đóng sự kiện thừa | K | thử thật; đo 24 giờ | `watcher.notifyTo` (T10) | `p-47pu2chrur` | land, release, plan `done`; chưa thử thật; row giữ mở |
| [M5](#t-m5) | Keeper đánh thức người hỏi, chăm lead, bật lại phiên chết | K | chưa rõ | - | chưa rõ | chưa làm |
| [M6](#t-m6) | Thiết kế lại Miu và supervisor | K | chưa rõ | - | chưa rõ | chưa làm; `asc/ambient` gác |
| [M10](#t-m10) | Giới hạn số planner | K | chưa rõ | - | chưa rõ | đề xuất, chưa làm |
| [ROT](#t-m4b) | Release không xoay phiên | K | chưa rõ | - | chưa rõ | chưa làm |
| [PARK](#t-parked) | Lệnh ngưng của owner được nhớ | K | đóng `p-qduhhgkhuq` | - | chưa rõ | code xong; row chưa đóng |
| [C1](#t-c1) | Phase park nằm chờ, không ai được đánh thức | K | không còn lần chờ quá 2 giờ không người gỡ | M5 (phần đánh thức) | chưa rõ | một phần (`speed/wake`, `2e6dc1a5bc`, `12566fff34`); còn lại lớn nhất: `lifts` chữ tự do |
| [C5](#t-c5) | Supervisor thức vô ích | K | chưa rõ | - | chưa rõ | một phần (`speed/wake`); phần còn lại chưa lên plan |
| [M7](#t-m7) | Plan fast không có lead (persona `doer`) | W | chưa rõ | FAST (đã land) | chưa rõ | đã quyết cách A, chưa làm |
| [M8](#t-m8) | Lead kiểm plan một lần | W | đo trên lead thật | - | chưa rõ | đã release; chưa đo; row mở |
| [M9](#t-m9) | Ghim plan và đòi bằng chứng cho plan rủi ro | W | quyết có siết không | plan lớn để quan sát | chưa rõ | đã release; ít khi chạy, đang chờ xem |
| [CHECKS](#t-checks) | Hướng "checks và moments" | W, G | chưa rõ | - | `p-6ql7xbzfcl` | đang làm lúc 26/12 10:32, xong chưa gộp lúc 10:50; việc gộp và trạng thái row: chưa rõ |
| [OWNER-Q](#t-ownerq) | Câu hỏi và việc treo chờ owner | K | chưa rõ | - | owner | khoảng 18 câu (26/12, chưa đếm lại) |
| [FAST](#t-fast) | Workflow `coding/fix-fast` | W | chưa rõ | - | chưa rõ | workflow đã land (`912cb2c710`) và release; phần còn lại chưa rõ |
| [FAST-rigor](#t-rigor) | Head đọc `rigor` từ workflow/persona | W | chưa rõ | - | chưa rõ | chưa rõ |
| [FAST-quyền](#t-leadwrite) | Lead ghi được trên nhánh của nó | W, S | chưa rõ | - | chưa rõ | chưa rõ |
| [SYNC](#t-sync) | Prose và kiểm trước cho luồng nhánh ghép | W | chưa rõ | - | chưa rõ | prose luồng sync đã land, release (đợt hai, đợt ba); phần khả năng và phép kiểm: chưa rõ |
| [DS](#t-deepseek) | Deepseek viết ở fast lane | W | test thật, đúng model | owner duyệt | chưa rõ | đề xuất, chờ owner |
| [A1](#t-a1) | Khoá `unitVerify` | W, G | test `core_loops.rs`, test quyền | - | chưa rõ | đã release, đã khai; chưa đo tác dụng |
| [A5](#t-a5) | Hai skill lead | W | 16 file test nặng xanh ở cổng đóng | - | chưa rõ | đã vào main và release; kết quả 16 file: chưa rõ |
| [A9](#t-a9) | `leading-a-plan.md` chỉ giữ tra cứu | W | không câu nào mất chỗ | - | chưa rõ | chưa làm (để sau) |
| [A10](#t-a10) | `implement-item`, `review-item` theo plan/phase | W | đọc task-spec | - | chưa rõ | chưa làm (để sau) |
| [A11](#t-a11) | Ghép, changelog, cổng đóng | W | `noNewRed` | A1 đến A10 | chưa rõ | chưa rõ (code A đã vào main và release) |
| [A12](#t-a12) | Chứng minh trên 5 plan thật | W, G | báo cáo số | release | secretary | chưa làm (để sau) |
| [B1](#t-b1) | Bỏ mốc `approved`, ghi chú vào commit merge | W, C | chưa rõ | - | chưa rõ | đã quyết; cài đặt chưa rõ |
| [B2](#t-b2) | Lead tự sửa việc nhỏ | W, S | chưa rõ | - | chưa rõ | đã quyết A; cài đặt chưa rõ |
| [B3](#t-b3) | Gộp duyệt frame vào duyệt plan | W | chưa rõ | - | chưa rõ | xong trên `bottleneck/frame`, đã ghép; nợ: trần theo từng case, chưa chạy plan thật |
| [E3](#t-e3) | Git là một adapter | W | chưa rõ | E6 | chưa rõ | chưa kiểm được (26/12) |
| [E4](#t-e4) | Tài liệu, persona chung hết giả định coding | W | chưa rõ | - | chưa rõ | chưa kiểm được (26/12) |
| [E5](#t-e5) | Cổng cuối khai trên activity integrate | W, G | chưa rõ | - | `p-bii76twi4s` | owner đã duyệt A; cài đặt chưa rõ |
| [E6](#t-e6) | Domain thứ hai cho lead | W | một workflow có route thật | thương hiệu, chủ đề marketing | chưa rõ | chưa làm (để sau) |
| [D1](#t-d1) | Hợp đồng verify | W, G | chạy 0 test không xanh | - | chưa rõ | một phần: code `verify-contract` đã land; 0 test chưa bị coi là đỏ; vài câu hỏi có mặc định |
| [D2](#t-d2) | Node và Cargo thành adapter | W, G | dự án không khai gì bị báo rõ | D1 | chưa rõ | phần code `verify-contract` đã land; mức đạt từng việc: chưa rõ |
| [D3](#t-d3) | Kiến thức test của dự án tới worker | W, B | chưa rõ | D1 | chưa rõ | phần code `verify-contract` đã land; mức đạt: chưa rõ |
| [D4](#t-d4) | Công cụ theo dự án tới worker | W, B | worker biết dùng | - | chưa rõ | đã làm (`da5423b0f4`), gộp đợt ba; chưa thử với worker thật |
| [S1](#t-s1) | Shaper, planner chung đọc `fgos-leading` | W | chưa rõ | - | chưa rõ | chưa rõ (`lead-craft/shaping` đã gộp và land) |
| [S2](#t-s2) | Tách tay nghề khỏi luật vận hành trong `fgos-shaping` | W | chưa rõ | - | chưa rõ | chưa rõ (`lead-craft/shaping` đã gộp và land) |
| [S3](#t-s3) | Shaper phán lại domain | W | chưa rõ | - | chưa rõ | xong, còn nợ cửa ghi domain (`backlog set`) |
| [S4](#t-s4) | Workflow `shape` và lớp phủ cho marketing | W | chưa rõ | E6 | chưa rõ | chưa làm (để sau) |
| [W3](#t-w3) | Lát marketing đầu | W | chạy bài thật, chuyên gia duyệt | - | chưa rõ | đã ghép; chưa chạy bài thật, chưa duyệt |
| [W4](#t-w4) | `--context-ref` và capability `marketing:*` | W | chưa rõ | - | chưa rõ | chưa làm |
| [W5](#t-w5) | Workflow gọi tên skill lead của domain | W | chưa rõ | W1, W2 | chưa rõ | chưa kiểm được (26/12) |
| [W6](#t-w6) | Task-spec, skill, persona được gọi tên tới worker | W | chưa rõ | - | chưa rõ | đã giao; ghế tổng hợp chưa nhận |
| [F4](#t-f4) | Chọn pattern, ghế theo rủi ro | W | chưa rõ | - | chưa rõ | chưa rõ |
| [F5](#t-f5) | Persona cho workflow còn lại | W | chưa rõ | - | chưa rõ | chưa rõ |
| [F6](#t-f6) | Rà thứ tự và lệnh trong skill step | W | chưa rõ | - | chưa rõ | một phần; phần còn lại để sau |
| [G1](#t-g1) | Skill soạn việc | W | chưa rõ | A chạy thật | chưa rõ | một phần (bảng "câu nào đặt đâu") |
| [G2](#t-g2) | Cưỡng chế trong `compile` | W | chưa rõ | A4 | chưa rõ | chưa kiểm được (26/12) |
| [G3](#t-g3) | Khảo sát trước khi nói "độc nhất" | W | chưa rõ | - | chưa rõ | chưa rõ |
| [C4](#t-c4) | Một việc bị kiểm, ghi sổ nhiều lần | C | chưa rõ | - | chưa rõ | chưa lên plan (review: A8; kiểm plan: M8) |
| [C6](#t-fast) | Fast lane còn gần đủ nghi thức | W | đo lại rồi đề xuất | FAST, M7 | chưa rõ | được thay bằng quyết định Fast; đo lại chưa thấy ghi |
| [C7](#t-c7) | Commit sổ sách làm main bận | C | chưa rõ | - | chưa rõ | chưa lên plan |
| [P1, P3](#t-p) | Bỏ bắt land `Parked:`; fast lane một review | C | chưa rõ | nhóm tốc độ | chưa rõ | đã chốt làm; kết quả chưa rõ |
| [ĐÓNG](#t-close) | Đóng plan và row của việc đã giao | C | row đóng, plan `done` | T1 | chưa rõ | chưa làm |
| [DIRTY](#t-dirty) | Plan sửa dở trong main checkout | C | land hoặc khôi phục | - | chưa rõ | chưa đụng |
| [H1](#t-h1) | Che `~/.ssh`, `~/.config/gh` | S | chưa rõ | kiểm đường push | chưa rõ | mới kiểm; còn đọc được |
| [H2](#t-h2) | Verb chưa có dòng quyền | S | chưa rõ | - | chưa rõ | chưa lên plan |
| [H3](#t-h3) | Verify chạy code nhánh ngoài cage | S | chưa rõ | - | chưa rõ | ghi nhận, chưa có phương án |
| [HIDE](#t-hidelogins) | Che kho đăng nhập CLI | S | thử thật | - | chưa rõ | land, release; chưa thử thật |
| [RELDOOR](#t-reldoor) | Cửa release cho owner từ phiên mở tay | S | chưa rõ | M2 | chưa rõ | chưa làm |
| [C2](#t-c2) | `release check` chậm và đỏ giả | G | đỏ giả gần 0, trung vị giảm | R1 đến R6 | chưa rõ | một phần |
| [R3](#t-r3) | Test chập chờn, tiến trình sót, đỏ trunk | G | chưa rõ | - | `speed/tests` | chưa rõ |
| [R4](#t-r4) | Rút ngắn pha rust | G | chưa rõ | - | `speed/tests` | chưa rõ |
| [C3](#t-c3) | Unit không đạt | G | mọi lượt được phân loại, loại lớn nhất đã sửa | - | chưa rõ | một phần (U1 đến U6); ứng viên sửa nhỏ: chưa rõ |
| [U4](#t-u4) | Timeout | G | chưa rõ | - | chưa rõ | theo dõi |
| [PROPOSE](#t-propose) | Cửa `workflow propose` hỏng | G | chưa rõ | - | chưa rõ | một phần (đã có hạn riêng cho `propose`) |
| [SKIPWT](#t-sw) | `--sync` bị chặn vì skip-worktree | G | chưa rõ | - | `p-e3arjew7jh` | chưa kiểm |
| [ĐO-unitVerify](#t-unitm) | Đo tác dụng `unitVerify` | G | có số đo | vài plan chạy | chưa rõ | chưa đo |
| [ZERO](#t-zero) | 0 test phải là đỏ | G | 0 test là đỏ | D1 | chưa rõ | chưa làm |
| [VERIFY-KHAI](#t-debug) | `code:debug` và moment `land` | G | chưa rõ | - | chưa rõ | còn mở |
| [REL-MOMENT](#t-relmoment) | Release dùng moment `release`? | G | owner quyết | - | owner | chưa quyết |
| [TMP](#t-tmp) | Test dọn `/tmp` | G | chưa rõ | - | `speed/tests` | chưa rõ |
| [DISK](#t-disk) | Đo đĩa theo từng ổ | G | thử hai ổ thật; đóng row | - | `p-4rx4bdlmka` | land, release, plan `done`; chưa thử; row mở |
| [DỌN](#t-clean) | Dọn build, worktree còn sót | G | đã dọn | - | chưa rõ | còn mở |
| [WB-WT](#t-wrongwt) | Worktree chờ "đề sai" bị xoá thì kẹt | G | chưa rõ | K3 | chưa rõ | còn mở |
| [CONV](#t-conv) | Convention | G | chưa rõ | - | `p-aq3eeqr7wp` | còn mở |
| [I1 đến I5](#t-i) | Lỗi và việc lẻ | G | chưa rõ | - | chưa rõ | chưa làm (để sau); I3 lần đó tự hết |
| [K1](#t-k1) | Đơn vị chỉ dẫn cho worker | B | chưa rõ | - | `asc/worker-brief` | làm xong trên nhánh; luật worker land `470f7cedc2`, release; việc land cả nhánh không được ghi riêng |
| [K2](#t-k2) | Engine chỉ tìm, chép, kiểm, rẽ | B | chưa rõ | - | `asc/worker-brief` | như K1 |
| [K3](#t-k3) | Trường "đề sai" | B | thử agent thật | - | chưa rõ | đã release; chưa thử thật |
| [K4](#t-k4) | Câu viết cứng ra file | B | chưa rõ | - | `asc/worker-brief` | như K1 |
| [K5](#t-k5) | Persona ghi quyền tự quyết | B | chưa rõ | - | chưa rõ | chưa rõ |
| [X1](#t-x1) | Lời giao worker qua ASC | B | khởi động worker thật | - | `asc/worker-brief` | làm xong trên nhánh; việc land cả nhánh không được ghi riêng; chưa thử worker thật |
| [X2](#t-x2) | Khai cách tắt từng nguồn | B | chưa rõ | X1 | `asc/ambient` | gác |
| [X3](#t-x3) | Đo `claudeMdExcludes` | B | có số đo | - | `asc/ambient` | gác (chưa thấy số đo) |
| [X4](#t-x4) | Tắt connector, skill claude.ai | B, K | chưa rõ | owner, M6 | `asc/ambient` | gác |
| [X5](#t-x5) | Đo omp, codex, agy nạp gì | B | có số đo | - | chưa rõ | chưa rõ |
| [N1 đến N5](#t-n) | `friction` thành `lesson` | B | chưa rõ | - | chưa rõ | chưa làm |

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

### 1.3 Đang tạm, phải nhớ gỡ

- `supervisor.maxDiscoveries: 0` (`23cd45d1a0`): không mở việc tìm hiểu mới. Anh chưa bảo bật lại.
- `supervisor.fastLaneLeads: 0` (`237a1bffdd`): không mở lead fast-lane mới. Anh chưa bảo bật lại.
- 7 planner đã đóng; trả lời câu duyệt plan nào thì planner đó mở lại.
- Khoá `runner.capabilities.code:implement.unitVerify: fgos coding test run` (`38079d03e4`) phải gỡ trước khi kích hoạt
  một bản release cũ hơn bản đạt ngày 2026-12-25 17:51.

### 1.4 Thứ tự đề xuất hiện hành

Cho nhóm chốt sổ và supervisor (2026-12-28): T1, rồi T5 và T6 (gỡ chỗ đau nhất, việc nhỏ), rồi T2, T3, T4 (hạ tầng
checkpoint), rồi T7, T8, T9. T10 làm được ngay. T11 và T12 chen khi rảnh. Thứ tự các đợt ngày 26/12 (đợt 0 đến 3) và
các thứ tự cũ hơn nằm ở phụ lục A.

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
ngoài cage; xem [danh sách đã rút](#h-rut).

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
| <a id="t-w3"></a>W3 | Lát marketing đầu (skill lead, `brand-guardian`, task-spec, cổng brand, chốt đăng); doctor trial binding chịu được unit có `verify` | `marketing-port/slice1` | chạy bài thật, chuyên gia duyệt | chưa rõ |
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
| <a id="t-sync"></a>SYNC (không mã gốc) | [Luồng nhánh ghép](#h-sync): sửa prose chống lại luồng (`fgos-coding-delivering` "Never" và bước 4; `domains/coding/AGENTS.md` ưu tiên rebase; mốc land mặc định cuối plan) | các file vừa nêu | chưa rõ | phải kiểm trước: `fgos run --sync` từ lead cần case và activity nào (`lead-run-outside-case`); unit chỉ sync có trừ `dispatches`/`mutatingDispatches` (`frame-over-approved`); sync sạch thì lead gọi kiểm bằng ticket, đo thời gian |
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
  (`backlog checkpoint`) chỉ supervisor và Miu được chạy (xem [mục 5](#s-close)); `fgos release run` chỉ nhận từ request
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

**Các ghi nhận khác.** Supervisor thức vô ích 919 trên 1150 wake (xem đính chính ở phụ lục B: đó là verdict theo sự kiện,
không phải theo wake). Ngày 26/12, một phiên supervisor (13:32 đến 14:24) phần lớn làm việc máy làm được; thiết kế Miu +
supervisor rối, supervisor bận cả ngày. Bảng sự kiện → keeper: `research-261226-1455-keeper-event-action-map.md` (7 ngày:
supervisor tự ghi chỉ 21% lần được xét là cần làm). Đối chiếu discussion `ds-2codhmcri4` với code: [phụ lục B.3](#h-t9).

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

Khối giờ lớn nhất đo ngày 2026-12-25 (chi tiết ở [phụ lục B.1](#h-do)): lead nằm chờ 148 giờ-lead (24 khoảng hơn 2 giờ,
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

# Phụ lục: lịch sử, ảnh chụp trạng thái cũ, quyết định, bằng chứng

Phần này giữ nguyên văn các khối cũ. **Không khối nào ở đây là trạng thái hiện hành.** Số mục trong nguyên văn ("mục 6",
"mục 3.2"…) là số của bản trước khi sắp lại.

## Phụ lục A. Ảnh chụp trạng thái và quyết định theo thời gian

### A.1 Ghi chú đầu file của bản trước

> Cập nhật 2026-12-25: **danh sách việc cần làm đầy đủ ở mục 6**. Mục 3 và 4 là bản soát ban đầu; chỗ nào mục 6 nói
> khác thì mục 6 đúng.
>
> **Đọc ở cuối file: "Trạng thái 2026-12-28 11:30", rồi "Thảo luận và việc phải làm 2026-12-28" (bản mới nhất).**

### A.2 Đầu mục 6 và "Đã làm xong" (2026-12-25)

#### 6. Việc cần làm (gom từ toàn bộ thảo luận, cập nhật 2026-12-25 khoảng 10:15)

Trạng thái: **đang làm** (đã có agent hoặc nhánh), **đã lên plan**, **chờ anh quyết**, **chưa lên plan**,
**cần kiểm trước** (chưa đủ bằng chứng để làm), **đã rút**.

##### Đã làm xong (cập nhật 2026-12-25 13:35)

**Đã vào main 2026-12-25 15:2x: `a0b88d736e`** (sáu nhánh đầu + `speed/runs` + `speed/wake`; owner duyệt
`q-arhcuj7pmo`; test Node không chạy trước land theo lựa chọn của anh). **Chưa release:** đã nhờ Miu chạy. Còn ngoài
main: `asc/worker-brief` (`d8f4d458f5`, sau release), `speed/tests` (còn chạy `cargo test -p fgos-git -p fgos-land`).

| Việc | Mục | Nhánh | Còn nợ |
|---|---|---|---|
| Khoá `unitVerify`, `propose` thôi in `--verify`, persona tới worker, compile từ chối khoá lạ | A1-A4 | engine | khai `unitVerify`, `verify` cho `code:test`, `docs:write` sau release |
| Hai skill lead, coach tại hiện trường, lead được dặn nạp, bảng "câu nào đặt đâu" | A5, A6 một phần, 6.5d, G1 một phần | lead-skills | planner, shaper lõi chưa khai skill (A6); đường ghi phát hiện hay (N) |
| Chỉ chạy lại test đỏ ở điểm rẽ, vá báo xanh sai, test Rust chạy lại một lần | R1, R2, R5 | bottleneck/gate | hiệu lực sau release; một phần test Rust chưa chạy |
| Nhận hết quota Codex, giữ tên test đỏ, hạn riêng cho `propose`, mã lỗi ticket đúng | U3, U1a, C1 một phần, U6 | bottleneck/small | |
| Gộp duyệt ngân sách vào duyệt plan | B3 | bottleneck/frame | trần theo từng case; chưa chạy plan thật |
| Task-spec và skill của hoạt động tới worker; 4 persona council | W1, W2, W6 | engine | ghế tổng hợp chưa nhận |
| Lát marketing đầu (skill lead, `brand-guardian`, task-spec, cổng brand, chốt đăng), doctor chịu unit có `verify` | W3 | marketing-port/slice1 | chưa chạy bài thật, chưa chuyên gia duyệt |
| Toàn bộ lời giao worker qua ASC, câu cư xử thành đơn vị chỉ dẫn, release mang luật lõi | 6.5f, K1, K2, K4, X1 | asc/worker-brief | phải release đợt ghép trước; 3 test ASC đỏ (có vẻ có sẵn); chưa khởi động worker thật |

Đã kiểm, không sửa: nguồn worker tự nạp (`analysis-261225-1214-worker-ambient-instructions.md`), kho chuyên môn
marketing (`analysis-261225-1040-marketing-cockpit-expertise-inventory.md`).

**Đang làm (anh đổi thứ tự 13:36: nhóm tốc độ trước D1-D4):** C1, C5 (`speed/wake`); R3, R4, rác `/tmp`, đỏ sẵn trên
main (`speed/tests`); U2, U4, U5, R6 (`speed/runs`); C4, C6, C7 chỉ đề xuất, chưa code. **D1-D4 tạm dừng** (agent đã
dừng trước khi sửa gì; nhánh `project/verify-contract`). A12 chờ release.

**Sau nhóm tốc độ (anh chốt 13:4x):** E1-E6, rồi S1-S4, rồi D1-D4. E5 cần anh duyệt vì đổi một luật khoá. E1 chỉ
chuyển phần khai lệnh kiểm sang pack, không thiết kế giao kèo mới (việc của D1).

**Anh chốt 13:49 theo đề xuất (`analysis-261225-1335-process-overhead-proposals.md`):** làm P1 (bỏ bắt land dòng
`Parked:`) và P3 (fast lane một lượt review) sau nhóm tốc độ; P2 chờ xác nhận discovery còn chạy đều; P4 bỏ. Hai số
"284 trên 405 land" và "fast lane trung vị 7,4 giờ" ở mục 6.3 không dựng lại được (đo lại: 3,0 giờ theo git, 44 phút
theo ticket lead), đừng dùng.

**Anh chốt 14:05: release sớm để giảm nghẽn hàng đợi test.** Đợt release này = nhánh ghép + `speed/runs` + `speed/tests`
nếu kịp; không chờ `speed/wake`, ASC. Sau kích hoạt khai `unitVerify` ngay (bớt chạy cả workspace ở mỗi unit).

**Anh cho quyền (14:1x):** khi kiểm xanh thì tự làm liền: land, nhờ Miu `fgos release run`, khai `unitVerify`, đo lại
hàng đợi test. Mốc so: `release check` trung vị 57 phút (lâu nhất 250), chờ ghế khoảng 20 giờ/42 lần (suy ra), unit
verify đạt 5/51.

**Trình tự:** (1) kiểm nhánh ghép, vào main, release (`fgos release run` chỉ chạy được từ phiên head: nhờ Miu), khai `unitVerify`; (2) nhóm tốc độ, rồi P1, P3; (3)
ASC, rồi chặn nguồn ngoài (X2-X5); (4) đổi `friction` thành `lesson`; (5) E1-E6; (6) S1-S4; (7) D1-D4; (8) còn lại.

### A.3 Plan A (mục 6.1)

#### 6.1 Đang làm: plan `plans/261225-0948-coding-deliver-uses-the-design`

Dòng backlog `p-fpnoqe7x3q`. Plan đã qua hai người đọc độc lập và đã sửa (`0037b79846`). Plan **chưa `ready`**: nội
dung đổi sau khi anh bảo chạy, nên trước khi đưa code vào main phải trình anh bản cuối và hỏi một lần. "Done when"
của dòng backlog còn ghi "unit verify từ workflow", cần sửa thành "từ cấu hình dự án".

| # | Việc | Chi tiết | Xong khi | Trạng thái |
|---|---|---|---|---|
| A1 | Khoá `capabilities.<cap>.unitVerify` | Thứ tự: verify của unit, rồi `unitVerify`, rồi `verify`. Thêm vào config-schema và config-standard; head không patch được. Repo này khai `fgos coding test run` cho `code:implement`. Cổng cuối vẫn dùng `verify`. Nguồn: `loops/verify.rs` | test trong `core_loops.rs` và test quyền | đang làm (nhánh `engine`) |
| A2 | `propose` thôi in `--verify` cho guide do head chạy | Cũng thôi bắt `verify` ở mảnh, cả hai chỗ `slice-verify-missing` trong `propose/mod.rs`. Lý do: lead bị cage bị từ chối cờ này | `tests/propose.rs` | đang làm |
| A3 | Persona của activity tới được worker | `unit.persona` chỉ gán cho ghế người viết; ghế kiểm lấy persona của activity review; giữ qua `--resume`, cả `--unit`. Nguồn: `activity_unit_of`, `bind.rs`, `unit_run/start.rs` | test trong `engine/tests/unit_run.rs` | đang làm |
| A4 | `compile` từ chối khoá không được đọc | Operation, activity, `unit` của activity. Cho phép `pattern, params, persona, capability, kind, step, units, seats, roleTasks`. Chỉ siết ở compile, không siết lúc nạp file đã compile. Cập nhật `definition-syntax.md` và lịch sử quyết định của spec | `tests/compile.rs`; mọi workflow đóng gói qua | đang làm |
| A5 | Hai skill lead | `core/skills/fgos-leading`, `domains/coding/skills/fgos-coding-leading`; shaping và planning bảo người dẫn đọc cả hai. Commit `08f7703c06` | 16 file test nặng còn hoãn phải xanh ở cổng đóng | xong trên nhánh, chưa vào main |
| A6 | Khai skill lead cho persona người dẫn | Chưa persona nào trong `core/agents` (lead, planner, shaper) liệt kê hai skill mới. Đề xuất: persona lõi chỉ khai `fgos-leading`, không đưa skill coding vào persona lõi | persona lead, planner, shaper nạp đúng | chưa lên plan |
| A7 | Hai persona mới và gắn vào workflow | `investigator`, `red-team` (nội dung trong bản nháp persona). `deliver.yaml`: check-plan và review-item dùng `code-reviewer`, implement-item và scoped-subtask `fullstack-developer`, fix-verify-red `debugger`, scout và resolve `researcher`. `investigate.yaml`, `shape.yaml`: investigate-cause `investigator`. Compile bằng `npm run fgos:dev` | `fgos workflow show`; `compile --check` | đã lên plan, chờ A3 |
| A8 | Skill delivering | Bỏ thứ tự đã có trong `deliver.yaml`; mảnh thường một review; mảnh high hoặc critical thêm một người đọc `red-team`; thêm dòng đọc hai skill lead. Không tạo activity red-team (`propose` từ chối hai activity review). Ra cùng release với engine | đọc `SKILL.md` | đã lên plan |
| A9 | `leading-a-plan.md` | Chỉ giữ phần tra cứu (lệnh, mã từ chối); mỗi câu bị bỏ được ghi chỗ mới trong `reports/` | không câu nào mất chỗ | đã lên plan (`debt-ok`) |
| A10 | `implement-item`, `review-item` | Nói theo plan và phase thay vì item, `awaiting-approval`; bảng Collaboration chỉ giữ phần workflow chưa nói | đọc task-spec | đã lên plan |
| A11 | Ghép, changelog, cổng đóng | `npm run build:skills`, `fgos coding authority render`, `changelog.d/`, `fgos release check --worktree` phải `noNewRed` | xanh so với điểm rẽ | đã lên plan |
| A12 | Chứng minh trên việc thật | 5 plan sau release. So với mốc 24/12: unit đạt 19/122, unit verify đạt 5/51, `ready` tới `done` trung vị 10,7 giờ; thêm số lần park và hỏi owner. Người làm: secretary | báo cáo số | đã lên plan |

Đường lui của A: kích hoạt lại release trước, rồi revert commit merge, rồi mở lại case bị ảnh hưởng.

### A.4 Câu chờ anh quyết và trả lời (mục 6.2)

#### 6.2 Chờ anh quyết

| # | Câu hỏi | Vì sao phải quyết | Đề xuất | Nếu chưa quyết |
|---|---|---|---|---|
| B1 | `coding/deliver` có giữ mốc `approved` (owner duyệt cây đã ghép) không | closure đòi `approved` rồi `merged` ở approve door, nhưng lead land bằng `fgos land` và case đóng với lý do "plan done"; lại trái luật "plan `ready` chạy không cần owner" | bỏ mốc, giữ một lần duyệt đích cuối | giữ nguyên, ngoài plan |
| B2 | Lead được tự sửa việc nhỏ không | sửa một dòng cũng phải dựng worker mới đọc lại từ đầu | được, vẫn qua test và review của model khác | vẫn cấm |
| B3 | Lead không phải fast còn phải hỏi duyệt frame không | `leading-a-plan.md` bắt hỏi, trái `ready-plan-runs-unattended` | bỏ câu hỏi, lấy ngân sách mặc định, vượt thì hỏi | giữ nguyên |

**Owner trả lời 2026-12-25 15:5x:** E5 = A (khai lệnh kiểm cuối trên bước integrate, thay RUL-WF-32 và RUL-WF-35,
chỉ đọc từ bản đã đăng ký). B2 = A (lead được sửa việc nhỏ, đề xuất tối đa 20 dòng và một file, vẫn qua test và
review của model khác, không tự review).
B1 = bỏ mốc `approved` (không chờ owner duyệt cây ghép); `fgos land` nhận ghi chú và đặt vào thân commit merge (vì
sao, đã bỏ cách nào, chỗ còn ngờ, bài học) để owner đọc bằng `git log --merges`; bài học cho lead sau vẫn ghi bằng
verb bài học.

<a id="h-rut"></a>

### A.5 Đã rút hoặc đã bỏ, đừng làm lại nếu không có số mới

- "Một phiên làm hết, bỏ lead, case, check-plan" và toàn bộ mục 4 đến 6 của báo cáo 24/12: rút vì đi trước số đo.
- Harness đọc lệnh verify hẹp từ slice list (mục 4.1 ở trên): bỏ, vì đưa lệnh do lead viết ra ngoài cage.
- Ghi cứng lệnh test vào workflow: bỏ, vì xanh rỗng ở dự án khác.
- `persona` trên operation, activity `red-team-slice`: bỏ (lý do ở A3, A8).
- Một lead theo work-item suốt đời (phương án b): anh nghiêng về a.

### A.6 Thứ tự đề xuất cũ và kết quả release ngày 25/12

#### 6.11 Thứ tự đề xuất (cập nhật 2026-12-25 13:16; trạng thái ở các bảng trên có chỗ cũ, mục này đúng hơn)

Đã xong trên nhánh, đã ghép vào `integrate/lead-and-bottlenecks`, đang kiểm: A1-A5, hai skill lead, R1, R2, R5, U1a,
U3, U6, hạn cho `propose`, gộp duyệt frame (B3), W1-W3, W6, lát marketing đầu, bảng đặt câu.

1. Kiểm nhánh ghép xanh, hỏi anh, vào main, release. Sau kích hoạt: khai `unitVerify`, `verify` cho `code:test` và
   `docs:write`.
2. **C1 phần đánh thức (khối giờ lớn nhất, chưa ai đụng):** phát hiện "điều kiện gỡ đã thoả", phase `parked` không bị
   bỏ qua, hàng đợi supervisor.
3. `/tmp`: test tự dọn thư mục tạm.
4. ASC cho worker (đang làm), rồi 6.5e: chặn nguồn ngoài dự án.
5. Đổi `friction` thành `lesson` (N1-N5).
6. A6-A10, W4, W5, K3, K5; chạy thử một bài marketing thật.
7. D, E, F, G; H1 làm sớm được. C3-C7 đo lại sau release.

Còn chờ anh: B1 (mốc `approved`), B2 (lead tự sửa việc nhỏ), cỡ mảnh chỉ dẫn, khoá `when:` mới cho engine.

Tài liệu liên quan cùng thư mục: `analysis-261224-2326-lane-simplification.md` (số đo),
`draft-261225-0850-skill-lead-general.md`, `draft-261225-0850-skill-lead-coding.md`,
`draft-261225-0850-lead-skills-and-personas.md`.

#### 6.12 Kết quả release `a0b88d736e` (supervisor ghi, 2026-12-25 16:26)

- Phiếu `c-2832410-1798182733708`: **rolled-back**. Mọi kiểm tra và bước build đều qua, rồi `fgctl upgrade` thoát mã 2.
- Hai kiểm tra doctor đỏ: `active-release-matches-checkout` (main đã đổi hai file `land-refusals.md` trong lúc kiểm tra)
  và `event-store-legacy-layout` ("legacy ref missing or differs from fence"; bản cũ sau khi quay lui không báo lỗi này,
  nguyên nhân chưa chứng minh).
- Máy đang dùng lại bản trước. Chưa khai `unitVerify`. Sự cố: event `56ba7386455122fb`.

#### 6.13 Release đạt trên `76c754b7cf` (supervisor ghi, 2026-12-25 17:51)

- Phiếu `c-2684118-1798193112744`: **released**. Test Node 1180 đạt, 0 lỗi; test Rust, kiểm tra cấu trúc, định dạng, build,
  nâng cấp và bước thử đều qua. Commit này chứa `a0b88d736e`.
- Lỗi `event-store-legacy-layout` ở mục 6.12 đã sửa bằng `56de926180`. Từ giờ khai `unitVerify` được.

<a id="h-sync"></a>

### A.7 Dàn xếp luồng nhánh ghép và đồng bộ main (2026-12-25 tối; owner đã đồng ý)

Đã đọc: `coding/deliver`, `fgos-coding-delivering` (và fast-lane), `domains/coding/AGENTS.md`, `leading-a-plan`,
`plan-contract` §4, `fgos-coding-leading`, bản trên `integrate/batch-two`. Chưa chạy thử lệnh nào.

#### Owner đã đồng ý
- Lead ghi được trên nhánh ghép của nó. Worker giữ nhánh phase.
- Trước khi phase kéo nhánh ghép, nhánh ghép kéo main. Xung đột giải ở nhánh phase.
- Quy trình nằm trong workflow và prose, không hard code.

#### Luồng một đợt
1. Lead nhận plan, dùng lại hoặc tạo nhánh ghép.
2. Plan một phase hoặc phase tuần tự: worker làm thẳng trên nhánh ghép, lần lượt ghi (đề xuất giữ như cũ để không
   thêm case và worktree).
3. Phase song song: mỗi phase một nhánh, tách từ đầu nhánh ghép.
4. Phase xong và qua review thì về lần lượt: nhánh ghép `--sync` main; phase `--sync <plan>/plan`; test phase nếu
   vừa kéo được gì mới; nhánh ghép `--sync <plan>/pNN` (sạch, không agent); push.
5. Hết đợt: kiểm cây ghép.
6. Land khi đợt để main dùng được; bị từ chối vì trùng file thì sync, kiểm lại, land lại.

#### Chỗ prose hiện tại đang chống lại luồng này (phải sửa)
- `fgos-coding-delivering` "Never": cấm refresh nhánh ghép khi còn worktree phase; "a phase branch never refreshes
  itself"; bước 4 ghép bằng một unit, không nhắc `--sync`.
- `domains/coding/AGENTS.md`: ưu tiên rebase hơn merge. `--sync` là merge, và lead bị nhốt không rebase được. Đổi
  thành merge bằng `--sync`, kiểm sau khi merge.
- Mốc land mặc định đang là cuối plan.

#### Cần code (chỉ phần khả năng, không phải quy trình)
Lead ghi được: worktree nhánh ghép có sẵn lúc khởi động (khai bằng dữ liệu trong persona/bảng quyền, không thêm
nhánh `if persona == ...` như shaper), cấp quyền ghi ngoài project root, quyền `session save`, thư mục build chung.

#### Phải kiểm trước khi sửa prose
- `fgos run --sync` từ lead cần case và activity nào (lượt ghi ngoài case bị `lead-run-outside-case`).
- Unit chỉ sync có trừ vào `dispatches`/`mutatingDispatches` của frame không. Hai đến ba lượt sync mỗi phase song
  song có thể làm `frame-over-approved`.
- Sync sạch không có worker nào chạy test: lead phải gọi kiểm bằng ticket. Đo xem tốn bao lâu.

### A.8 Fast: việc phải làm, nợ và quyết định tối 25/12 và 26/12

##### Phải làm (chưa làm)
- Viết workflow `coding/fix-fast` và cho `fgos supervisor fast-lane` chọn nó (route table của coding).
- Khởi động head đọc `rigor` từ workflow nó chạy, không có thì từ persona. Hiện
  `apps/fgos/src/wiring/head_session/start.rs` viết cứng `"standard"` và không đọc `lead.yaml`.
- Lead phải ghi được: worktree có sẵn lúc khởi động, quyền ghi, quyền `session save`, thư mục build chung.
- Kiểm xem cửa land có đòi case cho việc lead tự làm không, và workflow một bước do lead làm có cần case không.
- `speed/sync-merge` đang viết fast lane theo kiểu nhánh phase (`fast-lane.md` bước 2 và 3); thay bằng workflow này
  trước khi land commit chỉ dẫn.

##### Ghi để làm sau
Mỗi case kiểm plan lại một lần (trung vị khoảng 86 giây), nên plan nhiều phase kiểm cùng một plan nhiều lần.

##### Nợ sau S3 (2026-12-25)
`fgos backlog set` không có `--domain`: domain shaper phán lại chỉ nằm trong `DISCUSSION.md`, planner vẫn đọc domain
của dòng backlog. Cần cửa ghi domain (việc riêng).

##### Owner quyết 2026-12-25 23:5x
- Che kho đăng nhập CLI khỏi worker và head bị nhốt: làm ngay (nhánh `safety/hide-logins`). `~/.ssh` và
  `~/.config/gh` (H1) chỉ kiểm, chưa đổi.
- Kiểm plan một lần khi lead nhận: làm thành việc riêng, sau khi đợt đang dở land xong. Cần: `workflow start --plan`,
  plan ghi trên `case.opened`, khoá `scope: plan` trong workflow, digest bỏ trạng thái và bảng phase do cửa ghi,
  thừa hưởng theo plan và nội dung thay vì request và commit gốc.
- Chưa trả lời, giữ mặc định: lead fast chạy opus; connector claude.ai tắt cho mọi head (kể cả Miu) theo nhánh
  `asc/ambient`.
- Câu 2 (owner, 2026-12-26): **giữ nguyên thứ tự ưu tiên**, cấu hình theo persona thắng; lead fast tạm chạy opus. Bỏ
  đề xuất cho workflow đè persona. Muốn fast rẻ sau này: persona riêng (ví dụ `fixer`) với dòng `runner.personas` của
  nó, chỉ làm sau khi có kết quả thử model.

#### Owner quyết 2026-12-26: plan fast không có lead

- Plan fast không có lead. Người làm (worker/doer) nắm phiên. Thay cho ghi chú trước đó ở trên về việc lead chạy fix-fast và persona riêng `fixer`.
- Chưa chọn cách làm (A: workflow khai persona giữ plan, persona mới `doer`; B: giữ vai `head:lead-*`, chạy doer bên dưới; C: đổi định dạng vai). Đề xuất A, làm thành plan riêng.
- Kết quả thử model rẻ: analysis-261225-2335-cheap-model-fast-lane-trial.md.

### A.9 Các mục trạng thái 26/12 đến 28/12 11:30

#### Trạng thái 2026-12-26 02:30

- Release mới nhất từ main 319ef3812c đã kích hoạt, có đợt hai. Prose của luồng sync mới giờ được phép land.

#### Owner quyết 2026-12-26 09:20

- Đồng ý land và release `safety/hide-logins`.
- Plan fast không có lead: chọn **A** (workflow khai persona giữ plan, quyền `holds: plan`, persona mới `doer`). Làm thành plan riêng sau khi land các nhánh đang chờ; trước đó land `fix-fast` như hiện tại.
- Đã xoá thư mục thử model rẻ `forgent-worktrees/.bench/` (27 GB). Số liệu còn lại trong report thử nghiệm.

#### Trạng thái 2026-12-26 09:37 (bản tổng hợp mới nhất, thay các mục "chưa làm" ở trên)

##### Đã xong
- Đợt hai (có ba chỗ sửa luồng sync) đã land và release.
- `safety/hide-logins` đã qua kiểm tra, owner duyệt (q-4n5e7uxtby), land ở `d048557e50`. Sửa kèm một fixture test (socket herdr giả phải nằm trong thư mục riêng).
- Thử model rẻ: analysis-261225-2335-cheap-model-fast-lane-trial.md. Thư mục thử đã xoá.

##### Đang làm
- Release `d048557e50`: đã xin supervisor và secretary, **chưa kích hoạt** (bản đang chạy dựng từ `299d3754b5`). Không land gì trong lúc release chạy.
- Agent gom đợt ba trên `land/batch-three` (fix-fast, workflow/cleanup, verify-contract, phần code ASC, wrong-brief nếu được). Chỉ gộp và kiểm nhẹ, không land.

##### Code xong, chưa land
| Nhánh | Nội dung | Vướng |
|---|---|---|
| `speed/fix-fast` | workflow fix-fast, prose luồng sync mới | không |
| `workflow/cleanup` (gồm `lead-craft/shaping`) | persona, review, bước land, kỹ năng lead và shaper | 9 test `project-agents` từng đỏ, chưa xác minh |
| `project/verify-contract` | D1–D4 | vài câu hỏi có mặc định |
| `asc/worker-brief` | lời giao worker qua một cửa | tách commit trộn code và luật |
| `asc/ambient` | chặn nguồn worker tự nạp | phải hỏi owner: giữ Gmail, Drive, meetings cho Miu không |
| `worker/wrong-brief` | worker báo "lời giao sai" | land sau ASC |

##### Đã quyết, chưa làm
- Plan fast không có lead, cách A (persona `doer`), plan riêng sau các nhánh trên.
- Lead kiểm plan một lần, không kiểm lại mỗi case (khoảng 86 giây mỗi lần).

##### Đề xuất, owner chưa duyệt
- Deepseek làm người viết ở fast lane (cần test thật, kiểm đúng model đã chạy).

##### Để sau
Gộp friction thành lesson; S4; A9, A10, A12; phần còn lại của F6; nhóm I; E6 (cần thương hiệu và chủ đề marketing); H1 (mới kiểm); `backlog set` chưa sửa được domain; đo tác dụng `unitVerify`; đo Gemini sau 2026-12-29 (phải dựng lại bộ đề).

##### Tồn đọng hệ thống
Khoảng 18 câu hỏi đang chờ owner (đếm từ đầu phiên, chưa đếm lại); một số việc treo chỉ nằm trong file, chưa vào kho câu hỏi.

- 2026-12-26 09:43: owner bảo làm nốt D4 (worker được dặn dùng công cụ, lệnh kiểm và kiến thức test của dự án). Agent làm trên `project/worker-project-tools`, dựa trên `project/verify-contract`. Secretary đã xin release d048557e50 (yêu cầu 663f82c946d7eb9a).

- 2026-12-26 10:00: `land/batch-three` (3648e46d69) đã gom xong fix-fast, workflow/cleanup, verify-contract (phần code); test hẹp xanh, chưa chạy verify đầy đủ. Luật worker tách sang `asc/rules-after-release` (255b812747), land sau khi release mới kích hoạt, và trước asc/worker-brief, asc/ambient, worker/wrong-brief. wrong-brief chưa gộp (xung đột rules.json). 9 test project-agents không do nhánh. Release d048557e50 chưa kích hoạt.

- 2026-12-26 10:04: D4 xong (`project/worker-project-tools`, da5423b0f4): worker được giao lệnh verify và công cụ của dự án; sửa đường dẫn `<domain>` chưa thay trong lời giao head. Chưa chạy thử với worker thật. Đang gộp vào `land/batch-three`. Release d048557e50 vẫn chưa kích hoạt.

- 2026-12-26 10:32: release bản bảo mật đã kích hoạt (507af4cd47). Owner bảo đưa hướng "checks và moments" (p-6ql7xbzfcl) vào luôn; agent làm trên `project/check-moments`, chồng lên land/batch-three; đã báo planner-ds-3l4p5jn5vf và secretary. Ngoài phạm vi: gộp release check vào coding verify, release.checks và CI, ngưỡng chọn test.

- 2026-12-26 10:50: kiểm đầy đủ đợt ba đỏ 2 test Node (khai báo soát git cũ; khai báo workflow fix-fast không khớp), Rust xanh. Agent đang sửa và gộp `project/check-moments` (15e3771667, xong, chưa gộp). Đề xuất gộp release check vào coding verify (A) đang chờ owner. Đã gỡ worktree integ2, /data còn 74 GB. Release bảo mật xong 10:32; chưa thử thật bằng worker mới.

- 2026-12-26 11:40: đợt ba đã qua kiểm đầy đủ, owner duyệt (q-y4w76npbjz), land ở 912cb2c710; đã xin release. Sau khi release kích hoạt: chạy `fgos config refresh-docs`, rồi mới land `asc/rules-after-release` (9763a68a16, cần owner duyệt riêng), sau đó asc/ambient (hỏi về Miu) và worker/wrong-brief.

- 2026-12-26 11:52: owner chọn A, gộp `release check` vào `coding verify` (một lệnh trước land, so với điểm rẽ nhánh; thêm `--moment`, mặc định land). Kiểm lúc release giữ nguyên. Agent làm trên `project/one-preland-command`. Chưa quyết: release có dùng moment `release` hay không.

- 2026-12-26 12:15: gộp xong trên `project/one-preland-command` (bb0f874ab0, D-ADR0104), chưa kiểm đầy đủ, chưa land. Phải release ngay sau khi land (giữa hai mốc, main đỏ sẵn vẫn chặn nhánh). Đang chờ release đợt ba kích hoạt. Đã gỡ 4 worktree đã land, /data còn 138 GB.

- 2026-12-26 13:55: `project/one-preland-command` qua kiểm đầy đủ (8052 test; 1 test run-supervisor chập chờn). Owner duyệt (q-uwfdj7ls32) cả phần gộp verify và 4 luật worker; land ở 470f7cedc2; đã xin release (e69a92cb9efa992c). Sau khi kích hoạt: chạy `fgos config refresh-docs` rồi commit (chú thích config do release sinh ra; bản ghi dở lúc 12:25 đã bỏ để land được). Còn lại: asc/ambient (hỏi owner về connector của Miu), worker/wrong-brief.

- 2026-12-26 14:30: owner: sẽ nhờ Miu tra Drive/lịch nên gác `asc/ambient`; thiết kế Miu + supervisor rối, supervisor bận cả ngày, cần xem lại. Đo một phiên supervisor (13:32–14:24): phần lớn là việc máy làm được (chạy và chờ release, mở phiên, ghi sổ, hỏi lại trạng thái). Sự cố: land 470f7cedc2 lúc release khác đang chạy làm release đó bị lùi sau khi đã qua 6565 test (lỗi đã biết p-p5bxw6kxfy); không land gì cho tới khi release chạy từ 14:22 xong.

- 2026-12-26 15:10: release 8a18f32dc5 (gồm 470f7cedc2: một lệnh `coding verify` trước land, 4 luật worker) đã kích hoạt; chú thích config land ở fda8b93361. Đính chính: phiên `lead:SUPERVISOR` của owner chính là phiên đang ghi report này. Bảng sự kiện → keeper: `research-261226-1455-keeper-event-action-map.md` (7 ngày: supervisor tự ghi chỉ 21% lần được xét là cần làm). Đang chờ owner: (a) bấm hộp ở phiên nào cũng được tính; (b) làm ba việc keeper đầu bảng. Đang làm: p-cyozl74xji trên `project/owner-answer-hook`.

- 2026-12-26 15:20: p-cyozl74xji land ở 912a27c883 (hook ghi được câu trả lời của đúng phiên và báo khi ghi hụt), chưa release, row chưa đóng (plan còn draft). p-j4flc6ls6b chờ owner quyết cách làm. Mở row p-jdgpyuidop (xoay phiên làm mất thảo luận; 58/66 lần xoay là do release) và giao agent trên `project/rotation-keeps-discussion`. Đề xuất: release một lần cho cả hai, để không xoay mất phiên đang chat thêm một lần.

- 2026-12-26 15:45: owner duyệt (q-5fixmpd3za) land và release ngay; p-jdgpyuidop land ở b05a79f0fa (cùng bản sửa hook 912a27c883); đã xin release. Chưa thử trên phiên thật. Sau khi kích hoạt: `config refresh-docs`, thử một phiên đang chat, đóng hai row.

#### Trạng thái và trình tự 2026-12-26 16:35 (thay các mục "chưa làm" ở trên)

- Đợt 0 (đang chạy): release b05a79f0fa; sau đó refresh-docs, thử giữ phiên đang chat, đóng p-cyozl74xji và p-jdgpyuidop. Keeper chạy release theo yêu cầu (p-ssgqqhpsah, gồm p-p5bxw6kxfy): agent đang làm, rồi verify, owner duyệt, land.
- Đợt 1 (giảm phiền cho owner): bấm hộp ở phiên đang nói chuyện cũng được tính và p-j4flc6ls6b (chờ owner); keeper tự đóng sự kiện thừa và "phiên không có kết quả" (chờ owner); worker/wrong-brief.
- Đợt 2 (nhanh hơn): fast plan không lead (persona doer); lead kiểm plan một lần.
- Đợt 3: thiết kế lại Miu và supervisor (keeper đánh thức người hỏi, chăm lead; quyết asc/ambient ở đây).
- Để sau: friction thành lesson; verify không coi 0 test là đỏ; H1 (~/.ssh, gh còn đọc được); thử thật việc che kho đăng nhập; Deepseek viết fast lane (chưa duyệt); đo Gemini sau 29/12; S4, A9, A10, A12, phần còn lại F6, nhóm I, E6, unitVerify, `backlog set` domain.

##### Mã cho việc mới ngày 2026-12-26 (dùng tiếp kiểu đánh mã của mục 6)

M1 release b05a79f0fa, refresh-docs, thử giữ phiên đang chat, đóng p-cyozl74xji và p-jdgpyuidop. M2 keeper chạy release theo yêu cầu (p-ssgqqhpsah). M3 bấm hộp ở phiên đang nói chuyện cũng được tính, p-j4flc6ls6b (chờ owner). M4 keeper tự đóng sự kiện thừa (chờ owner). M5 keeper đánh thức người hỏi và chăm lead. M6 thiết kế lại Miu và supervisor (gồm X4). M7 fast plan không lead. M8 lead kiểm plan một lần.
Trình tự: M1, M2; rồi M3, M4, K3; rồi M7, M8; rồi M5, M6; còn lại để sau.
Kiểm lại 16:40: xong A6, A7, A8, E1, E2, F1, F2, F3; chưa K3, N1-N5, W4; chưa kiểm được E3, E4, W5, G2.

- 2026-12-26 16:45 (M1): release 1e3fa5dc1e kích hoạt 16:35, gồm bản sửa hook và giữ thảo luận; không cần sửa chú thích config. Kiểm: code mới đọc được nhật ký của phiên đang sống, đã ghi talk.json cho một shaper; CHƯA thấy một lần hoãn xoay thật vì chưa có phiên nào đang chat lúc release. Chưa đóng p-cyozl74xji, p-jdgpyuidop. Release từ tối 25 tới giờ: 15 lần, khoảng 8,7 giờ, 8 lần thành công và 7 lần hỏng. Đề xuất gom M2, M3, M4, K3 thành một lần release cuối ngày.

- 2026-12-26 16:55: áp bộ khai verify cho chính repo (6e95c4e882): `code:test`, `code:refactor`, `coding:implement`, `fgos-coding-implement` nay có `unitVerify` và `verify` như `code:implement`. Còn mở: `code:debug` (không khai thành capability, 16 lượt dùng trong 3 ngày) và `execute` (chung, không phải code); `verify.moments.land` không chạy check/clippy/build; 0 test chưa bị coi là đỏ.

- 2026-12-26 18:00: M2 (keeper chạy release theo yêu cầu) xong trên `project/keeper-release`, verify đạt (7071 test, ecfb8319c5), chờ owner duyệt land. Lần verify đầu hỏng biên dịch khi dùng chung thư mục build; chạy lại với thư mục riêng thì đạt (nghi vấn, chưa chứng minh nguyên nhân).
- 2026-12-26 18:00: theo owner, đóng 7 planner rảnh và đặt `supervisor.maxDiscoveries: 0` (23cd45d1a0). Gỡ khoá này để chạy lại. Chưa có công tắc ngừng planner cho thảo luận đã chốt (planner-ds-oeexio66vo vẫn tự mở).

- 2026-12-26 18:10: M2 đã land (940419752a, owner duyệt q-wsuvcqdeq6), CHƯA release. Lần release kế tiếp vẫn chạy theo cách cũ (supervisor `release run`); sau đó mới thử `supervisor raise --kind release-requested`. Plan `261226-1700-keeper-release-on-request` còn draft, ba row chưa đóng.

- 2026-12-26 21:50: release ff60688783 kích hoạt 20:57 (36 phút): keeper chạy release, K3, M8, ghim plan rủi ro. Còn mở: thử thật keeper release và đề sai; đóng plan/row của các việc đã giao (p-cyozl74xji, p-jdgpyuidop, p-ssgqqhpsah, p-p5bxw6kxfy, p-7ucuarysia, p-ayyx5yr4lw); M3, M4 (chờ owner); M5, M6, M7; `supervisor.maxDiscoveries: 0` còn đặt; theo dõi lead store-fast-front.

#### Trạng thái 2026-12-26 22:00 (đã được mục 2026-12-28 ở cuối thay)

Bản đang chạy trên máy này: `ff60688783` (kích hoạt 20:57). "Đã release" chưa có nghĩa đã thử thật.

##### Việc mã M và K3

| Mã | Việc | Trạng thái |
|---|---|---|
| M1 | Hook ghi câu trả lời (p-cyozl74xji), giữ thảo luận khi xoay phiên (p-jdgpyuidop) | đã release; chưa thử hoãn xoay thật; chưa đóng row |
| M2 | Keeper chạy release theo yêu cầu (p-ssgqqhpsah, p-p5bxw6kxfy, p-7ucuarysia) | đã release; chưa có release nào chạy qua đường mới; chưa đóng plan và row |
| K3 | Worker báo "đề sai" | đã release; chưa thử với agent thật |
| M8 | Lead kiểm plan một lần (p-ayyx5yr4lw) | đã release; chưa đo trên lead thật |
| M9 | Luật ghim plan và đòi bằng chứng cho plan rủi ro (RUL-WF-43/44) đọc đúng đường dẫn plan | đã release; ít khi chạy (84/93 lượt validate-plan không ghi plan; bảng rủi ro thiếu cột mức độ không được nhận ra), chờ xem plan lớn rồi quyết có siết không |
| M3 | Bấm hộp ở phiên đang nói chuyện cũng được tính, p-j4flc6ls6b | đã làm và release 2026-12-28, xem cuối file |
| M4 | Keeper tự đóng sự kiện thừa và "phiên không có kết quả" | đã làm và release 2026-12-28, xem cuối file |
| M5 | Keeper đánh thức người hỏi, chăm lead | chưa làm |
| M6 | Thiết kế lại Miu và supervisor (gồm `asc/ambient`) | chưa làm; ambient gác |
| M7 | Fast plan không lead (persona `doer`) | chưa làm |
| M10 | Giới hạn số planner (chặn cả đường thảo luận đã chốt) | đề xuất, chưa làm |

##### Đang tạm, phải nhớ gỡ

- `supervisor.maxDiscoveries: 0` (23cd45d1a0): không mở việc tìm hiểu mới.
- 7 planner đã đóng; trả lời câu duyệt plan nào thì planner đó mở lại.

##### Đang theo dõi

- Lead `head:lead-forgent-261226-1756-store-b5065` (plan `261226-1756-store-fast-front`), plan lớn đầu tiên theo quy trình mới. Prompt theo dõi đã giao owner; chưa biết phiên theo dõi đã chạy chưa.

##### Còn mở khác

- Đã áp bộ khai verify cho các capability code (6e95c4e882); `code:debug` chưa khai.
- Chạy 0 test vẫn chưa bị coi là đỏ.
- Worktree của unit đang chờ trả lời "đề sai" bị xoá thì việc kẹt.
- N1-N5, W4, H1 và nhóm "để sau" không đổi.

- 2026-12-26 23:00: owner chọn M4 = A và M3 = bấm ngay tại phiên đang hỏi. Cả hai code xong, gộp ở `project/batch-four`, check nhanh đạt; CHƯA verify đầy đủ, chưa land, chưa release (đợi lead store-fast-front bớt tải). M3: click được máy chủ ghi hộ, `via hook:claude-forwarded`; agent bị nhốt cố ý giả được click cho câu của chính nó, kể cả duyệt land; phiên đang sống phải khởi động lại sau release; p-j4flc6ls6b chưa đóng (row mới p-woywttax5c). M4: chỉ ẩn phát hiện dọn dẹp khi `watcher.notifyTo` có người nhận (hiện chưa đặt).

#### Trạng thái 2026-12-28 11:30 (bản mới nhất, thay các mục trạng thái ở trên)

Main lúc ghi: `51347a7af4`. Bản đang chạy trên máy này được kích hoạt 2026-12-28 08:53, sau khi `project/batch-five`
và store đã land. "Đã release" chưa có nghĩa đã thử thật.

##### Mới xong từ 26/12

| Việc | Trạng thái | Còn lại |
|---|---|---|
| M3: bấm trả lời ngay tại phiên đang hỏi (p-woywttax5c) | land, release; plan `261226-2245-click-in-asking-session` ghi `done` | chưa thử thật (p-gc4lxrcpm2, hẹn 29/12); chưa đóng row |
| M4: keeper tự đóng sự kiện thừa (p-47pu2chrur) | land, release; plan `261226-2242-keeper-closes-noise` ghi `done` | chưa thử thật, chưa có row cho việc thử; row giữ mở cho các nguyên nhân còn lại và lần đo 24 giờ |
| Đo đĩa theo từng ổ, khai thư mục build trong convention (p-4rx4bdlmka) | land, release; plan `261227-1520-disk-floor-per-filesystem` ghi `done` | chưa thử trên hai ổ thật; chưa đóng row |
| Store (`261226-1756-store-fast-front`) | code đã land | trạng thái plan không thuộc việc của phiên này |

Ba việc M3, M4, đo đĩa **chưa có ai review độc lập**, chỉ có test và verify lúc land. Với M3, agent bị nhốt quyền vẫn
có thể tự giả một lần bấm duyệt, kể cả duyệt land.

##### Đang kẹt

- `fgos backlog checkpoint` chạy hàng chục phút và giữ slot merge của main (p-tzxd6f6fde; liên quan p-b2gs5epuy2,
  p-xyznocwbz2). Anh giao bên store; mô tả ở `handoff-261228-1120-slow-backlog-checkpoint.md`.
- Checkpoint còn từ chối `unknown-source` vì row `p-bxrrowpwra` (tạo trên máy `fg-server`) không có file row ở máy này.
- Vì hai việc trên, frontmatter ba plan vẫn hiện `draft` và các row chưa đóng.
- `plans/261226-1648-fast-p-elpp5kv3nx/plan.md` đang sửa dở trong main checkout, chưa đụng.

##### Đang tạm, phải nhớ gỡ

- `supervisor.maxDiscoveries: 0`: không mở việc tìm hiểu mới.
- `supervisor.fastLaneLeads: 0` (237a1bffdd): không mở lead fast-lane mới.
- Anh chưa bảo bật lại, nên cả hai còn nguyên.

##### Việc mã M và K3 còn lại

Theo ghi nhận 26/12, chưa kiểm lại hành vi: M1 (chưa thử hoãn xoay thật), M2 (chưa thấy release nào qua đường keeper),
K3 (chưa thử với agent thật), M8 (chưa đo trên lead thật), M9 (chờ xem plan lớn). Các row của M1, M2, M8 vẫn mở.

M5 (keeper đánh thức người hỏi, chăm lead), M6 (thiết kế lại Miu và supervisor), M7 (fast plan không lead), M10 (giới
hạn planner): chưa làm.

##### Còn mở khác

- Convention: p-aq3eeqr7wp; bằng chứng ở `research-261227-1449-convention-data-audit.md`.
- Thư mục build do agent tự tạo ngoài chỗ đã khai chưa được dọn tự động.
- Dọn tay còn lại: worktree `keeper-closes-noise` (công cụ từ chối vì có repo lồng bị ignore), thư mục
  `/home/vantt/fgos-build/disk-floor-per-filesystem` (40 GB, cargo từ chối), các worktree `verify-base-*`.
- `code:debug` chưa khai verify; chạy 0 test chưa bị coi là đỏ; worktree của unit đang chờ trả lời "đề sai" bị xoá thì
  việc kẹt.
- N1-N5, W4, H1 và nhóm "để sau" không đổi.

### A.10 Buổi bàn 2026-12-28 (lời mở đầu và bảng việc T1 đến T12 như lúc ghi)

### Thảo luận và việc phải làm 2026-12-28 (bản mới nhất)

Phần này ghi buổi bàn ngày 28/12 về chốt sổ, checkpoint và supervisor. Nó bổ sung mục "Trạng thái 2026-12-28 11:30".
Cập nhật cho mục đó: row `p-bxrrowpwra` đã được supervisor dựng lại và land (`ad27d4f68c`), nên lỗi
`unknown-source` không còn chặn.

#### 4. Việc phải làm

| Mã | Việc | Xong khi | Phụ thuộc | Row, người làm | Trạng thái |
|---|---|---|---|---|---|
| T1 | Checkpoint thôi duyệt cả lịch sử | xong dưới 60 giây, số tiến trình git có chặn | - | p-tzxd6f6fde, bên store | anh đã giao; `handoff-261228-1120-slow-backlog-checkpoint.md` |
| T2 | Nội dung row nằm trong store | máy khác ghi ra được row nó chưa từng thấy | - | p-e5hfbk7yuj, bên store | chưa làm |
| T3 | Mục hỏng không chặn mục khác; chỉ giữ slot merge lúc publish | mục sai được bỏ qua và nêu tên; land khác không đợi phần tính | T1 | p-e5hfbk7yuj | chưa làm |
| T4 | Đóng row dựa vào store, không đợi file plan | `backlog set done` chạy ngay sau khi plan `done` | - | p-e5hfbk7yuj | chưa làm |
| T5 | Head tự chốt sổ: quyền `backlog checkpoint` cho shaper, planner, lead; thêm bước vào skill; lệnh lâu chạy kiểu vé | planner đóng việc trọn vẹn khi không có supervisor hay Miu | T1 (chưa nhanh thì càng nhiều người kẹt) | p-e5hfbk7yuj | chưa làm |
| T6 | Sửa luật bắt nhờ khi đã có quyền (mở row, và rà chỗ tương tự) | không còn bước "nhờ" cho việc đã có quyền; sửa ở `core/instructions/` | - | chưa có row | chưa làm |
| T7 | Một tài liệu kết thúc cho mỗi vai: shaper, planner trước, rồi lead, worker | đọc một chỗ đủ mọi bước; bảng mục 3 làm đầu vào | T5, T6 | chưa có row | đã có bảng shaper, planner; chưa có lead, worker |
| T8 | Gỡ mâu thuẫn persona và skill supervisor về khởi động lead | ba tài liệu nói cùng một điều | - | p-zhrxtog5j2 | chưa làm |
| T9 | Xem lại toàn bộ giám sát; phần keeper đang quyết bước tiếp theo thì xét đưa ra prose | thiết kế được anh duyệt | - | p-zhrxtog5j2, discussion `ds-2codhmcri4` (chưa commit); đề nghị mở shaper | chưa làm |
| T10 | Đặt `watcher.notifyTo` | tin chỉ để biết thôi vào hàng đợi supervisor; cảnh báo supervisor kẹt tới được ai đó | - | cấu hình | chờ anh chọn người nhận (đề xuất Miu) |
| T11 | Bớt giới hạn sandbox: trả lời phân trang, lệnh lâu trả vé | hai loại friction trên thôi tăng | - | rà row sẵn có trước khi mở mới | chưa làm |
| T12 | Thư gửi `lead:SUPERVISOR` không tới: báo có thư mà đọc ra rỗng | tìm ra nguyên nhân | - | friction `mailbox-wake-typed-inbox-empty` | chưa làm |

Thứ tự đề xuất: T1, rồi T5 và T6 (gỡ chỗ đau nhất, việc nhỏ), rồi T2, T3, T4 (hạ tầng checkpoint), rồi T7, T8, T9.
T10 làm được ngay. T11 và T12 chen khi rảnh.

## Phụ lục B. Số đo và bằng chứng

<a id="h-do"></a>

### B.1 Điểm nghẽn đã đo (mục 6.3 và 6.3b, 2026-12-25)

#### 6.3 Điểm nghẽn đã đo (khối giờ lớn nhất, chưa lên plan)

Số từ ticket của 27 vai lead từ 17/12 (276 giờ, các khối chồng nhau một phần). `fgos land` **không** phải điểm nghẽn.

**C1. Phase bị park rồi nằm chờ (20 lần hơn 2 giờ, khoảng 125 giờ).** Cần kiểm trước.
- Nguyên nhân thấy: lỗi của chính fgOS (propose bị cắt hoặc từ chối không đọc được, cửa workflow case, test scan) hoặc
  chờ duyệt.
- Việc: lập danh sách từng lần park với nguyên nhân; kiểm lỗi nào còn sống (phần lớn là plan macOS ngày 17 đến 19/12);
  lỗi đang chặn phase được sửa trước việc khác và có người gỡ có tên; park có hạn và tự đánh thức đúng người.
- Xong khi: không còn lần chờ quá 2 giờ mà không ai biết mình phải gỡ.

**C2. `fgos release check` (42 lần, 50 giờ, trung vị 57 phút, lâu nhất 250).** Cần kiểm trước.
- Kết quả: 11 xanh, 7 đỏ có sẵn, 21 "đỏ mới", 3 không có phán quyết. Một test đỏ `introduced` ở 3 plan khác nhau.
  Một ghế gate nên xếp hàng (ước khoảng 20 giờ chờ, chưa kiểm).
- Việc: nêu tên và sửa test chập chờn; chạy lại riêng test đỏ trước khi kết luận là do plan; giao chủ cho đỏ sẵn trên
  trunk; đo phần chờ ghế; chỉ sau đó mới xét tăng ghế.
- Xong khi: "đỏ mới" giả gần bằng 0 và trung vị giảm rõ.

**C3. Unit không đạt (279 ticket `run`, 54 giờ, 94 thoát 0, 71 có finding).** Cần kiểm trước.
- Việc: phân loại 114 ticket còn lại (lỗi chạy, verify đỏ, từ chối policy, đĩa thấp); xác minh "unit verify 5/51" đo cái
  gì. Đính chính: verify của unit chạy **trên host, ngoài cage** (đã lần code), không phải trong sandbox như báo cáo
  24/12 viết. A1 có thể sửa phần lớn số này nhưng chưa chứng minh.
- Các sửa nhỏ ứng viên, mỗi cái kiểm còn xảy ra không rồi mới làm:
  - unit "không có gì phải sửa" không tính là thất bại;
  - vòng 2 nhận đủ finding và tên test đỏ (20 trên 40 brief vòng 2 trống finding);
  - seat có thư mục build và `/var/tmp` riêng ghi được;
  - `fgos coding test run` trong cage không ghi được file khoá;
  - lead tự chạy `cargo test --workspace` trong cage đỏ 67 test y như main, nên `child-verified` không đạt được.
- Xong khi: mọi lượt không đạt được phân loại, biết loại nào tốn nhiều giờ nhất, và loại đó đã được sửa.

**C4. Một việc bị kiểm và ghi sổ nhiều lần.** Chưa lên plan (A8 chỉ xử phần review).
- Kiểm plan: planner rồi lead. Lead chỉ kiểm lại khi main đổi đúng file plan nêu.
- Test: trong unit, cuối phase, sau mỗi wave, trước land, cổng cuối. Chốt mỗi loại bằng chứng một chỗ.
- Sổ sách (propose, mở case, xin mở rộng file, hỏi ticket, ghi trạng thái): máy tự ghi khi lead chạy lệnh.

*Đính chính 2026-12-25 (đo lại): "919 trên 1150" là verdict theo sự kiện, không phải theo wake; hàng đợi supervisor
lúc đo lại còn 1, không phải khoảng 139. Đã sửa C1 một phần và C5 một phần ở `speed/wake` (`2e6dc1a5bc`,
`12566fff34`). **Còn lại lớn nhất:** `lifts` là chữ tự do chiếm khoảng 1732/1966 giờ-phase của các lần chờ dài. Đề xuất
sau release: cửa ghi buộc `lifts` trỏ tới mã câu hỏi, plan hoặc row; chữ tự do bị từ chối.*

**C5. Supervisor thức vô ích (919 trên 1150 wake).** Theo dõi, khởi động lại, xếp lượt là việc của chương trình; lệnh
đọc hoặc bị từ chối không đánh thức supervisor; model chỉ được gọi khi cần phán đoán. Chưa lên plan.

**C6. Fast lane vẫn gần đủ nghi thức** (một ca mất 122 phút cho một bộ lọc; 17 fast plan bị rút so với 30 xong; trung vị
7,4 giờ). Chưa có thiết kế được anh chọn. Đo lại sau khi A xong rồi mới đề xuất.

**C7. Commit sổ sách làm main bận** (284 trên 405 lần land là plan và backlog; khoảng hai phần ba commit 7 ngày không
phải code). Chưa lên plan.

#### 6.3b Kết quả đo C1, C2, C3 (2026-12-25 10:20; chỉ máy fg-server2)

**C1, lead nằm chờ: 24 khoảng hơn 2 giờ, 148 giờ-lead (19 giờ là chủ ý).**

| Nguyên nhân | Giờ | Còn sống | Sửa nhỏ nhất, chứng minh |
|---|---|---|---|
| Cửa `workflow propose` hỏng (bị cắt 60 giây, trả lời quá lớn, test scan, thiếu lệnh cổng) | 64 | một phần | `VERB_TIMEOUT` ở `run-supervisor/rust/src/head_request.rs:44`: cho propose hạn riêng (`p-nozjvg2be3`). Trả lời quá lớn: `session-host/rust/src/forwarder.rs:581`, `supervisor plans` và `questions` mặc định chỉ việc đang mở (`p-3zmm5jihmg`, `p-sjjghrvsnu`). `p-l7tqnmzss3` đã sửa, đóng sau một lần chạy thật |
| Xin owner duyệt giữa chừng (frame, validate) | 15 | **có** | đưa frame vào câu duyệt trước `ready`, plan check từ chối nếu thiếu (`p-kkvgkh4roi`, trùng B3) |
| Chờ plan khác | 12 | cơ chế còn | xem mục đánh thức dưới |
| `--sync` bị chặn vì file skip-worktree | 11,5 | chưa kiểm (`p-e3arjew7jh`) | |
| Ít đĩa; ghế reviewer không đăng nhập được | 19 | không | |

Không ai được đánh thức vì: `lifts:` chỉ là chữ, không có event "điều kiện gỡ đã thoả" trong
`core/watcher/definitions/`; phase `parked` bị bỏ qua khi kiểm lead đứng yên (`watcher.rs:540`, `sources.rs:55`); hàng
đợi supervisor còn khoảng 139 event chưa xử. Sửa: một định nghĩa phát hiện "điều kiện gỡ đã thoả" (câu hỏi đã trả
lời, plan hoặc row đã `done`).

Đang chờ lúc đo: `261223-2330` (main vượt ba lần, chờ `q-frwbb3kw7i`), `261224-0738` (xếp sau 2330); trên fg-server
`q-g37sbnq2g7`, `q-cgjykctmht`.

**C2, `release check` (50 giờ).** Chờ ghế khoảng 20 giờ (suy ra); chạy lại cả bộ ở điểm rẽ nhánh 7,9 giờ; rust ở
đỉnh nhánh 13,5 giờ.

| # | Sửa | Lợi (ước) | Chỗ |
|---|---|---|---|
| R1 | Chỉ chạy lại test đỏ ở điểm rẽ nhánh | 6 đến 7 giờ, thêm khoảng 4 giờ hàng đợi | `session-host/rust/src/release.rs:1212-1300`, `domains/coding/rust/src/test/` |
| R2 | Test rust đỏ được thử lại một mình, qua thì ghi là flaky | 5 đến 10 giờ (suy ra) | `test/run.rs`. **Đổi điều cổng chứng nhận, cần anh quyết** |
| R3 | Sửa test chập chờn (`two_adds`, `p-ln6kvsltgm`), lỗ tiến trình còn sót, giao chủ cho đỏ trunk | vài giờ | |
| R4 | Rút ngắn pha rust (`worktree.rs` 139 giây) | tới 5 giờ (chưa đo) | |
| R5 | **Lỗi đúng sai:** đỏ không nêu tên test vẫn được trả `noNewRed: true` | không tính giờ | `release.rs:1281` |
| R6 | Ghế gate theo thứ tự đến (`p-2luzfkxkgd`); chưa thêm ghế | chống chờ 220 phút | `head_request.rs:3104-3200` |

**C3, lượt worker không đạt (281 ticket, 187 không đạt, 46 giờ).** "Verify 5/51" là `cargo test --workspace` thật trên
máy, không phải do sandbox.

| # | Nguyên nhân | Giờ | Sửa |
|---|---|---|---|
| U1 | Verify đỏ (46 lượt) | 19 | U1a: giữ tên test đỏ (`unit_run/verify.rs` chỉ giữ 20 dòng cuối) và ghi vào `unit-summary.json`. U1b: chỉ chạy test bị ảnh hưởng (A1). Nghi thư mục build chung giữa worktree (chưa chứng minh) |
| U2 | Producer báo `blocked` | 7 | phần lớn thiếu quyền hoặc ngoài phạm vi ghi; brief đừng giao việc chỉ host làm được |
| U3 | Hết quota OpenAI bị ghi là "không báo cáo" | 7 | thêm nhãn `codex error` trong `agent-protocol/rust/src/direct/mod.rs:199` |
| U4 | Timeout | 8 | phần lớn ngày 18/12, để theo dõi |
| U5 | Không có gì phải sửa bị tính là hỏng | 1,4 đến 3 | `settlement/evidence.rs:285`, tính merge `--sync` là bằng chứng |
| U6 | Mã lỗi ticket đánh lừa | 0 | `head_ticket.rs`, lấy lý do của ghế đầu tiên không đạt |

Đang sửa trực tiếp bằng agent: R1, R5, U1a, U3, U6 và hạn thời gian cho `propose`.

**Owner chốt 2026-12-25 11:09:** R2 = có (chạy lại một mình mà qua thì xanh, ghi là chập chờn); B3 = gộp frame vào lần
duyệt plan. Cả hai đang được sửa. B1 và B2 vẫn chưa chốt.

**Phát sinh 2026-12-25 11:28: test để lại rác làm cạn inode của `/tmp`** (tmpfs, 1 triệu inode, còn 94). Mọi lệnh
của phiên agent không khởi động được, và test của mọi phiên có thể đỏ giả. Đã dọn một phần theo lệnh owner; còn
khoảng 11.000 mục `fgos-*`. Việc: tìm các test không dọn thư mục tạm (nhiều nhất: `fgos-gt-gate`,
`fgos-doctor-supervisor`, `fgos-transport-round`, `fgos-head-req`), sửa để tự dọn, và cổng kiểm báo đỏ hạ tầng khi
hết inode thay vì đổ cho nhánh. Chưa làm.

**Phát sinh 2026-12-25 15:2x: owner cho quyền release mà phiên mở tay vẫn không chạy được.** `fgos release run` chỉ
nhận từ request socket của head (supervisor, secretary); quyền owner cấp trong chat không có đường vào. Phải đi nhờ Miu
hoặc đẩy supervisor, thư nằm chờ tới lượt công cụ kế của Miu. Việc: cho owner một cửa chạy release từ phiên mở tay
(hoặc thư yêu cầu release đánh thức được người chạy). Chưa làm.

**Release đạt 2026-12-25 17:51** (lượt 46 phút, sau ba lượt hỏng: 134, 16, 1 phút), gồm `a0b88d736e` và bản vá
`af094c48be`. Đã khai `runner.capabilities.code:implement.unitVerify: fgos coding test run` (`38079d03e4`); gỡ khoá
này trước khi kích hoạt bản release cũ hơn. **Chưa đo được tác dụng:** chưa có unit nào chạy với khoá mới. Đo lại
sau khi có vài plan chạy, so với mốc: release check trung vị 57 phút, chờ ghế khoảng 20 giờ/42 lượt, unit verify đạt
5/51.

### B.2 Thứ tự đề xuất và hướng sửa của bản soát đầu

Nguyên văn nằm ở mục 2.2 của file này.

<a id="h-t9"></a>

### B.3 T9: đối chiếu discussion `ds-2codhmcri4` với code trên main (2026-12-28)

Thảo luận mở ngày 26/12 về vai của watcher, keeper, supervisor. File đó chưa commit và chưa ghi các kết quả dưới đây.
Đối chiếu theo commit và code, chưa thử trên hệ đang chạy.

| # | Thứ tự làm trong thảo luận | Tình trạng | Bằng chứng, còn lại |
|---|---|---|---|
| 1 | Keeper không làm bước của case | xong | `3a9febe659`, `b3abbeb4e9` |
| 2 | Lệnh ngưng của owner được nhớ | xong | `3b2f9f249a`: phase đặt `parked`, release không bật lại lead. Row `p-qduhhgkhuq` chưa đóng |
| 3 | Release không xoay phiên | chưa | keeper vẫn xoay phiên khi có release (`rule_release_rotations`), trừ lead có mọi plan đã `parked`. Xoay không còn cắt cuộc nói chuyện đang dở (`6188b37351`) |
| 4 | Keeper tự nhắc lead, đóng sự kiện thừa | một nửa | đóng sự kiện đã làm (M4). Nhắc lead chưa: `lead-turn-ended` vẫn thành việc của supervisor |
| 5 | `widen` đọc bản ghi; cú bấm ở mọi phiên được tính | xong code | `bfad9410ce`; M3, chưa thử thật |

Ngoài thứ tự đó, trong hai bảng của thảo luận:

- Đã có: keeper chạy release theo yêu cầu, xoay phiên khi gần đầy token, đóng ticket có runner chết.
- Chưa: keeper đánh thức người hỏi khi câu hỏi có trả lời; bật lại phiên chết ngoài lead; chuyển việc tất định của
  supervisor xuống keeper. Hai việc đầu nằm trong M5.

Lưu ý khi bàn tiếp:

- Bảng quyền của thảo luận khuyên không cấp thêm `checkpoint` cho lead. Nguyên tắc chốt 28/12 (người làm chính đủ quyền)
  và việc T5 ngược lại, nên dòng đó phải sửa.
- "Nhắc mấy lần rồi đưa lên supervisor" là quy trình, nên viết trong prose; code chỉ cung cấp lệnh gõ vào phiên và kiểm
  phiên có rảnh không.

## Phụ lục C. Bảng việc nguyên văn của bản trước (25/12)

### C.1 Kiểm thử theo dự án (mục 6.4)

#### 6.4 Kiểm thử và kiến thức theo từng dự án (anh nêu 2026-12-25; chưa lên plan, chưa mở dòng backlog theo ý anh)

Vấn đề: mỗi dự án có framework, tool, cách test khác nhau; phải tuỳ biến được, tới được worker, không hardcode trong
Rust. A1 mới giải phần "lệnh".

| # | Việc | Chi tiết |
|---|---|---|
| D1 | Hợp đồng verify | Harness đưa cho lệnh của dự án điểm rẽ nhánh và danh sách file đổi (hiện không đưa). Lệnh trả đạt hay không **và số test đã chạy**; chạy 0 test không được tính là xanh. Dự án tự chọn test bằng script của mình |
| D2 | Node và Cargo thành adapter | `fgos coding test` (`domains/coding/rust/src/test/`) chỉ hiểu Node và Cargo; giữ làm hai adapter của hợp đồng D1, không thêm ngôn ngữ vào Rust. Dự án không khai gì phải bị báo rõ, không xanh rỗng |
| D3 | Kiến thức test của dự án tới worker | Framework, fixture, bẫy nằm trong skill hoặc hướng dẫn của dự án. **Cần kiểm trước:** cửa nào để dự án thêm vào ngữ cảnh worker mà không chép đè cả workflow (`fgos/agents`, project workflow, instruction unit theo `when`) |
| D4 | Công cụ theo dự án | Đã có: capability và provider trong cấu hình. Kiểm lại khi làm D3 rằng worker biết dùng |

### C.2 Trả domain về đúng chỗ (mục 6.5)

#### 6.5 Trả domain về đúng chỗ (chưa lên plan)

| # | Việc | Chi tiết |
|---|---|---|
| E1 | Bỏ capability gắn cứng khỏi lõi | `propose/mod.rs` gắn `code:implement` cho cổng cuối, `review` và `advise` cho hai lượt đọc, đòi `verify` cho mọi domain có ghi. Chuyển vào khai báo của pack |
| E2 | Bỏ test scan khỏi lõi | `expansions`, `test-scan-too-wide` là chuyên môn coding; lead từng bị park vì lỗi ở đây (xem thêm row `p-pcen5sar2j`) |
| E3 | Git là một adapter | case buộc vào git worktree (RUL-WF-27); domain không dùng git chưa có chỗ đứng |
| E4 | Tài liệu và persona chung hết giả định coding | `leading-a-plan.md` nói worktree, nhánh, footprint, land; `lead.yaml` nói worktree và land; `core/agents/researcher.yaml` liệt kê skill của coding |
| E5 | Cổng cuối khai trên activity integrate | row có sẵn `p-bii76twi4s`; cần anh duyệt vì đổi một luật khoá |
| E6 | Cho lead dẫn một domain thứ hai | marketing và council không có `registry.yaml`; làm một workflow có route thật **trước** khi trừu tượng hoá E1 đến E4 quá xa |

### C.3 Người dẫn hai tầng và phát hiện khi porting marketing (mục 6.5b)

#### 6.5b Người dẫn hai tầng, gồm cả shaper và planner (anh nêu 2026-12-25 11:18; chưa lên plan)

| # | Việc |
|---|---|
| S1 | Shaper và planner chung cũng đọc `fgos-leading` (nhánh `lead-skills` mới chỉ dặn skill shaping, planning của coding) |
| S2 | Tách tay nghề dẫn thảo luận ra khỏi luật vận hành trong `fgos-shaping` (file, save, land) |
| S3 | Shaper được phán lại domain khi thảo luận lộ ra khác; một chủ đề chạm hai domain thì nạp cả hai, mỗi quyết định ghi thuộc domain nào |
| S4 | Marketing chưa có workflow `shape` và lớp phủ thảo luận; chỉ viết khi có chỗ khác thật so với bản chung |

**Phát hiện khi porting marketing, 2026-12-25 (nhánh `marketing-port/slice1`):**

| # | Việc | Tình trạng |
|---|---|---|
| W1 | Task-spec của step không tới worker: `unit_fields_of_template` làm rơi `taskSpec`. Đúng cho mọi domain, kể cả coding | đã kiểm trong code; đang sửa trên nhánh engine |
| W2 | Skill của step không tới worker trên đường unit (đường `discovery` thì có). **Luật owner 2026-12-25:** workflow là cửa vào của mảnh việc; mọi thứ nó gọi tên phải được engine nạp, giao, và biết vận hành; gọi tên thứ không có thì compile từ chối | đang sửa trên nhánh engine |
| W5 | Workflow phải gọi tên skill lead của domain cho người chạy nó (`runner`), thay cho dòng viết tay trong skill shaping/planning/delivering | chờ W1, W2 |
| W6 | Đã giao task-spec, skill (`0210faa4cc`). Còn: worker không được nhận skill của người dẫn; 5 persona được gọi tên mà không tồn tại (`advisor`, `panelist`, `synthesizer`, `critic`, `brand-guardian`) | đang sửa trên nhánh engine |
| W3 | Doctor trial binding không chịu được unit có `verify` | đang sửa trên nhánh marketing |
| W4 | `--context-ref` chỉ tới step đầu; `marketing:*` chưa đăng ký capability | chưa làm |

### C.4 Doctrine của worker, coach, ASC (mục 6.5c đến 6.5f)

#### 6.5c Doctrine của worker ở ngoài engine (anh chốt hướng 2026-12-25; làm sau khi ghép các nhánh)

Anh: engine không đưa rule vào code, chỉ chép; engine giữ việc tất định.

| # | Việc |
|---|---|
| K1 | Đơn vị chỉ dẫn cho worker, **dùng cơ chế instruction units có sẵn** (`core/instructions`, `domains/<d>/instructions`, `.fgos/instructions`), không thêm loại file mới. Nói cách cư xử: tự quyết gì, trả lên gì, khi nào nói đề sai. Chưa kiểm cơ chế ghép có hỗ trợ người nhận là worker |
| K2 | Engine chỉ tìm, chép vào lời giao, kiểm dạng kết quả, rẽ đường theo trường |
| K3 | Trường "đề sai" trong kết quả: có thì dừng mảnh, đưa lên lead, không tính là hỏng; lead phải trả lời |
| K4 | Chuyển các câu viết cứng trong `assignment/builder.rs` (không commit, `needsWrites`, không gọi verb vòng đời) ra file, xoá bản trong code |
| K5 | Persona ghi rõ tự quyết gì, trả lên gì |

Khuôn có sẵn để dựa: `contractTemplate` dựng lời giao từ mẫu ngoài code.

#### 6.5d Lead làm coach tại hiện trường (anh duyệt 2026-12-25)

Đã thêm mục "Coach while you lead" vào `fgos-leading` (`87554f5a4b`, nhánh skill). Đã kiểm đường ghi: **phát hiện hay
chưa có chỗ ghi nào tới được coach.** `friction record` chỉ có loại trở ngại (bug, instability, missing, awkward,
doc); coach đọc friction, observe, câu trả lời của owner và một số transcript; `fgos-coding-knowledge` chỉ chạy ở bước
retrospective của item và không nhận báo cáo đóng plan làm bằng chứng. Chờ anh quyết: thêm loại `lesson` vào friction
(đề xuất), hay cách khác.

**Anh chốt 2026-12-25: đổi `friction` thành `lesson`, một verb.** Làm ngay sau khi ghép các nhánh.

| # | Việc |
|---|---|
| N1 | Verb, contract, code, skill, instruction, test đổi sang `lesson`; xoá tên cũ, không alias |
| N2 | Phân loại bằng `--kind` có sẵn, thêm một giá trị cho điều hay (đề xuất `practice`) |
| N3 | Bản ghi đã lưu (`fgos.friction.*`, hơn 2.800 dòng) không sửa; đọc nhận cả hai tên; trường `frictions` trong result claim của run đang dở vẫn nhận |
| N4 | Coach tách điều hay khỏi trở ngại khi xếp hạng |
| N5 | Skill `fgos-leading` mục "Coach while you lead" ghi rõ cách ghi |

#### 6.5e Worker chỉ nạp thứ của fgOS (làm sau khi ghép; chi tiết: `analysis-261225-1214-worker-ambient-instructions.md`)

#### 6.5f Toàn bộ lời giao worker đi qua ASC (đang làm, nhánh `asc/worker-brief`)

Anh chốt 2026-12-25: một cửa ASC cho mọi lời giao; luật worker của fgOS đi theo **bộ luật lõi đã biên dịch trong
release**, ASC ghép với bộ của dự án (phương án A). Engine nói tình huống và tên được gọi, không nắm doctrine. Còn để
sau: ACE lập mục lục task-spec, persona, skill; thêm dữ kiện `lượt thứ mấy` và `loại ghế` (chưa chốt).

### C.5 Dọn workflow, công cụ soạn, an toàn, việc lẻ (mục 6.6 đến 6.10)

#### 6.6 Dọn workflow và task-spec (chưa lên plan)

| # | Việc |
|---|---|
| F1 | Task-spec còn tên chặng cũ (`discovery`, `executing`, `planning`); đổi theo tên đang dùng |
| F2 | `approve-merge.md` không workflow coding nào nêu; kiểm người dùng ngoài workflow rồi xoá hoặc nối lại (liên quan B1) |
| F3 | Bảng Collaboration của mọi task-spec lặp workflow; phần "ai gọi ai, lúc nào" chuyển về workflow |
| F4 | `implement-item` nói rủi ro không quyết việc review, `deliver` gắn cố định `reviewed`; chốt một cách và chọn pattern, ghế theo rủi ro (nhỏ: một viết một review; contract, khoá, git, quyền: thêm red-team; thiết kế mơ hồ: panel trước khi viết) |
| F5 | Persona cho các workflow còn lại: discover (`researcher`), plan (`code-reviewer` cho validate, `researcher` cho scout), review, retro (`docs-manager`); bảng đề xuất ở bản nháp persona |
| F6 | Skill step (shaping, planning, delivering) còn chứa thứ tự và lệnh: rà theo ranh giới ở 6.0 |

#### 6.7 Công cụ soạn mảnh việc (anh đề xuất; làm sau khi A đã chạy thật)

| # | Việc | Chi tiết |
|---|---|---|
| G1 | Skill soạn việc | Dẫn người soạn: việc này sợ gì, bằng chứng là gì, rào nào thật cần, câu này thuộc workflow, task-spec, skill hay persona. Xây trên `core/skills/fgos-workflow/references/quality-standard.md` đã có, không viết bộ mới |
| G2 | Cưỡng chế trong `compile` | Ngoài A4: mỗi việc trỏ tới task-spec, skill, persona có thật và được dùng thật; điều kiện đóng phải đạt được |
| G3 | Chứng minh trước khi nói "độc nhất" | Chưa khảo sát hệ khác |

#### 6.8 An toàn và quyền (chưa lên plan, độc lập với tốc độ)

- H1. Trong cage mạng mở, `~/.ssh` và `~/.config/gh` đọc được (`p-jqecyf6na2`, `p-x4qeqdvfl5`). Che hai chỗ này sau khi
  kiểm việc push đi đường nào. **Cần kiểm trước:** chưa thử trực tiếp trên phiên bị cage.
- H2. Verb chưa có dòng quyền thành câu hỏi cho owner; nên chạy trong cage hoặc từ chối kèm lý do, chỉ `ask` cho việc
  không đảo được.
- H3. Verify chạy code của nhánh (test, build script) ngoài cage. Đã đúng từ trước với `cargo test`; ghi nhận, chưa có
  phương án.

#### 6.9 Lỗi và việc lẻ gặp trong lúc làm

- I1. Truy vấn đo thời gian land hỏng (friction `observe-definition-undeclared-attr`).
- I2. `fgos events export` bị kill, chưa rõ nguyên nhân.
- I3. Plan trỏ tới dòng backlog mà file dòng chưa lên main thì mọi checkpoint bị từ chối (`p-xq3shspjlt`). Lần này đã
  tự hết nhờ checkpoint `1e6966f782`.
- I4. Đo chất lượng từng model trước khi giao việc cho model rẻ: Deepseek 85/375, Gemini 265/601, nhưng lẫn lỗi hạ tầng
  và hết quota.
- I5. Liên quan việc lead chọn người làm: row `p-56oslt7ejt`.

#### 6.10 Đã rút hoặc đã bỏ, đừng làm lại nếu không có số mới

