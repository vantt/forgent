# Archon, làm mới ngày 2026-12-24: so sánh với fgOS và đi sâu vào workflow

Nguồn đã đọc: `gh api` trên `coleam00/Archon` (nhánh `dev`, commit `4b8f34978325`, 2026-12-23) và
`dynamous-community/archon-software-factory` (nhánh `main`, 2026-12-22, đã tải về đọc 10 trong 31 file workflow:
`build`, `stage-build`, `stage-check`, `review`, `verdict`, `landgate`, cùng `pack.yaml` và `how-it-works.md`);
phía fgOS: `domains/coding/workflows/{deliver,review,plan}.yaml` và `domains/coding/task-specs/review-item.md`.
Chưa đọc mã engine Archon, và chưa đọc `drain`, `split`, `land`, `landed`, `plan`, `link`, `triage` của gói mới.
Điểm số là phán đoán, không đo chạy thật.

> **Cập nhật 2026-12-25:** đã đọc đủ 36 workflow của gói mới (kể cả `drain`, `split`, `land`, `landed`, `landgate`, `link`, `triage`, `plan`) và ghi vào kho distill; xem §9. Câu "chưa đọc" ở trên và ở §5 là của ngày 12-24.

## 1. Điều đã đổi so với báo cáo cũ

| Báo cáo cũ nói | Hiện tại (đã kiểm) |
|---|---|
| Gói `sdlc` tự ghi deprecated, "chưa kiểm gói thay thế" | Đúng. `pack.yaml` ghi sẽ bị gỡ. Thay bằng `dynamous-community/archon-software-factory` (MIT, 48 sao, 31 workflow). Gói cũ đông lạnh ở `Wirasm/archon-sdlc-pack` |
| Archon là "harness builder" cho coding | Nay là **factory builder**: engine chạy YAML workflow cho mọi quy trình; SDLC chỉ là nhà máy đầu. Cốt lõi nhỏ (engine, cách ly, trạng thái bền, hàng đợi attention, audit); mọi thứ ra ngoài cắm qua plugin |
| Điểm 15/16 của fgOPC | Chấm cho gói `sdlc` cũ. Gói mới chưa được chấm |
| **fgOS chỉ có verdict `APPROVED`/`REJECT`** (báo cáo forgent 2026-12-18, mục "BỎ" số 1) | **Sai ở thời điểm này.** Commit `229a9b8f74` đã cho `review-item` trả bảng finding `{id, severity P0-P3, route, evidence, disposition}`; chỉ P0/P1 mở mới chặn merge. Điều học "bảng finding" đã được nhận một phần, xem mục 4 |

## 2. Bảng so sánh tổng thể (đã cập nhật)

| Chiều | Archon (engine + Software Factory) | fgOS |
|---|---|---|
| Định vị | Công cụ dựng "nhà máy" cho mọi quy trình có bước, kiểm tra, quyết định | Nền tảng cho agent app; phát triển dự án khác và vận hành workflow nghiệp vụ, không tự phát triển chính nó (D-ADR0035) |
| Ai điều khiển luồng | **Engine chạy đồ thị**; agent chỉ là nút lá. Luồng giữa các giai đoạn nằm trong `bindings` của pack (sự kiện `run_ended` kích giai đoạn kế) | **Một head LLM (lead) dẫn**, bị chặn bởi guard. Workflow là "guide": milestone, activity, decision `should`/`mayInstead`, luật `must` |
| Đơn vị workflow | ~31 workflow nhỏ (`stage-build`, `stage-check`, `landgate`...), mỗi cái 2-30 KB, ghép bằng `include:` và bindings | 8 workflow lớn (`deliver`, `plan`, `shape`, `discover`, `investigate`, `review`, `retro`, `cleanup`), 1,5-5,7 KB mỗi cái; nhỏ vì chi tiết nằm ở task-spec và skill |
| Nguồn sự thật | Issue tracker + DB engine (SQLite/Postgres). Item có `key`; trạng thái giữ bằng lịch sử run (`history_of`, `result_of`) | Event store là chân lý, markdown chỉ là bản render (L3). Backlog qua `fgos backlog`; id mint qua `fgos identity mint` |
| "Xong" do ai quyết | Code: lệnh `until_bash`, script `limit`/`scope`/`ending`; cổng land đọc verdict + CI tại đúng head | Guard: `verify-receipt` gắn digest cây, `human-consent` gắn digest, `platform:approve-door`; `fgos release check` trả `noNewRed` |
| Vòng sửa | Khai báo bằng số: `limit: { starts: 2, reset_on: plan }`; vòng thứ ba thành ask; một "vòng thu hẹp" tự lấy một lần | Chỉ có ngân sách khung `fallbackPerSeat: 2`, `deviationsBeforeAsk: 2`; `deliver.yaml` không có trần số vòng fix/review |
| Review | 3 kiểm tra chạy song song, ngữ cảnh mới: review, tests, product. Rồi một nút `verdict` gộp, **không đọc code, chỉ tin báo cáo** | Một `review-item` (seat reviewer, `independence-blind`), bảng finding có severity/route/disposition; không có kiểm tra test và product riêng |
| Hỏi người | Mỗi ask mang danh sách lựa chọn `{id, label, does, cost}`; id người chọn **quyết giai đoạn nào chạy tiếp** | Mẫu 5 phần (hiện trạng, nguyên nhân, phương án kèm chi phí, khuyến nghị, phạm vi); trả lời đi qua question store, lead quyết bước kế |
| Merge | Cổng `landgate`, mặc định `shadow` (luôn hỏi, ghi lại điều chính sách sẽ làm); `policy` mới tự land | Land là giao dịch tối thiểu, merge consent gắn digest; không có "tự merge theo loại" |
| Việc phát hiện thêm | Hàng đợi `discoveries`: file/track/drop; mỗi review có trường `noticed` tách khỏi finding | `discoveredFrom` có cấu trúc (RUL45); chưa có trường `noticed` riêng trong review |
| Cách ly và an toàn | Worktree riêng cho mỗi run; chưa thấy xử lý nội dung không tin cậy; không giới hạn tool theo node | Sandbox chứng minh bằng 9 probe, fail-closed; Untrusted Input; `write-scope-isolation` |
| Đo lường | `metric-views.json`, bộ `eval-review`/`eval-round` đo chính các trạm | `fgos metrics`, `fgos friction`; chưa có bench cho reviewer |
| Cấu hình | Mặc định trong pack, dự án ghi đè ở `.archon/packs/sdlc.yaml` và `policy/*.md`; mọi trạm nhận `*_policy` | Config standard + schema, một cửa; project ghi đè global |
| Mô hình | Vai theo tầng ngay trong workflow: `model: ['@reviewer', large]`, `['@verdict', medium]` | Persona + seat-binding; workflow không ghim model (quy tắc "never pin infrastructure") |
| Điểm yếu | Chính sách văn xuôi cho LLM; file lớn (`review-synthesize.md` 37 KB); gói ít tuổi; nhiều giai đoạn nên khó nhìn toàn cục | Chậm; luồng phụ thuộc phán đoán lead trong khung guard |

