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

Vòng 3 (2026-12-01). Owner dán bản **đầy đủ** của seed AH-261201-01 (thêm §6–§11: eval suite Browser Worker,
eval-driven development và ablation, KPI và hard gate, lộ trình, danh sách đọc, sáu nguyên tắc) và một link chia sẻ
ChatGPT. Link đó không đọc được từ phía này (trang chia sẻ chỉ trả "Check out this chat"); nếu nó có gì ngoài seed thì
cần dán text.

Đọc chung cả seed: vòng **Verification** fgOS đã có gần đủ; vòng **Eval** là chỗ thiếu (giữ nguyên kết luận vòng 2,
§6.1). Phần mới của seed thêm ba điều:
1. **Dashboard KPI phần lớn đã đo được** trên record v2 (§6.3): first-pass success là thước đo bộ lái 7,
   inconclusive rate có trong `metrics harness`, retry có trong `fgos.unit.settled`. Thiếu: pass^k, false pass /
   false reject của verifier, regression rate, "token cho mỗi thành công đã verify". Phần lớn là **định nghĩa ở tầng
   trên** (OM-D5), không phải cơ chế mới.
2. **Hard gate cho lỗi nghiêm trọng**, không gộp mọi thứ thành một điểm → Q3 cũ thiếu lựa chọn này; đã thay bằng
   `q-mwswnxqfrq` (§3 V16).
3. **Ablation**: dùng eval để chứng minh một verifier, panel hay persona có đáng giá hay không thay vì tin cảm tính.
   Đây là lý do mạnh nhất cho mission #1/#2: chọn executor/pattern cho project dùng fgOS dựa trên bằng chứng.

Nguồn mới đã kiểm: OpenAI *Testing Agent Skills Systematically with Evals* (đọc trực tiếp), OpenAI cookbook *Agent
improvement loop* và Anthropic *skill-creator evals* (qua tóm tắt và đọc trang). Cả hai nhà đều đi đúng hình §6.2: case
nhỏ lấy từ lỗi thật, chấm tất định trên trace và file trước, rubric sau, có case âm (skill **không** được kích hoạt), so
sánh có skill với không có skill.

