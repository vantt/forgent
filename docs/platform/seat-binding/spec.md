# Spec: Seat Binding (một authority cho câu hỏi "ghế này chạy bằng gì")

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Preserve the Seat Binding contract, rules, decisions and implementation pointers
Design status: Accepted at atomic cutover
Owner: Seat Binding component
Source: docs/specs/seat-binding.md at 947dc310396071a4d530216d5c06d05993d63bf5
Implementation: Built and on main. Owner approved the full text on 2026-10-20; the ranking and tier stages are the Rust crate `fgos-seat-binding` (`packages/seat-binding/rust`), the `bind()` composition is `fgos-execution`, and Node calls both through the host route (section 16). The delivery plan 261020-2132 is still marked draft, but its work landed (program board), so its status is a stale record, not a gap in the code
Provenance: docs/specs/seat-binding.md at 947dc310396071a4d530216d5c06d05993d63bf5; first committed in e0e52312a (2026-10-20)
Writer type: Human + agent coauthor
Canonical for: Which single authority answers "what does this seat run on": the seat binding contract, rules, decisions and implementation pointers
Use this when: Changing how a seat resolves to a provider, model or tier, or reading the seat binding decisions
Do not use this for: Per-run executor selection outside seat binding, or implementation claims beyond the cited code pointers
Canonical: Yes
Last reviewed: 2026-11-06
Related:
- docs/platform/component-boundary.md
- docs/platform/work-state/contracts/knowledge-registry.md
```

Legacy source metadata (provenance only; not implementation coverage or promotion):

```yaml
---
area: seat-binding
updated: 2026-10-21
status: implemented — owner duyệt toàn văn 2026-10-20 21:31 ("ok, duyệt spec Seat Binding"); quyết định D-ADR0072 (Seat Binding: one authority for agent seat choice) (mục 15); code land 2026-10-21, con trỏ thực thi ở mục 16. Các câu "trước Seat Binding" trong mục 1–12 mô tả code trước đợt; mục 13 là bằng chứng của bản duyệt; điều đợt triển khai chứng minh là sai nằm ở mục 17 (erratum).
sources: [seat-binding-spec-draft-rev2-consolidated, seat-binding-spec-draft-rev1, seat-binding-council-synthesis, seat-binding-needs-and-mechanisms-inventory, model-family-tier-ladders]
decisions: []
coverage: full-target
---
```

> **Trạng thái: implemented (2026-10-21).** Spec này là hợp đồng của Seat Binding và code đã theo nó; câu nào nói "trước Seat Binding" mô tả code trước đợt chuyển đổi, và chỗ đợt triển khai chứng minh spec sai được sửa tại chỗ và ghi ở mục 17. Spec thay phần chọn ghế của RUL80 (an account is chosen first, then a CLI), RUL91 (a person may pin the provider account of a unit run), RUL98 (workflow start passes --timeout and --account to each Unit), RUL102 (a tier cell names its pool; one family has one executor), RUL103 (runner.maxTier caps every seat) và RUL106 (a seat walks a tier declared order and its cell entries) trong [spec.md](../runner/spec.md) (mục 15).

## 1. Mục đích và phạm vi

Trước Seat Binding một quyết định, "ghế này chạy bằng executor, model, effort, tier, account nào, hỏng thì đi đâu", bị tính ở nhiều nơi: `bind()`, `provider-capacity`, `assignment-policy`, cổng ghi, doctor. Ba gốc rễ: `rigor` gánh ba việc (số checker, độc lập, tier); config không có tầng "ghế"; cùng một quyết định bị tính lại ở nhiều chỗ nên lệch nhau.

Mục tiêu của owner (2026-10-20 09:54): mọi nhu cầu đều cấu hình được, kể cả khẩu vị theo ghế và theo capability; máy in ra một câu cho mỗi ghế, nói rõ executor, model, effort, tier, account nào được chọn và quy tắc nào cấp từng phần; mỗi sự thật khai một lần.

Nguyên tắc chọn model (owner 09:50): việc đã có kế hoạch và hướng dẫn chạy model rẻ ở đúng mức; việc nghĩ phức tạp, góc nhìn riêng, thiết kế đặc biệt chạy họ premium.

**Phạm vi: chỉ ghế agent.** Một capability do tool executor (`kind: tool`, ví dụ `impact-analysis` → `gitnexus`, `pane-labeling` → `herdr`) phục vụ giữ đường đi hiện có; Seat Binding không giải và không viết lại nó.

## 2. Từ vựng

| Từ | Nghĩa |
|---|---|
| **seat** | một chỗ ngồi trong một Unit, id duy nhất trong Unit |
| **role** | một trong năm: `producer`, `synthesizer`, `reviewer`, `red-team`, `judge`. `panelist` bị bỏ; panel = N ghế `producer` cộng một `synthesizer` |
| **persona** | ai ngồi ghế (giọng, phong cách, ranh giới quyết định, skill, phạm vi tool). Seat, role và persona là ba thứ tách |
| **posture** | thuộc tính của pattern: `readOnly`, `forceOutOfProcess`, stance của thành viên panel. Hành vi ghi và launch đến từ posture, không bao giờ từ role `producer` |
| **tier** | mức mạnh của model, sáu bậc (mục 5.1) |
| **effective rigor** | độ cẩn thận; chỉ quyết số checker và độc lập (mục 5.2) |
| **cell** | một ô `modelPolicies.<family>.<tier>`: model cộng effort tuỳ chọn (mục 5.3) |
| **family / pool** | một agent executor phục vụ đúng một family (doctor `executor-family-unique`), nên id executor gọi tên family; pool là bên billing và có state riêng |
| **recommendation** | `tier` do workflow khai trên ghế: tier khuyến nghị, mặc định mang theo như R2 (mục 6), không phải sàn |

## 3. Authority và ranh giới

**Seat Binding là authority duy nhất trả lời "ghế agent này chạy bằng executor, invocation, model, effort, tier và account nào, và nếu hỏng thì đi đâu", kèm lý do cho từng phần.** Không component nào khác tính tier, model, thứ tự executor, thứ tự account hay bước fallback cho ghế agent. Hàng Execution Core của [component-boundary.md](../component-boundary.md) (trước đợt: `bind.mjs` là authority đó) đã chuyển sang Seat Binding cùng đợt.

| Seat Binding sở hữu | Seat Binding không sở hữu |
|---|---|
| Tier, trần, thứ tự executor, cell và pool, thứ tự account, quyết định rotate-hay-next (walk), kiểm ghim và override, độc lập lúc chọn, lời giải thích | Danh sách ghế của Unit: pattern và `seats:` của workflow sinh ra; Seat Binding nhận qua một seat resolver (mục 7.1) |
| Trạng thái account như một port: lease, release, quarantine, lazy probe (adapter = `provider-capacity`) | Chạy agent, transport, confinement, copy login-store (Dispatch Transport and Confinement) |
| `explain` và `dry-bind` = cùng một hàm, chạy không giữ lease | Case admission, frame, trần seat-launch (Workflow; Seat Binding báo số launch đã dùng) |
| Từ vựng tier và định nghĩa ladder (một hằng, nguồn của `$comment`) | Nạp persona và các lớp của nó (`agent-definitions`; tên và đường dẫn do Convention) |
| | Capability do tool executor phục vụ |

**Một cửa đọc, một cửa chọn.** Mọi lần đọc `runner.capabilities` đi qua `bind()` (các trường ràng buộc, qua crate) hoặc `src/runner/capability-config.mjs` (mỗi trường một hàm, chỉ đọc section phẳng `runner.capabilities`); một executor chỉ được chọn từ `prefer` bởi crate (một purpose đi qua `purposeSeatOf` trong `src/runner/dispatch/plan.mjs`); `for` của tool executor chỉ `toolProvidersOf` đọc. Các hàng `doors` trong `packages/component-authority/model/` (đọc `runner.capabilities`, chọn executor từ `prefer`, tra tool theo capability, tên cũ của registry công cụ, `catalogOf`) buộc điều này bằng `test/architecture.test.mjs`. (retired; last at `85760c6f2`)

Bên gọi chỉ hỏi: `runUnit` sau `fgos run` và `fgos workflow`, đường Work (`assignment-policy` thành consumer mỏng), cổng ghi, doctor, `fgos dispatch explain`, `workflow start --seats`. Walker thứ hai `attemptProviderCapacityFallback` bị xoá (L10).

**Ai hỏi, qua đâu (đợt Execution read door, S5).** Một `bind()` duy nhất, soạn bằng Rust trong crate `fgos-execution` (`packages/execution/rust/src/bind.rs`: persona, launch view, account view, cấu hình keyed theo family) rồi gọi hàm xếp hạng của crate `fgos-seat-binding`; hợp đồng mô hình executor mà bên soạn đọc do Execution sở hữu ([executor-model.md](../runner/contracts/executor-model.md)). Bên gọi trong Rust (`fgos dispatch decide`, `explain`, hook `dispatch-decide`) gọi thẳng trong tiến trình. Bên gọi Node còn lại (S6a: `plan.mjs`, `assignment-runner.mjs`, `run.mjs`, `dry-bind.mjs`, `head-start.mjs`; S7: `loop.mjs`; hai hàng doctor trên bridge) hỏi qua facade `src/runner/execution/bind.mjs` (deleted after e7cb13c089) và `src/seat-binding/client.mjs` tới route `fgos internal seat-binding` **protocol 2**; route nằm ở host wiring (`apps/fgos/src/wiring/seat_binding.rs`), không còn ở crate thuần. Protocol 2 kiểm tra trước op; op là `bind`, `explain`, `plan`, `preflight`, `digest`, `ladder`; mỗi request mang section runner của bên gọi (ảnh chụp lúc run), và trạng thái account do Node gửi theo khoá của lease. Node không tự dẫn xuất lại gì: các hàm dẫn xuất Node còn giữ cho code launch là twin khai trong hàng `doors` "derive executor facts" (`retiredBy` S6a) và chạy cùng vector với hợp đồng. Hàng `doors` "the Node bind facade has only its named callers" liệt kê đúng các bên gọi facade, mỗi bên kèm bước sở hữu. Từ harden 5n (2026-12-16) không còn bên gọi Node nào: facade, client `src/seat-binding/client.mjs` và hàng `doors` đó đã xoá; route `fgos internal seat-binding` không còn bên gọi Node, nên route và hàng doctor `seat-binding-route` đã xoá sau b9912669cd.

## 4. Hình dạng: Shape S (mặc định) và Shape B (nhánh có tên)

### 4.1 Shape S

- **Hai stage thuần trong crate Rust.** Stage 1 *policy*: (seat ask, config) → tier, trần, tập cell, executor theo thứ tự, effective rigor, ràng buộc; cache theo seat + digest config. Stage 2 *ranking*: (policy, peers, walk state, accountView) → một danh sách candidate xếp hạng gọi tên executor, invocation, model, effort, pool, account; chạy lại ở mỗi bước walk và mỗi `lease-conflict`.
- **Facade Node mỏng** gọi crate qua route nội bộ của Rust host, cùng kiểu Convention và Session Identity. Thiếu route thì fail closed; không có JS policy fallback.
- **Không exec host dưới provider lock.** Facade thu `accountView` ngoài `withProviderStateLock`, gọi crate, rồi mới acquire dưới lock. Trước Seat Binding ranking và `ranked[0]` chạy trong lock (`provider-capacity.mjs:623-636`).
- **Quyết định, acquire và replay là một authority.**
  - Mỗi attempt lưu một `bindingInput` có version (seat, role, posture, effective rigor, peers `independentOf`/`preferIndependentOf` lúc quyết, walk state, digest config, nguồn tier và trần, digest accountView) và một `leaseReceipt`.
  - Adapter acquire đúng account crate đã gọi tên, dưới lock hiện có, hoặc trả `lease-conflict`; runner rồi bind lại với view mới, cùng policy.
  - Cổng ghi replay giai đoạn 1 từ config đã commit ở digest của run (từ chối khi lệch) và chạy giai đoạn 2 không có trạng thái lease; receipt của lease được đối chiếu với record provider lúc settle, trước khi một lượt pass được commit; không đọc lại đồng hồ quarantine hôm nay. Câu trả lời sức khoẻ hiện tại của `explain` và doctor chỉ là tạm.
  - Giữ nguyên: ghim cứng; không retry đè lên ghi dở của ghế ghi (RUL92 (a writing seat is not rerun over its own partial writes)); quarantine và lazy probe; trần launch; ghim chạy-cả-run bỏ qua ghế nó không áp được.
- **Ngân sách exec.** Plan phải nêu và đo số host exec cho mỗi seat × round × bước walk, trên facade có sẵn (Session Identity hoặc Convention), với panel ba ghế một bước walk. Chưa đo trong đợt này (mục 13).

### 4.2 Shape B (nhánh có tên, không mặc định)

Rust chỉ sở hữu policy tĩnh của ghế; Execution Core Node giữ placement, độc lập, spread, walk và lease. B khớp bản đồ ranh giới trước đợt này và loại bỏ vấn đề "quyết định và acquire tách đôi" từ cấu trúc, nhưng khi đó hai component cùng trả lời câu hỏi ghế và `explain` ráp từ hai nguồn. **Điều kiện đảo:** owner bác giao thức hai-stage, không-exec-dưới-lock của S, hoặc ngân sách exec đo được thất bại; khi đó hỏi lại S-hay-B kèm bảng chi phí. Shape A (resolver trong `bind.mjs`, không crate) chỉ là mốc giá Node; nó trái quyết định Rust-trước nên không phải lựa chọn.

## 5. Tier

### 5.1 Ladder (một nguồn, `$comment` sinh ra)

| Tier | Việc | Tự kiểm | Ví dụ |
|---|---|---|---|
| nano | mechanical, no reasoning | only recognizes or transforms by pattern? | classify, extract, format, route, vote |
| mini | light reasoning over the given input, narrow scope | enough information, only understand and summarize? | summarize, answer from a given document, small exact fix, review a small diff |
| standard | follows an existing plan, many steps | is there a plan with detailed instructions? | code to a plan, write tests, refactor as described |
| advanced | finds its own way, no ready answer | must investigate and decide how? | hard debugging, complex code, many files with no plan |
| flagship | judgment, design, critique | is the result an opinion or a design? | review, red-team, solution design, panel synthesis |
| frontier | the costliest decisions | hard to reverse, costly if wrong? | architecture lock-in, final synthesis of an important council |

Bảng là một file hợp đồng chung `packages/seat-binding/contracts/seat-binding.tier-ladder.v1.json` (tên tier, độ mạnh, định nghĩa); crate nhúng nó lúc build (`tier.rs`), loader config Node đọc cùng file đó cho `MODEL_POLICY_TIERS`, nên hai bên không thể lệch. Cách hiển thị đã đổi (xem mục 15, bản ghi cập nhật Config): thang nằm trong `description` của `modelPolicies`, `tierFallback`, `maxTier` ở `core/config-schema/runner.schema.yaml` và được hiển thị thành dòng `@fgos:doc` trong file config (docs/platform/config/spec.md mục 7); khoá `"$comment"` không còn được ghi hay đọc;  `explain` in định nghĩa tier của ghế. `$comment` bị gỡ trước khi validate và trước hash config ngữ nghĩa.

### 5.2 Rigor tách khỏi tier

| Khái niệm | Trả lời | Do ai quyết |
|---|---|---|
| tier | model mạnh cỡ nào | mục 5.4 |
| effective rigor | cẩn thận cỡ nào | mạnh hơn của rigor capability (entry cap, không có thì prefix) và rigor của unit |
| ↳ số checker | bao nhiêu ghế checker | `runner.loops.reviewed.checkersByRigor[effectiveRigor]` ∪ `params.minCheckers` |
| ↳ độc lập cứng | các ghế có buộc khác family | bảng pattern mục 7.3, độ chặt theo effective rigor |
| trần ngân sách | nhiều nhất một ghế được | `maxTier` (mục 5.4 bước 4) |

`rigorToTier` bị xoá; tier khai trực tiếp. Hệ quả: code đã có plan chạy rigor cao (nhiều checker, độc lập chặt) trên tier rẻ; hội đồng thiết kế chạy tier cao không cần thêm checker. Work item `risk: heavy` không tự nâng tier nữa; chỉ thêm checker.

### 5.3 Cell

| Dạng cell | Nghĩa |
|---|---|
| `"<model>[@<pool>]"` | model; pool mặc định là pool của family; không effort |
| `{ "model": "...", "pool": "...", "effort": "..." }` | `pool` và `effort` tuỳ chọn |
| mảng không rỗng các dạng trên | entry theo thứ tự, walk lần lượt trong family |
| bỏ khoá tier | **unmet**: family không phục vụ tier này (deepseek và glm không có flagship, frontier) |

- Một cell là model cộng effort tuỳ chọn. Collapse khai báo giữa hai tier liền kề được phép.
- `parseTierCell` (`tier-cell.mjs:25-40`, trước đợt từ chối mọi giá trị không phải chuỗi) nhận dạng object; cell chuỗi vẫn hợp lệ nên cell cũ migrate nguyên.
- Effort là một phần lời hứa của tier: vào `bindingIdentity`, snapshot binding và so sánh ở cổng ghi. Override không được hạ effort của cell (từ chối `effort-below-cell`); override bằng hoặc cao hơn thì nhận như hôm nay.
- Cell không effort chạy ở mức riêng của template invocation (template pi/omp ghi cứng `--thinking medium`); mức đó được ghi lại nhưng không phải lời hứa.
- Effort mà CLI thật của candidate không render được thì bỏ candidate; với ghim cứng thì từ chối `effort-unsupported`, kèm các mức CLI render được.
- Từ vựng effort đợt này là `REASONING_EFFORT_VALUES` = `low, medium, high, max` (`config.mjs:519`). Mở rộng (`xhigh`, `minimal`, `off`) và đổi tên model có effort trong tên (gemini `-low`/`-medium`/`-high`) đi cùng diff làm mới model riêng.
- Không còn lối thoát inline-lead: ghế không có candidate nào sống sót thì bị từ chối theo tên, kể cả khi không cấu hình candidate nào. Trước đợt `bind.mjs:500-514` giao ghế `producer` cho lead phiên với `model: 'default'`, `source: 'session-lead-inline'`, vượt mọi luật tier, cell và trần; lối hẹp còn lại (Unit không cấu hình candidate nào, phiên không headless) không cửa production nào chạm tới vì mọi cửa đều headless (và mọi workspace đang chạy đều khai `tierFallback` cho đủ tier), nên đã gỡ hẳn cùng `fgos run record`.

### 5.4 Hợp tier (project thắng, `maxTier` là cần gạt ngân sách)

Cho một ghế agent, theo thứ tự:

1. **Tier đã giải** = giá trị đầu tiên được khai theo danh sách (bảng đầy đủ ở mục 6.3):
   1. khoá persona của project: `personas.<p>`;
   2. khoá role của project: `roles.<role>`;
   3. `tier` trong workflow (khuyến nghị): của ghế, rồi của unit;
   4. mặc định capability của project: `cap.tier`, rồi `prefix.tier`;
   5. tier trong domain package (đợt sau; vắng đợt này);
   6. `defaults.tier`.
2. **Override.** Tier override cao hơn tier đã giải bị từ chối `tier-escalation-unauthorized` trong đợt đầu (mục 5.5). Override bằng hoặc thấp hơn thì nhận, ghi `tierSource: override`.
3. **Nguồn hiển thị.** Binding record, run evidence và `explain` mang `tierSource` (đường config chính xác, `workflow:<id>/<unit>/<seat>` hoặc `override`). Khi giá trị chọn khác khuyến nghị của workflow, chúng mang cả khuyến nghị, ví dụ `workflow recommends frontier, project config sets flagship (personas.system-lens.tier)`.
4. **Trần ngân sách.** `maxTier` = `cap.maxTier` ?? `prefix.maxTier` ?? `maxTier` toàn cục; giá trị của capability được phép cố ý vượt giá trị toàn cục. Tier đã giải cao hơn `maxTier` thì **bị hạ xuống `maxTier`, hiển thị**: `tierSource`, `loweredFrom` và lý do `max-tier-cap` (gọi tên dòng `maxTier`) vào `explain`, binding record và run evidence.
5. **Cell.** Family không có cell ở tier cuối thì bị bỏ qua trong walk. Nếu không candidate được phép nào có cell ở tier đó, ghế bị từ chối `tier-cell-missing`, gọi tên dòng config cần đổi (khoá tier đã đặt nó, hoặc danh sách `prefer` đã hạn chế). Ghế ghim cứng vào family không có cell đó cũng bị từ chối như vậy. Thiếu cell không bao giờ hạ tier.
6. **Liên tục.** Ghế chạy nhiều round trong một unit (Delphi `sameSeat`, rebuttal của debate) giữ executor + model + effort. Xoay account trong cùng pool được phép nếu giữ được ghim đó; không thì ghế bị từ chối `seat-continuity-unavailable`. Invocation chỉ bị so khi nó được ghim (`prefer` hoặc override): invocation không ghim lấy theo môi trường của driver hiện tại (pane herdr hay process thường), như mọi round đầu, nên chạy tiếp từ một terminal khác không làm mất ghế. Candidate đã hỏng vẫn là hỏng dù chỉ invocation không ghim của nó khác. Lời từ chối gọi tên điều khác đầu tiên (executor không còn là candidate, model, pool, effort, invocation ghim, hoặc đã hỏng), giá trị đã giữ, giá trị đang có, và dòng config nếu có; khi ghế còn đúng danh tính nhưng không chạy được thì nói lý do bên trong (ví dụ pool và vì sao account của nó đã hết). Nơi engine nhận lời từ chối này, nó thêm trường `resume` (cách gỡ nguyên nhân và lệnh `fgos run --resume <id>`), tách khỏi lời từ chối; engine không biết playbook: khi Workflow kết thúc step vì lời từ chối này, nó chỉ nói là cần case mới và ledger của case không giữ trường `resume`.

Tên tier sai trong config là lỗi load. Việc hạ tier duy nhất từng xảy ra là `max-tier-cap` hiển thị; không gì hạ tier âm thầm.

### 5.5 Quyền nâng tier

- Cửa (ranh admission hoặc invocation) tính một `raiseAuthorized` đáng tin; crate không bao giờ đọc `override.origin`. Quyền mặc định là agent. Cùng cổng này điều khiển `acceptDependence` (trước đợt `bind.mjs:385` tin `origin === 'human-cli'`).
- Trước đợt `human-cli` là chuỗi tự khai: `bin/fgos.mjs:2851` gán cho mọi override không có origin; `:2862/:2878/:2889` tổng hợp cho `--effort`, `--timeout`, `--account`; `src/workflow/unit-handoff.mjs:198` (retired; last at `3fda0e6433`) tổng hợp trong handoff workflow.
- **Đợt đầu:** không cửa nào chứng thực được con người cho `fgos run` trực tiếp (mục 13), nên `raiseAuthorized` là false ở mọi cửa. Tier chỉ tăng qua config project đã commit (khoá tier, `maxTier`) hoặc khuyến nghị workflow. `fgos run --tier`/`--override` nâng tier bị từ chối `tier-escalation-unauthorized`; `--effort`, `--timeout`, `--account` vẫn chạy vì không phải nâng tier.
- `--capability` và `--persona` trên `fgos run "<prompt>"` là khai báo của chính unit (như cùng khoá trong file `--unit`), không phải nâng tier: tier của capability hay persona đó đã nằm trong config project đã commit nên được nhận. Chỉ `--tier`/`--override` nâng tier bị từ chối.
- **Mục sau:** nâng qua consent gate của workflow, trả lời bằng `fgos workflow answer --approve`, digest subject của nó phủ ghế và tier xin.

## 6. Cấu hình

### 6.1 Ai khai gì

| Bên khai | Khoá | Ghi chú |
|---|---|---|
| Workflow unit | `capability`, `pattern`, `persona?`, `rigor?`, `tier?`, `seats: [{seat, role, persona?, tier?}]` | `tier` là khuyến nghị: của ghế trước, rồi của unit (phủ mọi ghế unit chạy, cả ghế checker do pattern sinh); chỉ định nghĩa workflow đã đăng ký được khai, file unit/stdin bị từ chối; không bao giờ `prefer`, `executor`, `overrides` |
| Domain package (đợt sau) | `tier`, độc lập | chỉ phần mang theo được; không bao giờ `prefer` |
| Project `.fgos/config.yaml` `runner` | `defaults`, `maxTier`, `tierFallback`, `modelPolicies`, `capabilities`, `roles`, `personas` | tiếng nói cuối, trong khuôn mục 5.4 |
| Global `~/.fgos/config.json` | `llmAccounts`, executor máy | không nhận khoá mới đợt này (mục 9) |

Workflow khai ghế tường minh; workflow không bao giờ khai `prefer`. Khẩu vị role và persona sống trong hai bảng riêng của config project, áp cho mọi capability (`runner.roles.red-team.prefer = ["xai"]`); hàng capability chỉ giữ việc và khả năng tool (D-ADR0080 (persona and role taste live in runner.personas and runner.roles)). Một prefix capability không phải domain; không có khoá `domains`. Ghế checker mang capability của unit.

### 6.2 Schema

| Khoá | Hình | Nghĩa |
|---|---|---|
| `defaults.tier` | tier | mặc định hệ thống (`standard`) |
| `maxTier` | tier | trần ngân sách toàn cục |
| `tierFallback.<tier>` | danh sách family, đủ sáu khoá gồm `mini` | thứ tự walk sau danh sách lần đầu |
| `modelPolicies.<family>.<tier>` | cell (mục 5.3) | thiếu khoá = unmet |
| `capabilities.<cap-or-prefix>` | `{ tier?, maxTier?, rigor?, prefer?, ...khoá hiện có }` | `<prefix>:*` khớp mọi capability bắt đầu `<prefix>:` |
| `roles.<role>` | `{ tier?, prefer? }` | một trong năm role; chỉ file project; áp cho mọi capability |
| `personas.<persona-name>` | `{ tier?, prefer?, pool? }` | tên persona trần; chỉ file project; áp cho mọi capability |

- `prefer` là khoá duy nhất, giữ hình sẵn có: id executor, hoặc `{executor, invocation}` cho ghim. Không có khoá `families`: capability còn do tool executor phục vụ (`impact-analysis: prefer "gitnexus"`), nên "family" không phải khái niệm config chung. Với agent executor, id gọi tên family của nó (một executor mỗi family, `executor-family-unique`, `apps/fgos/src/wiring/doctor/execution.rs`), nhờ đó `prefer` gặp được `tierFallback` và `modelPolicies` khoá theo family (ví dụ executor `glm` ↔ family `z-ai`). Spec viết ghim invocation là `family#invocation`; trong config là entry `{executor, invocation}`.
- `personas.<name>.pool` (chuỗi không trống, không có mặc định; vắng = pool của cell như trước): ghế của persona chỉ thuê account từ pool này, cho mọi family nó đi qua; pool mà không cell tier nào gọi tên chỉ tới được qua khoá này. Mọi account, thứ tự, quarantine và lý do từ chối là của sẵn có: pool không có account bật giữ login store cho CLI là `pool-unusable`, pool hết account sẵn sàng là `no-account-available`, và ghế không bao giờ rơi sang pool của family. Role không có khoá này (`runner.roles.<role>.pool` bị schema từ chối đích danh, binding trả `invalid-config` với `roles.<role>.pool`). `explain` ghi nguồn: `pool: personas.<name>.pool = <pool>`. Bằng chứng: các case golden "a persona with a pool binds claude ..." đến "a blank persona pool ...".
- Khoá capability hiện có (`description`, `aliases`, `confinement`, `serves`, `persona`, `minCheckers`, `verify`) giữ nguyên.
- Không capability nào có `minCheckers` mặc định trong mã. `red-team` đến từ dòng `high` và `critical` của `checkersByRigor`, hoặc từ một mục `minCheckers` khai trong cấu hình (khoá khớp đúng được xét trước, rồi theo tiền tố). Quyết định owner 2026-12-25: việc nhỏ có một người viết, một người review; thay mặc định cũ "`code` và `code:*` luôn có `red-team`", vốn là tri thức domain nằm trong engine.
- `checkersByRigor` nằm ở `runner.loops.reviewed` (không còn dưới `runner.patterns.reviewed`). Một rigor dưới `standard` không có dòng riêng rơi về dòng `standard`; thiếu dòng `high` hoặc `critical` là lỗi cấu hình.
- Id ghế dành riêng là `verify` và `verifier`: một ghế khai trùng bị từ chối `param-invalid`. Tên dành riêng trong catalog pattern là `seatBinding` và `defaultRule`.

