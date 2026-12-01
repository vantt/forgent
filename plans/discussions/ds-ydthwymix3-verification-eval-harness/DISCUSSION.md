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

Vòng 1 (2026-12-01). Đã scout prior art (§5 mục 1). Kết luận chính: fgOS **đã có** hai trong ba tầng — kiểm chứng
code tất định (`npm test`, `cargo test`, nguyên tắc 8, manifest sở hữu test + mutant) và đo vận hành thật (record v2,
`fgos metrics harness`, friction, thước đo bộ lái 1/2/3/7). Tầng **thiếu** là eval hành vi của agent dưới chỉ dẫn
fgOS (skill, rule, persona, routing): sửa một skill hay rule hôm nay ship mà không có bằng chứng nó làm agent tốt hơn
hay tệ đi. Chỉ có hai mảnh rời làm việc này: bộ live `mailbox-behaviour` (pre-registered, có ledger quota) và eval
journal `observe.eval.v1` (rubric discussion-quality, blind judge) — journal gần như trống (4 dòng, 2026-10).

Đề xuất khung (chưa chốt, §6): ba tầng, mỗi tầng một cửa; phần mới chỉ là tầng giữa, dựng **qua** cửa sẵn có
(`fgos run` để chạy, record v2 để ghi điểm, máy pre-registration của mailbox-behaviour để chống tự lừa).

Mở, đã hỏi owner (một lô, mặc định A cả ba nếu chưa trả lời trước 2026-12-03): **Q1** `q-sg7zamcu7f` phạm vi/thứ tự tầng, **Q2** `q-q6mbuw7qgb` khách hàng của cửa eval (chỉ fgOS hay project dùng
fgOS), **Q3** `q-nv7dz4zzqt` độ cứng của cổng (báo cáo hay chặn). Trong lúc chờ: không có phần nào tiến
được mà không phụ thuộc Q1, nên vòng này dừng ở đây.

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

## 6. Thiết kế đã chốt {#design}

*Nháp khung, chưa chốt — chờ Q1–Q3.*

Ba tầng, mỗi tầng một cửa đã có hoặc một cửa mới duy nhất:

```mermaid
flowchart TB
  subgraph T1["Tầng 1 — Code tất định (đã có)"]
    A1["npm test / cargo test<br/>một proof mỗi hành vi"] --> A2["test-ownership + mutant<br/>đo độ mạnh proof"]
  end
  subgraph T2["Tầng 2 — Eval hành vi agent (THIẾU)"]
    B1["Scenario + scorer pre-registered<br/>(tổng quát hoá máy mailbox-behaviour)"] --> B2["chạy qua fgos run / workflow<br/>trần quota, ghi sổ"]
    B2 --> B3["điểm → record v2<br/>(kind eval, ref skill/rule/run)"]
  end
  subgraph T3["Tầng 3 — Đo vận hành thật (đã có, còn lỗ)"]
    C1["record v2 + metrics query<br/>harness / friction / bộ lái"]
  end
  B3 --> C1
  C1 -. "regression thật → scenario mới" .-> B1
```

- Tầng 2 không dựng store riêng: điểm eval là một kind khai báo trên record v2 (gộp luôn p-w7xxmhttze), nên join được
  với run, plan, skill revision bằng `fgos metrics query`.
- Tầng 2 không dựng runner riêng: một scenario là một Unit chạy qua `fgos run`/`fgos workflow`; máy chống tự lừa
  (freeze preregistration, pin revision, ledger trần quota, scorer tất định trước khi có kết quả) lấy từ
  mailbox-behaviour, biến thành dùng chung thay vì mỗi suite tự viết.
- Vòng khép: regression thấy ở tầng 3 (friction `verify-miss`, exec_failed tăng sau khi đổi skill) sinh scenario mới
  ở tầng 2.

## 7. Danh mục hạng mục / task {#tasks}

*Chưa điền — chờ hình chốt.*