Điểm theo tầng (tất định / nhanh / rõ ràng, thang 5, báo cáo forgent 2026-12-18, chấm gói `sdlc` cũ):
Điều phối fgOS 5/3/4 và Archon 3/4/4; Workflow fgOS 5/3-4/4 và Archon 4/4/4. Chưa chấm lại cho gói mới.

## 3. Đi sâu vào workflow

### 3.1 Mô hình của Archon: giai đoạn nhỏ, nối bằng sự kiện

Một giai đoạn (`stage-build`, `stage-check`, `landgate`...) là một workflow riêng chạy một lần rồi **kết thúc bằng một kết quả có kiểu**
(`outcome` thuộc một tập đóng, ví dụ `built | built_for_host | built_for_land | replan | ask`). Giai đoạn kế **không** nằm trong workflow:
nó nằm trong `bindings` của `pack.yaml`, ví dụ `stage-check-after-build` đọc `run_ended: { workflow: stage-build, outcome: built }`
và nhận đầu vào từ kết quả (`change: { result: /change }`). Mỗi binding khai `capacity`, `overlap: queue|skip`, và `limit`.
Có 86 binding, nên bản đồ luồng nằm ở một chỗ và đọc được như bảng định tuyến.

Các cơ chế đáng chú ý, đều thấy trong file đã đọc:

1. **Vòng lặp là đếm lần khởi động giai đoạn, không phải vòng lặp trong mã.** `stage-build-after-check` có `limit: { starts: 2, reset_on: plan }`:
   engine đếm số lần builder được khởi động lại vì check trả về, từ lần plan gần nhất, và từ chối lần thứ ba. Giai đoạn check đọc số đếm đó
   (`script: limit`) và khi hết lượt thì **đổi kết quả thành `ask`** thay vì bị engine từ chối, nên không có lỗi nào bị nuốt.
2. **Hết lượt thì một agent nhỏ phân xử** (`exhausted`, tầng `@judge` medium, chạy `when: limit == used_up`): đọc những gì còn lại, khuyến nghị một
   lựa chọn. Nếu thấy một "vòng thu hẹp" (chỉ sửa đúng điều đã nêu) là đủ, giai đoạn **tự lấy vòng đó một lần**, rồi mới hỏi người.
3. **Mỗi ask mang bảng lựa chọn** `returns.options`: `id`, `label`, `does` (việc gì sẽ xảy ra), `cost`. Các id (`send-back`, `one-more-round`,
   `replan`, `take-as-is`, `drop`, `reshape`) là chìa khóa của các binding `*-after-answers`: **câu trả lời của người chính là cạnh của đồ thị**.
4. **Phiên làm việc liên tục** (`context: same`): lần build đầu và mọi lần sửa sau là cùng một nút, nên builder nhớ thay đổi của mình. Ghi chú trong file nói
   rõ không được tách nút "fix" riêng vì sẽ mất ngữ cảnh. Còn các nút kiểm tra thì `context: fresh`.
5. **Vòng sau đọc ít hơn.** Nút `scope` (script, không LLM) tính từ git: vòng đầu đọc cả thay đổi; vòng sau chỉ đọc file có **dòng của chính thay đổi** đổi
   kể từ commit vòng trước (merge nhánh nền không tính). Chỉ đổi test thì chỉ chạy test check; chỉ đổi docs thì chỉ chạy product check.
   Nút `reports` ghi rõ "không chạy vòng này" để verdict không hiểu im lặng là đồng ý.
6. **Hợp đồng đầu ra là schema chặt, có thể thử lại đúng lúc.** `output_format` với `additionalProperties: false`, `retry: { max_attempts: 2, on_error: schema_unmet }`:
   trả lời sai schema được thử lại một lần, còn lỗi không rõ (ví dụ cắt ở giới hạn đầu ra) thì không.
7. **`mutates_checkout: false`** khai trên nút chỉ đọc; `trigger_rule: none_failed_min_one_success` để nút gộp vẫn chạy khi nhánh `when:` bị bỏ qua,
   nhưng không chạy khi nhánh trước thất bại.
8. **Tầng model theo vai** ngay trong file (`['@reviewer', large]`, `['@verdict', medium]`, `['@judge', medium]`): việc nhẹ dùng model nhẹ.

### 3.2 Chuỗi giao hàng của Archon (đã đọc)

`plan` → `stage-build` (mở PR nháp) → `stage-check` (review ‖ tests ‖ product → `verdict`) → `stage-host` (CI và review trên PR) → `landgate` → `land` → `landed` → `discoveries`.
Mỗi mũi tên là một binding. Quay lui có tên: check `return` → build (tối đa 2 lần mỗi lần plan), `replan` → plan (một lần), host `return` → build, land phát hiện nhánh tụt hậu → `catchup`.

