---
id: ds-nxua4vgdri
title: "Discovery: Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ"
status: open
source:
  - p-7njf4sgiu2
created: 2026-12-25
case: wf-run-1798161380619-8b95090b
---

# Discovery: Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's description is out of date. `fgos friction rank` is already a read-only view that groups friction by signature (fgos.friction.class) and reports count, distinctRefs, firstSeen and lastSeen. It differs from the ask in that it sorts by count rather than by number of affected items, distinctRefs mixes subjects and refs of every kind (not only work items), it covers unsettled friction only, and it does not suggest a likely fixing row. The coach procedure picks signatures by goal rank and links a filed row to its signature, which covers part of that last step by judgment.

**Open: the missing point**

> Does the owner still want a pain-spread view beyond `friction rank` and the coach run? If yes: rank by what unit (distinct subjects of any kind, or distinct work items or plans), and is the automatic match from signature to a likely fixing row still wanted? If no: close the row as superseded by `friction rank`.

**Evidence**

> packages/observe/rust/src/friction.rs:1453 - `rank` groups open friction by signature with count, distinct subjects and refs, first and last seen
> packages/observe/rust/src/friction.rs:1535 - groups sort by bucket, then count, then lastSeen, then class; distinctRefs is not a sort key
> packages/observe/rust/src/friction.rs:1507 - distinctRefs is the set of (kind, id) over all member refs, with no filter to work items
> packages/observe/rust/src/friction.rs:1391 - the ranked records are unsettled friction only, with each record's own subject added to its refs
> docs/platform/observe/spec.md:167 - `friction rank` and `friction classes` are the specified grouping-by-signature views
> core/skills/fgos-coach/SKILL.md:32 - the coach picks signatures ranked by the goal they hurt
> core/skills/fgos-coach/SKILL.md:45 - the coach opens a fix row whose notes name the friction signature
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:295 - deciding point recorded as whether the owner wants a pain-spread view (an idea, not a defect)

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ
> 
> 
> # Why
> 
> [MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).
> 
> ---
> 
> Thêm 1 metric/view PHÁT HIỆN (không phải khai báo tay) những 'nỗi đau lan rộng' -- cơ chế/lỗi mà VÔ TÌNH đi qua và cản trở NHIỀU work item khác nhau dù đồ thị deps/parent không hề nối chúng lại (item không PHỤ THUỘC nhau về logic, nhưng THỰC TẾ cùng bị chặn bởi cùng 1 nguyên nhân). Ví dụ cụ thể người dùng nêu (2026-07-28): 'làm gì cũng phải mở worktree mà mở worktree thì bị bug' -- worktree-creation là hạ tầng dùng chung (tsk-53f/tsk-1an/tsk-56t đang đào), nhưng deps graph không model được quan hệ 'mọi item executing đều tình cờ đi qua cùng 1 cơ chế' vì cần cạnh tới CẢ những item CHƯA TỒN TẠI -- đồ thị tĩnh không vẽ nổi. Cơ chế đề xuất: KHÔNG dùng category/nhãn tay (đã bị bác bỏ trong thảo luận -- đó chỉ là phân loại, không phải phát hiện) -- dùng field errorClass đã có sẵn, tự động, trên MỌI friction record (RUL13, addFriction, xác nhận qua code: 'verify-miss' xuất hiện ở 8 call site khác nhau, 'merge-conflict' ở 2 nơi -- cùng errorClass gắn xuyên nhiều item khi lỗi cùng loại lặp lại, không cần ai khai tay). Việc: (1) viết hàm gom TOÀN BỘ friction record trong log theo errorClass, đếm SỐ ITEM KHÁC NHAU bị dính mỗi errorClass (không đếm số lần, đếm distinct-item -- 1 item bị lặp nhiều lần không nên thổi phồng hạng); (2) xếp hạng errorClass theo số item bị ảnh hưởng, cao nhất lên đầu -- đây là tín hiệu 'nỗi đau lan rộng' khách quan từ dữ liệu thật, không suy đoán; (3) nối ngược (best-effort, không bắt buộc chính xác 100%) errorClass đang xếp hạng cao với work-item nào đang treo có khả năng là fix cho nó (match theo từ khóa mô tả, hoặc để trống nếu không match rõ -- không đoán bừa); (4) verb/view mới đọc-only, không ghi gì, không đổi machine envelope hiện có. Liên hệ (không phải dep cứng, khác nguồn dữ liệu -- kia đọc deps graph, đây đọc friction log): tsk-veg (view sort theo deps/milestone) -- 2 view có thể đứng cạnh nhau trong cùng lệnh list nâng cấp, nhưng nguồn số liệu khác hẳn nên tách item riêng theo đúng yêu cầu.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-2ci
> old status: todo
> kind: bug
> deps: none
> refs: none

**Open point**

> Does the owner still want a pain-spread view beyond `friction rank` and the coach run? If yes: rank by what unit (distinct subjects of any kind, or distinct work items or plans), and is the automatic match from signature to a likely fixing row still wanted? If no: close the row as superseded by `friction rank`.

Source: p-7njf4sgiu2
