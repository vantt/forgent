---
id: ds-wxdk7q2mmb
title: "Discovery: Split the work-state mutation door src/state/store.mjs from work-state"
status: open
source:
  - p-flmo3lbars
created: 2026-12-24
case: wf-run-1798152423796-59811879
---

# Discovery: Split the work-state mutation door src/state/store.mjs from work-state

discussion: open

## 1. Trạng thái hiện tại

**Vòng 1 (2026-12-25).** Việc này muốn tách `src/state/store.mjs`, cửa ghi trạng thái công việc thời Node, thành component
riêng. File đó đã bị xoá ngày 2026-12-16 nên "Done when" không còn đối tượng. Shaper khuyến nghị đóng việc và hỏi owner ở
Q1. Còn mở: Q1 (`q-o5jsql5pnk`).

### Bằng chứng của vòng 1 (đọc trên worktree này, 2026-12-25)

- **Đối tượng đã mất.** `src/state/` không còn trên worktree này và trên `origin/main`; commit `c59e306753` xoá `store.mjs`.
- **Lý do gốc đã mất.** Món nợ là một dòng `exceptions` giữ hợp đồng CTR002 nên bị gắn `split-candidate`
  (`plans/261209-1119-component-authority-every-stage/reports/phase-05-report.md`, mục "Proposed backlog rows"). Bốn dòng
  `exceptions` còn lại của `work-item` trong `packages/component-authority/model/components.yaml` không giữ hợp đồng nào.
- **Cửa ghi mới đã có chủ.** `work-item` (alias `work-state`) ghi rõ sở hữu cửa `fgos backlog`, và cung cấp hợp đồng
  `work-item/backlog-door.v1` cùng CTR002 (`contracts.yaml`).
- **Không thấy ai đòi tách cửa mới.** Tìm theo từ khoá trong backlog, spec và các thảo luận; không đọc hết từng việc.
- **Cỡ của hướng viết lại.** `apps/fgos/src/wiring/backlog_door.rs` có 2.293 dòng; `packages/work-item` và
  `packages/work-state` có khoảng 11.000 dòng Rust. Chưa đo bao nhiêu phần trong đó là phần ghi.

### Kết quả discovery (nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The premise of p-flmo3lbars is stale. The Node mutation door src/state/store.mjs, its work-state path exception and its CTR002 path are gone from main. The write door now is the fgos backlog door, and the component is now named work-item, which covers both packages/work-state/ and packages/work-item/.

**Open: the missing point**

> Decide whether this item is closed as overtaken (the file and the named placement debt no longer exist) or rewritten to mean: give today's backlog write door (apps/fgos/src/wiring/backlog_door.rs and the packages/work-item write path) its own component with a declared boundary, apart from the work-item component. The second reading needs a fresh reason, because the recorded one (a path exception providing CTR002, flagged split-candidate) no longer applies; no document found asks for it.

**Evidence**

> plans/backlog/p-flmo3lbars-split-the-work-state-mutation-door-src-state-store-mjs-from-work-state.md - created 2026-12-11; its only reason is that the component-authority plan left the door in work-state as named placement debt; done when the door owns its own component
> plans/261209-1119-component-authority-every-stage/reports/phase-05-report.md:17 - the debt was the src/state/store.mjs path exception providing CTR002, flagged split-candidate
> commit c59e306753 (2026-12-16, on main) - deleted the Node Work store core including store.mjs, removed its exception row from components.yaml and moved the CTR002 path to docs/platform/work-state/spec.md
> packages/component-authority/model/contracts.yaml:16-27 - CTR002 provider is work-item and its path is docs/platform/work-state/spec.md
> packages/component-authority/model/components.yaml:439-478 - component work-item (work-state is an alias) covers packages/work-state/ and packages/work-item/ and owns the fgos backlog door
> apps/fgos/src/wiring/backlog_door.rs - host wiring of the current backlog door (file located; contents not audited)

## 2. Mục tiêu & đề bài

Quyết định số phận của việc p-flmo3lbars sau khi `store.mjs` bị xoá: đóng, hay viết lại cho cửa ghi `fgos backlog` hiện nay.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái |
|---|---|
| "Done when" làm được như đã viết không? | Rõ: không, vì file cần tách đã bị xoá |
| Món nợ trong bản đồ kiến trúc còn không? | Rõ: không, dòng ngoại lệ đã được xoá cùng file |
| Có ai cần tách cửa ghi mới không? | Không tìm thấy (xem §1) |
| Đóng việc hay viết lại? | Chờ owner: Q1 (`q-o5jsql5pnk`), khuyến nghị đóng |

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-25, shaper hỏi Q1 (`q-o5jsql5pnk`): đóng việc (khuyến nghị), hay viết lại cho cửa ghi hiện nay. Không có trả lời thì
  thảo luận và việc để mở. Chưa có trả lời.

## 6. Thiết kế đã chốt {#design}

Chưa có; chờ Q1.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; chờ Q1.

## Hand-off

**Outcome (the item as written)**

> Split the work-state mutation door src/state/store.mjs from work-state
> 
> 
> # Why
> 
> The component-authority plan left the door in the work-state component as named placement debt.
> 
> # Done when
> 
> The mutation door owns its own component with a declared boundary.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Decide whether this item is closed as overtaken (the file and the named placement debt no longer exist) or rewritten to mean: give today's backlog write door (apps/fgos/src/wiring/backlog_door.rs and the packages/work-item write path) its own component with a declared boundary, apart from the work-item component. The second reading needs a fresh reason, because the recorded one (a path exception providing CTR002, flagged split-candidate) no longer applies; no document found asks for it.

Source: p-flmo3lbars