**Chất lượng của review** (đáng học nhất, từ `review.yaml`):
- `item_lines`: mỗi **dòng nghiệm thu** của item có một mục `{line, verdict: met|not_met|not_checked, how, evidence: ran|read|none}`.
- Mỗi finding bắt buộc có `evidence` + `evidence_kind: ran|read`, `cost_to_leave`, `disagrees_with` (phía kia của một đường nối), `met_in` (lỗi hành vi chỉ tính
  khi chỉ ra được ca xảy ra; nếu không thì là ghi chú) và **`if_wrong`** (nếu finding này sai thì sẽ thấy gì, và đã nhìn chưa).
- Tách ba loại: `findings` (phải sửa), `noticed` (lỗi không do thay đổi này gây ra, báo cho dự án), `notes`.
- Bắt buộc khai `least_sure` (kể cả khi approve), `safety_net` (nếu bỏ sót thì kiểm tra nào của dự án sẽ bắt), `not_checked`.
- `verdict` gộp ba báo cáo, **không đọc code**, phân từng thứ thành `inside` (item chưa đạt, trích lời item) hoặc `caused_by` (thay đổi tự gây ra điều item không đòi), và kèm `growth` (thay đổi phình ra thế nào qua các vòng).

**Cổng land** (`landgate.yaml`): mặc định `land_gate: shadow`, luôn hỏi người nhưng ghi lại điều chính sách *sẽ* làm; sang `policy` mới tự land. Lời đáp `land` trước đó
còn hiệu lực (chỉ có merge nhánh nền thêm vào) thì được thực hiện một lần, không hỏi lại.

### 3.3 Mô hình của fgOS: một cuốn hướng dẫn và các guard

`deliver.yaml` là một `kind: guide` do **một head (lead)** chạy. Nó khai: `milestones` (mỗi cái có đối tượng, bằng chứng, ai chấp nhận), `activities` (điều kiện vào `entry` và `produces`, `effects: writes|none`),
`decisions` (`should` kèm lý do, `mayInstead`, `listedRoutesOnly`), `must` (guard: `verify-receipt`, `human-consent`, `write-scope-isolation`, `platform:approve-door`) và `unenforced` (điều không kiểm được bằng máy, ghi rõ).
Luồng: `check-plan` → `implement-item` (reviewed) → `verify` → `integrate` → `approve` (consent gắn digest cây) → `merged`. Lead chọn thứ tự trong khung; guard từ chối bước sai.

Điểm khác cốt lõi: Archon **đặt trình tự vào mã** (binding + script) và coi agent là việc con; fgOS **đặt trình tự vào một agent dẫn** nhưng khóa **bằng chứng** bằng guard.

| Câu hỏi | Archon | fgOS |
|---|---|---|
| Sai thứ tự bước thì sao | Không thể: không có binding thì không chạy | Lead có thể đi lối khác; guard chỉ chặn cái nằm trong `must` |
| Một bước hỏng giữa chừng | Run kết thúc với outcome có kiểu; binding kế quyết | Lead thấy và xử; `fallbackPerSeat`, `deviationsBeforeAsk` giới hạn |
| Bằng chứng "đã test" | Nút `tests` + CI tại đúng head, đọc bởi `verdict` | `verify-receipt` gắn digest cây; `review-item` phải dẫn diff và kết quả verify (RUL-WF-43) |
| Thêm một bước mới | Thêm workflow + binding (hai chỗ, nhưng đều là dữ liệu) | Thêm activity + task-spec + skill; admission rule kiểm |
| Chi phí khi sai | Thấp: vòng đã đếm, cắt đúng chỗ | Có thể cao nếu lead lạc hướng; bù bằng guard cứng ở các milestone |

### 3.4 Nhận định

- Archon mạnh ở **hình dạng của luồng**: giai đoạn nhỏ, kết quả có kiểu, vòng đếm được, câu trả lời của người là cạnh đồ thị, vòng sau đọc ít hơn.
- fgOS mạnh ở **tính đúng của bằng chứng**: guard gắn digest cây, cách ly seat review, land không chạy lệnh nào. Archon chưa có tương đương (chỉ thấy "đọc verdict + CI tại head").
- Hai bên không loại trừ nhau về ý tưởng. Cái đổi lại được trong fgOS mà **không đắp thêm cơ chế** (L10, RUL104) là các trường và con số trong cửa sẵn có, không phải một engine đồ thị mới.

## 4. Điều nên học, cập nhật sau khi đọc workflow

