---
id: ds-fqhmkoyquu
title: "Discovery: Split the runner loop src/runner/loop.mjs from runner"
status: open
source:
  - p-br2raf7juf
created: 2026-12-24
case: wf-run-1798152423225-f1bdf134
---

# Discovery: Split the runner loop src/runner/loop.mjs from runner

discussion: open

## 1. Trạng thái hiện tại

**Vòng 1 (2026-12-25).** Việc này muốn tách `src/runner/loop.mjs`, vòng lặp Node tự chọn việc rồi chạy, thành component
riêng. File đó đã bị xoá ngày 2026-12-15 nên "Done when" không còn đối tượng. Shaper khuyến nghị đóng việc và hỏi owner ở
Q1. Còn mở: Q1 (`q-uf5hvrcwzr`).

### Bằng chứng của vòng 1 (đọc trên worktree này và `origin/main`, 2026-12-25)

- **Đối tượng đã mất, có chủ ý.** Commit `6943966d04` (đã ở trên `origin/main`) xoá `loop.mjs` và `bin/fgos-runner.mjs`, lý do
  ghi trong commit: "delete Work, port none". `src/runner/` không còn file nào trên `origin/main`.
- **Lý do gốc đã mất.** Món nợ là một dòng `exceptions` của `runner` giữ hợp đồng CTR003 nên bị gắn `split-candidate`
  (`plans/261209-1119-component-authority-every-stage/reports/phase-05-report.md`, mục "Proposed backlog rows"). Cùng commit
  trên xoá dòng đó. Component `runner` nay chỉ còn đường dẫn `docs/platform/runner/`, không còn ngoại lệ.
- **Phần việc còn lại đã có chủ.** CTR003 nay do `execution-core` cung cấp (`contracts.yaml`), và component này ghi rõ sở hữu
  "unit run execution loop". Điều phối các kế hoạch thuộc `supervision` (`components.yaml`).
- **Không thấy ai đòi tách vòng lặp mới.** Tìm theo từ khoá trong `plans/backlog` và `docs/platform`; không đọc hết từng việc.
- **Cỡ của hướng viết lại.** Hai thư mục `packages/execution/engine/src` và `packages/execution/rust/src/loops` có khoảng 47.600
  dòng Rust. Chưa đo bao nhiêu phần trong đó là vòng lặp.
- **Có một thảo luận trùng.** `ds-sfsxekp7uc` (`plans/discussions/ds-sfsxekp7uc-discover-p-br2raf7juf`) mở cho cùng việc này, do
  lỗi đã biết p-cqzv55d2w6 (hai máy cùng khảo sát một việc). Lần khảo sát đó độc lập và cùng kết luận: đối tượng đã mất,
  khuyến nghị đóng. Nó đang `open`, chưa ai nhận và không có câu hỏi riêng. Câu trả lời cho Q1 dùng cho cả hai: khi có trả
  lời, dừng `ds-sfsxekp7uc` và chỉ tiếp tục (nếu cần) ở thảo luận này.

### Kết quả discovery (nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's target no longer exists. Commit 6943966d04 (2026-12-15) deleted src/runner/loop.mjs and the fgos-runner entry without porting the loop, and the runner component now declares only docs/platform/runner/ as its path. The done condition cannot be met as written.

**Open: the missing point**

> Whether to close the row as obsolete (recommended: the loop was removed, not split, so it should not be recorded as delivered) or to re-target it at a different loop. The item names no other target. The model already lists 'unit run execution loop' under the execution component, but nothing shows the item meant that loop.

**Evidence**

> plans/backlog/p-br2raf7juf-split-the-runner-loop-src-runner-loop-mjs-from-runner.md:10 - item created 2026-12-11, status proposed (line 4)
> plans/261127-1247-component-authority-layerings/plan.md:121 - loop.mjs was declared as a ring departure (orchestrator) of the runner component, the placement debt the item refers to
> plans/261124-1026-harden-next-round/phase-05d-runner-engine-and-take-pick.md:71 - src/runner/loop.mjs listed as deleted
> git commit 6943966d04 (2026-12-15) - deletes src/runner/loop.mjs (1743 lines) and bin/fgos-runner.mjs; message: 'delete Work, port none'
> packages/component-authority/model/components.yaml:699 - runner component paths are only docs/platform/runner/
> packages/component-authority/model/components.yaml:666 - the execution component owns 'unit run execution loop'
> domains/coding/rust/tests/authority_check_rules.rs:327 - still names src/runner/loop.mjs, as a string in a test fixture only

## 2. Mục tiêu & đề bài

Quyết định số phận của việc p-br2raf7juf sau khi `loop.mjs` bị xoá: đóng, hay viết lại cho vòng chạy unit hiện nay.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái |
|---|---|
| "Done when" làm được như đã viết không? | Rõ: không, vì file cần tách đã bị xoá |
| Món nợ trong bản đồ kiến trúc còn không? | Rõ: không, dòng ngoại lệ đã được xoá cùng file |
| Có ai cần tách vòng chạy unit mới không? | Không tìm thấy (xem §1) |
| Đóng việc hay viết lại? | Chờ owner: Q1 (`q-uf5hvrcwzr`), khuyến nghị đóng |

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-25, shaper hỏi Q1 (`q-uf5hvrcwzr`): đóng việc (khuyến nghị), hay viết lại cho vòng chạy unit hiện nay. Không có trả lời
  thì thảo luận và việc để mở. Chưa có trả lời.
- 2026-12-25, thư từ một agent khác (`a84d0970e152cecd`) báo thảo luận trùng `ds-sfsxekp7uc`. Đã đọc làm bằng chứng; không
  phải câu trả lời của owner, không đổi Q1.

## 6. Thiết kế đã chốt {#design}

Chưa có; chờ Q1.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; chờ Q1.

## Hand-off

**Outcome (the item as written)**

> Split the runner loop src/runner/loop.mjs from runner
> 
> 
> # Why
> 
> The component-authority plan left the loop in the runner component as named placement debt.
> 
> # Done when
> 
> The loop owns its own component with a declared boundary.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Whether to close the row as obsolete (recommended: the loop was removed, not split, so it should not be recorded as delivered) or to re-target it at a different loop. The item names no other target. The model already lists 'unit run execution loop' under the execution component, but nothing shows the item meant that loop.

Source: p-br2raf7juf
