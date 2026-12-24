# Các thành phần cấu hình của workflow: Archon so với fgOS

Ngày 2026-12-24. Báo cáo này đi từng thành phần cấu hình của một workflow, bên Archon và bên fgOS, và nói mỗi thành phần ở đâu, làm gì, ràng buộc ra sao.
Nó bổ sung cho `plans/reports/research-261224-1208-archon-refresh-vs-fgos.md` (so sánh tổng thể).

## 0. Nguồn và giới hạn

- **Archon** (nhánh `dev`, 2026-12-23): `reference/workflow-language.md` (4.808 dòng, đọc các mục Workflow fields, Node fields, Durable waits, Retry, Run budgets, trigger_rule, when, Signature, fan_out),
  `guides/loop-nodes.md`, `guides/workflow-triggers.md`, `reference/variables.md`, `guides/publishing-plugins.md`; cùng gói `archon-software-factory` (`pack.yaml`, 10 workflow đã đọc).
- **fgOS**: `docs/platform/workflow/spec.md` (RUL-WF-1 đến 45), bộ kiểm tra định nghĩa `packages/workflow/rust/src/definition/{validate,guide}.rs`,
  `domains/{coding,council,marketing}/workflows/*.yaml`, `domains/coding/registry.yaml`, `core/config-standard/runner.yaml`.
- Chưa đọc: mục Hooks, MCP, Plugins, Persistent Sessions, Typed Artifacts chi tiết của Archon; `propose/frame.rs` chỉ đọc phần ngân sách; chưa đọc `admission/rules.rs` từng luật.
- Hai bên **không cùng cấp độ trừu tượng**. Archon khai *cách chạy* (đồ thị nút). fgOS khai *điều phải đúng* (milestone, guard, khung) và để một agent điều phối chọn thứ tự. Vì vậy nhiều dòng dưới đây không có đối ứng một-một; cột "Ghi chú" nói rõ.

## 1. Các tầng cấu hình

| Tầng | Archon | fgOS |
|---|---|---|
| 1. Gói / domain | `archon-plugin.json` (kind, name, owner, compatibility, entrypoints, skill, document); `.pack/pack.yaml` (inputs, bindings, groups, forge, deprecated) | `domains/<tên>/registry.yaml` (roleGraph, classification, statusLabels, parkReason, defaultWorkflow, workflowFor); `pack.yaml` cho domain có động từ riêng (`domain-pack.v1`); `compiled.json` |
| 2. Workflow | Một file YAML: `name`, `description`, `nodes`, mặc định provider/model, `budget`, `resource`, `inputs`/`returns`, `display`... | Một file YAML: `id`, `title`, `input`/`output`/`runner`, đầu "guide" (kind, purpose, roles, milestones, activities, decisions, must, unenforced, frameDefaults, closure), rồi `steps` |
| 3. Đơn vị công việc | Nút (`prompt`, `command`, `bash`, `script`, `loop`, `loop_group`, `wait`, `cancel`, `include`, `workflow`) | Step, gồm unit (`template`) và/hoặc operation; một activity của guide trỏ tới operation hoặc unit |
| 4. Nối giữa các workflow | `bindings` trong `pack.yaml` (sự kiện, `run_ended`, `asks_settled`, `limit`, `resource`, `capacity`, `overlap`) | Bảng tuyến `workflowFor` trong `registry.yaml`; `input`/`output` khai artifact của từng workflow |
| 5. Cấu hình chạy của dự án | `.archon/packs/<owner>.<name>.yaml` (inputs của pack), `config.yaml` (concurrency.resources...) | `core/config-standard/*.yaml` (`runner.loops`, `runner.patterns`, `supervisor`, `watcher`...), khung của từng case (`--frame`) |

## 2. Cấp workflow