| # | Điều học | Từ đâu | Cách nhỏ nhất ở fgOS | Trạng thái so với fgOS hôm nay |
|---|---|---|---|---|
| 1 | Bảng finding có phân xử | `review.yaml`, `verdict.yaml` | Đã có `{id, severity, route, evidence, disposition}` (commit `229a9b8f74`) | **Đã nhận phần lớn.** Còn thiếu `if_wrong`, `met_in`, `cost_to_leave`, `evidence_kind: ran|read` |
| 2 | `item_lines`: mỗi dòng nghiệm thu có verdict + bằng chứng `ran|read` | `review.yaml` | Thêm vào output của `review-item`; khớp tiêu chí `[core]`/`[debt-ok]` của plan | **Chưa có.** Độ tin cậy cao |
| 3 | Tách `findings` / `noticed` / `notes` và `inside` / `caused_by` | `review.yaml`, `verdict.yaml` | Thêm trường `noticed` vào review; kênh sẵn có cho việc phát hiện thêm là RUL45 (báo cáo việc worker phát hiện: một lần mỗi run, an toàn khi lỗi, không tin cậy, có trần và khử trùng); fgOS **không** có cửa `discoveredFrom` (đã sửa ngày 2026-12-25) | Chưa có |
| 4 | Vòng sửa đếm được và hết vòng thì hỏi theo mẫu | `limit: {starts, reset_on}` | Khóa `maxFixRounds`/`reset_on` ở `deliver.yaml`; hết thì admission hỏi owner theo mẫu 5 phần | Có **ngân sách phê duyệt trước** (`fix_per_slice` theo rigor trong `propose/frame.rs`: high/critical 1, còn lại 0, cộng vào trần `dispatches`); chưa có bộ đếm lúc chạy và chưa có `reset_on` |
| 5 | Vòng sau chỉ đọc phần đổi, bỏ kiểm tra không liên quan | nút `scope` | Một check máy trong `fgos coding test run --base`/review scope; không dùng LLM | Chưa kiểm fgOS có làm chưa |
| 6 | Ask có lựa chọn `{id, does, cost}` và id chọn quyết bước kế | `returns.options` | Mẫu câu hỏi 5 phần đã có chi phí; thiếu việc **gắn mỗi lựa chọn với một hành động có tên** | Một phần |
| 7 | Phiên liên tục cho builder qua các vòng sửa (`context: same`) | `stage-build.yaml` | `fix-verify-red` nối phiên với `implement-item` của cùng slice | Chưa kiểm |
| 8 | Cổng ở chế độ `shadow` trước khi bật | `landgate.yaml` | Ghi lại điều chính sách *sẽ* làm vào receipt khi land vẫn hỏi; đo trước khi bật | Chưa có; chỉ liên quan khi có "tự merge theo loại" |
| 9 | Tầng model theo vai ngay ở bước | `model: ['@verdict', medium]` | Qua seat-binding, không ghim trong workflow (đã đúng quy tắc) | Không nhận cách ghim trong workflow |
| 10 | `least_sure`, `safety_net`, `not_checked` bắt buộc | `review.yaml` | Ba dòng trong báo cáo review | Chưa có |
| 12 | `origin` của lỗi đỏ (`red_cause`) | `release check` của fgOS | Đã làm: `Origin` introduced/inherited/environment/incomplete và `noNewRed` (commit `71007a5782`, p-fitrhijwu5) | **Đã có trên main**; báo cáo forgent 12-18 còn ghi là thiếu |
| 11 | Bench đo chính reviewer (`eval-review`, `eval-review-case`) | gói mới | Bộ PR mẫu có lỗi biết trước | Chưa có |

**Không nhận:** LLM đọc chính sách văn xuôi để quyết merge; trình tự đặt hoàn toàn trong binding (sẽ là một engine mới cạnh `fgos workflow`, trái L10); kênh Slack/email leo thang.
**Giữ và làm tốt hơn:** guard gắn digest cây, `independence-blind`, land không chạy lệnh nào, sandbox có probe.

## 5. Chưa kiểm chứng

- Chưa đọc mã engine, và 21 trong 31 workflow của gói mới (nhất là `drain`, `split`, `land`, `landed`, `link`, `triage`, `plan`).
- Số "363 trên 524 PR" là lời của Archon, chưa xác minh.
- Chưa kiểm fgOS đã có nối phiên cho vòng sửa, thu hẹp phạm vi đọc ở vòng sau, và `origin` của lỗi đỏ ở mức nào (báo cáo `release check` có nhãn origin theo luật DoD).
- Gói mới 48 sao, ít lịch sử; độ bền chưa biết.

## 6. Câu hỏi còn mở cho chủ

- Có muốn mở row backlog cho các điều học 2, 3, 4 (những điều ít tốn nhất, độ tin cậy cao) không? Tôi đề xuất gom thành một plan nhỏ về hợp đồng `review-item` và trần vòng sửa.
- Có muốn tôi đọc tiếp 21 workflow còn lại (ưu tiên `drain`, `split`, `land`) để hoàn tất phần workflow không?

## 7. Phần vận hành (chạy hằng ngày)

Nguồn: `pack.yaml` (bindings), README mục "Run it day to day", các workflow `drain`, `order`, `catchup`, `discoveries` của gói Archon;
`core/config-standard/{scheduler,watcher,supervisor,workerSlots,secretary}.yaml` và `core/watcher/definitions` của fgOS.

