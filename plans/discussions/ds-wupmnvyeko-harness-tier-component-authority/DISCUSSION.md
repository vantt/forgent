---
id: ds-wupmnvyeko
title: "Component-authority: does the agent harness need its own tier? Mapping the nine harness components onto the existing layerings"
status: open
source:
  - p-54zqhvv3rd
created: 2026-12-09
---

discussion: open

# Component-authority: harness tier

```txt
discussion: open
topic: backlog row p-54zqhvv3rd (standardize one agent-harness tier in component-authority)
shaper: head:shaper-harness-tier
opened: 2026-12-09
domain: coding (platform code; domains/coding/AGENTS.md read, it adds no rule for this topic)
open owner questions: q-ooquuufdzj
```

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-09). Đã đối chiếu chín thành phần harness của bài viết với 51 row trong
`packages/component-authority/model/components.yaml` và bốn layering trong `layers.yaml`. Kết quả: cả chín đều đã
có chủ trong mô hình; không cái nào cần tier mới. Ba cái mà row backlog đoán là "chưa có nhà" (context manager,
planning, guardrails) đều có chủ: context manager là `agent-context-engine` + `agent-start-context` +
`session-rotation`; planning là skill/workflow của domain (T7) cộng `workflow` (T6); guardrails là
`agent-confinement`, `launch-gate`, `containment-port`, `write-scope`, `holder-lock` và chính cổng kiến trúc.
Cái thật sự yếu là `fgos authority locate` không tìm ra các chủ đó bằng từ vựng harness (§3 hàng 3).

Đề xuất đang nghiêng về: **không thêm tier hay layering**; thay vào đó thêm alias từ vựng harness vào các row đã có
và ghi bảng ánh xạ vào spec component-authority (tốt hơn, không to hơn, RUL104).

Câu hỏi owner đang mở: **q-ooquuufdzj** (§3 hàng 1: A alias + bảng ánh xạ, khuyên; B layering `harness-role`; C đóng row). Mặc định nếu không có trả lời tới 2026-12-11: chốt A và giao planner.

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
| 1 | Thêm tier/layering "harness" hay không | đề xuất: không (chờ owner, q-ooquuufdzj) | §6 bảng ánh xạ: chín cái trải T0..T9, nên không thể là một bậc của `stack` (stack xếp phụ thuộc, một tier "harness" sẽ cắt ngang mọi tier). Một layering trực giao mới ("harness-role", chín giá trị) là phương án duy nhất khả dĩ; nó trả lời câu "thành phần này đóng vai gì trong harness" nhưng chưa có câu hỏi nào của plan/land gate cần câu đó: không luật nào (order-downward, isolation, port-wiring) dùng được trên nó. Vai "orchestration" đã có layering riêng (`orchestration-ring`). |
| 2 | fgOS có sở hữu model interface, tool registry, vòng lặp execution bên trong không | rõ: không | Agent CLI giữ. Phần fgOS giữ là chọn và cấu hình: `seat-binding` (executor, model, tier, account), `executor-model` (invocation, args như `--allowedTools`, ds-ayxhxswso6), `agent-protocol` (chuẩn hóa output CLI), hook table của `packaging-distribution` (door `agent-hook-table`). |
| 3 | `locate` không tìm được chủ bằng từ vựng harness | rõ, là gap thật | Vòng 1 chạy `fgos authority locate` cho chín câu: "confine agent processes in a sandbox" xếp `agent-confinement` thứ 5 (điểm 1); "store and recall learned knowledge" chỉ ra điểm 1 rải rác; "break a goal into a plan" không ra row planning nào; "coordinate many agents" ra `herdr-transport` đứng đầu. Thêm alias harness (context manager, guardrails, memory, planning, tool registry...) vào đúng row là sửa trong phạm vi mô hình hiện có. |
| 4 | `session-rotation` đứng ở T2-workspace | chưa rõ, ngoài lề | Nó xoay phiên agent qua ranh giới context window và viết handoff; nghĩa gần T3/T4 hơn workspace. Chỉ ghi nhận; không thuộc đề bài này trừ khi owner muốn gộp. |
| 5 | Feedback loop có chủ chưa đủ | rõ: có chủ, đang lớn | `observe` (T3), `run-result` (T5), watcher của `supervision` (T8). Plan nháp `261201-2353-verification-eval-engine` sẽ khai báo engine verify/eval qua `fgos authority declare` ở tier `layers.yaml` cho phép; không cần tier mới cho nó. |
| 6 | `fgos authority locate` trả `authority: inactive` trong worktree này, nhưng chạy được từ main checkout | rõ: theo thiết kế | `.fgos/` của linked worktree là snapshot tách rời; `fgos questions` nói rõ và gợi ý `--dir <mainRoot>`, còn `locate` chỉ im lặng trả `inactive`. Ghi friction (thông báo của locate nên nói lý do như questions); không phải đề bài này. |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày | Nguồn |
|------|-----------|------|-------|
| _(chưa có; một điểm chỉ thành D-ID sau khi đứng vững qua hơn một vòng)_ | | | |

## 5. Q&A log

- **2026-12-09 vòng 1 (shaper, không có owner).** Mở discussion từ row p-54zqhvv3rd. Scout: `components.yaml` (51 row),
  `layers.yaml` (4 layering), chín lần `fgos authority locate`, plan `261201-2353-verification-eval-engine`,
  discussion `ds-ayxhxswso6`, `ds-at6x3xj2ng`. Kết luận nháp: chín cái đều có chủ; đề xuất không thêm tier, thêm alias
  + bảng ánh xạ. Một câu hỏi owner được đặt cho hàng 1 §3: q-ooquuufdzj.

## 6. Thiết kế đã chốt {#design}

_Bản nháp (chưa chốt), để owner đọc một lần._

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
- **D-IDs.** chưa có (chờ §3 hàng 1).
- **Sibling.** p-2lb5zjj7wq (layering mặc định cho project khác) đọc cùng bảng nếu một project khác muốn mô hình harness.
- **Draft verify.** Với mỗi câu trong chín câu vòng 1, `fgos authority locate "<câu>" --json` xếp row chủ trong ba
  kết quả đầu; `npm test` xanh.