| Thành phần | Archon | fgOS | Ghi chú |
|---|---|---|---|
| Định danh | `name` bắt buộc (cho phép một thư mục + tên, không `..`) | `id` dạng `domain/tên` (ví dụ `coding/deliver`), `title` | Archon cho phép thư mục lồng một tầng; fgOS đặt tên cố định theo domain |
| Mô tả | `description` bắt buộc; trợ lý chat đọc để chọn workflow | `title`, `purpose` | Archon dùng mô tả để định tuyến bằng LLM; fgOS định tuyến bằng bảng `workflowFor` |
| Đầu vào | `inputs` có `required`, `default`, `description`, `result_of` (kết quả run trước), `at: checkout`, `history_of`, `reset_on`, `session`. Khóa không khai bị từ chối; workflow không khai `inputs` thì cho qua | `input: {artifact, status, stage}`: điều kiện để workflow được chọn (vd `plan` ở `ready`, `stage: execute`) | Khác bản chất: Archon là tham số; fgOS là điều kiện kích hoạt theo trạng thái artifact |
| Đầu ra | `returns: {node, outcome}`, `returns.ends` (outcome kết thúc item), `returns.options` (lựa chọn cho ask) | `output: [{artifact, status}, {items: discoveredFrom}]`; `discoveredFrom` là loại item mới duy nhất được phép | Archon trả một kết quả có kiểu; fgOS khai trạng thái đích của artifact |
| Ai chạy | Engine | `runner: {kind: role\|case, ref, maxRounds}`; khóa lạ bị từ chối | `role` là một head persona (lead, planner, shaper); `case` là các unit trên engine case |
| Mặc định model | `provider`, `model`, `effort`, `fallbackModel`, `betas`, `sandbox`, `webSearchMode` ở cấp workflow | **Cấm**: `executor`, `provider`, `model`, `invocation`, `prefer`, `overrides` bị từ chối (DISALLOWED_G2_FIELDS); `tier` chỉ cho phép ở unit | fgOS chủ ý tách hạ tầng khỏi workflow (G2). Archon cho khai nguyên văn nhưng cũng có tham chiếu di động `@alias`/`small|medium|large` phân giải từ config |
| Worktree / checkout | `worktree.enabled`, `mutates_checkout`, `container {enabled, write_back}` | Không khai trong workflow; ràng buộc worktree là bản ghi binding của case (RUL-WF-27) | |
| Tài nguyên | `resource: {name, capacity}` | `supervisor.maxLeads`, `workerSlots.ceiling`... ở config, không ở workflow | |
| Ngân sách | `budget: {max_work_units, max_spend_usd}` | `frameDefaults` (6 khóa, xem mục 9) | |
| Chạy tiếp từ nơi dừng | Resume DAG: node đã xong được phát lại từ cache; `always_run` bỏ cache | `fgos workflow resume` chạy lại step hỏng vì hạ tầng một lần; `--inherit <case>` nhận mốc đã đạt (RUL-WF-31, 38) | |
| Quan sát mà không tham gia | `observes: true` | Không có tương đương | |
| Yêu cầu | `requires: [github]` | Không có (domain khai verb và quyền ở `domain-pack`) | |
| Nhãn, ngừng dùng | `tags`, `deprecated {message}` | Không có | |
| Hiển thị | `display {label, short, blurb, story}` (không bao giờ đọc bởi executor) | Không có tương đương | |
| Phiên bản | Pack kiểm `compatibility.archon` | Case ghim bản guide lúc mở (RUL-WF-9); `compiled.json` phải khớp nguồn | |

## 3. Cấp đơn vị công việc

### 3.1 Archon: nút

| Loại nút | Việc làm |
|---|---|
| `prompt` / `command` | Giao việc cho agent (inline hoặc file lệnh trong `commands/` của pack) |
| `bash` | Chạy shell; stdout là `$id.output`; có `timeout`, `on_timeout: skip` |
| `script` | TypeScript (bun) hoặc Python (uv) với `runtime` |
| `loop` / `loop_group` | Lặp prompt, hoặc lặp cả một DAG con, tới khi điều kiện đạt |
| `wait` | Dừng bền: `duration_ms`, `until`, `event` + `deadline_ms`, `attention` |
| `cancel` | Kết thúc run kèm lý do |
| `include` | Chèn DAG con lúc nạp (có `with`, `fan_out`) |
| `workflow` | Chạy workflow con thành run riêng (có `input` hoặc `with`, `isolation`) |

Trường chung của nút: `id`, `depends_on`, `display`, `when`, `trigger_rule`, `context`, `idle_timeout`, `retry`, `mutates_checkout`, `always_run`, `output_type`, `asks`.
Trường riêng của nút AI: `provider`, `model`, `output_format`, `allowed_tools`, `denied_tools`, `hooks`, `mcp`, `skills`, `plugins`, `agents` (sub-agent nội tuyến), `tools` (script làm công cụ),
`effort`, `maxBudgetUsd`, `systemPrompt`, `fallbackModel`, `betas`, `sandbox`, `settingSources`.