Mở, owner: **Q1** `q-sg7zamcu7f`, **Q2** `q-q6mbuw7qgb`, **Q3** `q-mwswnxqfrq` (thay `q-nv7dz4zzqt`, thêm lựa chọn
hard gate hẹp), mặc định A cả ba sau 2026-12-03. Chưa mint D-ID nào.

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
| V7 | Kết quả eval chặn land/release hay chỉ báo cáo? | chưa rõ → **Q3** `q-mwswnxqfrq` (thay `q-nv7dz4zzqt`) | eval model không tất định và tốn quota; mailbox-behaviour cố ý nằm ngoài `npm test` |
| V8 | Đơn vị bị eval là gì (một skill, một rule, một persona, một cấu hình routing, một pattern)? | chưa rõ, chờ Q1 | |
| V9 | Ai chấm: scorer tất định, LLM judge mù, hay owner? | chưa rõ, chờ Q1 | mailbox dùng scorer tất định pre-registered; discussion dùng judge mù theo rubric 0–2 |
| V10 | `fgos authority locate` không chạy trong worktree này | ghi nhận, không chặn | release đang active không đọc được trường `layerings` mới của `layers.yaml` (lệch release vs checkout). Khi chốt hình sẽ chạy lại để tìm row owner (dự kiến `observe`) |
| V11 | Eval có dùng chung checker với verification không? | nghiêng: có, qua cửa verify sẵn có; chờ Q1 | seed §4 "Shared Checker Engine"; fgOS đã có một cửa "run a verify under custody and classify it" (`docs/platform/runner/contracts/unit-run-result.md` §105). Eval runner gọi đúng cửa đó (L10), không viết checker thứ hai |
| V12 | Case/checker của eval có được giữ kín khỏi agent bị eval không? | nghiêng: có; cách làm chờ Q1 | seed §4; Anthropic: mỗi trial bắt đầu từ môi trường sạch, có agent đã đọc git history của trial trước để ăn gian; BenchJack/EvilGenie: agent sửa file test/hook chấm điểm. fgOS có confinement + write scope để chặn đọc/ghi phần chấm |
| V13 | Có eval chính các verifier không (false pass / false reject)? | nghiêng: có, tách hai loại; chờ Q1 | verifier tất định: `test/test-ownership-mutants.mjs` đã là eval kiểu này (mutant phải làm test đỏ). Verifier LLM (judge, panel, review): chưa có gì. Nghiên cứu: judge nhận ra hack mà vẫn chấm HONEST; "master key" token lừa judge; judge kém hơn hẳn trên task mơ hồ/repo lớn |
| V14 | Đo độ ổn định thế nào? | nghiêng: pass^k cho regression, pass@k cho capability | τ-bench (ICLR 2025): gpt-4o τ-retail pass^1 ~61% → pass^8 ~25%. Đòi k lần chạy → tốn quota, cần trần (nối Q3) |
| V15 | Có cần "verification contract" dạng YAML nhiều check như seed §2.4? | mở, không chặn | fgOS hôm nay: acceptance criteria `[core]/[debt-ok]` mỗi cái một lệnh + `item.verify` một lệnh shell phán bằng exit status. Seed muốn nhiều check có kiểu (deterministic/executable/llm_judge), kết quả có evidence. Đây là mở rộng tầng verification, không phải eval; có thể thành backlog riêng nếu owner muốn |
| V16 | Q3 thiếu lựa chọn hard gate | chưa rõ → **Q3** `q-mwswnxqfrq` (thay `q-nv7dz4zzqt`) | seed §8: lỗi nghiêm trọng là hard gate, không bù trừ bằng điểm. Bản thay đề xuất A = báo cáo + hard gate hẹp: chỉ case gắn nhãn nghiêm trọng VÀ chấm tất định, tụt dưới pass^k đã khai thì thành finding chặn; điểm LLM không bao giờ chặn land. B = chỉ báo cáo; C = cổng ở release check |
| V17 | Eval cho skill có cần case âm và mốc "không có skill" không? | nghiêng: có cả hai | OpenAI eval-skills: mỗi dòng có `should_trigger`, ít nhất một case `false`; 10–20 prompt đủ bắt regression cho một skill. Anthropic skill-creator: so có skill với không có skill, comparator chấm mù, mỗi run một context sạch. fgOS: `fgos-routing` và mô tả skill quyết định skill nào được nạp, nên eval kích hoạt là chỗ đo được |
| V18 | KPI dashboard là cơ chế mới hay định nghĩa trên record v2? | nghiêng: định nghĩa (OM-D5) | §6.3; chỉ pass^k, false pass/reject và regression rate cần nguồn mới, và nguồn đó chính là kind điểm eval |
| V19 | Ablation (so cấu hình) có thuộc phạm vi không? | nghiêng: có, là một cách dùng của cùng cửa eval | seed §7.1; how-to so sánh discussion setup đã làm tay một lần. "Chi phí cho mỗi thành công đã verify" tính bằng token, không bằng tiền (OM-D2) |
| V20 | Engine chung hay bộ riêng mỗi chức năng? | nghiêng: engine chung + contract dữ liệu theo chức năng (§6.4); chờ Q1/Q2 để chốt | khớp Q2-A (cửa sản phẩm ba nguồn). Mở rộng cửa verify từ một lệnh thành danh sách check có kind là việc của tầng verification (nối V15) |
| V21 | Dùng engine ngoài (Inspect, promptfoo, DeepEval, Harbor) làm lõi hay tự dựng? | nghiêng: tự dựng mỏng qua cửa sẵn có, engine ngoài làm checker `command` hoặc adapter nhập (§6.5) | engine ngoài tự chạy agent và tự lưu log → cửa thứ hai và store song song (L10, RUL104) |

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

- 2026-12-01 ~14:20 — Owner dán bản đầy đủ của seed (thêm §6–§11) và link chia sẻ ChatGPT
  (chatgpt.com/share/6b0ed95a-…); link không đọc được, trang chỉ trả câu mời.
