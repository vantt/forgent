---
id: ds-k5lg2ryalf
title: "Discovery: Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class"
status: open
source:
  - p-grjglnhv4p
created: 2026-12-24
case: wf-run-1798101415079-5fbc934c
---

# Discovery: Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-24): chủ nêu hướng. Quá trình làm nên dùng TDD; không muốn quay lại việc phải ghi bằng chứng. Ba hướng
của Q1 không khớp ý này nên q-tulp7s3qpi được huỷ. Đề xuất đang chờ chủ xác nhận trong chat: giữ TDD làm cách làm, bỏ
phần bắt chép dòng đỏ và dòng xanh, không thêm cổng hay bước soát.

## 2. Mục tiêu & đề bài

Một lệnh kiểm (verify) chưa từng báo đỏ thì chưa chứng minh được gì: nó có thể báo xanh dù phần việc chưa làm. Việc này
muốn máy chặn điều đó: kế hoạch chưa được `ready`, hoặc phase chưa được bắt đầu, khi lệnh kiểm chưa được chạy và báo đỏ
trên mã gốc. Việc cũng cho phép kết thúc khác: chủ ghi nhận phần đang có đã đủ, rồi đóng kèm bằng chứng.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Bằng chứng |
|---|---|---|
| `verify-miss` có phải là "kiểm xanh giả" không? | Rõ: không | 248 bản ghi không trùng (kể cả bản đã xử lý) trong `.fgos/observe` đều có nội dung là kiểm báo đỏ hoặc không chạy xong sau khi làm (phần lớn `goal-check failed ...`). Bước "phải đỏ trước" không giảm được loại này |
| `verify-miss` còn đứng đầu không? | Rõ: không | `fgos friction rank`: 31 bản ghi chưa xử lý, dưới bốn lớp khác và bằng một lớp nữa. Bản ghi cuối 2026-09-07 |
| Còn gì ghi `verify-miss` không? | Rõ: không thấy trong mã | Tìm `verify-miss` trong `packages apps domains core bin scripts`: chỉ còn test, ví dụ và tài liệu. Vì vậy tiêu chí "đọc lại số sau một tuần" không đo được gì |
| Kiểm xanh giả có thật không? | Rõ: có, từng xảy ra | `plans/261218-1217-iron-law-refusal-from-facts/reports/evidence-261218-1530-implement-quality-failures.md`: F3, 5 ca lệnh kiểm trỏ sai đích hoặc chạy 0 test; F7, 3 test yếu, chỉ review mới bắt được (21 báo cáo, 11 đến 18/12) |
| Đã làm gì với nó? | Rõ | `40986dbf2c` (2026-12-18 18:59) đưa vào `core/skills/_shared/coding-worker-contract.md` và skill implement: test phải đỏ trước, ghi dòng đỏ và dòng xanh; chạy 0 test hoặc sai đích là đỏ |
| Sau 18/12 còn lọt không? | Chưa thấy ca lọt | Tìm theo từ khoá trong 199 báo cáo có ngày từ 18/12: các ca tìm thấy được bắt lúc soát kế hoạch hoặc review, ví dụ `plans/261223-0841-fast-p-4p463ojp5j/dispositions.md:14,22`. Tìm theo từ khoá nên có thể sót |
| Agent có làm theo luật mới không? | Chưa rõ | Đếm theo từ khoá: 20 trên 73 lượt chạy có ghi mã từ 18/12 cho thấy dòng đỏ. Số này thô: đọc 6 lượt không thấy thì 2 lượt không có kết quả, 1 bị chặn, 1 chỉ sửa chú thích, 1 chỉ sửa test; chỉ 1 lượt đổi hành vi |
| Người review có được dặn tìm dòng đỏ không? | Rõ: không | `domains/coding/task-specs/review-item.md` không nhắc tới |
| Q1: ai soát TDD? | Thay bằng Q2 (q-tulp7s3qpi đã huỷ) | Chủ, vòng 3 |
| Q2: bỏ phần bắt chép dòng đỏ, dòng xanh, giữ bước TDD? | Tạm, chờ chủ xác nhận trong chat | Phần chép nằm ở `core/skills/_shared/coding-worker-contract.md:98-99`, `domains/coding/skills/fgos-coding-implement/SKILL.md:130`, `references/return-mechanics.md:36-37`, `references/implement-and-collaboration.md:42-43` |