| Chức năng vận hành | Archon | fgOS | Nhận xét |
|---|---|---|---|
| Việc vào bằng đường nào | Work order (`trigger fire`), nhãn `factory` trên issue, nhãn `factory-review` trên PR, `drain` | Owner nói với secretary, secretary mở row backlog; shaper, planner | Archon có cửa vào từ forge; fgOS chỉ qua người |
| Giai đoạn kế khởi động thế nào | Sự kiện `run_ended` trong 86 binding; engine đếm và từ chối vượt `limit` | Watcher phát hiện (không LLM), keeper hành động, supervisor admit plan và mở lead | Hai bên đều tách "phát hiện" khỏi "hành động"; fgOS tách thành ba vai |
| Sức chứa | `capacity` và `overlap: queue|skip` cho từng giai đoạn (land là 1, drain là 1 và `skip`) | `supervisor.maxLeads: 4`, `fastLaneLeads: 1`, `maxDiscoveries: 2`, `workerSlots.ceiling: 4`, sàn RAM 1024 MiB và đĩa 2 GiB | fgOS giới hạn theo tài nguyên máy; Archon theo giai đoạn |
| Chờ CI | Giai đoạn kết thúc `waiting`, nhả agent và slot; khi `checks.settled` engine khởi động lại đúng giai đoạn, đúng checkout | Chưa thấy cơ chế tương đương trong cấu hình; lead chờ hoặc được keeper đánh thức | Điểm Archon rõ hơn: không giữ slot khi chờ |
| Câu hỏi không ai trả lời | Không thấy `if_unanswered` trong gói hiện tại (chỉ có trong ghi chú fgOPC cũ) | `questionDefaultAfterMinutes: 480`: sau 8 giờ watcher áp dụng mặc định đã nêu, trừ câu hỏi đánh dấu `boundary`; trả lời muộn vẫn được nhận. Số 8 giờ đo từ 331 câu | **fgOS đã có**, và có số đo thật |
| Claim hoặc run mồ côi | `archon workflow attention` liệt kê "run whose owner is gone" | `claimTakeoverAfterSec: 1800`: holder cũ không ghim thì supervisor của máy sống tiếp quản; holder ghim thì chỉ báo owner | **Báo cáo forgent 12-18 ghi "không có takeover" là sai.** fgOS có |
| Phát hiện kẹt | `stuck.ts` (chưa đọc) | 16 định nghĩa: `session-gone`, `session-idle`, `session-no-result`, `plan-no-progress`, `head-gone`, `supervisor-stuck`... | fgOS phong phú hơn; hai ngưỡng `sessionGoneLimit` và `sessionNoResultLimit` đang tắt (0) |
| Chọn việc nào làm trước | `drain`: một phán đoán trên cả lô, `judge_limit: 20`, chế độ `off|shadow|ask|auto`, có chạy thử lùi (`as_of`) | Secretary xếp theo thứ tự ưu tiên sản phẩm; `maxDiscoveries` và kéo theo thứ tự | Archon có một bước tự động hóa việc chọn; fgOS do secretary làm |
| Ưu tiên khẩn và tạm dừng | `item priority-set` và `archon hold set/withdraw` (không run mới, nhưng vẫn ghi nhận lệnh và chạy sau theo thứ tự) | Chưa thấy khóa cấu hình tạm dừng toàn dự án; có `watcher.enabled` | Archon có "công tắc dừng" rõ cho người vận hành |
| Cái gì đợi mình | Một danh sách `workflow attention [--watch]`; trả lời bằng `workflow answer --choose` | Question store, mailbox, secretary gom câu hỏi theo bộ | fgOS gom và xếp theo mẫu 5 phần; Archon là một hàng đợi duy nhất |
| Lập lịch | Không có timer trong pack; dùng scheduler ngoài với khóa có ngày (`drain-<date>`) | `scheduler` có bảng job (`presence` 60 giây, `detect`, `keep`, `cleanup-digest` ngày) | fgOS có xung nhịp riêng |
| Dọn dẹp | Worktree riêng; chưa đọc phần dọn | Keeper dọn worktree đã giao, nhánh đã gộp, đóng case của plan `done`, giữ ngân sách đĩa 60 GiB cho build target | fgOS rõ hơn |
| Nhiều máy | Một cài đặt (SQLite hoặc Postgres) | Mailbox liên máy, `presence`, claim là một ref trên origin | fgOS có thiết kế liên máy |
| Đo chính vận hành | `metric-views.json`, bench `eval-*` | `fgos metrics`, `fgos friction`, `coach` | Tương đương; Archon có bench cho reviewer |

### Điểm Archon làm rõ hơn

1. **Nhả slot khi chờ.** `waiting` kèm `wake` theo sự kiện, khởi động lại đúng giai đoạn trong đúng checkout. Chờ CI không tốn agent.
2. **Cửa vào từ forge.** Nhãn trên issue hoặc PR bắt đầu một việc; có danh sách người được phép gắn nhãn.
3. **Công tắc dừng.** `hold set/withdraw` giữ các lệnh đến và chạy lại đúng thứ tự khi bỏ.
4. **Chạy thử lùi.** `drain` nhận `candidates` và `as_of` để đo quyết định của nó trên dữ liệu cũ, trước khi bật `auto`.
5. **Một danh sách "đang chờ bạn"** kèm chế độ `--watch`.

### Điểm fgOS đã có và hơn

1. Mặc định sau 8 giờ cho câu hỏi chưa trả lời, có số đo thật.
2. Tiếp quản claim khi máy chết, phân biệt claim ghim và không ghim.
3. Phát hiện kẹt theo 16 định nghĩa không dùng LLM, tách khỏi hành động.
4. Sàn tài nguyên (RAM, đĩa) trước khi admit lead.
5. Dọn dẹp tự động và liên máy.

### Việc nên cân nhắc (thuộc phần vận hành)

| Ý | Lý do (bằng chứng) | Lợi ích |
|---|---|---|
| Nhả lead khi chờ một sự kiện đã biết (CI xong) thay vì giữ slot | Archon làm vậy; fgOS giới hạn `maxLeads: 4` | Nhiều plan chạy cùng lúc hơn với cùng giới hạn. Chưa kiểm fgOS đã làm chưa |
| Công tắc "tạm dừng toàn dự án" kiểu `hold` | Chưa thấy khóa tương đương trong `core/config-standard` | Dừng nhận việc mà không giết run đang chạy |
| Chạy thử lùi cho quyết định chọn việc của secretary | `drain` có `as_of` | Đo trước khi tự động hóa |

## 8. Khả năng cấu hình nhiều loại domain

Nguồn: Archon `archon-plugin.json`, `guides/global-workflows.md`, `guides/publishing-plugins.md`, `guides/proactive-workflows.md`, `reference/workflow-language.md`;
fgOS `docs/platform/domainization/architecture/domainization.md`, `domains/{coding,council,marketing}/`, `domains/coding/registry.yaml`.
Chưa đọc `domain-pack.v1.json`, chưa kiểm chỉ mục plugin công khai của Archon (có pack bên thứ ba nào ngoài `sdlc` và factory hay không).

