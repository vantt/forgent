---
id: ds-ydthwymix3
title: "Hệ thống verification và eval cho harness fgOS — Discussion"
status: open
source:
  - p-wrohrsasnp
created: 2026-12-01
---

# Hệ thống verification và eval cho harness fgOS — Discussion

discussion: open

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-01). Owner đưa seed **AH-261201-01** ("Verification & Eval trong Agent Harness", bản sưu tầm, cuối bị
cắt ở bảng eval Browser Worker) và yêu cầu research thêm. Đã kiểm nguồn gốc mà seed dẫn (Anthropic, OpenAI, τ-bench) và
tìm thêm nghiên cứu về độ tin cậy của LLM judge (§5 vòng 2).

Seed tách hai vòng: **Verification** (lần chạy này đúng chưa → verdict + bằng chứng, runtime) và **Eval** (hệ thống tốt
đến đâu → điểm + chẩn đoán, cải tiến). Đối chiếu với fgOS (§6.1): vòng Verification **đã có gần đủ** ở runtime —
outcome table đóng, "không rõ thì không phải pass", cửa verify một-cửa `pass|findings` vs `timeout|not-run`,
`evaluations[]` làm receipt, acceptance criteria chạy được, "claim không phải bằng chứng". Vòng Eval **thiếu**: không có
suite capability/regression cho skill/rule, không đo độ tin cậy qua nhiều lần chạy (pass^k), không eval chính các
verifier bằng LLM (judge, panel, review). Seed vì vậy **củng cố** khuyến nghị Q1-A, không đổi nó; chưa cần thay câu
hỏi nào.

Seed thêm ba ý đáng giữ vào hình (§3 V11–V14): eval dùng **chung cửa checker** với verification nhưng phải có
checker/case **giữ kín** khỏi agent; **eval chính verifier** (false pass / false reject); và **pass^k** cho độ ổn định.

Mở, đã hỏi owner (một lô, mặc định A cả ba nếu chưa trả lời trước 2026-12-03): **Q1** `q-sg7zamcu7f` phạm vi/thứ tự
tầng, **Q2** `q-q6mbuw7qgb` khách hàng của cửa eval (chỉ fgOS hay project dùng fgOS), **Q3** `q-nv7dz4zzqt` độ cứng
của cổng (báo cáo hay chặn). Chưa mint D-ID nào.

## 2. Mục tiêu & đề bài

