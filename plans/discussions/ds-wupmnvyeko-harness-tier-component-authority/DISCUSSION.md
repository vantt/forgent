---
id: ds-wupmnvyeko
title: "Component-authority: does the agent harness need its own tier? Mapping the nine harness components onto the existing layerings"
status: settled
source:
  - p-54zqhvv3rd
created: 2026-12-09
---

discussion: settled

# Component-authority: harness tier

```txt
discussion: settled
topic: backlog row p-54zqhvv3rd (standardize one agent-harness tier in component-authority)
shaper: head:shaper-harness-tier
opened: 2026-12-09; settled: 2026-12-09
domain: coding (platform code; domains/coding/AGENTS.md read, it adds no rule for this topic)
open owner questions: none (q-ooquuufdzj answered A by the owner in chat, 2026-12-09; the store copy still shows open until the owner runs the answer verb, which refuses an agent caller)
```

## Hand-off cho planner

- **Outcome.** Component-authority không thêm tier hay layering nào cho agent harness. Chín thành phần harness
  (model interface, tool registry, context manager, planning module, execution engine, memory system, feedback and
  observation loop, safety and guardrails, orchestration) được tìm thấy bằng chính từ vựng đó: `fgos authority locate`
  hỏi bằng từ harness trả đúng row chủ, và spec component-authority có bảng ánh xạ chín dòng (§6).
- **Constraints.** HT-D1, HT-D2. Chỉ sửa trong mô hình hiện có (`components.yaml` alias hoặc `meaning`, spec
  component-authority); không field mới, không layering mới, không đổi tier của row nào (RUL104). Alias của component
  còn là alias của decision scope (`src/report/decision-index.mjs`, bảng holder trong `docs/platform/governance.md`
  do `packages/component-authority/rust/src/render.rs` sinh): mỗi alias harness phải thuộc đúng một row, không trùng
  alias có sẵn, và là cụm có nghĩa (vd. "agent context manager", "agent guardrails"), không phải từ trơn như
  "memory" hay "planning". Nếu một cụm cần trỏ tới nhiều row, đặt nó vào `meaning` của row chính thay vì alias.
  Bảng ánh xạ có một nguồn: sinh từ mô hình hoặc viết một lần trong spec, không chép tay ở nơi thứ hai.
- **Non-goals.** Không chuyển tier của `session-rotation` (§3 hàng 4, chỉ ghi nhận). Không sửa thuật toán chấm điểm
  của `locate`. Không thêm thành phần cho phần bên trong harness mà agent CLI giữ (model call, tool loop). Không đụng
  engine verify/eval (plan `261201-2353-verification-eval-engine` tự khai báo).