### 3.2 fgOS: step, unit, operation, activity

| Thành phần | Trường | Ràng buộc kiểm lúc nạp |
|---|---|---|
| Step | `id`, `title`, `dependsOn`, `kind` (chỉ `standard`), `gate`, `units` | Trùng id bị từ chối; `kind: integrate` và `target` đã bị gỡ (merge chỉ ở cửa approve); vòng `dependsOn` bị từ chối |
| Gate (cổng người) | `kind` (mặc định `human`), `mode` (`consent` hoặc `input`), `question`, `header` | `mode` ngoài hai giá trị bị từ chối |
| Unit | `id`, `template`, `dependsOn` | |
| Unit template | `capability` (bắt buộc, dạng `domain:verb`), `objective`, `pattern`, `rigor` (`low`, `standard`, `high`, `critical`), `tier`, `writes`, `taskSpec`, `persona`, `timeoutMs`, `verify`, `skills`, `params`, `seats`, `contextRefs`, `acceptOutcomes`, `stanceOptions`, `anonymizeInputs`, `blind`, `inputs` | `writes` phải là đường dẫn repo-tương-đối chuẩn hóa; `verify` là một chuỗi lệnh khác rỗng; `skills` là danh sách không rỗng; `acceptOutcomes` chỉ cho template `reviewed` và chỉ nhận `pass`/`findings`; `stanceOptions` không trùng và không dùng chữ `other`; `inputs` mỗi mục `{step, sameSeat?, label?}`; `prefer`, `plan` chỉ cho unit ad-hoc |
| Seat | `{seat, role, persona?, tier?}`; role như `producer`, `synthesizer`, `judge` | |
| Operation (trong guide) | `id`, `primary`, `taskSpec`, `role`, `reason`, `dispatch` (chỉ `human-only`), `skills`, `policy` | `policy` không được chứa trường hạ tầng |
| Activity | `id`, `operation`, `entry`, `produces`, `effects` (`none` hoặc `writes`), `proof`, `unit` | Activity có operation phải khai `proof` (`review-verdict`, `gate-verdict`, `plan-check`, `none`); `effects: writes` không được giao cho vai chỉ đọc (RUL-WF-43) |
| Task-spec | File markdown theo từng loại việc: `domain`, `role`, `reason`, `requires-skill`; mục Input, Output (`result-1.json`), Gates, Verify-template, Collaboration | Hợp đồng đầu ra của một operation nằm ở đây, không ở workflow |

**Ghi chú.** Archon đặt nội dung việc (prompt, schema đầu ra) ngay trong nút hoặc `commands/` của pack. fgOS đặt nó ở task-spec và skill của domain, còn workflow chỉ gọi tên. Hệ quả: một workflow fgOS ngắn (1,5 đến 5,7 KB) vì phần dài nằm ở task-spec.

## 4. Điều khiển luồng

| Thành phần | Archon | fgOS | Ghi chú |
|---|---|---|---|
| Phụ thuộc | `depends_on` giữa nút; nút không phụ thuộc chạy cùng lớp đầu | `dependsOn` giữa step/unit; **và** `entry` milestone của activity: activity eligible khi mọi milestone vào đã `achieved` (RUL-WF-2) | fgOS sinh thứ tự từ điều kiện milestone, không từ số bước |
| Điều kiện rẽ nhánh | `when:` biểu thức: `==`, `!=`, số `>` `>=`, `&&`, `\|\|`, ngoặc, tham chiếu `$node.output.field` | **Cấm biểu thức**: các khóa `when`, `if`, `unless`, `expr`, `expression`, `condition`, `predicate` bị từ chối trong guide (RUL-WF-25) | Khác biệt cấu trúc lớn nhất. fgOS: mọi luật là một dòng gọi tên một kiểm tra đã có |
| Rẽ nhánh theo phán đoán | Không (chỉ `when`) | `decisions: {at, should, reason, mayInstead, listedRoutesOnly}`: SHOULD + lý do, MAY instead; route ngoài danh sách được phép kèm lý do, trừ điểm `listedRoutesOnly` | |
| Nối nhánh | `trigger_rule`: `all_success` (mặc định), `one_success`, `none_failed_min_one_success`, `all_done` | Không có; milestone `achieved` hay chưa | |
| Hủy | Nút `cancel` | `case.closed` qua `fgos workflow close`; findings là kết cục chứ không làm hỏng case (RUL-WF-19) | |
| Bỏ qua | `when` false hoặc `on_timeout: skip` | Không có; activity chỉ eligible hoặc không | |
| Chặn bắt buộc | Không (chỉ cấu trúc đồ thị) | `must: {id, guard, subject, reason}` với 6 guard nguyên thủy và 10 guard nền tảng | Xem mục 10 |
| Điều không kiểm được | Không có khái niệm | `unenforced: {id, becomes?, note}`: nghĩa vụ cứng không gọi tên được guard thì ghi ở đây, không được viết thành MUST (RUL-WF-6) | |
| Điều kiện kết thúc | Nút cuối của `returns`; run kết thúc khi nút cuối xong | `closure: [milestone]`: case đóng khi các milestone này đạt | |