### 6.3 Thứ tự ưu tiên theo từng thuộc tính

| Thứ | `tier` | `prefer` (thứ tự lần đầu) | `maxTier` | `rigor` |
|---|---|---|---|---|
| 1 | override bằng hoặc thấp hơn tier đã giải (mục 5.4 bước 2) | override executor | `cap.maxTier` | `cap.rigor` |
| 2 | `personas.<p>` | `personas.<p>` | `prefix.maxTier` | `prefix.rigor` |
| 3 | `roles.<role>` | `roles.<role>` | `maxTier` toàn cục | — |
| 4 | **`tier` của workflow: ghế, rồi unit** | `cap.prefer` | | |
| 5 | `cap.tier` | `prefix.prefer` | | |
| 6 | `prefix.tier` | `tierFallback.<tier>` | | |
| 7 | tier domain (đợt sau) | | | |
| 8 | `defaults.tier` | | | |

Luật:
- Mỗi thuộc tính giải độc lập xuống cột của nó; một ghế có thể lấy `tier` từ dòng này và `prefer` từ dòng khác. `maxTier` rồi chặn `tier` (mục 5.4 bước 4).
- Danh sách thay thế, không gộp; bảng `roles` và `personas` tra theo khoá, một lần cho mọi capability.
- Vắng = kế thừa dòng sau. `prefer: []` là lỗi load.
- `prefer` chỉ xếp thứ tự lần thử đầu; khi hỏng, walk theo `tierFallback.<tier>` giới hạn trong các family của danh sách ghế (capability chỉ thu hẹp).
- Prefix = chữ trước dấu `:` đầu tiên; capability không có `:` không có dòng prefix. Chỉ một cấp prefix nên không có hoà giữa các prefix.
- Fallback bare-verb (`code:review` → `review`, `bind.mjs:70-84`) bị gỡ cùng đợt; plan liệt kê mọi consumer của lookup đó (dòng doctor, `explain`) trước khi xoá. Lookup thành: khoá chính xác → `<prefix>:*` → defaults, gộp theo từng thuộc tính thay vì chọn một entry theo `prefer` dùng được.
- Độc lập và spread áp sau precedence, như một bộ lọc (mục 7.3); `explain` gọi tên bộ lọc đã di chuyển một ghế.