## 4. Quyết định đã chốt

Chưa có quyết định mới. Quyết định trước có liên quan: chủ chọn A ở q-wb6tznw64v (2026-12-18) khi hỏi về cổng land. Ở đó
"đỏ trước, xanh sau" vẫn là luật của skill implement; phương án B, chạy lại test trên mã gốc rồi ghi bằng chứng, không
được chọn. Phạm vi câu trả lời đó là cổng land, nên không tự động đóng việc này.

## 5. Q&A log

### Vòng 0, 2026-12-24: discovery

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Existing cover is partial and is not a gate. The plan check's rules read no phase verify command, the validating skill is told not to re-design it, and a writing slice only has to carry a verify string. Failing-test-first is written practice for the implementer, and a bug-reproduction criterion is shown before and after. No code found by name search runs a verify on the base.

**Open: the missing point**

> What must be shown red, when, and for which phases. At `ready` the phase's tests are not written yet, so a base run is either red only because the target is missing or selects nothing; a move or refactor has no failing test by the repository's own practice. So the row's 'cannot go ready, or a phase cannot start' needs a choice. (A, recommended) The check sits at slice or phase start in the run harness, not at ready admission: the new or extended test is run on the base code and must fail for the named reason, and behaviour-preserving, docs-only and similar phases declare an exemption; cost: a new harness step and a way to run new tests against old code. (B) The check sits at `ready` and requires every verify command to exit non-zero on the base; cost: cheap, but a missing target passes it, so it does not catch a vacuous pass, and move phases are refused. (C) No gate: the owner records that failing-test-first practice and the bug-reproduction criterion are enough and closes the row; cost: nothing mechanical enforces it.

**Evidence**

> domains/coding/rust/src/plan/rules.rs:582 - a search of this file for 'verify' and 'base' found the verify.regenerate read and the plan's base-sha rules, and no rule that reads or runs a phase's verify command
> core/skills/_shared/plan-contract.md:199-204 - a phase file states a verify command and pass condition (its own tests plus the affected-test command); nothing asks for it to be red first
> domains/coding/skills/fgos-coding-validating/SKILL.md:22-23 - the validator does not plan or re-design the implementation's verify
> packages/workflow/rust/src/propose/mod.rs:1299-1300 - a writing slice is refused only when it has no verify string (slice-verify-missing)
> domains/coding/skills/fgos-coding-implement/references/implement-and-collaboration.md:41-43 - failing test first: see it fail before the change; prose practice for the implementer
> domains/coding/skills/fgos-coding-implement/references/implement-and-collaboration.md:45-47 - a move or refactor that changes no behaviour has no failing test
> domains/coding/task-specs/implement-item.md:18-19 - an acceptance criterion that reproduces a failure is run before and after
> domains/coding/skills/fgos-coding-implement/SKILL.md:117-118 - a missing target or a run of 0 tests is to be treated as red, so a bare non-zero exit on the base proves little
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:721 - Q19 records the red-check as work to do, before `executing`
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:761-763 - the origin case is a verify that exited 0 although its check had failed, proven in both directions before use
> apps/fgos/src/wiring/backlog_host.rs:272 - the one door that asks a pack's plan check already exists, if the choice is a check at `ready`

### Vòng 1, 2026-12-24: shaper soát tiền đề

Kết quả soát nằm ở §3. Ba hướng cho Q1:

- **A (khuyến nghị): đóng việc, không thêm gì.** Luật đã có từ 18/12 và chưa thấy ca nào lọt từ đó. Mất: không có máy bắt buộc.
- **B: thêm một dòng cho người review.** Thay đổi hành vi mà báo cáo thiếu dòng đỏ thì thành một finding. Rẻ, nhưng vẫn
  dựa vào người đọc.
- **C: bước kiểm tự động khi bắt đầu phase.** Chạy test mới trên mã gốc, phải đỏ đúng lý do. Đây là hướng discovery khuyến nghị
  (A của vòng 0), và cùng loại với phương án B mà chủ không chọn ở q-wb6tznw64v. Phải có ngoại lệ cho refactor và tài liệu.

Shaper đổi khuyến nghị của discovery vì discovery chưa xét bản chất các bản ghi `verify-miss` và câu trả lời ngày 18/12.

### Vòng 2, 2026-12-24: chủ hỏi "cơ chế này là TDD sao lại bỏ"

Trả lời: không bỏ TDD. Luật "test phải đỏ trước" giữ nguyên ở cả ba hướng; Q1 chỉ hỏi có thêm người hoặc máy soát luật đó
không. Câu hỏi cho thấy chủ coi trọng TDD, còn hiện không ai được dặn soát nó và chưa đo chắc được mức làm theo, nên shaper
nghiêng sang B. Chủ chưa chọn; q-tulp7s3qpi vẫn mở.

### Vòng 3, 2026-12-24: chủ trả lời Q1 bằng lời

Chủ: "khoan hồi trước nó có vụ phải ghi bằng chứng thì khó chịu vô cùng. anh không muốn vậy mà quá trình làm nên dùng tdd".

Shaper rút khuyến nghị B, vì B buộc agent nộp bằng chứng. Tìm thêm: luật ngày 18/12 bỏ file bằng chứng riêng nhưng vẫn bắt
chép dòng đỏ và dòng xanh vào báo cáo. Đề xuất Q2: giữ bước TDD, bỏ phần bắt chép.

## Hand-off

**Outcome (the item as written)**

> Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class
> 
> 
> # Why
> 
> Left open by discussion ds-5i3t6na4ym (round 11, Q19, reconciled 2026-12-18). The friction class verify-miss still counts 31 records on 27 refs since 2026-08-04 (fgos friction rank). fgos coding test run --base already selects the affected tests from the diff, but nothing found on main checks that a plan's verify command runs and fails before the code is written, which is the check the discussion named (a verify that has never been red is not a verify; a vacuous pass is the failure it caught in round 8).
> 
> # Done when
> 
> A plan cannot go ready, or a phase cannot start, while its verify command has not been shown to run and to fail on the base; or the owner records that the existing plan-lint and validator already cover this and the row closes with that evidence. The verify-miss count is read again after the check has run for a week.
> 
> # Notes
> 
> Check first whether plan-lint, the validating skill or the plan contract already carry this; the discussion predates them. Near plan-contract rows p-swtkbr2abm and p-kf4qq3kn5x: the ready admission check may be the one place for it, so read their plans before designing a second door.

**Open point**

> What must be shown red, when, and for which phases. At `ready` the phase's tests are not written yet, so a base run is either red only because the target is missing or selects nothing; a move or refactor has no failing test by the repository's own practice. So the row's 'cannot go ready, or a phase cannot start' needs a choice. (A, recommended) The check sits at slice or phase start in the run harness, not at ready admission: the new or extended test is run on the base code and must fail for the named reason, and behaviour-preserving, docs-only and similar phases declare an exemption; cost: a new harness step and a way to run new tests against old code. (B) The check sits at `ready` and requires every verify command to exit non-zero on the base; cost: cheap, but a missing target passes it, so it does not catch a vacuous pass, and move phases are refused. (C) No gate: the owner records that failing-test-first practice and the bug-reproduction criterion are enough and closes the row; cost: nothing mechanical enforces it.

Source: p-grjglnhv4p