## 5. Lặp và song song

| Thành phần | Archon | fgOS |
|---|---|---|
| Lặp một agent | `loop: {prompt\|command, max_iterations (bắt buộc), on_exhausted (fail\|complete), fresh_context, until_bash, until_field}`; cần ít nhất một kênh hoàn tất | Pattern `reviewed`: một producer rồi các vòng checker tới khi chấp nhận hoặc hết ngân sách; `runner.loops.reviewed.maxRounds` (mặc định 2), `checkersByRigor` (`standard` reviewer; `high` thêm red-team; `critical` thêm tester) |
| Lặp một DAG con | `loop_group` (cùng `on_exhausted`, đọc `$LOOP_PREV.<node>.output`) | Không có |
| Chạy song song theo danh sách | `fan_out: {items, as, max_parallel (mặc định 5 hoặc all), join (mặc định all_done)}` trên `include` hoặc `workflow` | Pattern `panel` (nhiều producer độc lập + một synthesizer); `debate` (nhiều agent tranh luận nhiều vòng, có judge); `research-fan-out` |
| Song song ngầm | Nút cùng lớp chạy song song | Activity eligible có reservation rời nhau chạy đồng thời, không cần khai (RUL-WF-2) |
| Tên mẫu hợp tác | Không có | `runner.patterns.<tên>`: `promise` (một câu), `loop` (solo, reviewed, panel, debate), `defaults`, `invariants` (`atLeast` cho danh sách, `fixed` cho giá trị), ví dụ `code-change`, `consult`, `rfc`, `research-fan-out`. Lớp cấu hình: dự án, global, đi kèm |
| Tham số mẫu | Không | `params`, `roleTasks`, `seats`, `maxRounds`; mức hợp tác chủ yếu qua params (RUL-WF-29) |
| Hết vòng | `on_exhausted: fail` hoặc `complete`; ở cấp binding thì `limit` (xem mục 12) | `deviationsBeforeAsk` trong khung; hết vòng `reviewed` thì unit dừng |

## 6. Tương tác với người

| Thành phần | Archon | fgOS |
|---|---|---|
| Cơ chế | Nút `wait: {attention: <câu hỏi>}` dừng run bền, trả slot | Gate của step (`gate.mode`); consent là grant của human gate gắn digest subject; operation `dispatch: human-only` |
| Dạng trả lời | `form`: `message`, `approval` (approve/reject), `select`, `multi_select`; đầu ra `{text}`, `{decision,text}`, `{decision,text,value?}`, `{decisions,text}` | `mode: consent` (duyệt đúng bản này) hoặc `mode: input` (nhập thông tin); câu trả lời gắn digest artifact lúc duyệt (RUL-WF-14) |
| Lựa chọn | `options` với `id` (kebab-case, duy nhất), `label`, `does`, `value`; `other: true` thêm lựa chọn tự do | Mẫu câu hỏi 5 phần với phương án kèm chi phí; `stanceOptions` cho seat debate |
| Khuyến nghị | `recommendation: {option, why, confidence (low\|medium\|high)}` | Có trong mẫu câu hỏi (phương án khuyên dùng đứng đầu, kèm mặc định) |
| Tham chiếu động | `options` và `recommendation` có thể là tham chiếu `$plan.output.options` | Không |
| Nhãn | `labels` (map phẳng) để workflow xử lý chọn item trong hàng đợi attention | Không có |
| Ai được trả lời | Không quan tâm (người, agent qua CLI, chat) | **Chỉ owner**, chỉ tới cổng đang được hỏi, không từ worker đã dispatch (RUL-WF-34) |
| Trả lời mà câu hỏi đã đổi | Nếu câu hỏi đổi trước câu trả lời đầu thì bỏ câu trả lời cũ và hỏi lại một lần | Subject đổi thì consent không còn hiệu lực (`stale`) |
| Mặc định khi không ai trả lời | Không thấy trong gói hiện tại (`if_unanswered` chỉ có trong ghi chú fgOPC cũ) | `questionDefaultAfterMinutes: 480` ở watcher (trừ câu hỏi `boundary`) |
| Dừng chờ có hạn | `wait: {event, deadline_ms}` hết hạn thì nút hoàn tất với `status: expired` | Không có tương đương trong workflow |