### 6.4 Persona

- Workflow loader khám phá workflow đóng gói (`<wf>/wf.<wf>.yaml`) bên cạnh file phẳng và gắn `{sourcePath, workflowDir, owningDomain|null}`; `owningDomain` đến từ vị trí file, không bao giờ từ prefix capability. Hôm nay `src/workflow/loader.mjs:72-98` (retired; last at `3fda0e6433`) chỉ quét file phẳng.
- Thứ tự tìm persona: workspace `fgos/agents` → thư mục workflow (`wf.<name>.yaml`, `agent.<name>.yaml`) → domain sở hữu → core. `agent-definitions` giải thứ tự này, nhận `agent.<name>.yaml` cạnh workflow; persona của một domain chỉ thấy trong domain đó. Hôm nay `agentTierDirs` (`agent-definitions.mjs:36-54`) gộp mọi domain vào một tầng và chờ `<name>.yaml`.
- Convention sở hữu luật tên và đường dẫn; đọc, thứ tự lớp và ghim ở lại `agent-definitions`.
- Persona được giải trước `bindSeat`; binding lưu identity đủ (`<layer>:<source>/<name>`) và digest. Khẩu vị tra theo tên persona trần trong `runner.personas`.
- **File persona không bao giờ mang `prefer` hay `tier`**: persona dùng chung giữa các project, còn chọn model là việc của project (project thắng). File persona mô tả ai ngồi ghế (giọng, phong cách, ranh giới quyết định, skill, phạm vi tool). Trường `rigor` sẵn có của nó hôm nay không code chọn ghế nào đọc, và không ảnh hưởng tier hay số checker. Khẩu vị cho persona chỉ khai trong config project, `runner.personas.<name>.{tier, prefer}`, xếp hạng persona > role (owner 21:23; bảng riêng theo D-ADR0080 (persona and role taste live in runner.personas and runner.roles)).