- 2026-12-01 ~14:30 — Research thêm, nguồn mới:
  - OpenAI, *Testing Agent Skills Systematically with Evals* (developers.openai.com/blog/eval-skills, 2026-01-22), đọc
    trực tiếp: case = prompt + trace JSONL + file sinh ra + bộ check; check tất định trên trace và filesystem; rubric
    qua một lượt read-only có output schema; cột `should_trigger` với ít nhất một case âm; 10–20 prompt đủ bắt
    regression; "để lỗi thật dẫn độ phủ"; không bàn lặp nhiều lần (nên pass^k là phần fgOS tự thêm).
  - Anthropic, *Improving skill-creator: test, measure, and refine Agent Skills* (claude.com/blog), đọc trang:
    benchmark theo dõi pass rate, thời gian, token; A/B hai bản skill hoặc có skill với không có skill, comparator
    chấm mù; eval mô tả skill để giảm kích hoạt sai; mỗi run một context sạch. Nếu model nền qua eval khi không có
    skill thì skill có thể đã thừa.
  - OpenAI cookbook, *Build an Agent Improvement Loop with Traces, Evals, and Codex* (developers.openai.com/cookbook/examples/agents_sdk/agent_improvement_loop, 2026-05),
    qua tóm tắt: trace thật → phản hồi người và model → eval chạy lại được → xếp hạng thay đổi harness → handoff cho
    Codex. fgOS có sẵn nửa sau: `evolve` (friction → item) và handoff.
- 2026-12-01 ~14:40 — Soạn câu thay Q3 (V16). `fgos questions ask` lỗi hai lần (`ETIMEDOUT`, rồi
  `event-store-read-failed: repository-config-changed-during-read`); store không ghi nhận câu mới. Không thử thêm; gửi
  lại ở vòng sau.

- 2026-12-01 ~15:00 — Owner dán text của link ChatGPT: trùng nội dung seed AH-261201-01 đã đọc ở vòng 3, chỉ thêm
  dòng gợi ý cuối của ChatGPT. Không có dữ liệu mới. Store câu hỏi đọc được lại; gửi câu thay Q3 thành công:
  `q-mwswnxqfrq`, `supersedes` `q-nv7dz4zzqt`.

- 2026-12-01 ~15:20 — Owner hỏi: cách tốt nhất để có một engine verification/eval dùng chung cho fgOS và các hệ
  phát triển bằng fgOS; có thể là một hệ tổng quát "đưa luật là kiểm" hay mỗi chức năng phải tự viết bộ riêng. Trả lời ở
  §6.4: engine chung, luật khai báo dạng dữ liệu theo chức năng, biên dịch luật thành check tất định một lần, judge
  chỉ cho phần còn lại. Thêm V20.

- 2026-12-01 ~15:40 — Owner hỏi có engine có sẵn, nổi tiếng, thông dụng cho việc này không, hay dùng một test
  framework làm engine. Research (§6.5): Inspect AI (inspect.aisi.org.uk), promptfoo (promptfoo.dev, guide evaluate
  coding agents, agent-rubric), DeepEval, Harbor (github.com/harbor-framework/harbor), các bảng so sánh 2026 (mlflow.org,
  futureagi.com, morphllm.com; viết bởi nhà bán nên chỉ dùng để liệt kê). Chưa kiểm trực tiếp: reducer epoch của
  Inspect, cách chấm của Harbor. Thêm V21.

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

### 6.3 KPI của seed trên dữ liệu fgOS

| KPI (seed §8) | Nguồn fgOS hôm nay | Trạng thái |
|---------------|--------------------|-----------|
| Task success rate | thước đo bộ lái 1 (hoàn tất); `metrics harness` `ok` / `total` | có |
| First-pass success | thước đo bộ lái 7 (qua cổng lần đầu) | có |
| pass^k | — | thiếu, cần kind điểm eval có k trial |
| False pass rate | proxy: friction `verify-miss`, block `verify-fail-post-merge` | chỉ proxy; số thật cần suite eval-verifier |
| False reject rate | — | thiếu, cùng suite eval-verifier |
| Inconclusive rate | `metrics harness` `inconclusive` (79/2124) | có |
| Repair success, retry | `fgos.unit.settled` `fgos.attempts`, rounds, fallback | có, chưa có định nghĩa có tên |
| Chi phí cho mỗi thành công đã verify | token của `fgos.run.attempt` ÷ unit có `fgos.unit.verify` = `pass` | đo được, chưa có định nghĩa; token, không tiền (OM-D2) |
| P50/P95 latency | `fgos.duration` | có |
| Policy violation | `policy_refused`, `outOfScope` | có |
| Regression rate | — | thiếu, cần điểm eval theo revision skill/rule |

Ngoài phần "thiếu", các dòng còn lại là **định nghĩa** đặt ở tầng dùng (OM-D5), chạy qua `fgos metrics query`.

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