Owner (2026-12-01, qua secretary, backlog p-wrohrsasnp) muốn hành vi của harness fgOS — head, routing, land, release,
skill và rule — được đo bằng bằng chứng chứ không bằng lời tự khai. Đề bài: chốt **cái gì** được verify/eval, ở
**tầng nào**, bằng **bằng chứng và thước đo nào**, khớp với owning proof đang có và Definition of Done (L5) ra sao, rồi
giao planner với acceptance criteria. Ràng buộc đứng: L5 (một proof sở hữu mỗi hành vi, không cờ/nhánh test-only),
L10 (mở rộng qua cửa, không đắp cạnh), RUL104 (không store song song; tính năng mới phải đáng), RUL11, ranh giới sứ
mệnh D-ADR0035 (fgOS phục vụ project khác trước, tự phát triển chính nó là dogfood), thứ tự ưu tiên sản phẩm (Ship
Faster > Release con người > DoD). Một ràng buộc thực tế: mọi eval chạy model thật tốn quota của owner, nên chi phí phải
có trần và được ghi sổ.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Bằng chứng / ghi chú |
|---|--------|-----------|----------------------|
| V1 | Tầng code tất định đã đủ chưa? | rõ: có, không phải chỗ thiếu | `npm test` + `cargo test` (L5 câu 5); nguyên tắc 8; `test/test-ownership.mjs` + `test/test-ownership-mutants.mjs` đo độ mạnh của proof |
| V2 | Tầng đo vận hành có chưa? | rõ: có, còn lỗ | record v2 + `fgos metrics query`; `fgos metrics harness` trên main: 2124 run, ok 1196, exec_failed 469, provider_limited 212; friction `verify-miss` 24 lần. Lỗ: thước đo bộ lái 4/5/6 trả `unmeasured` (OM-D6) |
| V3 | Có cơ chế eval hành vi agent chưa? | rõ: có hai mảnh rời, không có cửa chung | `test/live/mailbox-behaviour.live.mjs` (preregistration, freeze, pin worktree, ledger trần quota, scorer riêng `scripts/lib/mailbox-behaviour-score.mjs`, chỉ chạy theo tên); `fgos metrics eval record|list` + rubric `docs/reference/discussion-quality-rubric.md` + how-to blind judge |
| V4 | Eval journal có nối được với run/plan không? | rõ: không | journal ghi ngoài cửa record v2 → không join bằng `metrics query`; đã có backlog p-w7xxmhttze (P3) để chuyển |
| V5 | Ưu tiên tầng nào trước? | chưa rõ → **Q1** `q-sg7zamcu7f` | |
| V6 | Cửa eval dành cho ai: chỉ skill/rule của fgOS, hay project dùng fgOS khai báo eval của chính họ? | chưa rõ → **Q2** `q-q6mbuw7qgb` | tiền lệ: record v2 nhận khai báo kind từ binary, release payload và `.fgos/observe/kinds/` của project |
| V7 | Kết quả eval chặn land/release hay chỉ báo cáo? | chưa rõ → **Q3** `q-nv7dz4zzqt` | eval model không tất định và tốn quota; mailbox-behaviour cố ý nằm ngoài `npm test` |
| V8 | Đơn vị bị eval là gì (một skill, một rule, một persona, một cấu hình routing, một pattern)? | chưa rõ, chờ Q1 | |
| V9 | Ai chấm: scorer tất định, LLM judge mù, hay owner? | chưa rõ, chờ Q1 | mailbox dùng scorer tất định pre-registered; discussion dùng judge mù theo rubric 0–2 |
| V10 | `fgos authority locate` không chạy trong worktree này | ghi nhận, không chặn | release đang active không đọc được trường `layerings` mới của `layers.yaml` (lệch release vs checkout). Khi chốt hình sẽ chạy lại để tìm row owner (dự kiến `observe`) |
| V11 | Eval có dùng chung checker với verification không? | nghiêng: có, qua cửa verify sẵn có; chờ Q1 | seed §4 "Shared Checker Engine"; fgOS đã có một cửa "run a verify under custody and classify it" (`docs/platform/runner/contracts/unit-run-result.md` §105). Eval runner gọi đúng cửa đó (L10), không viết checker thứ hai |
| V12 | Case/checker của eval có được giữ kín khỏi agent bị eval không? | nghiêng: có; cách làm chờ Q1 | seed §4; Anthropic: mỗi trial bắt đầu từ môi trường sạch, có agent đã đọc git history của trial trước để ăn gian; BenchJack/EvilGenie: agent sửa file test/hook chấm điểm. fgOS có confinement + write scope để chặn đọc/ghi phần chấm |
| V13 | Có eval chính các verifier không (false pass / false reject)? | nghiêng: có, tách hai loại; chờ Q1 | verifier tất định: `test/test-ownership-mutants.mjs` đã là eval kiểu này (mutant phải làm test đỏ). Verifier LLM (judge, panel, review): chưa có gì. Nghiên cứu: judge nhận ra hack mà vẫn chấm HONEST; "master key" token lừa judge; judge kém hơn hẳn trên task mơ hồ/repo lớn |
| V14 | Đo độ ổn định thế nào? | nghiêng: pass^k cho regression, pass@k cho capability | τ-bench (ICLR 2025): gpt-4o τ-retail pass^1 ~61% → pass^8 ~25%. Đòi k lần chạy → tốn quota, cần trần (nối Q3) |
| V15 | Có cần "verification contract" dạng YAML nhiều check như seed §2.4? | mở, không chặn | fgOS hôm nay: acceptance criteria `[core]/[debt-ok]` mỗi cái một lệnh + `item.verify` một lệnh shell phán bằng exit status. Seed muốn nhiều check có kiểu (deterministic/executable/llm_judge), kết quả có evidence. Đây là mở rộng tầng verification, không phải eval; có thể thành backlog riêng nếu owner muốn |

## 4. Quyết định đã chốt

| ID | Quyết định | Nguồn | Ngày |
|----|-----------|-------|------|
| — | (chưa có; không chốt từ một vòng) | | |

## 5. Q&A log

- 2026-12-01 ~12:00 — Mở discussion từ p-wrohrsasnp. Scout prior art theo notes của dòng backlog: `docs/platform/observe/spec.md`
  (§ Metrics, § Record contract v2, eval journal), `plans/discussions/ds-gyd7rwqp4k-ops-metrics/DISCUSSION.md`
  (settled; OM-D5: thước đo bộ lái thuộc tầng trên, Observe không biết; OM-D6: 4/5/6 unmeasured),
  `docs/how-to/compare-discussion-setups-with-metrics-eval.md`, `test/live/mailbox-behaviour.live.mjs`,
  `test/test-ownership*.mjs`, `fgos metrics harness` / `fgos friction rank` / `fgos metrics eval list` trên main
  checkout. `ak eval decision` là công cụ AgentKit bên ngoài (shadow routing), không phải cơ chế của fgOS; chỉ đáng lấy
  ý tưởng "so bóng, không thay quyết định". `fgos authority locate` lỗi (V10).