## 7. Danh tính ghế và pattern

### 7.1 Hợp đồng ghế

- Mỗi ask và result mang `seat` (id duy nhất trong unit), `role` (một trong năm) và **posture** của pattern (`readOnly`, `forceOutOfProcess`, stance của thành viên panel).
- Binding, thư mục assignment, seat ledger, resume của panel và debate, ref handoff đều khoá theo `unitRun + seat + round + attempt`. Trước đợt khoá theo role (`role-ledger.mjs:20-34`), nên ba ghế `producer` sập thành một ô.
- Một seat resolver sinh danh sách ghế cho thực thi, mô phỏng, doctor và đếm launch của admission. Nó kiểm id ghế duy nhất và bội số role của pattern.
- Thành phần:
  - `solo`: một ghế `producer` trừ khi khai khác.
  - `reviewed`: ghế `producer` cộng một **ghế checker** mỗi tên từ `checkersByRigor[effectiveRigor]` ∪ `minCheckers` (xem mục 6.2), id ghế = tên ghế checker trừ khi khai. Ghế checker là `reviewer`, `red-team` hoặc `tester`; `tester` mang role `reviewer` (chỉ để tra khẩu vị) nhưng posture không phải verdict: kết quả của nó không đòi assessment và không đỡ verdict receipt. Một unit khai ghế phải khớp đúng tập ghế checker cần, thiếu hay thừa bị từ chối `seat-multiplicity`. Rigor chỉ quyết tập này, không quyết tier. (Erratum E1.)
  - `panel` và `debate`: bắt buộc `seats:`. `params.members`, `params.role`, `params.synthesizeRole` và khoá `panelist-N` của `roleTasks` bị xoá; `roleTasks` và `workflow start --seats` khoá theo ghế.
  - `debate`: `thesis` và `antithesis` thành ghế role `producer`; `judge` là ghế role `judge` (trước đợt `patterns/debate.mjs:35-43` khoá chúng theo role).
- `CHECKER_ROLES` (`bind.mjs:19-24`, ép out-of-process theo tên role và tiền tố `panelist-`) được thay bằng posture.
- Stance ghi theo posture thành viên panel, không theo loại role (`role-tasks.mjs:100` trước đợt khoá theo `kind === 'panelist'`, đã bỏ).

### 7.2 Thứ tự launch

Ghế được bind và giữ chỗ theo thứ tự resolver liệt kê; mỗi binding được công bố lên seat ledger trước khi ghế kế bind; launch chỉ song song sau khi cả batch đã bind. Facade subprocess không được để ba producer đọc tập peer rỗng (trước đợt chỉ đúng vì bind-and-note chạy trong một đoạn đồng bộ, `role-ledger.mjs:13-17`; nay hàng đợi tuần tự của seat ledger bảo đảm).

### 7.3 Độc lập theo pattern

| Pattern | Mềm (spread, ưu tiên khác family) | Cứng (từ chối nếu không đạt) |
|---|---|---|
| solo | — | — |
| panel | các producer với nhau; synthesizer so với producer | — |
| reviewed | — | mỗi checker so với producer; ở high/critical, các checker đôi một |
| debate | hai bên | judge so với cả hai bên |

Luật cứng không đạt thì từ chối ghế `independence-unsatisfiable`, gọi tên các peer; `explain` in luật nào đã di chuyển một ghế.

## 8. Ghim và cờ `--provider`

- Ghim invocation (`family#invocation`, trong config `{executor, invocation}`) là cứng: invocation đã ghim không có thì từ chối ghế `pin-unsatisfiable` (hoặc bỏ candidate khi ghim thuộc override chạy-cả-run); không bao giờ âm thầm đổi invocation khác; `explain` in lý do. Chỉ entry không có invocation mới để transport chọn. (Một lần chạy từng thấy ghim `codex-cli-bwrap` của `code:review` bị thay bằng `codex-herdr`; điều đó thành từ chối.)
- Ghi chú cho diff cấu hình model sau: ghim `code:review` và `code:debug` (`codex-cli-bwrap`, `claude-cli-bwrap`, cạnh `confinement: {mode: required, policy: host-write-denied}`) là ứng viên gỡ, chỉ giữ yêu cầu confinement. Invocation herdr thoả yêu cầu đó lúc bind (mục 13), kèm caveat `herdr-partial-maturity` đã ghi.
- `fgos run --provider` giữ khoá theo executor đợt này; entry `{executor, invocation}` lo dạng ghim.
- Ghim account (`--account pool/account`, khoá `account` của override) chỉ áp cho ghế mà lựa chọn đầu tiên đã thuộc pool đó; nó không bao giờ chuyển ghế sang pool khác, kể cả sang entry của cùng family ở pool khác. Ghế còn lại chạy không ghim và lý do `account-pin-other-pool` ghi trong provenance (quyết định 71, 3a của chủ dự án; case vàng "an account pin never moves a seat whose first choice is in another pool").

## 9. Chuyển đổi (đã xong, mã chuyển đổi đã gỡ)

Đợt chuyển từ "rigor chọn tier" sang "config khai tier" đã chạy xong trên mọi workspace; mã chuyển đổi, doctor `seat-binding-drain` và test hàng rào đã gỡ ngày 2026-10-23 (mục 15). Những gì còn sống:

1. **Config.** Config project mang tier khai trực tiếp; `runner.rigorToTier` không còn trong schema. Một config project còn khoá đó bị validation thường từ chối, tên khoá trong thông báo, và người dùng xoá khoá rồi khai `tier` (`packages/execution/rust/tests/core_runner_config.rs`, tests `the_loader_gives_the_checked_config_or_the_refusal_node_gave_for_every_recorded_document` and `a_refused_door_gives_the_door_message_or_the_retired_key_sentence_with_its_position`). `fgos setup` (12f8a187a) không chuyển config cũ nữa. Marker `runner.patterns.seatBinding.schema` là tên dành riêng trong catalog pattern; config project đã chuyển mang `schema: 2`, validator đọc `1` và `2`, và một release cũ không đọc được `2` nên từ chối file đó (hàng rào có chủ ý). Thiếu marker không bị từ chối, nhưng `fgos doctor` cảnh báo khi project có `runner.loops.*` mà marker thiếu hoặc dưới `2`.
2. **File global.** File global không nhận khoá seat binding. Một `runner.rigorToTier` trong `~/.fgos/config.json` bị từ chối lúc nạp, thông báo nêu tên file global; doctor `config-unknown-key` báo khoá đó (là khoá không còn trong schema) ở cả hai cấp. Đoạn bỏ khoá trong bộ nhớ (`dropRetiredGlobalKeys`) đã gỡ 2026-10-24, sau khi chủ máy xoá khoá khỏi file global trên cả ba máy.
3. **Hash.** `snapshotRunnerConfig` (`run.mjs`) phủ `defaults`, `maxTier`, `tierFallback` và không có `rigorToTier`.
4. **Bản ghi cũ.** `unit.json` trước hàng rào (không có `seatSchema`) không resume được: bị từ chối `record-predates-seat-binding`; lịch sử của nó và ref theo role vẫn đọc qua `legacy-seat-read.mjs`, giữ vĩnh viễn theo quyết định của owner.
5. **Doctor.** `seat-binding-dry-bind` bind mọi ghế của mọi workflow đã đăng ký (cả workflow đóng gói) bằng cùng hàm, trong phiên headless cố định, không lease, không khởi động gì. Từ chối chính sách là fail; không có pool, trạng thái account, `max-tier-cap` và family dùng chung là thông tin. `seat-binding-config` chỉ so `$comment` của config project với ladder (lệch được báo, không fail). `fgos setup` (đã gỡ trong 12f8a187a) làm mới `$comment` lệch, không backup.
6. **Bản ghi quyết định.** D-ADR0072 (Seat Binding: one authority for agent seat choice) supersede phần chọn ghế của sáu rule ở mục 15 (không sửa tại chỗ); spec runner và workflow trỏ về đây.

## 10. Ví dụ minh hoạ

### 10.1 Config dùng cho các ví dụ

```json
"defaults": { "tier": "standard" },
"maxTier": "flagship",
"capabilities": {
  "architecture:*": {
    "tier": "flagship", "rigor": "high",
    "prefer": ["claude", "openai", "gemini", "xai", "deepseek"]
  },
  "architecture:shape": { "rigor": "critical", "maxTier": "frontier" },
  "architecture:critique": { "maxTier": "frontier" },
  "architecture:synthesize": { "rigor": "critical", "maxTier": "frontier" },
  "group-cognition:*": { "prefer": ["claude", "openai", "gemini", "xai", { "executor": "glm", "invocation": "pi-cli-bwrap" }] }
},
"roles": { "red-team": { "prefer": ["xai"] } }
```

`architecture:explain` không cần entry: nó kế thừa flagship từ prefix. Ghế critique nào mang frontier là khuyến nghị của workflow trên ghế đó; ví dụ đặt nó ở producer của critique. Tên model dưới đây là cell của config forgentX lúc duyệt.

### 10.2 `architecture-advisory` từ đầu đến cuối

Workflow (`shape-proposals` đã chuyển):

```yaml
- id: shape-proposals
  template:
    capability: architecture:shape
    pattern: panel
    blind: true
    seats:
      - { seat: system,      role: producer,    persona: system-lens, tier: frontier }
      - { seat: alternative, role: producer,    persona: alternative-lens }
      - { seat: constraint,  role: producer,    persona: constraint-lens }
      - { seat: synthesis,   role: synthesizer }
```

| Unit / ghế | Tier (nguồn) | maxTier | Executor → model | Độc lập |
|---|---|---|---|---|
| frame-context / producer | flagship (`architecture:*`.tier) | flagship (toàn cục) | claude → `opus` | — |
| shape / system | frontier (khuyến nghị workflow thắng `architecture:*`.tier) | frontier (cap) | claude → `fable` | panel mềm |
| shape / alternative | flagship (`architecture:*`.tier) | frontier | spread: openai → `gpt-6.1-sol` | mềm |
| shape / constraint | flagship | frontier | spread: gemini → `gemini-4-argon-high` | mềm |
| shape / synthesis | flagship | frontier | xai → `grok-4.6` (spread mềm: family ít peer nhất thắng; erratum E2) | mềm |
| critique / producer | frontier (khuyến nghị workflow của ghế) | frontier (cap) | claude → `fable` | — |
| critique / reviewer | flagship (prefix) | frontier | cứng ≠ claude: openai → `gpt-6.1-sol` | cứng so với producer |
| critique / red-team | flagship | frontier | `roles.red-team.prefer` → xai `grok-4.6` | cứng; đôi một ở high |
| synthesize / producer | frontier (khuyến nghị workflow của ghế) | frontier | claude → `fable` | — |
| synthesize / reviewer, red-team, tester | flagship (prefix); rigor critical → ba checker | frontier | openai; xai; tester → gemini | cứng, đôi một |
| explain / producer | flagship (prefix) | flagship | claude → `opus` | — |

**Biến thể A (ngân sách bằng mặc định capability).** Project đặt `"architecture:*": { "tier": "standard" }`. Ghế không có khuyến nghị workflow chạy standard; `system` giữ frontier, vì khuyến nghị workflow thắng `tier` của capability và prefix, miễn `architecture:shape.maxTier` cho phép.

**Biến thể B (ngân sách bằng trần).** Project không khai entry `architecture:shape` và giữ `maxTier: flagship` toàn cục. `system` giải ra frontier từ workflow rồi bị hạ: `tier flagship (max-tier-cap: maxTier = flagship, global), lowered from frontier (workflow:architecture-advisory/shape-proposals/system)`. Muốn giữ frontier cho ghế đó, đặt `capabilities."architecture:shape".maxTier = "frontier"`. Muốn ghim thấp hơn cho một persona, đặt `personas.<name>.tier`.

**Biến thể C (từ chối).** Project đặt `"architecture:shape": { "prefer": ["deepseek"] }` dưới biến thể B. Tier bị cap xuống flagship; deepseek không có cell flagship; `prefer` thay danh sách nên không còn candidate khác. Kết quả: `tier-cell-missing: shape-proposals/system flagship — no allowed executor has a cell; change capabilities."architecture:shape".prefer or the tier set by maxTier`.

Một dòng `explain` cho một ghế:

```
architecture-advisory / critique-proposals / red-team  (role red-team, capability architecture:critique)
  → xai grok-4.6 @ flagship, effort: invocation default (medium), account xai/<id>
    tier: capabilities."architecture:*".tier = flagship; maxTier: capabilities."architecture:critique".maxTier = frontier (not applied)
    prefer: roles.red-team = [xai]; independence: ≠ producer(claude) ok, ≠ reviewer(openai) ok
    on failure: rotate xai accounts → tierFallback.flagship ∩ [xai] → none left: refuse
```

### 10.3 Debate: `group-cognition / dialectical-critique`

```yaml
- id: dialectical-critique
  template:
    capability: group-cognition:critique
    pattern: debate
    persona: critic
    seats:
      - { seat: thesis,     role: producer }
      - { seat: antithesis, role: producer }
      - { seat: judge,      role: judge, tier: flagship }
```

| Ghế | Tier (nguồn) | Chọn | Luật |
|---|---|---|---|
| thesis | standard (`defaults.tier`) | claude `sonnet` | hai bên mềm |
| antithesis | standard | spread: openai `gpt-5.6-terra` | hai bên mềm |
| judge | flagship (khuyến nghị workflow; ≤ `maxTier` toàn cục) | cứng ≠ claude, openai: gemini `gemini-4-argon-high` | judge cứng so với cả hai |

Round rebuttal: thesis và antithesis giữ executor + model + effort (mục 5.4 bước 6). Nếu gemini, xai và glm đều thiếu cell flagship dùng được, judge bị từ chối `independence-unsatisfiable`, gọi tên family của cả hai bên; glm (z-ai) không có cell flagship sau khi đổi ladder nên bị bỏ qua, không bao giờ bị hạ. Project có `maxTier: standard` toàn cục sẽ cap judge xuống standard, hiển thị (`max-tier-cap`).

### 10.4 Các câu trả lời khẩu vị còn lại thành dòng config

Owner đã chốt khẩu vị 2026-10-20 13:26: `shape-proposals` một ghế frontier (lăng kính system) và hai flagship; `architecture:explain` flagship; synthesis business và delphi standard; panel ý kiến dẫn bằng family rẻ (gemini, deepseek, glm); `code:review` và `code:debug` giữ codex rồi claude.

| Câu trả lời | Dòng |
|---|---|
| synthesis business/delphi standard | `"business:synthesize": {"tier": "standard"}`, `"delphi:synthesize": {"tier": "standard"}` |
| panel ý kiến dẫn rẻ | `"business:perspectives": {"prefer": ["gemini", "deepseek", "glm", "claude", "openai"]}` (tương tự cho capability panel ý kiến) |
| code review/debug codex rồi claude | `"code:review"`/`"code:debug"`: `{"prefer": [{"executor": "openai", "invocation": "codex-cli-bwrap"}, {"executor": "claude", "invocation": "claude-cli-bwrap"}]}` (dòng cấu hình sẵn có; xem ghi chú mục 8) |
| khẩu vị red-team | `"roles": {"red-team": {"prefer": ["xai"]}}` (một thứ tự cho mọi capability, không theo mảng; D-ADR0080 (persona and role taste live in runner.personas and runner.roles)) |

## 11. Bằng chứng phải có (proof list cho plan)

Plan của code change phải chứng minh mọi mục sau; không mục nào được bỏ:

- hai ghế producer resume riêng biệt;
- producer của panel không bao giờ ghi;
- judge của debate độc lập cứng với cả hai bên;
- bind panel đồng thời theo thứ tự với spread mềm;
- khuyến nghị workflow thắng `tier` của capability/prefix nhưng thua khoá seat, persona và role;
- tier đã giải cao hơn `maxTier` bị hạ kèm `max-tier-cap` và giá trị `loweredFrom` trong `explain`, record và evidence; `maxTier` capability cố ý cao hơn toàn cục thì qua;
- thiếu cell thì bỏ family, ghế không còn cell nào được phép thì từ chối gọi tên dòng config, ghim cứng thì từ chối;
- effort không hỗ trợ hoặc thấp hơn không thể nhận tier;
- `human-cli` không đáng tin không thể nâng tier hay `acceptDependence`;
- capability do tool executor phục vụ bind đúng như trước;
- một cuộc đua lease bind lại dưới cùng policy;
- replay ở cổng ghi sống sót sau một quarantine đến muộn hơn;
- persona liền kề chỉ che workflow hoặc domain của nó;
- stance vẫn ghi với ghế tường minh;
- số host exec khớp spec và bằng không dưới provider lock;
- chuyển đổi idempotent, và activation cũ từ chối schema project mới thay vì bind sai.

## 12. Không thêm

- cost accounting
- pattern cộng tác mới
- model evaluator
- API điều khiển thinking tổng quát
- phủ chế độ effort riêng của từng vendor
- walker thứ hai
- JS policy fallback khi thiếu route host
- `tierCeiling` trên frame
- đóng gói domain (tier domain mang theo, đợt sau)
- khoá `families`

`maxTier` (toàn cục và capability) là trần chi phí duy nhất của đợt này, nên trần đó và hiển thị `max-tier-cap` là thứ kiểm soát chi tiêu.

Lỗi sống ngoài spec này: `{objective}` rò vào `roleTasks` của checker trong `domains/council/workflows/architecture-advisory.yaml`.

## 13. Bằng chứng xác minh (đọc-only, 2026-10-20)

Đây là bằng chứng hiện hành tại HEAD lúc duyệt (trước đợt triển khai), không phải hợp đồng; trạng thái sau triển khai ở mục 16 và 17. Bản đầy đủ: bản nháp hợp nhất mục 11.

- **Effort theo CLI** (`REASONING_EFFORT_CONTROLS`, `provider-adapter.mjs`): claude `--effort` (low…max, xhigh); codex không có flag, qua `-c model_reasoning_effort=<v>` và adapter ánh xạ `max` → `xhigh`; pi `--thinking` và omp `--thinking=` (off…max); mọi CLI đã cấu hình render đủ `low, medium, high, max`. agy cài sẵn nhưng chưa cấu hình; grok chưa có ánh xạ; gemini chưa cài.
- **Không có đầu vào chứng thực con người** cho `fgos run` trực tiếp: `bin/fgos.mjs:2851` (deleted after 352bc104c0), `:2862`, `:2878`, `:2889`, `unit-handoff.mjs:198` tự gán `human-cli`, `bind.mjs:385` tin nó; Session Identity chỉ cho biết phiên nào ghi (`docs/platform/identity/spec.md:52`). Cửa mạnh nhất hiện có là consent gate của workflow (`case-verbs.mjs:167-184, 222-233`, `case-runtime.mjs:176-209`, `case-admission.mjs:153-160`); bản ghi của nó không mang identity người trả lời (`case-runtime.mjs:193`) nên tin theo quy ước.
- **Herdr và `confinement: required`:** thoả lúc bind (`confinement/policies.mjs:682-701, 717-744`; `codex-herdr-bwrap` và `claude-herdr-bwrap` khai `backend: bwrap`); confinement authority vẫn ghi `herdr-partial-maturity` và IPC host nằm ngoài phạm vi (`confinement/authority.mjs:424-468`).
- **Một executor mỗi family:** doctor `executor-family-unique` có thật (`apps/fgos/src/wiring/doctor/execution.rs`).
- **Đã đo khi triển khai (2026-10-21):** exec cost của facade Shape S trên host release, config 22 KB, một ghế: p50 3.71 ms, p95 4.23 ms; ngân sách (hai lần p95 của `identity`, 5.02 ms) đạt. Host debug của dev door không đạt (p95 6.76 ms): ngân sách tính trên host đã kích hoạt. Ba ghế panel một vòng: 3 exec, p50 11.5 ms, p95 15.5 ms. Seat Binding không exec dưới provider lock (test `client.test.mjs`: mọi lời gọi client là đúng một exec, và không exec trong hot mutex). Số đo ở báo cáo phase 04 và 08.
- **Vẫn chưa xác minh:** tuyên bố vendor về tier, model, giá trong các cell, chỉ quan trọng cho diff làm mới model sau; effort pass-through của OpenRouter cho deepseek/z-ai.
- **Sau triển khai:** các mục "hôm nay" và "trước đợt" ở trên mô tả code trước 2026-10-21; code nay theo spec, con trỏ ở mục 16.

## 14. Điều kiện đảo quyết định

- Shape S đổi sang B: mục 4.2.
- Nâng tier qua override: mở lại khi có cửa chứng thực người, đầu tiên là consent gate của workflow (mục 5.5).
- Đổi luật "project thắng": chỉ owner; lý do gốc ở mục 15.

## 15. Lịch sử quyết định

- 2026-12-29 — Luật liên tục (mục 5.4 điểm 6) chưa bao giờ giữ invocation, nhưng bộ lọc trong crate so cả invocation từ lúc viết. Một unit bị chặn, chạy tiếp trong herdr sau khi chạy lần đầu ngoài herdr, vì thế bị từ chối ghế dù executor, model và effort còn nguyên. Sửa theo spec: chỉ so invocation được ghim.

### D-ADR0081 (Persona pool key: a persona leases only from its own account pool) — một khoá tuỳ chọn `runner.personas.<name>.pool` để persona thuê account từ pool riêng

[valid_from:: 2026-11-18]

- **Quyết định:** `runner.personas.<name>.pool` (chỉ file project) khiến mọi ghế của persona thuê account chỉ từ pool đó, cho mọi family nó đi qua; vắng khoá = pool của cell, hành vi cũ không đổi. Backlog `p-mnymjukvqd`, quyết định OD4 của thảo luận account-lease-secretary.
- **Vì sao không ghim account:** một ghim `pool/account` chỉ áp khi lựa chọn đầu của ghế đã thuộc pool đó và "never moves a seat to another pool" (mục 8), nên không đưa được ghế sang pool mà không cell nào gọi tên.
- **Hệ quả thấy được:** pane không bao giờ chạm pool của persona (không cell nào gọi tên nó); persona có pool hết account thì bị từ chối đích danh, không rơi sang pool `claude`. Role không có khoá này.
- **Điều kiện đảo:** owner muốn pool theo role hoặc theo capability (nơi của nó là một dòng backlog mới).

### D-ADR0080 (persona and role taste live in runner.personas and runner.roles) — khẩu vị persona và role có bảng riêng; hàng capability giữ việc và khả năng tool; sửa mục 6.3 của D-ADR0072 (Seat Binding: one authority for agent seat choice), luật file persona của nó giữ nguyên

[valid_from:: 2026-11-17] [amends:: D-ADR0072]

- **Quyết định:** khẩu vị persona và role sống trong `runner.personas` và `runner.roles` (chỉ file project), áp cho mọi capability; hàng capability chỉ giữ việc và khả năng tool (`tier`, `maxTier`, `rigor`, `prefer`, `confinement`, `serves` và các khoá hiện có). Mỗi loại tuỳ biến có đúng một chỗ (`docs/platform/vision.md` mục 6).
- **Sửa mục 6.3 của D-ADR0072 (Seat Binding: one authority for agent seat choice):** thứ tự mỗi thuộc tính, phần còn lại giữ nguyên thứ tự tương đối: `tier` là override > `personas.<p>` > `roles.<role>` > tier workflow (ghế, rồi unit) > `cap.tier` > `prefix.tier` > `defaults.tier`; `prefer` là override executor > `personas.<p>` > `roles.<role>` > `cap.prefer` > `prefix.prefer` > `tierFallback.<tier>`. Khoá khẩu vị theo ghế (`cap.seats.<seat>`) bị bỏ: ghế mang tier qua workflow (khuyến nghị của ghế, rồi của unit), không qua config. Luật file persona của D-ADR0072 (file persona không mang `tier` hay `prefer`, mục 6.4) đứng nguyên; chỉ nơi khẩu vị của persona đổi sang `runner.personas.<name>`.
- **Hệ quả thấy được:** một thứ tự role khai một lần giờ áp cho mọi capability, không chỉ `code:*` hay `marketing:*`; hai thứ tự red-team khác nhau của hai prefix gộp thành một giá trị. Một role chỉ nêu hai family thì không đủ phục vụ ba checker khác family ở rigor cao: danh sách role cần đủ family.
- **Chuyển config:** `fgos doctor --fix` (fix `move-capability-taste` của Config) chuyển khoá cũ, giữ dòng lý do của từng giá trị; hai giá trị khác nhau cho một đích thì dừng để người quyết; `seats` bị gỡ.
- **Điều kiện đảo:** owner muốn khẩu vị theo việc hoặc theo ghế trở lại (nơi của nó là p-bjmoxexuwi).

### D-ADR0072 (Seat Binding: one authority for agent seat choice) — một authority cho ghế agent; project thắng; tier khai trực tiếp; supersede phần chọn ghế của RUL80 (an account is chosen first, then a CLI), RUL91 (a person may pin the provider account of a unit run), RUL98 (workflow start passes --timeout and --account to each Unit), RUL102 (a tier cell names its pool; one family has one executor), RUL103 (runner.maxTier caps every seat), RUL106 (a seat walks a tier declared order and its cell entries)

