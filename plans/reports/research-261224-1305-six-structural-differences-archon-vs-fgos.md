# Sáu khác biệt cấu trúc của workflow: Archon so với fgOS, đi chi tiết

Ngày 2026-12-24. Tiếp theo `research-261224-1259-workflow-config-components-archon-vs-fgos.md` (mục 14). Mỗi điểm dưới đây có: Archon làm gì, fgOS làm gì, ví dụ đặt cạnh nhau,
đánh đổi, và điều có thể đổi trong fgOS mà không làm nó to ra (RUL104, L10).

## 0. Hai điều sửa so với các báo cáo trước

1. **Archon không ghim hạ tầng cứng trong file như tôi đã viết.** Cú pháp `model: ['@reviewer', large]` là *tham chiếu di động*: tầng `small|medium|large` và bí danh `@tên` được phân giải từ `tiers:` và `aliases:` trong
   `~/.archon/config.yaml` hoặc `.archon/config.yaml` (`workflow-language.md`, mục "Portable Model References"). Archon *cho phép thêm* `provider:` và id model nguyên văn, nhưng gói Software Factory dùng tham chiếu di động.
   Khác biệt thật với fgOS nhỏ hơn tôi nói: xem điểm 4.
2. **`if_unanswered` và `would_change` không có trong gói Archon hiện tại.** Hai trường này tôi lấy từ báo cáo fgOPC cũ (chấm trước khi `sdlc` bị đánh dấu deprecated). Trong gói
   `archon-software-factory` (đọc ngày 2026-12-24) tôi chỉ tìm thấy `would_change` ở nút `cut-review` (một ý khác), còn `if_unanswered` không có. Ngược lại, hàng đợi câu hỏi của fgOS **đã có**
   `parts.default`, `deadline` và `boundary` (`docs/platform/questions/spec.md` mục 2). Điểm 6 so sánh lại trên cơ sở này.

Nguồn đọc cho báo cáo này: `workflow-language.md` (mục when, trigger_rule, Durable waits, Retry, Run budgets), `guides/workflow-triggers.md` (mục limit, resource), gói Software Factory (`stage-check`, `stage-build`,
`review`, `verdict`, `.shared/ask.md`, `.pack/pack.yaml`), fgOS `docs/platform/workflow/spec.md` (RUL-WF-1 đến 45), `packages/workflow/rust/src/{admission/rules.rs,definition/guide.rs}`,
`packages/execution/rust/src/run_result/evidence.rs`, `docs/platform/seat-binding/spec.md`, `docs/platform/questions/spec.md`. Chưa chạy thử cả hai bên.

---

## Điểm 1. Biểu thức điều kiện

### Archon
`when:` là một chuỗi biểu thức, đọc lúc nạp và kiểm bằng `archon validate workflows`.
- Toán tử chuỗi `==`, `!=`; toán tử số `<`, `>`, `<=`, `>=` (vế phải phải là số); ghép `&&` và `||` (`&&` chặt hơn); không có ngoặc đơn.
- Vế trái là tham chiếu: `$node.output`, `$node.output.field` (JSON lồng, kiểm theo schema đã khai), `$INPUTS.<tên>`, `$LOOP_PREV.<node>.output`. Vế phải luôn là hằng, kể cả khi trông như tham chiếu.
- Bẫy được chặn lúc nạp: so cả đầu ra của nút AI không có `output_format` với một hằng bị từ chối, vì mô hình viết "This is a BUG." thì phép so `== 'BUG'` sai và nút bị bỏ qua mà run vẫn trông thành công. Cách đúng là khai `output_format` có enum rồi so một trường.
- Fail-closed: số mà đầu ra không phải số thì bỏ qua nút; tham chiếu không giải được thì làm hỏng nút; đầu ra của nút đã hỏng không bao giờ được đánh giá.
- Nút bị bỏ qua truyền trạng thái bỏ qua xuống nút phụ thuộc, trừ khi `trigger_rule` cho phép (`all_done`, `none_failed_min_one_success`).

### fgOS
Guide **không có biểu thức**. `guide.rs` có danh sách `EXPRESSION_KEYS = [when, if, unless, expr, expression, condition, predicate]` và từ chối chúng (RUL-WF-25: "không DSL luật; mọi luật là một dòng gọi tên một kiểm tra đã có").
Điều kiện nằm ở bốn chỗ, mỗi chỗ là dữ liệu:
- **`entry` milestone** của activity: activity eligible khi mọi milestone vào đã `achieved` (RUL-WF-2). Đây là phép AND duy nhất; không có OR, không có so sánh.
- **`must` + guard**: `{id, guard, subject, reason}`; `guard` thuộc catalog đóng (6 nguyên thủy + 10 nền tảng), mỗi guard là mã Rust có kiểm thử.
- **`decisions`**: `should`/`mayInstead` liệt kê route; `listedRoutesOnly` khóa lại.
- **Bảng tuyến `workflowFor`** của domain: khóa theo loại việc rồi `artifact:status`.