| Chiều | Archon | fgOS |
|---|---|---|
| "Domain" là gì | Một **workflow pack** (`archon-plugin.json`, `kind: workflow-pack`): các entrypoint workflow, tùy chọn một skill và một tài liệu. Không có khái niệm domain ở lõi | Một thư mục `domains/<tên>/` do lõi quét: `workflows/`, `task-specs/`, `skills/`, `agents/`, `specs/`, `templates/`, `AGENTS.md`, `registry.yaml`. Lõi là "cổng đóng", domain là "bộ chuyển mở" |
| Ngôn ngữ khai báo | Một ngôn ngữ workflow chung: prompt/command, bash, script, loop, wait/approval, cancel, include, `fan_out`, MCP, `allowed_tools`/`denied_tools`, `budget`, artifact có kiểu, `$STATE_DIR` | Một "guide" chung: milestone, activity, decision, `must`, `unenforced`, `frameDefaults`; việc cụ thể nằm trong task-spec và skill của domain |
| Nơi đặt kiến thức domain | Chính sách markdown (`policy/*.md`) và file lệnh trong pack | `AGENTS.md` của domain (đọc sau khi routing xác định domain), task-spec, skill, knowledge, persona |
| Vòng đời riêng của domain | Do pack tự dựng bằng bindings (triage, plan, build... là của SDLC) | **Bảng tuyến `workflowFor`** trong `registry.yaml`, khóa theo loại việc rồi theo `artifact:status` (`plan:ready` đi tới `coding/deliver`); `classification` (kind, risk) và nhãn trạng thái là dữ liệu của domain |
| Vai và người làm | Mô hình theo tầng (`@reviewer`, `large`); không có đồ thị vai | `roleGraph` khai vai (implementer, researcher, reviewer, helper, advisor), cạnh gọi nhau (`consult` đồng bộ, `advise` bất đồng bộ) và trần độ sâu `callstackCap: 3`; chọn người làm theo `requires-skill` |
| Dùng lại giữa domain | Node và workflow con (`include:`); công cụ dùng chung khai trong `.shared/` của pack | Cùng guard (`human-consent`, `write-scope-isolation`) dùng ở `coding/deliver` và `marketing/content-publish`; chính engine và quy tắc admission |
| Cách ly giữa domain | Mỗi pack có `commands/` và `scripts/` riêng, chỉ resolve trong pack đó | Kiểm máy: lõi không import domain, domain không import domain khác; tên agent duy nhất toàn cục; `compiled.json` phải khớp bản biên dịch (`fgos workflow compile --check`) |
| Mở rộng bởi dự án dùng | Rất mở: workflow dự án > global (`~/.archon`) > bundled; cài pack bên thứ ba `archon plugin add owner/repo[@tag]`; cài đặt theo pack ở `.archon/packs/<owner>.<name>.yaml` với `inputs` có kiểu (enum, list); chính sách md ghi đè | **Hẹp có chủ ý**: doctrine đọc từ payload fgOS đang chạy, dự án **không có đường mở rộng** (quyết định 79 Q4 a). Ngoại lệ hẹp: persona và knowledge của dự án ở `fgos/agents/*.yaml`, `fgos/knowledge/<domain>/*.md` |
| Phát hành domain | GitHub là registry; chủ đề `archon-plugin` để lên chỉ mục; có thể chứa nhiều pack trong một repo; kiểm tương thích phiên bản (`archon >=0.20.1`) | Domain đi cùng bản phát hành fgOS (payload); không có kênh cài domain của bên thứ ba |
| Điểm cắm ngoài ngôn ngữ workflow | 4 loại plugin: pack, provider (Claude Code, Codex, Pi), forge (GitHub), chat (Slack), mỗi loại có hợp đồng công bố | Domain pack Rust riêng (`domain-pack.v1`: động từ `fgos coding ...`, quyền của head, `planModel`); persona và agent theo domain |
| Giới hạn chi phí theo workflow | `budget: {max_work_units, max_spend_usd}`, từ chối trước khi chạy, chặn provider không báo được chi phí | `frameDefaults` (dispatches, mutatingDispatches, fallbackPerSeat) tính trước và duyệt một lần; chưa có trần chi tiêu tiền |
| Hạn chế công cụ theo bước | `allowed_tools`/`denied_tools` theo từng node (Claude, Pi; Codex bị từ chối) | Cách ly theo `effects: none|writes` và sandbox; không khai danh sách công cụ theo bước |
| Mức độ đã chứng minh | Một pack thật (SDLC / Software Factory) và một ví dụ nhỏ (`proactive-issue-investigation`); README tuyên bố hợp cho nội dung, nghiên cứu, vận hành, hỗ trợ nhưng tôi chưa thấy pack phi-phần-mềm nào | Ba domain đã có thật nhưng độ sâu rất lệch: `coding` đầy đủ (8 workflow, bảng tuyến, binary riêng), `council` 7 workflow thảo luận, `marketing` chỉ 1 workflow "smoke" và 4 persona ghi rõ là bản nháp chưa chuyên gia ký |

### Nhận định

1. **Archon cấu hình domain bằng cách thay pack; fgOS bằng cách thêm domain vào lõi chung.** Archon không có ngôn ngữ cho "vòng đời của một loại việc": mỗi pack tự nối bindings. fgOS khai vòng đời bằng dữ liệu (`workflowFor`, `classification`, trạng thái), nên domain mới đi vào cùng cửa backlog, claim, supervisor, mailbox.
2. **Archon mở hơn nhiều ở chiều "ai được thêm domain"**: bên thứ ba cài pack, dự án ghi đè từng chính sách. fgOS cố ý đóng (payload không đọc `domains/` của dự án). Hợp với mission #1/#2 chỉ khi domain do đội fgOS đưa vào; nếu muốn người khác dựng domain thì đây là chỗ thiếu thật.
3. **Archon có hai thứ fgOS chưa có để chia domain theo chi phí**: `budget` bằng tiền và `allowed_tools` theo bước. Cả hai liên quan trực tiếp tới việc chạy domain phi-code (marketing, nghiên cứu) với rủi ro khác nhau.
4. **fgOS có những thứ Archon không có để giữ domain khác nhau mà an toàn**: kiểm cách ly giữa domain bằng máy, đồ thị vai với trần độ sâu, và guard bằng chứng dùng chung (cùng `human-consent` cho "merge" và "publish").
5. **Chưa bên nào chứng minh nhiều loại domain.** Archon mới có một pack thật; fgOS có ba domain nhưng hai domain còn mỏng. Phát biểu "hợp mọi quy trình" của Archon là tuyên bố, chưa có bằng chứng trong những gì tôi đọc.