- **Trạng thái:** **Implemented (owner duyệt 2026-10-20 21:31, nguyên văn "ok, duyệt spec Seat Binding"; code land 2026-10-21).** Record chính thức ở "Lịch sử quyết định" của [spec.md](../runner/spec.md); mục này là bản tóm tắt trong spec khu vực. Code đi cùng plan của nó.
- **2026-10-23: mã chuyển đổi gỡ.** Điều kiện đã đủ trên cả ba máy: mọi workspace fgOS qua doctor `seat-binding-config` và `seat-binding-drain`, không còn release trước đợt nào được kích hoạt (kể cả đích rollback). Gỡ trong một đợt: bước file chuyển đổi của `fgos setup` (12f8a187a) (backup `config.json.pre-seat-binding-*`, diff in ra), từ chối config project chưa chuyển ở mọi cửa, từ chối khoá seat binding ở file global, doctor `seat-binding-drain` (chỉ là predicate dừng của đợt, không bảo vệ gì còn sống: resume bản ghi trước hàng rào vẫn bị từ chối `record-predates-seat-binding` dù không có doctor), và các test chuyển đổi, hàng rào, từ chối. `dropRetiredGlobalKeys` ở lại vì `~/.fgos/config.json` của chủ máy còn `runner.rigorToTier`. `legacy-seat-read.mjs` không đụng.
- **2026-10-24: `dropRetiredGlobalKeys` gỡ.** Owner 2026-10-24 09:01 chọn xoá `runner.rigorToTier` khỏi file global của mọi máy; khi cả ba máy đã xoá, loader từ chối khoá đó ở file global (nêu tên file) thay vì bỏ trong bộ nhớ, và doctor báo nó ở cả hai cấp.
- **Bối cảnh:** mục 1. Quyết định chọn ghế bị tính ở nhiều nơi nên lệch nhau (`bind()`, `provider-capacity`, `assignment-policy`, cổng ghi, doctor, hai walker); `rigor` gánh ba việc; không có tầng ghế trong config.
- **Quyết định:**
  1. Một authority, Seat Binding, trả lời toàn bộ câu hỏi ghế agent (mục 3); crate Rust, route nội bộ, facade Node mỏng; chuyển đổi một đợt (mục 4, 9).
  2. Rigor chỉ quyết số checker và độc lập; `rigorToTier` bị xoá; tier khai trực tiếp trên sáu bậc định nghĩa theo bản chất việc; cell = model cộng effort tuỳ chọn (mục 5).
  3. Năm role; panel = N `producer` cộng `synthesizer`; workflow khai ghế tường minh và không khai `prefer` (mục 6.1, 7).
  4. Khẩu vị role sống trong config capability; `prefer` là khoá duy nhất; không có `families`, không có `domains`; chỉ ghế agent (mục 6.2).
  5. Chỉ con người nâng tier; đợt đầu không nâng bằng override (mục 5.5).
  6. Ghim `family#invocation` là cứng (mục 8); `--provider` giữ khoá theo executor.
  7. Project thắng, `maxTier` hạ hiển thị, từ chối chỉ khi thiếu cell (mục 5.4).
- **Câu trả lời owner đã định hình quyết định:**
  - **2026-10-20 20:39:** project thắng khuyến nghị tier của workflow (thay mặc định "floor thắng" của hội đồng). Nguyên văn: "cho project thắng đi. nếu không thắng thì hạn chế người dùng, tool của chúng ta sẽ không có người dùng luôn, nếu họ không có kinh phí là ko thể dùng." Ghim `family#invocation` là cứng.
  - **2026-10-20 21:06:** (A) `prefer` ở lại là khoá duy nhất, không `families`, Seat Binding chỉ cho ghế agent vì capability còn do tool executor phục vụ; (B) không nâng tier bằng override trong đợt đầu, chỉ qua config đã commit, nâng qua gate-subject là mục sau; (C) `tier` capability và prefix nằm dưới khuyến nghị workflow, `maxTier` hạ hiển thị, từ chối chỉ khi thiếu cell; drain cộng doctor stop; `--provider` giữ khoá theo executor.
  - **2026-10-20 21:23:** file persona không mang `prefer` hay `tier` (mục 6.4).
  - Khẩu vị theo mảng: 2026-10-20 13:26 (mục 10.4).