## 7. Hợp đồng đầu ra

| Thành phần | Archon | fgOS |
|---|---|---|
| Đầu ra có cấu trúc | `output_format` (JSON Schema hoặc tên schema); ép bằng SDK trên Claude và Codex, gần đúng trên Pi; nút khai thì phải đạt schema | Kết quả worker là `result-1.json` + `report-1.md` theo task-spec; `assessment.verdict`, `evidenceRefs`, `findings[]` cho review |
| Thử lại khi sai schema | `retry.on_error: schema_unmet` | Settle từ chối (`receipt-evidence-missing` kèm các khoảng trống); kiểm hình dạng, không kiểm nội dung (RUL-WF-43) |
| Nhãn ngữ nghĩa | `output_type` (vd `plan`, `findings`); ghi cặp file kiểu + metadata | `proof`: `review-verdict`, `gate-verdict`, `plan-check`, `none`; mỗi cái quy định hình dạng bằng chứng |
| Hỏi người từ nút AI | `asks: true` thêm thuộc tính `asks` vào `output_format`, giới hạn trong `returns.options` | Không (hỏi qua question store) |
| Kết cục thất bại | Run kết thúc với exit reason; `outcome` có kiểu | `pass` hoặc `findings` (cả hai là kết cục hợp lệ); worker `blocked` thì không phán xét gì |
| Giao việc giữa các nút | `$id.output`, `$id.output.field`, `if_skipped`, `$NODE_OUTCOMES_FILE`, `$TYPED_ARTIFACTS_FILE` | `contextRefs`, `inputs: [{step, sameSeat, label}]`, handoff report; ghế `blind` không đọc được output của ghế đồng cấp |

## 8. Ngữ cảnh, phiên, trạng thái

| Thành phần | Archon | fgOS |
|---|---|---|
| Phiên agent | `context: fresh\|shared\|same\|{resume: node-id}`; `persist_sessions` (giữ phiên giữa các lần chạy lại); phiên theo workflow + nút | Mỗi seat là một phiên riêng; không có cơ chế nối phiên (đã nêu ở báo cáo tổng thể) |
| Biến có sẵn | `$ARGUMENTS`, `$USER_MESSAGE`, `$WORKFLOW_ID`, `$ARTIFACTS_DIR`, `$NODE_SCRATCH_DIR`, `$STATE_DIR`, `$PACK_DIR`, `$BASE_BRANCH`, `$DOCS_DIR`, `$CONTEXT`, `$INPUTS.<tên>`, `$LOOP_PREV_OUTPUT`, `$LOOP_PREV.<node>.output`, `$<node>.output` | Không có biến; dữ liệu đi qua ledger, `contextRefs` và task-spec |
| Trạng thái chéo run | `$STATE_DIR` theo dự án, không khóa (cảnh báo tự giải quyết đồng thời) | Ledger JSONL là chân lý (L3); view dựng lại được; mọi lần ghi qua một cửa `advance` (RUL-WF-24) |
| Đọc kết quả run trước | `result_of`, `history_of`, `reset_on`, `at: checkout` | `--inherit <caseId>` nhận mốc đã đạt, chỉ khi guide, request và commit gốc đều không dịch |
| Cô lập ngữ cảnh | `context: fresh`; `settingSources` | Ghế `blind`; cage đọc-chỉ; ledger chỉ đọc cho worker bị giam |

