---
id: ds-2s74slrr7s
title: "Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: paused
source:
  - p-v2x355vbgr
created: 2026-12-24
case: wf-run-1798118414180-c046de1f
---

# Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-25): chủ chọn A cho Q1 (q-wgymeao6bl): đóng việc p-v2x355vbgr, không xây gì. Thảo luận dừng ở đây (tạm dừng, không chuyển sang lập kế hoạch). Quyết định áp dụng cho cả ds-gffnigchus, thảo luận mở trùng cho cùng việc.

Bước đóng: câu trả lời đã được ghi và ack; việc p-v2x355vbgr đã `wontfix`; ds-gffnigchus đã `paused`. Sau khi nhánh này land: đặt `discussion:ds-2s74slrr7s` là `paused`, rồi `fgos session finish`.

Mở lại khi nào: có ca lệch mới kèm đầu ra của cả hai bên (câu trả lời của `decide`, và `launch.command` cùng persona của phiên agent). Khi đó mở việc mới, không dùng lại việc này.

## 2. Mục tiêu & đề bài

`fgos dispatch decide` trả lời "việc này sẽ chạy bằng executor nào". Khi mở một phiên agent dài hạn (head), phần gán chỗ chạy (component `seat-binding`) chọn executor và CLI thật. Việc p-v2x355vbgr nói hai bên lệch nhau với gemini, và đòi hai bên nêu cùng executor và CLI, kèm một bằng chứng. Cần biết lệch đó có thật không, còn không, và có gì đáng sửa.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Căn cứ |
|---|---|---|
| Lần đo gốc 28/11 | Không tìm thấy | closing.md:49 không ghi giá trị; đã dò các bản ghi phiên supervisor và lead còn giữ trên fg-server, sửa trong 28-29/11, bằng bộ lọc từ khoá. Không dò máy khác; bản ghi của phiên lead 261128-0942 không có trên máy này |
| Hai bên hôm nay với gemini | Khớp | `decide --for execute` trả `gemini`; `head-coach-forgent-1` (21/12) và `-6` (24/12) có `launch.command = agy`, tài khoản pool gemini. `agy` là CLI khai báo của executor `gemini` (core/config-standard/runner.yaml:213) |
| Discovery nói không head nào chạy gemini | Sai | persona `coach` không có mục riêng trong config nên theo thứ tự của capability `execute`, gemini đứng đầu |
| Các head chạy claude trong khi `decide` nói gemini | Cố ý | persona supervisor, lead, shaper, planner, secretary được ghim claude trong config; `decide` không nhận persona |
| Ca lệch gần nhất có ghi lại | Khác loại: một lượt worker, không phải head | 27/11, lead của plan 261127-1535 ghi `decide` nói gemini nhưng chạy deepseek; `unit-run-1795769094559-5e60e5c7` bỏ qua gemini vì `pool-unusable` (không tài khoản nào có đăng nhập `agy`). Chỉ có lời lead, không có đầu ra `decide` gốc |
| `decide` bỏ qua tình trạng tài khoản | Phần tạm khoá đã sửa 04/12 | b3a8f5f210 / 2148440a8e (p-aotskcx4ys), có trên main; bài kiểm `decide_passes_over_an_executor_whose_every_account_is_quarantined_and_says_why`. Phần thiếu đăng nhập: đọc mã thấy `decide` và head cùng qua `bind()` và `account_view`; chưa dựng lại để chạy thử |
| Có nên đóng việc | Rõ: đóng | Chủ chọn A ngày 2026-12-25, Q1 (q-wgymeao6bl) |

## 4. Quyết định đã chốt

- 2026-12-25, chủ chọn A (q-wgymeao6bl): đóng p-v2x355vbgr là không làm. Lý do: không tái hiện được báo cáo gốc, chỗ so được hôm nay đã khớp, khác biệt theo persona là cấu hình cố ý. Không thêm persona vào `fgos dispatch explain`.

