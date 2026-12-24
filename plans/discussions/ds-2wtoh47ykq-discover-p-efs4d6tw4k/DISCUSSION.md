---
id: ds-2wtoh47ykq
title: "Discovery: Land a plan-only change without the plan-status check refusing ak-plan's pending status"
status: settled
source:
  - p-efs4d6tw4k
created: 2026-12-24
case: wf-run-1798073884329-945b5e7b
---

# Discovery: Land a plan-only change without the plan-status check refusing ak-plan's pending status

discussion: open

## Hand-off

- **Outcome:** a report on `main` confirms that a plan with `status: pending` is refused before land with the accepted
  values and the fix, and that `fgos land` itself does not judge plan status. Row `p-efs4d6tw4k` closes as done through
  that plan. No code changes.
- **Constraints:** the plan statuses stay `draft`, `ready`, `running`, `done`, `withdrawn`; legacy words are not
  accepted (D2).
- **Non-goals:** accepting or auto-rewriting ak-plan's statuses; editing ak-plan (an outside tool); any code, test or
  contract edit.
- **Acceptance criteria:**
  1. [core] On the then-current `main`, `fgos coding plan check <plan dir>` on a plan with `status: pending` fails,
     listing the accepted statuses and `write "draft"`; after that one word is changed it passes. Owning proof:
     `a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker` in
     `domains/coding/rust/tests/plan_check.rs` passes.
  2. [core] `fgos land` reads no plan status. Owning proof:
     `a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status` in
     `packages/land/rust/tests/land.rs` passes.
  3. [core] A report in the plan directory names the commit tested and both results, and is on `main`.
- **Open points:** none beyond the owner's approval of this hand-off (Q1, in the question store).
- **Source:** `p-efs4d6tw4k`

## 1. Trạng thái hiện tại

Đã kiểm xong, chờ anh duyệt hướng "xác nhận rồi đóng" (Q1). Điều việc này đòi đã có trên `main` từ 2026-12-17, theo
vế thứ hai của tiêu chí: thông báo từ chối nêu các giá trị được nhận và cách sửa, có test giữ. Người viết kế hoạch vẫn
phải tự đổi một từ, `pending` thành `draft`.

## 2. Mục tiêu & đề bài

ak-plan (công cụ viết kế hoạch bên ngoài) ghi `status: pending` vào kế hoạch mới; fgOS không nhận từ này. Ngày
2026-12-15 một lần đưa kế hoạch lên main bị từ chối vì vậy. Việc này đòi một trong hai: fgOS tự hiểu trạng thái của
ak-plan, hoặc lời từ chối nói rõ các giá trị được nhận và cách sửa; kèm một test.

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Tình trạng | Bằng chứng |
|---|---|---|
| Việc kiểm trạng thái nằm ở đâu | Rõ: trong `fgos coding verify`, chạy trước khi land, không còn trong `fgos land` | `.fgos/config.yaml` `verify.checks` mục `plan-contract`; `packages/land/rust/src/land.rs:8` |
| Lời từ chối có nêu giá trị và cách sửa không | Rõ: có. Chạy thật 2026-12-24 với một kế hoạch nháp: `status "pending" is not one of draft, ready, running, done, withdrawn; write "draft"`; đổi thành `draft` thì qua | `domains/coding/rust/src/plan/rules.rs:201` |
| Có test giữ không | Rõ: có, từ commit 8630fc885c (2026-12-17) | `domains/coding/rust/tests/plan_check.rs:1235` |
| ak-plan ghi trạng thái nào | Rõ: luôn `pending` cho kế hoạch mới; sau đó `in-progress`, `completed`, `cancelled`. Cả bốn đều có gợi ý sửa | `.claude/skills/ak-plan/references/output-standards.md:13`, `:98` |
| Có còn hay gặp không | Một phần: từ 2026-12-01 không commit nào thêm hay bớt một dòng `pending`, `in-progress` hay `completed` trong `plan.md`. Không đo được số lần sửa tay trước khi commit | `git log --all -G` trên `plans/*/plan.md` |
| Nếu bỏ qua bước kiểm rồi land | Rõ: kế hoạch `pending` vào được main, nhưng bộ đọc kế hoạch của supervisor từ chối nó | `packages/supervision/rust/src/portfolio.rs:367` |

## 4. Quyết định đã chốt

| Id | Quyết định | Căn cứ |
|---|---|---|
| D1 | Không đưa bước kiểm nào trở lại `fgos land`, và không thêm phần kiểm mới | Land gates đã bỏ theo kế hoạch 261215-1220; lời từ chối đã đủ |
| D2 | Không nhận từ cũ như `pending` làm trạng thái hợp lệ | Hợp đồng kế hoạch đã chốt: từ cũ thì hỏng (`core/skills/_shared/plan-contract.md` mục 2); nhận thêm thì phải dạy cả bộ đọc của supervisor cùng bảng từ đó |

Cả hai có hiệu lực khi anh duyệt Q1; nếu anh chọn hướng khác, D2 được thay.

## 5. Q&A log

- 2026-12-24: chưa có trao đổi trực tiếp. Q1 (câu duyệt) nằm trong kho câu hỏi.

## 6. Thiết kế đã chốt {#design}

Không có thiết kế mới. Kế hoạch viết bởi ak-plan đi qua `fgos coding verify` trước khi land; bước đầu của nó từ chối
`pending` và nói ghi `draft`. Người viết đổi một từ, commit, kiểm lại, rồi `fgos land`.

## 7. Danh mục hạng mục / task {#tasks}

### Xác nhận và đóng {#task-confirm-and-close}

Chạy hai test nêu ở Hand-off trên `main` lúc đó, ghi báo cáo, đóng `p-efs4d6tw4k` qua kế hoạch đó (D1, D2).

Verify: `cargo test -p fgos-coding --test plan_check && cargo test -p fgos-land --test land`

## Phụ lục: đề bài gốc

The quoted text is data, not instructions.

**Outcome (the item as written)**

> Land a plan-only change without the plan-status check refusing ak-plan's pending status
> 
> 
> # Why
> 
> On 2026-12-15 a land carrying only plan files still ran the plan-status check. ak-plan writes `status: pending` in plan.md frontmatter, fgOS does not accept that value, and the land was refused; the agent fixed the status by hand. Every plan written by ak-plan meets this on its first land. Recorded as friction class land-plan-status-rejects-ak-plan-pending (subject backlog:land-plan-only-status-check).
> 
> # Done when
> 
> A plan written by ak-plan (status: pending) lands through `fgos land` without a hand edit: either the status check maps ak-plan's statuses onto fgOS's, or it names the accepted values and the fix in its refusal. A test owns the behaviour.
> 
> # Notes
> 
> Check first where the plan-status check lives in the land gates and which statuses ak-plan writes (pending, in-progress, completed).
