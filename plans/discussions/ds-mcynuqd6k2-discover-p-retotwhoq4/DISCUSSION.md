---
id: ds-mcynuqd6k2
title: "Discovery: Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule"
status: open
source:
  - p-retotwhoq4
created: 2026-12-25
case: wf-run-1798158467043-1e1906a3
---

# Discovery: Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule

discussion: open

## Hand-off

**Kết quả cần có.** Luật cấm dùng năm từ `event`, `state`, `store`, `signal`, `run` để đặt tên thứ khác được bỏ chính thức, có ghi quyết định. Người đọc bản đồ kiến trúc biết nghĩa đang dùng của từng từ nằm ở tài liệu nào.

**Ràng buộc.** Không sửa nội dung luật L1-L10. Không đổi tên code, thư mục hay thành phần nào. Không chép lại định nghĩa: mỗi từ chỉ có một liên kết tới tài liệu đang giữ nghĩa. Không sửa file trong `history/`. Số quyết định lấy từ `fgos identity mint d-adr`.

**Không làm.** Phép kiểm tên tự động. Bảng thuật ngữ mới. Việc đổi tên case/unit/run (thuộc p-oyp6kke6dh).

**Tiêu chí nghiệm thu.**

1. [core] Mục "Lịch sử quyết định" của `docs/platform/component-authority/spec.md` có một quyết định mới: bỏ luật 9.2 của bản đồ kiến trúc cũ, lý do, và nói rõ nó chỉ thay phần đó của D-ADR0010 (bản đồ kiến trúc v0.2 là bản chuẩn).
2. [core] `docs/platform/architecture-map.md` §2 không còn chỉ liệt kê trống năm từ: mỗi từ dẫn tới nơi giữ nghĩa theo bảng ở §6, và nói rõ đây không phải từ cấm.
3. [core] `docs/decisions/index.md` có hàng cho quyết định mới và `fgos decision-index --check` không báo lệch; mọi liên kết mới dẫn đúng chỗ.

**Điểm còn mở, không chặn.** Câu chữ cuối cùng do planner chọn. Không có điểm nào chặn.

**Nguồn.** p-retotwhoq4, ds-mcynuqd6k2.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã đối chiếu luật cũ với code và tài liệu đang sống. Đề xuất bỏ luật cấm, giữ nghĩa ở nơi đang có. Owner chưa trả lời câu hỏi duyệt Q1 (q-tthegl2ddr) trước hạn 2026-12-25 08:53 UTC, nên mặc định được áp dụng: thảo luận vẫn mở. Đây không phải là duyệt; chưa có quyết định nào được chốt.

Vòng 2 (2026-12-25, owner yêu cầu quét lại code): đề xuất vẫn là bỏ luật cấm, nhưng một căn cứ của vòng 1 sai và đã sửa: từng có một lần nhầm tên thật với từ `event` (§3 dòng 10). Q1 nêu căn cứ cũ, nên được thay bằng Q2, hỏi lại với căn cứ đã sửa. Nếu owner chọn `Approve` ở Q2 thì D1 và D2 có hiệu lực và thảo luận chuyển sang bước lập kế hoạch.

## 2. Mục tiêu & đề bài