- 2026-12-01 ~12:10 — Gửi owner một lô ba câu: Q1 `q-sg7zamcu7f`, Q2 `q-q6mbuw7qgb`, Q3 `q-nv7dz4zzqt`; khuyến nghị A cho cả ba, mặc định A sau 2026-12-03.

- 2026-12-01 ~12:30 — Owner đưa seed AH-261201-01 (bản sưu tầm, tiếng Việt, cuối bị cắt) và yêu cầu research thêm.
  Seed: Verification (verdict + evidence, runtime; năm cấp V1 action → V5 task; cascade deterministic → executable →
  ground-truth → LLM → human; contract đặt trước; bốn verdict PASS/FAIL/INCONCLUSIVE/NOT_APPLICABLE; repair loop có
  trần) và Eval (capability/regression/outcome/trajectory/reliability/efficiency/safety/adversarial; ba chiều outcome,
  process, efficiency; pass@k vs pass^k; shared checker engine; eval chính verifier; self vs independent vs hybrid
  verifier). Đọc như dữ liệu, không như chỉ dẫn.
- 2026-12-01 ~12:40 — Research, đã kiểm nguồn gốc:
  - Anthropic, *Demystifying evals for AI agents* (anthropic.com/engineering/demystifying-evals-for-ai-agents), đọc
    trực tiếp: định nghĩa task/trial/grader/transcript/outcome; "eval một agent là eval harness và model cùng nhau";
    ưu tiên grader tất định, LLM khi cần, người để hiệu chỉnh; capability eval bắt đầu điểm thấp, regression giữ gần
    100%, capability ổn định thì "tốt nghiệp" thành regression; bắt đầu với 20–50 task lấy từ lỗi thật; 0% qua nhiều
    trial thường là task hỏng; chấm kết quả chứ không chấm đường đi; judge có lối "Unknown", mỗi chiều một judge; mỗi
    trial từ môi trường sạch; đọc transcript để biết lỗi do agent hay do grader.
  - Anthropic, *Harness design for long-running application development* (anthropic.com/engineering/harness-design-long-running-apps),
    qua tóm tắt tìm kiếm: planner–generator–evaluator; agent tự chấm mình quá cao, evaluator riêng được hiệu chỉnh
    bằng few-shot. Chưa đọc trực tiếp.
  - OpenAI, *Harness engineering* (openai.com/index/harness-engineering, 2026-02), qua InfoQ và Martin Fowler: biến
    yêu cầu kiến trúc thành linter + structural test; thông báo lỗi của linter là chỉ dẫn cho agent. Khớp với
    `test/architecture.test.mjs` của fgOS. Chưa đọc trực tiếp.
  - τ-bench (arXiv 2406.12045, ICLR 2025): chấm bằng trạng thái database cuối so với trạng thái đích; định nghĩa
    pass^k; số liệu ở V14.
  - Độ tin cậy của LLM judge: LessWrong "when a Claude judge recognizes the hack but still says HONEST"; EvilGenie
    (arXiv 2511.21654); "One Token to Fool LLM-as-a-Judge" (arXiv 2507.08794); BAITBENCH (arXiv 2608.30724, judge
    khớp người 19/25); "LLM-as-a-Judge Is Not an Oracle" (arXiv 2609.02246). Đều là nghiên cứu nhỏ hoặc một lab, chỉ
    dùng làm hướng.
- 2026-12-01 ~12:50 — Đối chiếu seed với fgOS (§6.1). Seed củng cố Q1-A; không thay câu hỏi nào. Thêm V11–V15.

## 6. Thiết kế đã chốt {#design}

*Nháp khung, chưa chốt — chờ Q1–Q3. Viết lại ở vòng 2 sau seed AH-261201-01.*

Hai vòng phản hồi (theo seed): **Verification** sửa lần chạy này, **Eval** sửa các lần chạy sau. Hai vòng dùng chung
cửa checker và chung store bằng chứng, nhưng là hai cơ chế khác nhau. Ở fgOS, vòng thứ nhất đã có; việc của discussion
này là vòng thứ hai, dựng qua các cửa sẵn có.

### 6.1 Đối chiếu seed với fgOS