### Ý tưởng thêm (chỉ ghi nhận, theo RUL104 chờ chủ chọn)

| Ý | Lý do (bằng chứng) | Lợi ích |
|---|---|---|
| Trần chi tiêu theo workflow (`max_spend_usd`) bên cạnh `frameDefaults` | Archon từ chối trước khi chạy, và từ chối provider không báo được chi phí | Chạy domain phi-code mà không sợ chi phí ngoài khung đã duyệt |
| Khai công cụ được phép theo bước | `allowed_tools` của Archon; fgOS chỉ cách ly theo `effects` | Bước chỉ đọc (review, nghiên cứu) bị khóa công cụ ghi bằng khai báo |
| Kênh cài domain của bên thứ ba | Archon dùng GitHub topic làm chỉ mục | Chỉ cần nếu chủ muốn người khác dựng domain; hiện trái quyết định 79 Q4 a |

## 9. Cập nhật 2026-12-25: phần đã đọc thêm, các điều sửa lại và việc đã mở

Mục này gom những gì có trong cuộc thảo luận nhưng chưa ghi vào báo cáo. Nguồn đã đọc: bản git của `dynamous-community/archon-software-factory` tại commit `97958297ad02` (36 thư mục workflow, `.pack`, `.shared`, `policy`, `skill`, README của các bộ eval; chưa đọc `build/` vì hook cục bộ chặn đường dẫn, và chưa đọc dữ liệu ca eval).

### 9.1 Land: bốn việc tách riêng mà fgOS có thể đang gộp

1. **Phê duyệt còn hiệu lực khi chỉ nhánh đích di chuyển?** `landgate` tính các commit trên head mà chưa check phê duyệt nào đọc, với kết quả `none`, `unrecorded`, `same`, `moved`; với `moved` nó báo thêm `own_unchanged` (các dòng của chính change so với nhánh đích giống lúc được duyệt) hay `own_differs` (`landgate/landgate.yaml#L95-L109`). Quyết định `land` trước đó của operator chỉ được thực hiện lại khi head vẫn được phủ: cùng change, cùng head hoặc chỉ có merge sạch từ nhánh đích, diff riêng không đổi; bị vô hiệu khi nhánh bị viết lại hoặc có commit không phải merge nhánh đích; chỉ thực hiện một lần cho mỗi head (`landgate/scripts/ruling.ts#L5-L25`, `#L90-L111`).
2. **Chính sách đọc từ cây nào.** Chính sách land được đọc từ nhánh đích như hiện tại, không từ checkout của change, để một change không bị phán xét bằng chính bản sửa chính sách của nó (`.shared/scripts/policy.ts#L1-L12`, `land/land.yaml#L106-L110`). Đã tự đọc lại các dòng này.
3. **Cổng chạy `shadow` trước.** Mặc định cổng vẫn hỏi operator mỗi lần và ghi điều chính sách *sẽ* làm; chỉ khi đặt `policy` mới tự land. Không có chính sách thì luôn hỏi (`.shared/scripts/landing.ts#L26-L42`, `.pack/pack.yaml#L80-L90`). Mỗi dòng chính sách không chứng minh được thì thành "hỏi".
4. **Giữ landing khi nhánh đỏ, kiểm cây đã gộp, merge đúng base đã kiểm.** Khi nhánh đích đỏ chỉ bản sửa của nó được land (`land/scripts/hold.ts#L1-L8`, `#L56-L57`; không biết trạng thái thì cho đi, `#L47-L49`); cây đã gộp được dựng trong worktree tạm rồi chạy một lệnh khai báo (`.shared/scripts/combined.ts#L1-L24`); trước khi merge đọc lại đầu nhánh đích và chỉ merge lên base đã kiểm, kết quả merge không rõ thì không thử lại (`land/scripts/merge.ts#L1-L8`, `#L64-L77`).

**`landed` (sau merge):** trả lời "nhánh còn lành không và lỗi của ai": `clear`, `broken_here`, `broken_before`, `unclear`, `waiting`, `not_landed`, `none`, `fix`. Lỗi do change tạo ra thành item `<key>-fix-<n>` phụ thuộc item cũ; đỏ không phải do change, hoặc không rõ, thì mở đúng một issue `factory-repair` (khử trùng bằng marker); trong lúc đỏ, stage land không land gì khác. Check còn chạy thì kết thúc `waiting` và engine gọi lại khi xong, không có agent hỏi vòng CI (`landed/landed.yaml#L1-L42`, `.shared/repair.ts#L36-L75`).

### 9.2 Drain và split

- **Drain** có bốn chế độ `off`, `shadow`, `ask`, `auto`; việc chọn giống nhau ở mọi chế độ; chính sách admit trống nghĩa là không gì được tự bắt đầu; kết quả đo bằng backtest với điều người bảo trì thực sự đã xếp trong ba ngày sau, chỉ đọc dữ kiện (`drain/commands/drain.md#L17-L35`, `.pack/pack.yaml#L61-L70`, `evals/drain/README.md#L3-L14`).
- **Split** mặc định giữ nguyên; mỗi mảnh phải ghi lý do không thể nằm trong cùng một change; độ dài, danh sách nghiệm thu dài, kích cỡ lớn, mơ hồ và tựa đề "PRD" không phải lý do (`policy/split.md#L7-L33`, `split/commands/cut.md#L13`, `#L34`). Điều này **ngược** với quy tắc cỡ trong `plan-contract.md` ("tách theo ranh giới file trước"); cần so sánh trước khi chép bên nào.

### 9.3 Vòng lặp và `when:` (đã trả lời)