## 9. Ngân sách và giới hạn

| Thành phần | Archon | fgOS |
|---|---|---|
| Trần toàn run | `budget: {max_work_units, max_spend_usd}`; từ chối **trước** mỗi lần thử; provider không báo được chi phí bị từ chối trước khi chạy; không dùng được với `loop`, `loop_group`, `workflow`, `include+fan_out` | `frameDefaults`: `dispatches`, `mutatingDispatches`, `fallbackPerSeat`, `deviationsBeforeAsk`, `seatLaunchesPerDispatch`, `rigorFloor`; giá trị là số nguyên không âm hoặc `set-at-approval` |
| Trần theo nút | `maxBudgetUsd` (chỉ Claude) | Không có |
| Ai đặt | Tác giả workflow | Tác giả đặt mặc định; người duyệt đặt giá trị lúc duyệt; `workflow start --frame k=v` **chỉ thu hẹp**, không nới (RUL-WF-30) |
| Đơn vị đếm | Work unit (một lần thử của nút AI hoặc bash/script) + đô la | Dispatch (admission), seat launch (mỗi lần ghế khởi chạy, kể cả fallback) |
| Thời gian | `idle_timeout`, `timeout` của bash/script | `timeoutMs` của unit |
| Tiêu khung khi lồng | Chạy con tính vào ngân sách cha (một số dạng chưa hỗ trợ) | Playbook lồng, wave lồng, fallback provider tiêu khung cha, không nới được |
| Khi vượt | `budget_refused` | Hỏi người theo mẫu (deviation vượt `deviationsBeforeAsk`) |

## 10. Ràng buộc và an toàn

| Thành phần | Archon | fgOS |
|---|---|---|
| Công cụ theo bước | `allowed_tools`, `denied_tools` (deny thắng); Claude và Pi; Codex bị từ chối trước khi chạy | Không khai theo bước; cách ly theo `effects: none\|writes` và confinement |
| Ghi vào checkout | `mutates_checkout: false` (engine so dấu vân tay trước/sau và làm hỏng nút nếu đổi) | `writes` (danh sách đường dẫn chuẩn hóa) + guard `write-scope-isolation` |
| Sandbox | `sandbox` (chuyển nguyên cho Claude Code); `container` | Confinement có probe; `runner.confinement.strict`; vòng seat target |
| Móc, MCP, plugin | `hooks`, `mcp`, `plugins`, `skills`, `agents`, `tools` theo nút | `skills` theo unit/operation; persona; không có MCP theo bước |
| Guard bằng chứng | Không | `must` với 6 guard nguyên thủy: `milestone-reached`, `human-consent`, `verify-receipt`, `write-scope-isolation`, `independence-blind`, `frame-allowance` |
| Guard nền tảng | Không | 10 guard tham chiếu bằng `platform:<tên>`: `g2`, `bind-floor`, `persona-lock`, `harness-commit`, `worktree-mutation-gate`, `confinement`, `consent-gate`, `human-only-op`, `approve-door`, `lifecycle-transition` |
| Chủ sở hữu ràng buộc | Một tầng (workflow) | Ba tầng: guard nền tảng (code), dòng `must` của domain (guide), giới hạn riêng của case (khung); tầng hẹp chỉ thêm ràng buộc; hai luật cứng mâu thuẫn thì chặn và nêu tên cả hai (RUL-WF-8) |
| Cách ly độc lập | `context: fresh` | `independence-blind`: kiểm trên ledger rằng output ghế đồng cấp không đọc được với activity sau |
| Hạ tầng trong workflow | Cho phép (provider, model, sandbox) | Cấm khóa hạ tầng trong workflow, runner và operation policy |

## 11. Thử lại và xử lý lỗi