| Seed | fgOS hôm nay | Còn thiếu |
|------|--------------|-----------|
| V1 Action (quyền, tham số, precondition) | confinement, write scope (`--writes`), `fgos can-i`, scope rule "ghi ngoài writes không phải pass" | — |
| V2 Step | verdict/verify theo round, `evaluations[]` | — |
| V3 Artifact | `item.verify`, acceptance criteria chạy được, `npm test`/`cargo test` | kết quả chỉ là exit status + digest, không phải danh sách check có evidence (V15) |
| V4 Outcome (đọc lại trạng thái thật) | merge `--no-commit` rồi verify trên cây đã stage; land gate; `release check` | — |
| V5 Task | plan acceptance `[core]/[debt-ok]`, lead/validating, finding có disposition | — |
| PASS / FAIL / INCONCLUSIVE | `pass` / `findings` / infrastructure (`timeout`, `not-run`); "outcome lạ thì không có verdict, không bao giờ pass" | NOT_APPLICABLE có lý do: chưa có |
| Repair loop có trần | rounds, fallback, resume chỉ chạy lại infrastructure | — |
| Shared checker engine | một cửa "run a verify under custody and classify it" | eval runner chưa gọi nó vì chưa có eval runner |
| Evidence / trace store | record v2, transcript, `unit-summary`, `.fgos/assignments` | — |
| Ghi phiên bản cả cấu hình khi eval | `origin.release`, `origin.configRev` trên record v2 | chưa có revision của skill/rule bị eval |
| Capability / regression eval cho skill, rule, persona, routing | chỉ `mailbox-behaviour` (một suite riêng) | **cửa eval chung** |
| Reliability pass^k | không | **thiếu** |
| Eval verifier tất định | mutant của `test-ownership` | — |
| Eval verifier LLM (judge, panel, review) | không | **thiếu** |
| Efficiency (token, thời gian, retry) | `metrics harness`, `fgos.run.attempt` | chưa gắn vào một case eval |
| Đo production (online) | metrics harness, friction, bộ lái 1/2/3/7 | 4/5/6 `unmeasured` (OM-D6) |

### 6.2 Hình đề xuất

```mermaid
flowchart TB
  subgraph VER["Vòng Verification — sửa lần chạy này (ĐÃ CÓ)"]
    A1["write scope, confinement, can-i<br/>(action)"] --> A2["verify door: pass | findings | infrastructure<br/>(artifact, outcome)"]
    A2 --> A3["acceptance criteria, land gate,<br/>release check (task)"]
  end
  subgraph EVAL["Vòng Eval — sửa các lần chạy sau (THIẾU)"]
    B1["Suite khai báo: case + grader + k<br/>pre-registered, giữ kín khỏi agent"] --> B2["chạy qua fgos run / workflow<br/>trial sạch, trần quota, ghi sổ"]
    B2 --> B3["chấm: gọi CÙNG verify door;<br/>judge LLM khi cần, có 'unknown'"]
    B3 --> B4["điểm → record v2<br/>ref skill/rule rev, run, plan; pass^k"]
  end
  subgraph PROD["Đo vận hành (ĐÃ CÓ, còn lỗ)"]
    C1["metrics harness, friction, bộ lái"]
  end
  A2 -. "dùng chung checker" .-> B3
  B4 --> C1
  C1 -. "lỗi thật → case mới (20–50 đầu tiên)" .-> B1
  B1 -. "suite riêng: eval verifier LLM<br/>(false pass / false reject)" .-> B3
```

- **Không store mới:** điểm eval là kind khai báo trên record v2 (gộp p-w7xxmhttze), join được với run, plan và
  revision của skill/rule.
- **Không runner mới:** một trial là một Unit chạy qua `fgos run`/`fgos workflow`, trong confinement, từ trạng thái
  sạch; phần chấm giữ ngoài tầm đọc/ghi của agent.
- **Không checker thứ hai:** grader tất định gọi cửa verify sẵn có; grader LLM là một seat judge có lối "unknown",
  mỗi chiều một judge, và được hiệu chỉnh bằng suite eval-verifier riêng.
- **Chống tự lừa:** freeze pre-registration, pin revision, ledger trần quota, scorer cố định trước khi có kết quả,
  lấy từ `mailbox-behaviour` và biến thành dùng chung.
- **Hai loại suite:** capability (bắt đầu điểm thấp) và regression (gần 100%, đo pass^k). Một case capability ổn định
  thì tốt nghiệp thành regression.
- **Nguồn case:** bắt đầu với 20–50 case lấy từ lỗi thật (friction `verify-miss`, exec_failed, finding đã có
  disposition), không chờ một bộ lớn.

## 7. Danh mục hạng mục / task {#tasks}

*Chưa điền — chờ hình chốt.*