Bản đồ kiến trúc cũ (v0.2, 2026-07-16) dành riêng năm từ, mỗi từ một nghĩa, và cấm đặt tên module, biến hay khái niệm khác bằng năm từ đó. Khi bản đồ được rút gọn ngày 2026-12-20, luật này nằm lại trong file lịch sử, không còn hiệu lực rõ ràng nhưng cũng chưa ai bỏ. Cần một hướng dứt khoát: bỏ, hoặc giữ kèm chủ, bảng nghĩa và phép kiểm.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Luật chỉ còn trong file lịch sử, file này ghi "Canonical for: Nothing". Không tìm thấy phép kiểm nào cho nó. | rõ | `docs/platform/system-architecture/history/architecture-map-carriage.md:457`; trích discovery bên dưới |
| 2 | Code đang dùng `state` theo nghĩa "tình trạng của một thứ", trái nghĩa dành riêng ("view dựng lại được từ event log"). Ví dụ `ComposerState`, `PinState`, `DirtState`. | rõ | `packages/agent-protocol/rust/src/terminal/mod.rs:60`; `packages/identity/rust/src/pins.rs:32`; `packages/git/rust/src/worktree.rs:116` |
| 3 | `signal` cũng được dùng cho nghĩa khác: tín hiệu tiến trình của hệ điều hành và dấu hiệu lỗi của nhà cung cấp model. | rõ | `packages/execution/node-addon/src/process.rs:89`; `packages/agent-protocol/rust/src/outcome.rs:30` |
| 4 | 174 kiểu dữ liệu Rust trên main có một trong năm từ trong tên (không tính test và mã bên thứ ba; con số 154 ở vòng 1 là một lần tìm chữ khác). Theo từ, có trùng: `Run` 62, `State` 49, `Store` 34, `Event` 31, `Signal` 7. Đã đọc định nghĩa của 22 tên, chưa đọc hết. | đếm bằng tìm chữ; đọc mẫu | `git grep` trên main, 2026-12-25 |
| 5 | Nghĩa của `event` và `signal` đã có chủ. | rõ | `docs/platform/event-store/spec.md:49` |
| 6 | Nghĩa của `state` đã có ở L1 (log hay state); luật cho `store` (view dựng lại được, một cửa ghi) ở L3, trong đó điều 1 và 4 đã được D-ADR0055 thay. | rõ | `docs/platform/platform-foundations.md:112`, `:164` |
| 7 | Nghĩa của danh từ `run` đã được owner chốt lại ngày 2026-10-24: một ghế chạy một lần. | rõ | D-ADR0073 (bộ từ workflow / case / unit / pattern / run), `docs/platform/workflow/spec.md:843` |
| 8 | CAS-D26 (6) giao phần dữ liệu về `platform-foundations`, không nhắc luật cấm tên. Các dòng 5-7 cho thấy phần nghĩa đã có chỗ, nên không cần chép thêm vào đó. | rõ | `plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md:140` |
| 9 | Nơi ghi quyết định: scope `architecture-map` dẫn tới spec của `component-authority`. | rõ | `docs/platform/governance.md:561` |
| 10 | Đã có một lần nhầm thật: hàng đợi "event queue" của supervision dễ lẫn với Event Store. Owner đồng ý ngày 2026-11-27 đổi thành "attention queue", để "event" giữ một nghĩa. Việc đổi tên là p-bmrmckasdn, chưa làm. | rõ | D4, `plans/discussions/ds-64l3h22msc-gateway-cluster/DISCUSSION.md:117` |
| 11 | `Run` cũng được dùng cho thứ khác một lần chạy của ghế: một job của scheduler, một tiến trình giao thư, ngữ cảnh của một lệnh doctor, một kiểu hàm gọi OS. | rõ | `packages/scheduler/rust/src/ports.rs:19`; `packages/message-bus/rust/service/src/decide.rs:78`; `apps/fgos/src/wiring/doctor/mod.rs:170`; `packages/distribution/rust/src/timer.rs:397` |
| 12 | Quét lại vẫn không thấy phép kiểm hay tài liệu sống nào nhắc luật năm từ. | tìm chữ | `git grep` trên main, 2026-12-25 |

## 4. Quyết định đã chốt

Chưa có. Đề xuất chờ owner duyệt ở Q2 (thay Q1, q-tthegl2ddr); khi được duyệt thì có hiệu lực:

| ID | Đề xuất | Vì sao |
|---|---|---|
| D1 | Bỏ luật cấm đặt tên bằng năm từ. Không thay bằng luật hẹp hơn, không thêm phép kiểm. | §3 dòng 1-4 |
| D2 | Nghĩa của năm từ ở nguyên trong tài liệu đang giữ; bản đồ kiến trúc chỉ dẫn link. | §3 dòng 5-8 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper đối chiếu luật với code và tài liệu, đề xuất bỏ luật, hỏi owner duyệt (Q1).
- 2026-12-25 08:53 UTC: q-tthegl2ddr (Q1) hết hạn, owner chưa trả lời; mặc định áp dụng: "The discussion stays open." Đề xuất và thiết kế không đổi.
- 2026-12-25, vòng 2: owner yêu cầu "quét lại code xem". Shaper quét main, sửa dòng 4, thêm dòng 10-12; đề xuất D1, D2 không đổi.
- 2026-12-25, sau vòng 2: hỏi lại owner bằng Q2 với căn cứ đã sửa, thay Q1.

## 6. Thiết kế đã chốt {#design}

Bản đề xuất, chờ duyệt. Một quyết định mới trong spec của `component-authority` bỏ luật 9.2. Dòng "data/physics view" ở §2 của bản đồ kiến trúc được thay bằng phần dẫn sau:

| Từ | Nơi giữ nghĩa |
|---|---|
| `event`, `signal` | `docs/platform/event-store/spec.md` §1 |
| `state` | L1 trong `docs/platform/platform-foundations.md` |
| `store` | L3 trong `docs/platform/platform-foundations.md`, kèm ghi chú D-ADR0055 |
| `run` | D-ADR0073 trong `docs/platform/workflow/spec.md` |