### Đặt cạnh nhau: "nếu review phát hiện lỗi thì quay lại builder, nếu không thì sang bước host"
```
Archon (stage-check, pack.yaml)          fgOS (deliver.yaml, task-spec review-item)
  verdict.output.outcome: approve|return   review-item claim: assessment.verdict pass|findings
  binding run_ended outcome: return        activity fix-verify-red entry: [plan-validated]
        -> stage-build                     must: review-cites-diff-and-verify (verify-receipt)
  binding run_ended outcome: approve       milestone child-verified needs verify receipt
        -> stage-host                      lead picks the next activity among the eligible ones
```
Archon: một giá trị enum trong đầu ra chọn mũi tên (`outcome == 'return'`). fgOS: lead thấy `findings` rồi chọn `fix-verify-red`; điều **cưỡng chế** là guard từ chối `integrate` khi không có receipt.

### Đánh đổi
| | Archon (biểu thức) | fgOS (không biểu thức) |
|---|---|---|
| Đọc và kiểm | Tác giả thấy toàn bộ luật rẽ nhánh trong một dòng; kiểm lúc nạp được cú pháp và tham chiếu | Luật là tên guard; phải đọc mã guard để biết nó làm gì |
| Sức biểu đạt | So sánh số, AND/OR, đầu vào của người gọi | Chỉ "milestone đã đạt" và "guard cho qua"; muốn điều kiện mới thì thêm guard bằng mã |
| Rủi ro | Biểu thức sai im lặng bỏ qua nút (đã chặn một dạng) | Không có lớp rủi ro này; nhưng quyết định phi cưỡng chế do lead phán đoán |
| Mở rộng | Tác giả pack tự thêm điều kiện, không cần sửa engine | Thêm điều kiện cần sửa engine: đúng tinh thần "guide là dữ liệu" nhưng chậm với domain mới |

### Điều có thể học, không làm to ra
Không nên thêm DSL điều kiện (trái RUL-WF-25 và L10). Điều rút được: **kiểm lúc nạp để chặn bẫy "so cả văn bản tự do"**. fgOS đã có tương đương: `check_accept_outcomes` chỉ nhận `pass`/`findings`, `proof` buộc hình dạng bằng chứng.
Không thấy lỗ hổng cần vá ở điểm này.

---

## Điểm 2. Thứ tự: đồ thị cố định so với milestone

### Archon
- Thứ tự là **đồ thị `depends_on`** trong một workflow, cộng **bindings** giữa các workflow (`run_ended`, `asks_settled`, `event`).
- Nút không `depends_on` chạy ở lớp đầu; các nút cùng lớp chạy song song (trừ vài ngoại lệ trong vòng lặp). Một nút chạy khi mọi phụ thuộc đã ổn định và `trigger_rule` cùng `when:` cho phép.
- `trigger_rule` chọn cách nối: `all_success` (mặc định), `one_success`, `none_failed_min_one_success`, `all_done`.
- Thứ tự giữa các giai đoạn nằm ở 86 binding của `pack.yaml`; `archon pack graph` dựng bản đồ để đọc.
- **Quyền của agent**: không có. Agent không chọn bước tiếp; nó chỉ làm nút và trả đầu ra có kiểu (kể cả `asks`).

### fgOS
- `milestones` + `activities`: mỗi activity khai `entry` (milestone cần có) và `produces` (milestone nó tạo). "Thứ tự sinh từ điều kiện milestone, không từ số bước" (RUL-WF-1, 2).
- **Eligible ≠ bắt buộc**: activity có đủ milestone vào thì lead *được* chạy, không *phải* chạy. Hai activity eligible có reservation rời nhau chạy cùng lúc mà không ai khai "song song".
- `decisions` (`should` kèm lý do, `mayInstead`, `listedRoutesOnly`) là phần khuyến nghị; route ngoài danh sách được phép kèm lý do ghi lại, trừ điểm `listedRoutesOnly` (RUL-WF-5). Đi ngoài danh sách là **deviation**, tính vào `deviationsBeforeAsk`.
- Admission (`admission/rules.rs`) kiểm từng đề xuất theo 6 lớp: entry (`entry-milestone-stale|unmet|blocked`), `must` (consent, receipt, độc lập), write scope (`writes-overlap`), binding worktree, frame (`frame-exhausted`, `rigor-below-floor`), route (`unlisted-route-refused`, `deviation-limit-reached`). Mỗi lần từ chối có mã.
- Với **Playbook** (hội đồng, `content-publish`), mọi điểm đều `listedRoutesOnly`, và một "Playbook proposer" tự đề xuất SHOULD duy nhất, vẫn qua admission (RUL-WF-18). Thứ tự quan sát được giống hệt một đồ thị cố định.