- **Supersede (một phần, không sửa tại chỗ):** phần chọn ghế của sáu rule sau trong [spec.md](../runner/subcomponents/h-6979005beaf7/spec.md#runner-business-rules) bị D-ADR0072 (Seat Binding: one authority for agent seat choice) thay: RUL80 (an account is chosen first, then a CLI), RUL91 (a person may pin the provider account of a unit run), RUL98 (workflow start passes --timeout and --account to each Unit), RUL102 (a tier cell names its pool; one family has one executor), RUL103 (runner.maxTier caps every seat), RUL106 (mỗi rule mang một dòng trỏ tới đây). Phần không phải chọn ghế của chúng (khuôn inventory và credential store, lease, lưu giá trị cờ) giữ nguyên. RUL102 (a tier cell names its pool; one family has one executor) trong `docs/platform/packaging-distribution/spec.md` (soạn instruction) là một rule khác cùng số, không bị ảnh hưởng.
- **Đã thay thế trong quá trình duyệt:** "floor thắng" (20:39); "từ chối trên trần, không bao giờ cap" (giả định floor thắng); chuyển `prefer` thành `families` và cửa sổ deprecated của `prefer` toàn cục (21:06 A).
- **Điều kiện đảo:** mục 14.
- **Ranh giới:** đã đổi cùng đợt: hàng Execution Core của [component-boundary](../component-boundary.md) không còn quyền chọn ghế; Seat Binding có hàng riêng.
- **Bằng chứng:** mục 13; bản nháp, báo cáo hội đồng, inventory và nghiên cứu ladder ở mục 16.
- **Cập nhật 2026-10-22 (SEAT lead):** `--capability`/`--persona` gõ ở cửa `fgos run "<prompt>"` không còn bị coi là nâng tier; cơ chế selector của cửa (crate chỉ giữ persona do override gọi tên) bị xoá. Lý do: mục 5.5 chỉ gọi tên `--tier`/`--override`; tier của `docs:write` = flagship là config đã commit; công thức docs đã duyệt `fgos run "<prompt>" --capability docs:write` bị từ chối `tier-escalation-unauthorized`; phân biệt gõ ở cửa với khai trong file unit không bảo vệ điều gì. Điều kiện đảo: owner muốn giá trị gõ ở cửa bị coi là nâng tier.
- **Cập nhật 2026-10-25 (Config, Slice C):** the representation clause of D-ADR0072 (Seat Binding: one authority for agent seat choice) for the ladder, a `"$comment"` key written by `fgos setup`, is superseded: Config (owner decision 2026-10-22, docs/platform/config/spec.md section 7) renders the ladder as `@fgos:doc` lines and `$comment` keys are converted by migration; `src/setup/tier-ladder-comment.mjs` (deleted in 8b8e5f23b) and its test are deleted. The tier vocabulary, the single contract file and every other part of D-ADR0072 (Seat Binding: one authority for agent seat choice) stand.
- **Cập nhật 2026-11-06 (HARDEN T5, quyết định 62 của chủ dự án):** (1) mỗi quyết định ghế có đúng một bằng chứng sở hữu: các case vàng của `packages/seat-binding/contracts/seat-binding.golden.v1.json` (82 → 96 case, `8fa5c64b6`); test Node của ghế chỉ giữ điều facade thêm vào (executor facts, account view, ánh xạ từ chối, chọn transport herdr); `bind.test.mjs` 64 → 34 test, `tier-fallback.test.mjs` 9 → 4. (2) Một `askFor` trong `bind.mjs` dựng lời hỏi cho cả run và dry bind, mang `dependentExecutors` nên độc lập có hiệu lực hai chiều, và dry bind bind unit `blind` ở chế độ blind (`59f6b6d3a`). (3) Ngân sách facade Node: `bind.mjs` tối đa 520 dòng; hiện 590 (chưa đạt, `askFor` +27 dòng nằm ở đây như chủ của lời hỏi). (4) Một host exec cho mỗi lời gọi client và không exec trong hot mutex được chứng minh ở `client.test.mjs`; `exec-budget.test.mjs` bị gỡ (`cfff2aa7f`).
- **Cập nhật 2026-11-14 (capability reads, bước 1 của quyết định hàng capability đã triển khai; owner Q1-Q3):** một cửa đọc capability, một cửa chọn executor, một cửa tra tool.
  - **Đã chuyển:** mọi đọc `runner.capabilities` trong `src/`, `bin/` đi qua module `src/runner/capability-config.mjs` (deleted after e7cb13c089) (mỗi trường một hàm, không bao giờ trả một entry; `catalogOf` là hàm duy nhất trả cả section, cho bản ghi run và hiện diện ở doctor). Cổng gom khẩu vị cho crate là `bindingTasteOf`. Section lồng `{runner:{capabilities}}` không còn được đọc; chỉ section phẳng. Load validator của Config cũng hỏi qua các hàm này.
  - **Chọn executor (Q2, đã chọn A):** bộ chọn purpose thứ hai (`resolveExecutorAndOverrides` lấy phần tử `prefer` đầu tiên) và so khớp ngược `prefer` dạng chuỗi (Q3, đã chọn A, xoá) bị gỡ. `purposeSeatOf` là cửa duy nhất từ một purpose tới thứ phục vụ nó: executor đăng ký trùng tên, rồi tool executor qua `for`, rồi `bind()` cho hàng có pool `prefer` riêng. `decide --for` và Work nay nêu executor mà `bind()` sẽ chạy (hoặc `unavailable` kèm lý do từ chối) thay vì phần tử `prefer` đầu; `bindingSource` là `seat-binding`. Hệ quả thấy được: máy thiếu CLI của `prefer[0]` không còn bị `decide` nêu tên executor không chạy được; một hàng có `prefer` rỗng hoặc trắng là "không có pool" (trước đây là lỗi); một `prefer: [x]` một phần tử không còn khớp ngược do tình cờ.
  - **Tra tool (Q1, "một đường"):** `toolProvidersOf` đọc mọi phần tử `for` và probe sống; `fgos tool` (bf1a44f8d) (`query`, `check`), mô-đun `tool-registry` và file overlay `.fgos/runtime/tool-status.local.json` bị gỡ; `decide --for` và doctor `tool-registry-configured` cùng hỏi `toolProvidersOf`. Q1 thu hẹp luật tháng 8 năm 2026 "chỉ `prefer` ràng buộc một purpose" (`docs/history/capability-capacity-remodel/CONTEXT.md`) cho tool executor: với capability do tool phục vụ, `for` trên executor là nguồn, và `prefer` trên hàng đó bị bỏ qua (doctor cảnh báo `executor.<id>.tool-purpose-prefer-ignored.<cap>`). Với agent executor luật đó giữ nguyên (không cần `for`, `prefer` đủ). Thu hẹp này ghi tại đây theo cách các mục "Cập nhật" trước; `docs/platform/governance.md` ("newer approved decisions supersede older decisions") không đòi id mới nên không mint `D-ADR`. Đoạn lịch sử về `for` và `prefer` từng nằm trong comment của `resolve.mjs` được thay bằng mục này.
  - **Delta có chủ ý (đều có allowlist trong harness tương đương):** `decide --for` cho purpose do tool phục vụ (live: `pane-labeling` thành `in-process` với herdr, `impact-analysis` thành `unavailable` khi không có `.gitnexus`); executor có nhiều `for`; purpose không-có-CLI; `prefer` trống là không-pool; mất so khớp ngược; section lồng không đọc.
  - **Còn lại cho bước 2 (xoá 37 hàng, bảng theo persona và role) — đã xong ở S5 (2026-11-18): `DEFAULT_CAPABILITY_SLOTS` đã xoá, hàng business, council và marketing đã ra khỏi standard (tên capability không có hàng là nhãn bind như ghế unit), các hàng coding Work còn đi qua giữ lại như stopgap (backlog p-nnbfsrxcss, `retiredBy` S7). Bản mô tả lúc đó:** `DEFAULT_CAPABILITY_SLOTS` giữ nguyên; gián tiếp `fgos-coding-implement` (một skill của bước Work cũng là một hàng capability, resolve qua `purposeSeatOf`); hàng tool giữ `prefer` bị bỏ qua cho tới khi bước 2 gỡ.
  - **Bằng chứng:** `plans/261114-2051-capability-reads-one-door/reports/equivalence/` (harness so sánh cạnh base `0f47018b3`, 0 lỗi, 0 ghi chú) và các báo cáo phase trong `plans/261114-2051-capability-reads-one-door/reports/`.
Đổi quyết định này = supersede bằng record mới, không sửa tại chỗ.

## 16. Pointers

- Nguồn đã duyệt: bản nháp hợp nhất rev 2; lịch sử so sánh: bản nháp đầu, tổng hợp hội đồng, inventory nhu cầu và cơ chế, ladder tier theo family. Chúng là record trạng thái, không phải hợp đồng; hợp đồng là spec này.
- Spec chủ liên quan: [spec.md](../runner/spec.md) (Execution Core, `bind()`, các RUL bị supersede một phần), [spec.md](../workflow/spec.md) (khai ghế tường minh, admission, trần launch).
- Ranh giới component: [../component-boundary.md](../component-boundary.md).
- Session Identity (mẫu route nội bộ cho facade): [../identity/spec.md](../identity/spec.md).
- Triển khai (con trỏ, logic nằm ở mã và ở spec này):
  - Crate `fgos-seat-binding`: `packages/seat-binding/rust` (hai stage thuần, `tier.rs` đọc file ladder chung), vector vàng `packages/seat-binding/contracts/seat-binding.golden.v1.json`.
  - Cửa trong tiến trình của host `apps/fgos/src/wiring/seat_binding.rs` (op `explain`, `dry-bind` cho doctor và `workflow start`; route `fgos internal seat-binding` protocol 2 đã xoá sau b9912669cd vì không còn bên gọi); bên soạn `bind()` ở crate `fgos-execution` (`packages/execution/rust/src/bind.rs`, vector `packages/execution/contracts/bind.v1.json`); client Node `src/seat-binding/client.mjs` (deleted after e7cb13c089) (fail closed, host kích hoạt trong release đã kích hoạt, từ chối khi đang giữ state lock).
  - Facade `src/runner/execution/bind.mjs` (deleted after e7cb13c089) (`bind`, `explainSeat`, `askFor`; chỉ thu `launchView`, `accountView`; ngân sách Node tối đa 520 dòng, 590 sau HARDEN T5 vì `askFor` nằm ở đây, 600 sau packaging P01 vì facade thu thêm sự kiện "CLI của executor có trên máy" (`missingCli`, lý do bỏ qua `cli-missing`, lời từ chối `agent-cli-missing`); mục 15, cập nhật 2026-11-06), resolver ghế `seat-resolver.mjs`, ledger `seat-ledger.mjs`, đường đọc legacy `legacy-seat-read.mjs`, `dry-bind.mjs`.
  - Lease `acquireNamedAccountLease` và `auditLeaseReceipt` trong `src/runner/dispatch/provider-capacity.mjs` (Node files retired; last at `b7c0fa4f77`); mã lỗi `provider-capacity-lease-conflict` (`run-result.mjs`).
  - Đọc capability: `src/runner/capability-config.mjs` (cửa đọc duy nhất, mỗi trường một hàm), `purpose_seat` trong `packages/execution/rust/src/decide.rs` (purpose tới executor; `purposeSeatOf` trong `src/runner/dispatch/plan.mjs` là twin của launch, `retiredBy` S6a), `tools.rs` cùng crate (tool phục vụ capability; `toolProvidersOf` trong `src/runner/dispatch/tool-providers.mjs` là debt); các hàng `doors` tương ứng trong `packages/component-authority/model/`. (retired; last at `85760c6f2`)
  - Config: the runner config loader and cross-field validation in `packages/execution/rust/src/` (the Node `config.mjs` is deleted), `core/config-schema/runner.schema.yaml` (the ladder as `@fgos:doc`), doctor `seat-binding-dry-bind` (từ 2026-11-06 gồm cả điều kiện của `executor-posture-coverage` cũ) và `blind-steps-use-proven-pools` (`apps/fgos/src/wiring/doctor/workflow.rs`). (retired; last at `85760c6f2`)
  - Ngân sách exec: mục 13 (số đo phase 04 và 08).

## 17. Erratum (điều đợt triển khai chứng minh là sai, kèm bằng chứng)

- **E1. Thành phần `reviewed` theo ghế checker, không theo role** (mục 7.1, đã sửa tại chỗ). `tester` là ghế riêng, role `reviewer` chỉ để tra khẩu vị, posture không phải verdict. Bằng chứng: `CHECKER_SEATS` trong `src/runner/execution/seat-resolver.mjs`; `packages/execution/rust/tests/core_loops.rs` (`seat_rules_replay`). (retired; last at `85760c6f2`)
- **E2. Ví dụ 10.2, ghế `shape / synthesis`** (đã sửa tại chỗ). Luật spread "family ít peer nhất" chọn xai (còn cell flagship chưa dùng), không phải claude. Bằng chứng: báo cáo crate `plans/reports/phase-lead-261020-2215-seat-binding-phase-01-crate.md` mục 5; `packages/seat-binding/rust/src/rank.rs`.
- **E3. Predicate drain** (đã gỡ cùng mã chuyển đổi, mục 15 ngày 2026-10-23). Chỉ controller còn sống mới chặn; bản ghi trước hàng rào không controller là thông tin. Bằng chứng: phase 00 (28 `awaiting-resume`, 2 `legacy-run`, 81 không có `execution` trên forgentX) trong `plans/reports/phase-lead-261020-2215-seat-binding-phase-00-facts.md` mục 8.
- **E4. Receipt và doctor replay** (mục 6.x, đã sửa tại chỗ). Cổng ghi replay; receipt được đối chiếu với record provider lúc settle, không phải doctor, vì doctor bind không có lease và cổng chạy trước lease của chính lượt đó. Row doctor replay bị xoá. Bằng chứng: `auditLeaseReceipt` ở `src/runner/dispatch/provider-capacity.mjs`, `test/runner/provider-pool-lease.test.mjs` (Node files retired; last at `b7c0fa4f77`).
- **E5. Ladder text in config** (mục 5.1). The ladder is shown to a person as `@fgos:doc` lines rendered from the schema; `config-doc-drift` (warning in doctor, failure in `fgos config check`) reports a line that differs from the render and `fgos config refresh-docs` rewrites it. Proof: Config's own tests (`packages/config/rust/tests/authoring_equivalence.rs`), not a Seat Binding test.
- **E6. Lease conflict có mã lỗi riêng.** Lease từ chối tài khoản mà bind đã chọn settle thành `provider-capacity-lease-conflict`; bản ghi cũ giữ `provider-capacity-refused`. Bằng chứng: `packages/execution/engine/tests/settlement.rs` (`a_refused_lease_settles_as_a_provider_failure`), `packages/execution/rust/tests/core_loops.rs` (`record_rules_replay`).
- **E7. The secretary seat: why it bound gemini on 2026-11-18, and which key decides it now** (row p-sozeraj6zq). Until `e9f6ca0f23` (2026-11-18 19:46 +0700) the project config on origin had no `runner.personas.secretary` entry (the persona block lived only in the shared main checkout), so the secretary's seat had no persona taste to rank and walked the capability rows' executor order, whose first entry there was gemini (`runner.capabilities.execute`, `code:implement`, `code:test` `prefer: [gemini, deepseek, glm, claude]`, gemini back through agy since `7d744361cd`, 2026-11-17). That is the cause by config history; no live binding of that day was replayed. Now `runner.personas.secretary` in `.fgos/config.yaml` decides it: `tier: standard` and `pool: claude` (the `prefer` key was dropped by `c1d969fa76`, so the standard `claude` / `claude-herdr-bypass-bwrap` applies), and persona taste ranks above role and capability taste (section 6.4). Evidence: `fgos config explain runner.personas.secretary` reports the project layer, `project:config.yaml` line 227, standard `prefer` `claude`. The key path is `runner.personas.<name>`; there is no `seat.personas` key.