Bỏ luật chung không đụng tới D4 của ds-64l3h22msc: việc đổi "event queue" thành "attention queue" vẫn giữ. Tên nào gây nhầm thật thì sửa riêng tên đó.

Phương án đã xét và không chọn:

- Giữ luật cho tên thành phần mới, kiểm lúc khai báo: thêm một cơ chế, trong khi lần nhầm duy nhất tìm thấy (§3 dòng 10) là tên một hàng đợi bên trong thành phần, phép kiểm này không bắt được; nó đã được xử lý bằng một quyết định đổi tên riêng.
- Giữ nguyên luật: phải đổi tên hàng loạt hoặc lập danh sách ngoại lệ dài.

## 7. Danh mục hạng mục / task {#tasks}

### Bỏ luật năm từ dành riêng {#task-retire-reserved-words}

- Mục tiêu: ba tiêu chí ở Hand-off. Quyết định: D1, D2. Item: p-retotwhoq4.
- Nơi chạm: `docs/platform/component-authority/spec.md`, `docs/platform/architecture-map.md`, và `docs/decisions/index.md` (thêm hàng rồi chạy `fgos decision-index`). Ước lượng dưới 40 dòng, không có code.
- Lệnh kiểm tra nháp: `fgos decision-index --check`, `fgos coding authority render --check` và kiểm liên kết của các file đã sửa.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The rule exists only in the archived carriage. No live spec or check for it was found, and it cannot simply be revived as written because live component names already use some of the words. No decision found retires or keeps it.

**Open: the missing point**

> Owner direction: retire the ban on using event, state, store, signal and run to name other things, or keep it (possibly narrowed). If kept: which spec owns it, where the glossary of the five meanings lives, and which check enforces it, including how existing names are treated. Suggested starting point for shaping, not decided here: retire the blanket naming ban and keep any still-useful meanings as definitions in their owning specs, since a ban as written collides with existing names. CAS-D26 (6) already sends the data/physics content to platform-foundations, next to L1 and L3, but does not say whether the naming ban goes with it.

**Evidence**

> docs/platform/system-architecture/history/architecture-map-carriage.md:232 - the five words are declared reserved, each with one meaning (table at lines 235-241), and must not name anything else
> docs/platform/system-architecture/history/architecture-map-carriage.md:457 - rule 9.2 forbids naming modules, variables or other concepts with the five words
> docs/platform/system-architecture/history/architecture-map-carriage.md:11 - the carriage is 'Canonical for: Nothing'
> docs/platform/system-architecture/history/architecture-map-carriage.md:459 - the neighbouring map-enforcement rule covers import direction and component rows (lines 459-468), not the reserved words
> plans/261219-2306-component-authority-small-fixes/reports/phase-04-live-facts.md - row 2: no live spec holds the rule; a search of test/, scripts/, .githooks and platform-foundations.md for 'reserved word' / 'từ dành' found nothing
> docs/platform/architecture-map.md:36 - the live map still lists a data/physics view of store, event, state, signal, run, without meanings or a naming rule
> docs/platform/event-store/spec.md:49 - the event versus signal distinction is now live, so only part of the meaning table has an owner
> packages/ - component directories event-store, work-state, run-result and run-supervisor already use the words in names
> plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md:140 - CAS-D26 (6) moves the data/physics content to platform-foundations; (7) retires only the six authority roles

### Item gốc (trích)

**Outcome (the item as written)**

> Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule
> 
> 
> # Why
> 
> Phase 04 of plan 261219-2306 moved the architecture map to history. Its rule 2 reserved five words for one meaning each, but the meaning table lives nowhere live and no check enforces the rule. A naming law needs owner direction on owner, glossary home and enforcement.
> 
> # Done when
> 
> Owner either retires the rule or names its owning spec, the glossary of the five meanings and the check that enforces it; the outcome is written in that spec.
> 
> # Notes
> 
> Source: plans/261219-2306-component-authority-small-fixes/reports/phase-04-live-facts.md row 2. Carriage: docs/platform/system-architecture/history/architecture-map-carriage.md rule 9.2.

**Open point**

> Owner direction: retire the ban on using event, state, store, signal and run to name other things, or keep it (possibly narrowed). If kept: which spec owns it, where the glossary of the five meanings lives, and which check enforces it, including how existing names are treated. Suggested starting point for shaping, not decided here: retire the blanket naming ban and keep any still-useful meanings as definitions in their owning specs, since a ban as written collides with existing names. CAS-D26 (6) already sends the data/physics content to platform-foundations, next to L1 and L3, but does not say whether the naming ban goes with it.

Source: p-retotwhoq4