### Đặt cạnh nhau: ba bước build, check, host
```
Archon: stage-build --run_ended:built--> stage-check --run_ended:approve--> stage-host
        (mỗi mũi tên là một binding; mỗi stage là một workflow)
fgOS:   implement-item (produces child-verified)
        review-item    (entry plan-validated; không đợi child-verified: RUL-WF-33)
        integrate      (entry child-verified)
        approve        (entry integrated; consent gắn digest cây)
        lead chọn thứ tự trong các activity eligible
```
Điểm tinh tế: fgOS cho `review-item` chạy khi mới `plan-validated` để một review độc lập đọc một mảnh *trước khi* mảnh đó verified; Archon cần check sau build theo binding.

### Đánh đổi
| | Archon | fgOS |
|---|---|---|
| Tính dự đoán | Cao: cùng đầu vào thì cùng đường đi | Thấp hơn: lead chọn; bù bằng guard và `listedRoutesOnly` ở điểm quan trọng |
| Thích ứng | Phải thêm nút/binding để xử lý ca mới | Lead xử lý ca mới trong khung; deviation được ghi và học từ đó (RUL-WF-21) |
| Song song | Tường minh qua cùng lớp hoặc `fan_out` | Ngầm qua reservation rời nhau |
| Dấu vết | Run record từng nút | Ledger JSONL, route/deviation là event |
| Chi phí khi lệch | Lệch đồ thị là bất khả | Lệch được phép nhưng tốn khung; quá `deviationsBeforeAsk` thì hỏi owner |

### Điều có thể học
Archon xếp **quay lui có tên** thành binding riêng (`stage-build-after-check`, `-after-host-behind`, `-after-host-regenerate`) và **gắn hạn mức riêng cho từng loại**: hỏng do hạ tầng (`behind`, `regenerate`) không tốn vòng, chỉ lỗi thật mới tốn.
fgOS chưa phân biệt trong ngân sách khung: một lần sửa là một lần `fix`. Có thể thêm phân loại trong `frame.rs` mà không đổi mô hình. Xem điểm 5.

---

## Điểm 3. Bằng chứng

### Archon
- **Ai kiểm**: ba nút check chạy song song, mỗi nút một ngữ cảnh mới (`review`, `tests`, `product`), rồi nút **`verdict` gộp** chúng. `verdict.md` nói thẳng: "Trust each report for what it saw: do not open the code, and do not dispute what a check ran or read."
- **Hình dạng bằng chứng nằm trong schema** của `review.yaml`, ép bằng `output_format` (`additionalProperties: false`, thử lại `schema_unmet`):
  `item_lines[{line, verdict met|not_met|not_checked, how, evidence ran|read|none}]`; mỗi `finding` có `evidence`, `evidence_kind ran|read`, `cost_to_leave`, `disagrees_with`, `met_in`, `if_wrong`;
  cùng `least_sure`, `safety_net`, `not_checked`, `reaches`, `nearest_case`.
- **Bằng chứng ngoài báo cáo**: nút `base` đọc merge-base từ git; nút `scope` (script) tính từ git phần nào đổi; `stage-host` đọc CI và review trên PR; cổng land đọc verdict và CI tại đúng head commit và nhánh nền không đỏ. Không có chỗ nào so **digest cây**.
- **Phân loại finding** bởi `verdict`: `inside` (item chưa đạt, trích lời item), `caused_by` (thay đổi tự gây ra), và `noticed` (không phải do thay đổi này).
- Bằng chứng của builder: mô tả PR có mục `## Proof` với một bằng chứng cho mỗi dòng nghiệm thu.

### fgOS
- **Ai kiểm**: một `review-item` (seat độc lập, `independence-blind`) và **admission kiểm hình dạng bằng chứng bằng máy** khi settle (RUL-WF-43). `evidence.rs`:
  - review: `evidenceRefs` phải có tham chiếu diff (`evidence:candidate-diff` hoặc `diff:<ref>`) **và** tham chiếu verify (`evidence:verify-`, `verify:`, `test:`); bảng finding `{id, severity P0-P3, route patch|decision-needed|defer, evidence, disposition}`; verdict `pass|findings` phải khớp: có P0/P1 mở thì `findings`, không có thì `pass`; hàng sai dạng và placeholder (`none`, `n/a`, `todo`, `tbd`, `fake`...) bị từ chối.
  - validate: chấm 6 chiều reality gate (mode fit, repo fit, assumptions, smaller path, proof surface, impact-analysis posture) PASS/FAIL, mỗi chiều một trích dẫn cụ thể (file có thật, URL, ref `evidence:`/`diff:`/`verify:`/`test:`, lệnh); mỗi rủi ro từ mức medium trở lên của plan phải có một hàng feasibility có trích dẫn.
  - plan-check: trả lời "still needed" và "still true", mỗi cái kèm trích dẫn.
  - Hình dạng kiểm sai thì **mọi verdict receipt của settle mang `passed: false` và `evidenceGaps`**, và milestone bị từ chối `receipt-evidence-missing`.