- **Vòng lặp:** không nên thêm cấu trúc vòng lặp mới. Gói software factory không dùng nút `loop` nào (không có `until_bash`, `until_field` hay `max_iterations`); nó giới hạn bằng `limit: {starts, reset_on: plan}` ở từng binding (`.pack/pack.yaml#L614-L623`) và biến việc hết vòng thành câu hỏi. Hai ý nhỏ đã nằm trong các row: một vòng thu hẹp duy nhất trước khi hỏi, và hiện số vòng còn lại.
- **`when:`:** không nhận ngôn ngữ biểu thức, vì RUL-WF-25 cấm các khóa `when/if/unless/expr/condition/predicate`, và lý do nằm ở `docs/platform/workflow/spec.md` §1 ("Vì sao không DSL"). Nếu cần điều kiện mới, cách đúng là thêm tối đa một guard có tên vào danh mục đóng, và dùng điều kiện đảo ngược N3 (đo số lần độ lệch bị từ chối lặp lại) làm cổng.

### 9.4 Các điều đã sửa so với bản đầu

1. Archon **không** chỉ ghim hạ tầng: nó cho phép cả literal lẫn tầng di động (`@alias`, `small|medium|large`). Đã sửa trong báo cáo cấu hình.
2. `if_unanswered` và `would_change` không có trong gói hiện tại ("Không thấy trong gói hiện tại").
3. `noticed` không khớp `discoveredFrom`: fgOS không có cửa đó; kênh thật là RUL45 (đã sửa trong row `p-dwkqrwng6e` và bảng §4 dòng 3).
4. fgOS **có** phân biệt vòng sinh lại: `verify.regenerate` ở bước kiểm trước land.

### 9.5 Quyết định của chủ trong cuộc thảo luận

- Chọn cả ba nhóm: hợp đồng review, ngân sách khung, mẫu câu hỏi.
- Chọn ghi chi tiết nghiên cứu vào row (phương án A) và mở rộng cửa work-item để có thể thêm chi tiết vào row đã tạo (`p-qzfomblmjj`).
- Làm cả hai việc cuối: land các file distill, và dẫn bằng chứng vào hai row land gate và đo reviewer.
- Chủ không chọn gom thành một plan lớn: tách plan theo từng row, trừ cặp `p-xq3shspjlt` và `p-qzfomblmjj` dùng chung một plan.

### 9.6 Bảy việc, theo thứ tự giá trị (tất cả đang `proposed`, chưa có plan nào)

| # | Row | Nội dung | Ghi chú |
|---|---|---|---|
| 1 | `p-dwkqrwng6e` | Hợp đồng review: `item_lines`, `evidenceKind`, `ifWrong`, `noticed` | Nên mở plan draft đầu tiên |
| 2 | `p-xq3shspjlt` cùng `p-qzfomblmjj` | `checkpoint` từ chối render khi một row được trích dẫn chưa có file, và cho thêm chi tiết vào row | Không từ Archon: là nguyên nhân gốc của lỗi `unknown-source` đã chặn checkpoint; một plan chung |
| 3 | `p-anc7nt2uxd` | Lựa chọn của câu hỏi gắn với route có tên, kèm độ tin cậy | |
| 4 | `p-juwcwjf7gz` | Ngân sách khung: vòng hạ tầng không tính, một vòng thu hẹp, hiện số vòng còn lại | Kiểm hai điều chưa rõ trước; câu trả lời của chủ ở bước duyệt |
| 5 | `p-ch3ylgdvwj` | Lỗi đỏ trên trunk được phát hiện và có chủ | Đã thêm mục "Archon evidence" |
| 6 | `p-mg6mwbg2z4` | Land gate: phê duyệt có còn khi chỉ nhánh đích đổi, và đọc công thức từ cây nào | Kiểm trước; nếu cả hai đã an toàn thì đóng (có thể là lỗi bảo mật) |
| 7 | `p-yry3lqb2qi` | Đo chính reviewer: phát lại một vòng check đã ghi, ghi lại mọi lần operator bác | Cổng: đếm tỷ lệ bị lật trước |

Row `p-7d3bxwnsxr` (`fgos land --paths` bị `git-timeout` khi tải cao) là vấn đề nền của việc land các file này, chưa ai làm.

### 9.7 Kho distill và fgOPC

- Archon đã vào kho distill làm nguồn `archon-software-factory` (cursor `97958297ad02`): 39 bài học trong chín file `docs/distillery/lessons/`, đã land ở commit `bdc0e08210`. Skill dùng là `distill-repo` v0.2 của skillstation (forgent không còn skill `distill` riêng).
- Dữ liệu từ fgOPC gần như không dùng được: fgOPC chỉ có một dòng nhắc `coleam00/Archon` (khác repo), và kho distill của fgOPC dùng cùng cấu trúc lessons nhưng cho mục tiêu OPC.
- Chưa đưa vào row `p-dwkqrwng6e` các bài học `review-finding-carries-evidence-kind-cost-to-leave-and-if-wrong` và `verdict-sorts-each-finding-inside-caused-or-beside-the-item`.

### 9.8 Chưa kiểm chứng

- Chưa đọc mã engine Archon; chưa đọc `build/`.
- Số "363 trên 524 PR" là lời của Archon.
- Nhiều dòng bằng chứng ở §9.1 và §9.2 do các agent kiểm kê báo cáo; đã tự đọc lại chính sách đọc từ nhánh đích, giữ landing khi nhánh đỏ, không thử lại merge không rõ kết quả, vòng "behind" không tốn vòng và cây đã gộp. Script distill chỉ kiểm dòng bằng chứng tồn tại, không kiểm nội dung đúng.
- Phần chữ thêm vào các row có sống sót qua lần render sau không: chưa biết.
- Gói còn ít lịch sử; độ bền chưa rõ.

### 9.9 Câu hỏi còn mở cho chủ

- Mở plan draft cho row 1 (`p-dwkqrwng6e`) không? Plan giữ ở draft, không đặt `ready`.
- Đưa hai bài học review (§9.7) vào row 1 không?
- Có cho `p-xq3shspjlt` và `p-7d3bxwnsxr` lên hàng đầu không, vì lỗi nền này còn lặp lại?