### 6.4 Engine chung hay mỗi chức năng một bộ? (câu hỏi owner, vòng 5)

**Trả lời ngắn:** engine **chung** cho toàn bộ phần cơ khí; phần **"thế nào là đúng"** khai báo riêng cho từng chức
năng, nhưng khai báo bằng **dữ liệu** (luật, case), không phải viết code mới. Code riêng chỉ cần ở hai chỗ: adapter
đọc trạng thái của một **loại hệ thống** (viết một lần cho mỗi loại, không phải mỗi chức năng), và checker đặc thù
hiếm gặp, viết thành một lệnh trả kết quả theo contract chung.

Giống `npm test`: framework chung, còn assertion thì mỗi chức năng tự viết. Không engine nào tự biết "báo cáo đúng"
hay "cập nhật CRM đúng" là gì; tri thức đó phải đến từ người làm chức năng. Thứ engine bỏ được là mọi phần lặp lại
quanh tri thức đó.

**Sáu phần của engine — phần lớn đã có chủ ở fgOS:**

| Phần | Chung hay riêng | Chủ ở fgOS (đề xuất, chưa `authority locate` được, V10) |
|------|-----------------|------------------------------------------|
| 1. Bộ checker kind cố định, ít loại: `command` (exit + JSON kết quả), `assert` (schema/regex/json-path trên artifact), `trace` (tool được/không được gọi, ghi đúng scope, từ transcript), `state` (đọc lại qua adapter), `judge` (rubric, có `unknown`, mỗi chiều một judge), `human` (qua question store) | chung | Execution: mở rộng cửa "run a verify under custody and classify it" từ một lệnh thành danh sách check |
| 2. Contract khai báo: danh sách check (kind, tham số, `required`, `severity`, `hardGate`) + failure policy (số lần sửa, khi hết thì escalate, thiếu bằng chứng thì inconclusive) | **riêng mỗi chức năng, dạng dữ liệu** | Plan acceptance criteria và `item.verify` hôm nay là bản một-lệnh của nó; nạp ba nguồn như observe kinds (release, `.fgos/` của project) |
| 3. Verdict có bằng chứng: `pass | fail | inconclusive | not-applicable` + expected/observed/evidence/severity/hint | chung | Execution outcome table (đã có pass/findings/infrastructure) |
| 4. Runner hai chế độ: **verify** (một lần chạy, nối repair loop) và **eval** (bộ case × k trial, mỗi trial worktree sạch, confinement, trần quota) | chung | verify: Unit run (đã có); eval: `fgos workflow` chạy case như Unit |
| 5. Kết quả và tổng hợp: mỗi check, mỗi trial là một record; pass^k, false pass/reject, token cho mỗi thành công, so revision | chung | Observe record v2 + định nghĩa ở tầng dùng (OM-D5) |
| 6. Policy: check nào chặn, check nào chỉ báo; agent không được sửa contract của chính nó | chung, giá trị theo chức năng | write scope + freeze pre-registration (máy của mailbox-behaviour) |

**"Chỉ cần đưa luật là nó kiểm" — được tới đâu:**

- Luật viết bằng lời **không nên** đưa thẳng cho một judge LLM kiểm mỗi lần chạy: research ở §5 cho thấy judge bị lừa,
  nhận ra hack mà vẫn cho qua, kém trên việc mơ hồ.
- Cách đúng là **biên dịch luật một lần**, lúc viết contract: luật nào diễn được thành check tất định
  (`assert`/`command`/`trace`/`state`) thì thành check tất định; phần còn lại thành `judge` có rubric. Bước biên dịch
  này agent làm được, người duyệt một lần, rồi freeze. fgOS đã làm đúng việc này bằng tay: nguyên tắc 2 thành
  `test/architecture.test.mjs`, luật plan thành `scripts/plan-contract-check.mjs` (cũng là cách OpenAI làm trong
  *Harness engineering*).
- Judge được dùng thì chính nó phải qua eval-verifier (case biết trước đúng/sai) trước khi được tin.

**Kết quả thực tế cho một chức năng mới:** viết contract (vài chục dòng dữ liệu) + 10–20 case lấy từ lỗi thật; không
viết runner, không viết store, không viết báo cáo. Hệ thống phát triển bằng fgOS (vd Browser Worker) thêm một adapter
`state` cho hệ của nó (đọc lại CRM), một lần.