- **Bằng chứng gắn đối tượng**: `verify-receipt` đòi receipt do harness chạy trên đúng cây/đường dẫn; `testedDigest` là digest cây đã thử; một receipt cũ thành `receipt-stale` khi cây đổi (RUL-WF-13, 15); tích hợp là subject mới cần receipt riêng; validate ghim vào `plan.md` và thành `stale` nếu plan sửa sau đó (RUL-WF-44). Consent gắn digest (RUL-WF-14).
- **Giới hạn nói thẳng**: kiểm *hình dạng* không phải *chứng minh*; không tra tham chiếu với nhánh; báo cáo là dữ liệu không tin cậy. "Văn xuôi của worker không bao giờ là receipt."

### Đặt cạnh nhau
| Chiều | Archon | fgOS |
|---|---|---|
| Nơi buộc hình dạng | Schema `output_format` của nút review (một nơi, đọc được) | Mã `evidence.rs` + task-spec; claim JSON và báo cáo |
| Bằng chứng theo từng dòng nghiệm thu | **Có** (`item_lines`) | Không; theo diff và finding |
| Phân biệt "đã chạy" và "đã đọc" | **Có** (`evidence_kind ran|read`) | Chỉ thấy tham chiếu `verify:`/`test:`; không phân loại từng finding |
| Đối chứng "nếu tôi sai" | **Có** (`if_wrong`) | Không |
| Gắn bằng chứng với cây/đường dẫn | Không (đọc tại head commit) | **Có** (digest, `stale`) |
| Máy từ chối bằng chứng rỗng/giả | Schema bắt buộc trường, không bắt nội dung | **Có** (placeholder, file phải tồn tại) |
| Tách review khỏi người sửa | `context: fresh` cho nút check | `independence-blind` kiểm trên ledger |
| Ai gộp | Một nút `verdict` cố ý không đọc code | Receipt của từng seat; không có tầng gộp riêng |
| Phân loại `inside|caused_by|noticed` | **Có** | Không (`route` là cách xử lý, không phải nguồn gốc) |

### Điều có thể học
1. **`item_lines`** là khoảng trống thật: tiêu chí `[core]`/`[debt-ok]` của plan hiện không được máy đối chiếu với review. Thêm một mảng vào claim của `review-item` và một dòng trong `finding_table_gaps` là đủ; không thêm guard mới.
2. **`evidence_kind ran|read`** và **`if_wrong`** làm bằng chứng của từng finding tự khai mức tin cậy. Hai trường tùy chọn trong hàng finding.
3. **Không** nên bắt chước "verdict không đọc code": fgOS đã cho admission kiểm hình dạng bằng máy, tin hơn tin văn bản.
4. `noticed` (lỗi ngoài thay đổi) cần một trường để không lẫn vào finding; nối được vào `discoveredFrom`.

---

## Điểm 4. Hạ tầng trong workflow

### Archon (đã sửa)
- Ba mức khai: (a) **tham chiếu di động**: `small|medium|large` và `@alias` (có thể là danh sách ưu tiên `['@review-seams', '@reviewer', medium]`, mục đầu mà config định nghĩa thì thắng, không có thì dùng mục cuối); (b) `provider:` nguyên văn; (c) id model nguyên văn (Archon không giữ danh sách cho phép, API quyết).
- Tier và alias phân giải ra provider, model và `effort` từ `tiers:`/`aliases:` trong config cài đặt hoặc dự án; mặc định có sẵn cho Claude và Codex.
- Cũng khai ở workflow hoặc nút: `effort`, `fallbackModel`, `betas`, `sandbox`, `settingSources`, `maxBudgetUsd`, `systemPrompt`. Nhiều trường chỉ Claude.
- Provider thiếu năng lực (`toolRestrictions`, `costControl`, `sessionResume`, `sessionFork`, `agents`) bị **từ chối trước khi chạy** và `archon validate` báo lỗi trên nút tiêu thụ.
- Gói Software Factory dùng cách (a) (`['@reviewer', large]`, `['@verdict', medium]`, `['@judge', medium]`): workflow nêu *vai*, người cài ánh xạ vai sang model.

### fgOS
- `reject_infra_fields` từ chối trong định nghĩa: `executor`, `provider`, `model`, `tier`, `invocation`, `prefer`, `overrides`; riêng `tier` được phép ở unit và ghế (là "khuyến nghị"), `prefer` và `plan` chỉ cho unit ad-hoc.
- Workflow khai **việc, không khai người làm**: `capability`, `pattern`, `rigor`, `persona`, `seats[{seat, role, persona?, tier?}]`. Chọn model do **seat-binding** quyết.
- Thang tier cố định 6 bậc (`nano, mini, standard, advanced, flagship, frontier`) kèm việc điển hình và "tự kiểm" cho từng bậc. **Rigor tách khỏi tier**: tier là "model mạnh cỡ nào", rigor là "cẩn thận cỡ nào" (số checker, độ độc lập); `rigorToTier` đã xóa.
- Thứ tự ưu tiên theo từng thuộc tính, 8 bậc: override, `personas.<p>`, `roles.<role>`, **tier của workflow (ghế rồi unit)**, `cap.tier`, `prefix.tier`, tier domain, `defaults.tier`; `maxTier` là trần ngân sách chặn tier; `tierFallback.<tier>` và `modelPolicies.<family>.<tier>` quyết family và cell.
- Cấu hình ở `.fgos/config.yaml` mục `runner` (dự án thắng); persona và role có bảng riêng áp cho mọi capability.