| Thành phần | Archon | fgOS |
|---|---|---|
| Thử lại | `retry: {max_attempts (1 đến 5), delay_ms (mũ), on_error: transient\|schema_unmet\|all}`; nút AI và mỗi vòng `loop` mặc định 2 lần thử lại, 3 giây; bash/script không tự thử lại | `fallbackPerSeat` (chuyển sang seat dự phòng, mặc định 2); `fgos workflow resume` chạy lại step hỏng vì hạ tầng một lần mỗi lần gọi (RUL-WF-38) |
| Phân loại lỗi | Bốn nhóm do provider báo kiểu, không đọc câu lỗi | Theo hợp đồng giao thức (`ProviderSignal`, `terminal-outcomes.v1.json`) |
| Kết cục không biết | Run giữ "kết cục chưa rõ"; không tự tiếp tục; người quyết `resume` hay hủy | Usage "không biết" khác 0; `adopt` quyết toán attempt mồ côi |
| Nút chịu lỗi | `trigger_rule: all_done`; `on_timeout: skip` | Findings không phải thất bại của case |

## 12. Cấu hình kiểu pack (nối giữa các workflow và vận hành)

| Thành phần | Archon (`pack.yaml`) | fgOS |
|---|---|---|
| Cài đặt có kiểu | `inputs:` với `type: enum\|list\|...`, `default`, `description`, `section`; dự án ghi đè ở `.archon/packs/<owner>.<name>.yaml` | `core/config-standard/*.yaml` có `@fgos:doc`, kiểu, min/max, default; một cửa đăng ký |
| Khởi động workflow | `bindings:` mỗi cái khai `workflow`, `resource`, `capacity`, `overlap` (`queue\|skip`), `event {kind, actions, predicates}`, `item {field, prefix}`, `inputs` (từ `event`, `result`, `item`, `input`) | Keeper/supervisor khởi động theo bảng tuyến và watcher; không khai theo workflow |
| Nối theo kết thúc | `run_ended {workflow, outcome, checkout, linked}` | `workflowFor` theo `artifact:status` (vd `plan:ready` thành `coding/deliver`) |
| Nối theo câu trả lời | `asks_settled` với `option` chọn giai đoạn kế | Lead quyết bước kế sau câu trả lời |
| Nối theo sự kiện ngoài | `event` (vd `checks.settled`) + `wake {workflow, wait, about, checkout}` | Không có tương đương |
| Giới hạn lần khởi động | `limit {name, starts, reset_on}` đếm mỗi item; `grants` cho phép thêm một vòng bằng câu trả lời | Ngân sách khung; không đếm lúc chạy |
| Tài nguyên và sức chứa | `resource`, `capacity`, `overlap`; cấu hình cài đặt `concurrency.resources` thắng | `supervisor.maxLeads`, `workerSlots.ceiling`, sàn RAM/đĩa |
| Thuộc tính forge | `forge: {repository, operations [...]}` kiểm trước khi chạy | Không có (git qua cửa riêng) |
| Nhóm hiển thị | `groups` (nhãn, blurb, kind, stages) trong tài liệu pack | Không có |
| Ngừng dùng cả gói | `deprecated` trong `pack.yaml` | Không có |

## 13. Biên dịch và kiểm tra lúc nạp

| Thành phần | Archon | fgOS |
|---|---|---|
| Kiểm | `archon validate workflows` (lỗi nạp, cảnh báo `none_failed_min_one_success`, nhầm tên trường, provider thiếu capability) | `fgos workflow compile [--check]`: chạy mọi kiểm tra lúc nạp; `compiled.json` một file mỗi domain; engine chỉ đọc bản biên dịch (RUL-WF-45); doctor có dòng `workflow-compiled` |
| Từ chối trường lạ | Khóa lạ ở manifest bị bỏ qua từ 0.15.0; typo trong `budget` là lỗi nạp | Khóa lạ trong `runner` bị từ chối nêu tên; khóa biểu thức bị từ chối |
| Thử trước khi cài | `archon workflow try --source <root>`, `archon pack graph` | `fgos workflow validate` (quy tắc admission), nhưng không có "try" theo nguồn |
| Bản đã chạy giữ nguyên | Run chụp nguồn workflow lúc bắt đầu (captured source) | Case ghim snapshot guide lúc mở |

## 14. Những điểm khác nhau về cấu trúc đáng nhớ