**Điều không nên làm:** dựng một "ngôn ngữ luật" đủ mạnh để diễn mọi thứ: nó thành một ngôn ngữ lập trình thứ hai. Giữ
kind ít và cố định, lối thoát là `command` (một script bất kỳ trả JSON theo contract verdict).

### 6.5 Dùng engine có sẵn hay tự dựng? (câu hỏi owner, vòng 6)

| Engine | Là gì | Hợp với fgOS ở đâu | Vướng ở đâu |
|--------|-------|-------------------|-------------|
| **Inspect AI** (UK AISI, MIT, Python) | Task = dataset + solver (có thể là agent) + scorer; chạy nhiều epoch; sandbox container; log riêng `inspect view` | Mô hình khái niệm gần nhất với §6.4 (case, trial, scorer, model-graded); chuẩn đánh giá agent của AISI dựa trên nó | Tự chạy agent bằng solver của nó → đi vòng qua `fgos run` (bind, confinement, account, provenance); log riêng → store song song; Python |
| **promptfoo** (MIT, Node, YAML/CLI) | Ma trận test khai báo YAML; assertion `javascript`, `python`, `llm-rubric`, `agent-rubric`; provider Claude Agent SDK/Codex; exit code cho CI; red team | Gần nhất với "đưa luật là kiểm": từ vựng assertion khai báo; Node như phần legacy của fgOS | Agent chạy qua provider của nó, không qua `fgos run`; kết quả trong store riêng; mạnh về prompt/model, yếu hơn về agent dài nhiều bước |
| **DeepEval** (Apache-2.0, Python, kiểu pytest) | 50+ metric dựng sẵn (task completion, tool correctness...), chạy trong pytest | Mẫu "test framework làm engine eval" | Metric phần lớn là LLM judge; Python; dashboard là sản phẩm trả phí riêng |
| **Harbor** (từ nhóm Terminal-Bench, Apache-2.0, Python) | Chạy agent CLI bất kỳ (Claude Code, Codex, OpenHands) trên bộ task trong container, song song trên cloud sandbox | Benchmark executor/provider cho ablation chọn routing | Chưa kiểm cách chấm của nó; chạy agent ngoài `fgos run` |
| **Test framework thường** (`node:test`, `cargo test`, pytest) | Chạy assertion tất định | Đã là chế độ verify của fgOS (`npm test`, `cargo test`); thành checker `command` | Không có k trial/pass^k, trần quota, trial sạch, judge có hiệu chỉnh, so revision. Bằng chứng: `mailbox-behaviour` dựng trên `node:test`/script và phải tự viết preregistration, ledger, pin, scorer |

**Hướng nghiêng (V21):** không lấy engine ngoài làm lõi. Lõi engine của fgOS phần lớn là **keo nối** ba cửa đã có
(cửa verify, `fgos workflow`/`fgos run`, record v2); dựng mỏng quanh chúng rẻ hơn bọc một engine ngoài rồi gỡ phần nó
tự chạy agent và tự lưu log. Lấy từ bên ngoài:
1. **Mô hình và từ vựng**: Task/Sample/Scorer/epoch của Inspect, các kiểu assertion của promptfoo → bộ kind ở §6.4.
2. **Làm checker qua kind `command`**: project nào đã dùng pytest, DeepEval hay promptfoo thì giữ nguyên, gọi nó như
   một check trả JSON verdict; fgOS chỉ chạy, gom và chấm.
3. **Adapter nhập kết quả** (sau này, nếu cần): đọc log Inspect/promptfoo vào record v2 qua cửa ghi.
4. **Harbor/Terminal-Bench** cho ablation executor/provider khi có bước "routing theo bằng chứng" (seed lộ trình bước 8).

Lý do: L10 (một cửa chạy agent là `fgos run`), RUL104 (không store song song), nguyên tắc 3 (công cụ là driver sau
port), nguyên tắc 4 (nền tảng viết Rust), L3 (truth ở JSONL của fgOS). Theo thứ tự ưu tiên sản phẩm, phân tích đã chọn
rõ nên ghi là hướng nghiêng, không hỏi thêm; owner đổi được khi trả lời Q1.

## 7. Danh mục hạng mục / task {#tasks}

*Chưa điền — chờ hình chốt.*