### Đặt cạnh nhau
| Chiều | Archon | fgOS |
|---|---|---|
| Workflow nêu | Vai/tier (`@reviewer`, `large`) hoặc nguyên văn | Việc (`capability`), `rigor`, `persona`, `seats`, và *gợi ý* `tier` |
| Ai ánh xạ ra model | `tiers:`/`aliases:` trong config | `runner.*` (`modelPolicies`, `roles`, `personas`, `maxTier`, `tierFallback`) |
| Số bậc | 3 (`small|medium|large`) cộng alias tùy ý | 6 bậc cố định, một file hợp đồng chung |
| Rigor | `effort` (độ sâu suy luận) | `rigor` 4 mức quyết số checker và độc lập, tách khỏi tier |
| Trần chi phí | `max_spend_usd`, `maxBudgetUsd` | `maxTier` (trần bậc), `frameDefaults` |
| Cho phép nguyên văn | Có (`provider`, id model) | **Không**; bị từ chối lúc nạp |
| Kiểm năng lực | Từ chối trước khi chạy nếu provider thiếu capability | Bind kiểm `bind-floor`, `persona-lock`; confinement; hỏng thì `tierFallback` |
| Đổi model mà không sửa workflow | Có (đổi config) | Có (đổi config) |

### Nhận định
Hai bên **gần nhau hơn** tôi tưởng: cả hai để workflow nêu vai và để config ánh xạ. Khác biệt còn lại: Archon *cho phép* thoát ra nguyên văn (`provider`, id model); fgOS *cấm*. Điểm cộng của fgOS: rigor tách khỏi tier, và 6 bậc có định nghĩa tự kiểm.
Điểm cộng của Archon: danh sách ưu tiên có đáy (`['@a', '@b', medium]`) giúp workflow đi kèm pack chạy được trên cài đặt chưa định nghĩa bí danh.
Không thấy việc cần đổi.

---

## Điểm 5. Hạn mức lặp

### Archon: ba lớp, đều khai bằng số
1. **Trong nút**: `loop: {max_iterations (bắt buộc), on_exhausted: fail|complete, until_bash | until_field}`; cần ít nhất một kênh hoàn tất (`until_bash` chạy lệnh, `until_field` đọc trường `true` trong `output_format`). Hết vòng chưa đạt thì nút thất bại, hoặc hoàn tất với đầu ra cuối nếu `on_exhausted: complete`.
2. **Giữa các workflow**: `binding.limit: {name, starts, reset_on}` (`limit: {starts: 2, reset_on: plan}` trong `pack.yaml`). Admission đếm mỗi item số lần khởi động đã nhận (cả những lần đang xếp hàng), từ chối lần vượt trong cùng giao dịch, và ghi lý do `rejected` có tên giới hạn, item và số đã dùng. `reset_on: plan` đặt lại đếm mỗi khi workflow `plan` hoàn tất trên item. `grants: <tên>` cho phép **một lần nữa** mỗi khi người trả lời một lựa chọn, không đọc văn bản trả lời.
3. **Toàn run**: `budget: {max_work_units, max_spend_usd}`, kiểm trước mỗi lần thử (không dùng với `loop`, `loop_group`, `workflow`, `include+fan_out`).
- Cách xử lý **hết vòng ở `stage-check`**: nút `limit` đọc số đếm, nếu `used_up` thì nút `exhausted` (agent tầng `@judge` medium) đọc phần còn lại và khuyến nghị một lựa chọn; nó có thể quyết **một vòng thu hẹp** (chỉ sửa đúng điều đã nêu) mà giai đoạn tự lấy một lần kể từ lần plan gần nhất, rồi mới hỏi người. Kết quả cuối của giai đoạn đổi thành `ask`, không phải lỗi.
- **Phân loại vòng**: `stage-build-after-check` có giới hạn 2; `-after-host-behind` (nhánh nền đã di chuyển) và `-after-host-regenerate` (chỉ cần chạy bộ sinh tệp) **không giới hạn** vì "chi phí không phải một vòng".
- Quay về plan: `replan-after-build`, `replan-after-check` mỗi cái `limit: {starts: 1}`.