1. **Biểu thức.** Archon có ngôn ngữ điều kiện `when` (so sánh, số, `&&`, `||`). fgOS cấm mọi biểu thức trong guide (RUL-WF-25). Luật của fgOS là một dòng gọi tên một kiểm tra đã có.
2. **Thứ tự.** Archon: đồ thị `depends_on` do người viết cố định. fgOS: thứ tự sinh từ `entry` milestone; agent điều phối chọn; `listedRoutesOnly` khóa các điểm cần cố định.
3. **Bằng chứng.** Archon tin báo cáo (nút `verdict` "tin báo cáo, không đọc code"). fgOS kiểm hình dạng bằng chứng bằng máy (`proof`), và guard so digest cây.
4. **Nơi đặt hạ tầng.** Archon cho khai `provider`, id model và `sandbox` nguyên văn, nhưng gói của họ dùng tham chiếu di động (`['@reviewer', large]`) phân giải từ config. fgOS cấm khóa hạ tầng trong định nghĩa (chỉ cho `tier` gợi ý). Hai bên gần nhau hơn bản ghi trước; xem báo cáo sáu điểm, điểm 4.
5. **Chia nhỏ.** Archon chia thành nhiều workflow nhỏ nối bằng binding. fgOS giữ ít workflow, mỗi cái có guide đầy đủ, nối bằng bảng `workflowFor`.
6. **Hạn mức lặp.** Archon: số cụ thể ở `loop.max_iterations` và `binding.limit`. fgOS: ngân sách khung duyệt trước và `reviewed.maxRounds` ở config chạy.
7. **Hỏi người.** Archon: một nút `wait` có `form`, `options`, `recommendation`, `confidence`. fgOS: gate gắn digest, owner trả lời, mẫu 5 phần.
8. **Tên.** Mọi tên trong định nghĩa fgOS bị kiểm: id duy nhất, milestone tồn tại, guard nằm trong catalog đóng. Archon kiểm tên nút và tham chiếu `$id.output` phải là phụ thuộc đã khai.

## 15. Những thành phần có ở một bên mà bên kia không có (tổng hợp)

**Chỉ Archon:** `when` biểu thức, `trigger_rule`, `loop_group`, `fan_out`, `wait` theo thời gian/sự kiện, `cancel`, `include`/`workflow` con, `context` (nối phiên), `allowed_tools`/`denied_tools`, `mcp`, `hooks`, `agents` nội tuyến, `tools`, `retry` theo nút, `budget` bằng tiền, `idle_timeout`, `output_format` JSON Schema, `output_type`, `$STATE_DIR`, `observes`, `display`, `tags`, `deprecated`, `bindings` có `event`/`wake`, `limit`/`grants`, `forge`.

**Chỉ fgOS:** `milestones` có `subject` và `acceptedBy`, `activities` có `entry`/`produces`/`effects`/`proof`, `decisions` (`should`/`mayInstead`/`listedRoutesOnly`), `must` với catalog guard đóng, `unenforced`, `frameDefaults` + khung duyệt trước, `closure`, `roles` và đồ thị vai, `seats`/`blind`/`anonymizeInputs`/`stanceOptions`, `acceptOutcomes`, `rigor` (4 mức) và `rigorFloor`, pattern có `promise` và `invariants`, `writes` + binding worktree, `gate` consent gắn digest, `--inherit`, `--frame`, `compile --check`.

## 16. Chưa kiểm chứng

- Chưa đọc `admission/rules.rs` từng luật nên danh sách kiểm lúc chạy của fgOS có thể dài hơn bảng này.
- Chưa đọc mục Hooks, MCP, Plugins, Persistent Sessions, Typed Artifacts của Archon; các dòng liên quan chỉ lấy từ bảng tóm tắt của mục Node fields.
- Chưa chạy `archon validate` hay `fgos workflow compile --check`; mọi điều ở đây là đọc tài liệu và mã, không phải đo chạy thật.
- Chưa xác minh `variants` (khóa trong `GUIDE_HEAD_KEYS` của fgOS) dùng để làm gì.

## 17. Câu hỏi còn mở cho chủ

- Trong các điểm khác biệt ở mục 14, điểm nào bạn muốn đào sâu tiếp? Tôi đề xuất điểm 3 (bằng chứng) và điểm 6 (hạn mức lặp), vì chúng ảnh hưởng trực tiếp tới các điều học đã nêu ở báo cáo tổng thể.
- Bạn có muốn tôi đọc `admission/rules.rs` để hoàn chỉnh danh sách kiểm lúc chạy của fgOS không?