- **Acceptance criteria.**
  1. [core] Với chín câu ở §7 (#task-harness-aliases), `fgos authority locate "<câu>" --json` chạy từ checkout có
     authority active xếp row chủ (cột "Row fgOS giữ" §6, ít nhất một row trong đó) trong ba kết quả đầu.
  2. [core] Spec `docs/platform/component-authority/spec.md` có bảng ánh xạ chín thành phần, ghi rõ phần nào agent
     CLI giữ và phần nào fgOS giữ.
  3. [core] `layers.yaml` không đổi; không row đổi `stack`, `hexagon` hay `orchestration-ring`; không alias nào thuộc
     hai row (kiểm bằng phép kiểm mô hình đã có, mở rộng nếu nó chưa kiểm trùng alias).
  4. [core] Các bản sinh từ mô hình (`fgos authority render`, decision index) sinh lại sạch; `npm test` và
     `cargo test --workspace` xanh.
- **Open points that block only some parts.** Không có.
- **Source ids.** p-54zqhvv3rd; q-ooquuufdzj (owner: A); HT-D1, HT-D2; §3 hàng 1-3, 6.

discussion: settled

## 1. Trạng thái hiện tại

Settled 2026-12-09 (vòng 2). Owner chọn A cho q-ooquuufdzj: không thêm tier hay layering; thêm từ vựng harness vào
các row đã có và ghi bảng ánh xạ vào spec component-authority. Phát hiện thêm ở vòng 2: alias của component cũng là
alias của decision scope, nên alias harness phải duy nhất và là cụm có nghĩa (ràng buộc trong hand-off). Không còn
câu hỏi mở. Bước tiếp: một planner nhận hand-off ở trên.

## 2. Mục tiêu & đề bài

Owner hỏi (2026-12-01, qua Miu) component-authority có nên thêm một tầng chuẩn hóa "tier agent harness" không, dựa
trên bài mindstudio.ai nêu chín thành phần harness: model interface, tool registry, context manager, planning module,
execution engine, memory system, feedback and observation loop, safety and guardrails layer, orchestration layer.
Bài viết mô tả harness của MỘT agent (vòng lặp bên trong: gọi model, gọi tool, giữ context). fgOS không tự viết vòng
lặp đó: nó chạy các agent CLI có sẵn (Claude Code, Codex, omp, pi, agy), mỗi CLI tự là một harness bên trong. fgOS là
harness bên ngoài, bao quanh nhiều harness bên trong: chọn seat, dựng context lúc start, giam process, chạy unit,
quan sát, điều phối. Đề bài vì vậy là: với mỗi thành phần trong chín cái, phần nào fgOS sở hữu, row nào giữ nó, và
liệu một tier/layering mới có làm mô hình trả lời câu hỏi nào tốt hơn mà bốn layering hiện có (hexagon, stack,
orchestration-ring, domain-scope) không trả lời được. Done khi mỗi thành phần có chỗ (hoặc đúng một tier/layering mới
có luật của nó) và lý do vì sao các cái khác không cần.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Bằng chứng / ghi chú |
|---|--------|-----------|----------------------|
| 1 | Thêm tier/layering "harness" hay không | chốt: không (HT-D1; owner chọn A, q-ooquuufdzj) | §6 bảng ánh xạ: chín cái trải T0..T9, nên không thể là một bậc của `stack` (stack xếp phụ thuộc, một tier "harness" sẽ cắt ngang mọi tier). Một layering trực giao mới ("harness-role", chín giá trị) là phương án duy nhất khả dĩ; nó trả lời câu "thành phần này đóng vai gì trong harness" nhưng chưa có câu hỏi nào của plan/land gate cần câu đó: không luật nào (order-downward, isolation, port-wiring) dùng được trên nó. Vai "orchestration" đã có layering riêng (`orchestration-ring`). |
| 2 | fgOS có sở hữu model interface, tool registry, vòng lặp execution bên trong không | rõ: không | Agent CLI giữ. Phần fgOS giữ là chọn và cấu hình: `seat-binding` (executor, model, tier, account), `executor-model` (invocation, args như `--allowedTools`, ds-ayxhxswso6), `agent-protocol` (chuẩn hóa output CLI), hook table của `packaging-distribution` (door `agent-hook-table`). |
| 3 | `locate` không tìm được chủ bằng từ vựng harness | chốt: sửa bằng alias/meaning (HT-D2) | Vòng 1 chạy `fgos authority locate` cho chín câu: "confine agent processes in a sandbox" xếp `agent-confinement` thứ 5 (điểm 1); "store and recall learned knowledge" chỉ ra điểm 1 rải rác; "break a goal into a plan" không ra row planning nào; "coordinate many agents" ra `herdr-transport` đứng đầu. Thêm alias harness (context manager, guardrails, memory, planning, tool registry...) vào đúng row là sửa trong phạm vi mô hình hiện có. |
| 4 | `session-rotation` đứng ở T2-workspace | chưa rõ, ngoài lề | Nó xoay phiên agent qua ranh giới context window và viết handoff; nghĩa gần T3/T4 hơn workspace. Chỉ ghi nhận; không thuộc đề bài này trừ khi owner muốn gộp. |
| 5 | Feedback loop có chủ chưa đủ | rõ: có chủ, đang lớn | `observe` (T3), `run-result` (T5), watcher của `supervision` (T8). Plan nháp `261201-2353-verification-eval-engine` sẽ khai báo engine verify/eval qua `fgos authority declare` ở tier `layers.yaml` cho phép; không cần tier mới cho nó. |
| 6 | `fgos authority locate` trả `authority: inactive` trong worktree này, nhưng chạy được từ main checkout | rõ: theo thiết kế | `.fgos/` của linked worktree là snapshot tách rời; `fgos questions` nói rõ và gợi ý `--dir <mainRoot>`, còn `locate` chỉ im lặng trả `inactive`. Ghi friction (thông báo của locate nên nói lý do như questions); không phải đề bài này. |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày | Nguồn |
|------|-----------|------|-------|
| HT-D1 | Không thêm tier, layering hay field "harness" vào component-authority. Chín thành phần harness được ánh xạ vào row đã có; vai harness là từ vựng để tìm, không phải trục có luật. | 2026-12-09 | Vòng 1 đề xuất, vòng 2 owner chọn A (q-ooquuufdzj) |
| HT-D2 | Từ vựng harness sống trong alias (duy nhất theo row, là cụm có nghĩa) hoặc `meaning` của row chủ; bảng ánh xạ chín dòng nằm một chỗ trong spec component-authority. | 2026-12-09 | Vòng 1 đề xuất, vòng 2 owner chọn A; ràng buộc alias từ scout vòng 2 (`decision-index.mjs`, `render.rs`) |

## 5. Q&A log

- **2026-12-09 vòng 1 (shaper, không có owner).** Mở discussion từ row p-54zqhvv3rd. Scout: `components.yaml` (51 row),
  `layers.yaml` (4 layering), chín lần `fgos authority locate`, plan `261201-2353-verification-eval-engine`,
  discussion `ds-ayxhxswso6`, `ds-at6x3xj2ng`. Kết luận nháp: chín cái đều có chủ; đề xuất không thêm tier, thêm alias
  + bảng ánh xạ. Một câu hỏi owner được đặt cho hàng 1 §3: q-ooquuufdzj.

- **2026-12-09 vòng 2 (owner, trong chat).** Owner hỏi discussion đang bàn gì; shaper tóm tắt. Owner trả lời "A"
  cho q-ooquuufdzj. `fgos questions answer` từ chối shaper (`answer-not-owner`), nên câu trả lời được ghi ở đây; bản
  trong store chờ owner tự ghi. Scout thêm: alias component được `locate`, `render.rs` (bảng holder governance) và
  `src/report/decision-index.mjs` dùng làm alias decision scope, nên thêm ràng buộc alias duy nhất. Mint HT-D1, HT-D2;
  settled.

## 6. Thiết kế đã chốt {#design}

Chốt theo HT-D1, HT-D2.

fgOS là harness bên ngoài bao quanh các agent CLI. Bảng dưới ánh xạ chín thành phần của bài viết vào row đã có.

| Thành phần harness | Ai giữ phần bên trong | Row fgOS giữ phần bên ngoài | Tier (stack) | Ring |
|---|---|---|---|---|
| Model interface | agent CLI | `seat-binding`, `executor-model`, `agent-protocol` | T5, T5, T3 | dispatcher / none |
| Tool registry | agent CLI | `executor-model` (invocation args, tool executors), hook table trong `packaging-distribution`, `fgos-gateway` MCP | T5, T9 | dispatcher / surface |
| Context manager | agent CLI (cửa sổ trong một phiên) | `agent-context-engine`, `agent-start-context`, `session-rotation` | T3, T3, T2 | none |
| Planning module | agent CLI (bước trong một lượt) | `coding-domain` (skill planning, plan contract), `workflow` (guide, admission), `supervision` (plan admission) | T7, T6, T8 | none / driver / orchestrator |
| Execution engine | agent CLI (vòng lặp model-tool) | `execution-core`, `dispatch-transport`, `run-supervisor`, `launch-gate` | T5, T5, T4, T4 | dispatcher / none |
| Memory system | file memory của CLI | `event-store` (log, L1/L3), `learning-docs-registry`, `document-identity`, `observe` friction | T3, T9, T8, T3 | none / surface |
| Feedback & observation | — | `observe`, `run-result`, watcher của `supervision`; engine verify/eval (plan nháp 261201-2353) | T3, T5, T8 | none / orchestrator |
| Safety & guardrails | permission của CLI | `agent-confinement`, `launch-gate`, `containment-port`, `write-scope`, `holder-lock`, `component-authority` (cổng kiến trúc) | T5, T4, T0, T0, T1, T1 | none |
| Orchestration | — | `supervision`, `runner`, `work-state`, `workflow`, `session-host`, `agent-mailbox` | T8, T8, T8, T6, T3, T4 | orchestrator / launcher / driver / none |

Vì sao không có tier mới: một tier là một bậc phụ thuộc; chín vai trên trải từ T0 tới T9, nên "harness" là một mặt
cắt ngang, không phải một bậc. Vai orchestration đã có layering riêng. Mặt cắt "vai harness" chỉ có ích như từ vựng
để tìm chủ, nên nó thuộc về alias của row, không phải một layering có luật.

## 7. Danh mục hạng mục / task {#tasks}

### task: harness-aliases {#task-harness-aliases}

- **Goal.** `fgos authority locate` tìm đúng chủ khi câu hỏi dùng từ vựng harness; spec component-authority có bảng
  ánh xạ §6 (một nguồn, sinh hoặc trỏ, không chép tay).
- **§6 excerpt.** Bảng ánh xạ chín thành phần.
- **D-IDs.** HT-D1, HT-D2.
- **Sibling.** p-2lb5zjj7wq (layering mặc định cho project khác) đọc cùng bảng nếu một project khác muốn mô hình harness.
- **Chín câu kiểm (dùng nguyên văn).**
  1. call a language model provider, choose model and account for an agent
  2. catalog of tools an agent may call and which tools are allowed
  3. compose what goes into an agent prompt context at start
  4. break a goal into a plan with phases before execution
  5. run one agent unit, drive the agent attempt and settle its result
  6. store and recall learned knowledge across sessions
  7. observe agent runs, score results and feed signals back
  8. confine agent processes in a sandbox and refuse unsafe writes
  9. coordinate many agents, choose next work and hand off between agents
- **Draft verify.** Với mỗi câu trên, từ main checkout hoặc với `--dir`, `fgos authority locate "<câu>" --json` xếp
  một row chủ của dòng tương ứng §6 trong ba kết quả đầu; `npm test` và `cargo test --workspace` xanh.