### fgOS: ngân sách duyệt trước
- `frameDefaults`: `dispatches`, `mutatingDispatches`, `fallbackPerSeat`, `deviationsBeforeAsk`, `seatLaunchesPerDispatch`, `rigorFloor`. Một số đếm có thể là `set-at-approval`: người duyệt đặt lúc duyệt plan.
- `propose/frame.rs` **tính trước** từ các slice của plan: số lần ghi, `fix_per_slice` theo rigor (`low`, `standard` 0; `high`, `critical` 1), lần đọc spare, cổng; tổng thành `dispatches` và `mutatingDispatches`. Owner duyệt một lần. `workflow start --frame k=v` chỉ **thu hẹp**.
- **Đếm lúc chạy** là admission: giữ chỗ trước khi sinh tiến trình; `frame-exhausted`, `seat-launch-ceiling-exceeded`, `frame-remaining-unknown` (nếu còn một số chưa đặt thì **không** admit dispatch ghi), `rigor-below-floor`, `deviation-limit-reached`.
- **Vòng review**: `runner.loops.reviewed.maxRounds` (mặc định 2), `checkersByRigor`. Hết vòng thì unit dừng (RUL-WF-19: findings là kết cục, không làm hỏng case).
- Hết khung thì hỏi owner theo mẫu 5 phần; không có "vòng thu hẹp" tự lấy.
- Mọi dispatch lồng, fallback provider, wave lồng tiêu khung cha.

### Đặt cạnh nhau: "check trả về hai lần rồi hỏi người"
```
Archon:  stage-build-after-check: limit {starts: 2, reset_on: plan}
         vòng 3 -> exhausted (agent @judge) -> narrowed một lần HOẶC ask
fgOS:    fix_per_slice = 1 cho slice rigor high
         dispatches/mutatingDispatches duyệt lúc approve
         lead vượt deviationsBeforeAsk -> hỏi owner (mẫu 5 phần)
```
### Đánh đổi
| | Archon | fgOS |
|---|---|---|
| Khi quyết số | Tác giả pack, cố định trong file | Người duyệt từng plan, theo rigor |
| Độ khớp với việc | Một số cho mọi item cùng loại | Khung theo từng plan; slice rigor cao được thêm lượt sửa |
| Phân biệt chi phí | Có: vòng do hạ tầng (`behind`, `regenerate`) không đếm | Không; một dispatch ghi là một dispatch |
| Lượt thêm | `grants` bằng đúng một câu trả lời | Nới khung phải hỏi lại owner; khung chỉ thu hẹp lúc start |
| Hết vòng | Agent nhỏ khuyến nghị, có vòng thu hẹp tự lấy | Hỏi owner |
| Đặt lại | `reset_on: plan` | Không (mỗi case một khung) |
| Nhìn thấy còn bao nhiêu | `startLimits` trong `runs --item --json` (`starts`, `granted`, `used`, `left`) | Chiếu khung (`frame` và `breakdown` của `propose`); chưa có "còn lại" hiển thị cho lead |
| Chặn lỗ hổng | Giới hạn cho từng binding, nếu quên đặt thì vô hạn | Admission từ chối khi còn số chưa biết (`frame-remaining-unknown`): an toàn hơn |

### Điều có thể học (nhỏ, trong cửa sẵn có)
1. **Không đếm vòng do hạ tầng**: trong `frame.rs`, tách "sửa do nhánh nền di chuyển hoặc bộ sinh tệp lỗi thời" khỏi `fix_per_slice`. fgOS đã có `generatedFiles` ở domain pack và `catch-up` khi land; chưa thấy chúng được loại khỏi khung. Cần đọc mã land để xác nhận.
2. **Vòng thu hẹp một lần** trước khi hỏi owner: hợp với "Release con người" (ưu tiên 2): tự quyết trong khung đã duyệt. Có thể là một dòng trong khung (`narrowedRoundOnExhaust: 1`) thay vì một cơ chế mới.
3. **`grants` kiểu "một câu trả lời cho một vòng nữa"**: tương đương với việc owner nới khung bằng một câu trả lời đã có mẫu; chỉ cần ghi chủ ý rằng câu trả lời loại đó nới đúng một số đếm.
4. **Hiện số còn lại cho lead** (`startLimits`): rẻ và giúp lead tự quyết khi nào dừng.

---

## Điểm 6. Hỏi người