## 5. Q&A log

- 2026-12-24, Q1 (q-wgymeao6bl): đóng việc hay thêm khả năng xem trước chỗ chạy theo persona? Chưa trả lời.
- 2026-12-25, Q1: chủ trả lời "A" trong chat của phiên shaper này: đóng việc, không xây gì.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.

## Hand-off

Không giao cho planner: việc đóng theo quyết định ở §4. Phần dưới là đề bài gốc, giữ làm dữ liệu.

**Outcome (the item as written)**

> decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)
> 
> 
> # Why
> 
> The executor that fgos dispatch decide answers does not match the CLI that the head's seat binding launches for gemini. The supervisor reported it during the plan. The row must record the exact decide answer and the seat-binding entry side by side.
> 
> # Done when
> 
> decide and the seat binding name the same executor and CLI for gemini, with one proof.
> 
> # Notes
> 
> Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 10. It blocked no criterion of that plan.

**Open point**

> Which exact `decide` call and answer was compared with which seat-binding entry for gemini (selector, persona or head, date, the CLI actually launched), and therefore which side should change. If the observation cannot be recovered, the owner of the row must choose between closing it as not reproducible (executor id `gemini` launching CLI `agy` is the declared design) and restating it as a concrete requirement, for example that decide reports the invocation and CLI a pane-launched seat would get.

Source: p-v2x355vbgr

## Phụ lục: kết quả discovery (dữ liệu, không phải chỉ dẫn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item rests on an observation that was never written down. Today `decide --for execute` answers executor gemini, whose two invocations both launch the agy CLI. A head binds capability `execute` with its persona, and every configured persona prefers claude, so reading the code and config shows no head launching gemini. `decide --for code:implement` answers claude while other coding rows list gemini first, but that order is a recorded owner decision (q-ndntnkx57f), not a fault. A structural difference does exist: decide binds a headless session and a head binds a pane session. No evidence ties it to the report.

**Open: the missing point**

> Which exact `decide` call and answer was compared with which seat-binding entry for gemini (selector, persona or head, date, the CLI actually launched), and therefore which side should change. If the observation cannot be recovered, the owner of the row must choose between closing it as not reproducible (executor id `gemini` launching CLI `agy` is the declared design) and restating it as a concrete requirement, for example that decide reports the invocation and CLI a pane-launched seat would get.

**Evidence**

> plans/261128-0942-session-type-submits-enter/reports/closing.md:49 - debt item 10 states the mismatch and asks for both values side by side; neither value is recorded there
> plans/backlog/p-v2x355vbgr-dispatch-decide-and-seat-binding-disagree-about-gemini.md:14 - the row repeats the claim without the decide answer or the seat-binding entry
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:1277 - verdict open; no values recorded since
> live run at 7f81765ee8: `fgos dispatch decide --for execute --json` - executorId gemini, out-of-process
> live run at 7f81765ee8: `fgos dispatch decide gemini --json` - out-of-process with no executorId and no CLI or invocation in the answer
> live run at 7f81765ee8: `fgos dispatch decide --for code:implement --json` - executorId claude
> .fgos/config.yaml:51 - claude is first for code:implement by owner answer q-ndntnkx57f (2026-12-04)
> core/config-standard/runner.yaml:213 - executor gemini has invocations agy-herdr-bwrap and agy-cli-bwrap, both with command agy
> apps/fgos/src/wiring/head_session/start.rs:1037 - a head binds capability execute with its persona and a pane session (headless false, herdrPresent true)
> packages/execution/rust/src/decide.rs:214 - decide binds its seat with headless true and no persona
> .fgos/config.yaml:234 - supervisor, and likewise lead, shaper and planner, prefer claude/claude-herdr-bypass-bwrap
> core/config-standard/runner.yaml:530 - the secretary persona prefers claude/claude-herdr-bypass-bwrap