### Archon
Hai tầng:
1. **Engine** (`wait: {attention, form, options, other, recommendation, labels}`): `form` là `message`, `approval`, `select`, `multi_select`. `options` có `id` (kebab-case, duy nhất), `label`, `does`, `value` (chỉ `select`). `other: true` thêm lựa chọn tự do. `recommendation: {option, why, confidence low|medium|high}` (chỉ `select`, `approval`). `options` và `recommendation` có thể là tham chiếu `$plan.output.options`. Trả lời qua ref `<run-id>:<lần>` bằng `workflow answer --ref ... --choose ... --text`, API, chat hoặc console; **engine không quan tâm ai trả lời**. Nếu câu hỏi đổi trước câu trả lời đầu thì bỏ câu trả lời và hỏi lại một lần. `labels` để lọc hàng đợi.
2. **Giai đoạn** (`asks: true`): nút AI ghi `asks` vào đầu ra, giới hạn trong `returns.options` của workflow; mỗi lựa chọn là `{id, label, does, cost}`, và **`id` được chọn quyết định giai đoạn tiếp theo** (binding `asks_settled` có `option`). `.shared/ask.md` hướng dẫn khi nào dùng ("nếu không ai chọn khác bạn thì đó không phải một câu hỏi") và khi nào không (bạn tự quyết được, dự án đã trả lời trong `rulings.md`, bạn tìm ra được, chỉ là nghi ngờ, không phải do bạn gây ra, xin phép), cùng yêu cầu: hai đến bốn lựa chọn thật, mỗi cái kèm `does` và `cost`, một khuyến nghị, nêu điều gì làm bạn đổi ý, **tìm đủ mọi quyết định** trước khi dừng (người trả lời theo bộ, mỗi vòng thêm tốn một run), và không xây trên khuyến nghị của chính mình.
- Câu trả lời được ghi như "quyết định đã chốt" (`$INPUTS.answers`) và run chạy lại với chúng; câu hỏi cũ không được hỏi lại.
- Hàng đợi: `archon workflow attention [--watch]` liệt kê mọi thứ chờ người, gồm cả "run mà chủ sở hữu đã biến mất".

### fgOS
- **Cửa hỏi riêng** `fgos questions ask --ref <ref> --input <file>` kiểm hình dạng bằng hợp đồng `questions-input.v1.json`: `headline` một dòng tối đa 120 ký tự; `parts.what` và `parts.cause` tối đa 600 ký tự mỗi cái; **2 đến 4 phương án** `{label (≤60), does, gain, harm, cost, recommended?}`; **đúng một** phương án được khuyên; `recommendation`; **`parts.default`** (việc asker sẽ làm nếu không có trả lời, bắt buộc với câu hỏi quyết định); `scope.allows`/`scope.forbids`; `blocks`; tùy chọn `deadline` (RFC 3339) hoặc `boundary` (`grant`, `sandbox`, `protected-config`, `locked-law`; câu hỏi `boundary` không bao giờ tự mặc định).
- **Tự áp mặc định**: `apply_due_defaults` ghi `questions.defaulted` cho câu hỏi quyết định đã mở quá `questionDefaultAfterMinutes` (480 phút, đo từ 331 câu trả lời thật); asker đi tiếp với mặc định, và câu trả lời muộn vẫn được nhận.
- **Mặt chữ cái**: phương án khuyên dùng luôn là `A`, mọi bề mặt (list, show, dashboard, lệnh trả lời) dùng cùng một thứ tự.
- **Chỉ owner trả lời** (từ chối `answer-not-owner` nếu tổ tiên tiến trình có agent CLI); ngoại lệ: secretary và shaper ghi lại lời owner; hook của Claude Code ghi lựa chọn trong `AskUserQuestion`. Có `to` (người hoặc vai khác ngoài owner) và cổng thông báo.
- Câu hỏi mở rộng mà một phương án đòi chạy lệnh thì phải **gọi tên máy** (`x-command-names-machine`).
- **Gate của workflow** (`gate.mode: consent|input`): consent gắn digest subject; `answer` bị từ chối từ worker đã dispatch; câu trả lời chỉ tới một cổng đang được hỏi, không tới milestone giao hàng (RUL-WF-34).
- **Mẫu 5 phần** do tiêu chuẩn giao tiếp quy định (hiện trạng, nguyên nhân, phương án kèm chi phí, khuyến nghị, phạm vi) và "Before asking, run the three questions of When to ask".

### Đặt cạnh nhau
| Chiều | Archon | fgOS |
|---|---|---|
| Dạng trả lời | 4 form: message, approval, select, multi_select; `other` tự do | Chọn một phương án (`--option`) và/hoặc văn bản; không có multi-select; câu hỏi khám phá (`stage: discovery|shape`) cho phép không có phương án |
| Số phương án | Không giới hạn chặt trong engine; hướng dẫn nói 2 đến 4 | **2 đến 4** do hợp đồng ép |
| Mỗi phương án | `id`, `label`, `does`, `cost` (giai đoạn), `value` | `label`, `does`, `gain`, `harm`, `cost`, `recommended` |
| Khuyến nghị | `option`, `why`, `confidence` | đúng một phương án `recommended` + `recommendation` (không có `confidence`) |
| Mặc định khi không ai trả lời | **Không thấy** (trong các file hiện tại) | **Có**: `parts.default`, `deadline`, tự áp sau 480 phút, trừ `boundary` |
| Ranh giới không tự mặc định | Không có | `boundary` (4 loại) |
| Gắn kết quả với hành động kế | **Mạnh**: `id` chọn quyết định giai đoạn nào chạy | Lead quyết bước kế; không có ánh xạ khai báo |
| Ai trả lời | Bất kỳ ai hoặc agent; engine không quan tâm | **Chỉ owner** (hoặc kênh được chứng nhận); từ chối agent |
| Gom theo bộ | Hướng dẫn "tìm đủ mọi quyết định" cho giai đoạn; nhiều ask một lần dừng | Secretary gom theo bộ; mẫu và `fgos questions` liệt kê |
| Hỏi lại khi câu hỏi đổi | Có (một lần, bỏ câu trả lời cũ) | `superseded` bằng `--supersedes`; câu trả lời gắn id câu hỏi |
| Hạn chế hình thức | Schema cho `asks`; hướng dẫn văn xuôi | Hợp đồng máy kiểm (120/600/60 ký tự, đúng một khuyến nghị) và `question-unclear` |
| Hiển thị | `workflow attention --watch`, console | `fgos questions`, mailbox, dashboard; chữ cái thống nhất mọi bề mặt |
| Người nhận | Không chỉ định | `to` (vai hoặc bên ngoài), cổng thông báo, câu trả lời ngoài có xác minh |
| Dữ liệu động | `options`/`recommendation` lấy từ đầu ra nút trước | Soạn lúc hỏi |

### Nhận định
- **fgOS mạnh hơn ở cửa hỏi** (mặc định tự áp có số đo thật, `boundary`, hợp đồng máy kiểm, một chủ trả lời, gain/harm/cost từng phương án).
- **Archon mạnh hơn ở nối câu trả lời với hành động** (`id` lựa chọn chọn giai đoạn kế) và ở **đa dạng form** (`multi_select`, `other`, `approval`).
- Phát biểu ở báo cáo cũ "Archon có `if_unanswered` nên học" **không đứng vững**; fgOS đã có và hơn.

### Điều có thể học
1. **Gắn mỗi phương án với một hành động có tên** trong gate/khung: ví dụ khi câu hỏi hỏi về "hết vòng sửa", các phương án `send-back`, `one-more-round`, `replan`, `take-as-is`, `drop`, `reshape` mỗi cái chỉ tới một route đã khai ở `decisions` của guide. Tận dụng `decisions.mayInstead` và `route` của finding (`patch|decision-needed|defer`) thay vì thêm cơ chế.
2. **`other`** (lựa chọn tự do phải kèm văn bản): fgOS có `--text` cùng `--option`; rà xem có phương án "khác" bắt buộc kèm văn bản chưa.
3. **`confidence`** trên khuyến nghị: một trường tùy chọn rẻ trong `parts`.
4. Không cần `multi_select`.

---

## Tổng kết sáu điểm
| # | Điểm | Bên nào hơn | Có việc nên làm không (chỉ ghi nhận, chờ chủ chọn) |
|---|---|---|---|
| 1 | Biểu thức | Mỗi bên mạnh ở một hướng | Không; không thêm DSL |
| 2 | Thứ tự | Archon dự đoán được; fgOS thích ứng và có dấu vết deviation | Phân loại vòng do hạ tầng (xem 5) |
| 3 | Bằng chứng | fgOS hơn về gắn cây và kiểm máy; Archon hơn về từng dòng nghiệm thu và `ran/read` | `item_lines`, `evidence_kind`, `if_wrong`, `noticed` |
| 4 | Hạ tầng | Gần nhau; fgOS chặt hơn, Archon có danh sách ưu tiên có đáy | Không |
| 5 | Hạn mức lặp | Archon phân biệt vòng do hạ tầng và có vòng thu hẹp, `grants`, `reset_on` | Vòng không tính do hạ tầng, vòng thu hẹp một lần, hiện số còn lại |
| 6 | Hỏi người | fgOS hơn ở mặc định và ranh giới; Archon hơn ở nối câu trả lời với hành động | Gắn phương án với route; `confidence` |

## Chưa kiểm chứng
- Chưa đọc code land và `catch-up` của fgOS nên chưa biết lỗi do nhánh nền di chuyển hay tệp sinh có đang bị tính vào `fix_per_slice` không.
- Chưa đọc `propose.rs` và `proposer.rs` đủ để biết `fix_per_slice` thật sự đếm gì khi lead sửa nhiều lần.
- Chưa đọc `core/watcher/definitions` về câu hỏi quá hạn để chắc rằng việc áp mặc định thật sự chạy trên máy này (watcher tắt ở đây theo quyết định của chủ, bật trên fg-server2).
- Chưa đọc nội dung `drain`, `split`, `land` của Archon.

## Câu hỏi còn mở cho chủ
- Trong các điều "có thể học", bạn muốn gom nhóm nào thành một plan? Đề xuất: (a) hợp đồng `review-item` (điểm 3: `item_lines`, `evidence_kind`, `if_wrong`, `noticed`), (b) khung (điểm 5: vòng không tính do hạ tầng, vòng thu hẹp, hiện số còn lại).
- Bạn có muốn tôi đọc code land và `proposer.rs` để xác nhận hai điểm chưa kiểm ở điểm 5 trước khi mở plan không?
