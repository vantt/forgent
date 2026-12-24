---
id: ds-xi2z4w6mqi
title: "Discovery: A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role"
status: paused
source:
  - p-siwamt2owf
created: 2026-12-24
case: wf-run-1798115865536-607aa2b7
---

# Discovery: A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role

discussion: open

## Hand-off

Không có gì để lập kế hoạch. Owner chọn đóng việc p-siwamt2owf mà không xây gì (2026-12-24, Q1 `q-bang4uy4bp`). Thảo luận dừng tại đây.

- Cách làm khi lại gặp: phiên giám sát hoặc thư ký huỷ hộ câu hỏi dưới tên cũ. Câu đã trả lời khi đó mang trạng thái `cancelled` thay vì `acked`; nội dung trả lời vẫn còn.
- Mở lại khi: một head bị đổi tên lần nữa mà còn câu hỏi chưa đóng. Khi đó bắt đầu từ phương án B của Q1 (nhận ra phiên theo mã thảo luận), vì nó nhỏ nhất.

## 1. Trạng thái hiện tại

**Vòng 2 (2026-12-24).** Không còn điểm mở. Owner chọn phương án A của Q1: đóng việc, không xây gì.

**Vòng 1 (2026-12-24).** Việc này ghi từ đúng một lần đổi tên head, ngày 2026-12-04, chạm ba câu hỏi. Kho 894 câu hỏi
không có lần thứ hai. Shaper hỏi Q1 (`q-bang4uy4bp`) và khuyến nghị đóng.

### Bằng chứng của vòng 1 (đọc trên fg-server, 2026-12-24 khoảng 19:55)

- **Tần suất.** Trong `.fgos/cache/questions.json` (894 câu, từ 2026-11-19), chỉ `q-6gwdfa3xdi` và `q-eyyviqs2e6` bị huỷ với lý do
  "asker head renamed". Câu thứ ba của lần đó, `q-5rhicf7jzj`, bị huỷ vì đã trả lời trong chat. Cách tìm là khớp chữ trong lý
  do, nên một lần đổi tên không ai ghi lý do sẽ không hiện ra.
- **Hậu quả thật.** Câu trả lời của owner không mất: cả hai bản ghi vẫn giữ `answer` sau khi huỷ. Cái sai là trạng thái cuối
  `cancelled` thay vì `acked`, và một phiên khác phải đóng hộ.
- **Nguyên nhân gốc yếu đi.** Role cũ lấy từ tên chủ đề (`head:shaper-backlog-to-ready-pipeline`), nên đổi chủ đề là đổi role.
  Các shaper hỏi trong ngày 2026-12-24 đều mang role theo id thảo luận (`head:shaper-ds-...`), không đổi khi đổi chủ đề. Chưa hết
  hẳn: `core/skills/fgos-secretary/SKILL.md:82` vẫn mở shaper bằng `--name <slug>`; lần gần nhất thấy là 2026-12-23
  (`head:shaper-rule-homes`).
- **Luật có sẵn không dùng lại nguyên được.** `answer` của shaper đã xét "câu hỏi của chính thảo luận mình"
  (`packages/questions/rust/src/refcheck.rs`, `is_own_discussion`), nhưng so nguyên tên nhánh, mà tên nhánh cũng đổi trong lần
  đó; và nó đòi cùng role một cách cố ý (sửa sau review `05afda4fbc`, 2026-12-08). Phần không đổi là id `ds-3in4yb5thk`
  trong tên nhánh ghi kèm câu hỏi.
- **Mục tiêu cha** `p-6oeh24yhvs` (owner chốt ở `q-g2dy462ael`, 2026-12-20) cho phép mỗi việc con kết thúc `done` hoặc
  `wontfix` có lý do, nên đóng việc này không làm hỏng mục tiêu.
- **Component sở hữu:** `questions` (`fgos coding authority locate`). Không cần component mới.

### Kết quả discovery (nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The gap still exists: may_close matches only the asker's session id or a shared head: role (plus migrated or role-less questions), and the supervisor's StoreAskers names the successor from the asker's stored role. No record maps an old head role to a new one, and a search of the wiring, identity, questions and host-runtime contract paths found no head-rename verb, although the item's Done-when starts from 'renaming a head session'.

**Open: the missing point**

> The owner's choice for renamed heads: A, a rename verb writing an alias record that may_close and StoreAskers resolve through; B, rewriting open questions' asker roles with a re-asker event; or C, no mechanism, where the secretary or supervisor cancels under the old name and the question is re-asked. A and B are new mechanisms that RUL104 reserves for the owner. C is the recorded default, but it does not meet the item's current Done-when, so choosing C means closing or rewriting the row rather than building it. If A or B is chosen, shaping must also settle what 'renaming a head session' is (no verb exists) and whether answered questions, which need ack and a successor, are covered as well as open ones.

**Evidence**

> packages/questions/rust/src/usecase.rs:179 - may_close accepts the asker's session id, a shared head: role, or any head for migrated or role-less questions
> packages/questions/rust/src/usecase.rs:192 - may_cancel also accepts head:supervisor and head:secretary, so cancel has a manual route and ack does not
> apps/fgos/src/wiring/supervision.rs:2002 - StoreAskers takes the successor role from the asker's first stored head role
> packages/questions/rust/src/record.rs:59 - per the phase 10 report, Asker fields are fixed at ask time with no predecessor or continuation field
> plans/261204-2320-stabilize-land-heads-units/reports/phase-10-renamed-head-closes-its-questions.md - no old-to-new role record exists; options A, B, C with default C
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/plan.md:100 - this row was split out on 2026-12-19 as needing an owner design decision
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/reports/lead-261220-0300-close.md:17 - kept open for that decision
> .fgos/cache/questions.json - q-6gwdfa3xdi was answered, then cancelled by another session with reason 'asker head renamed, ack refused as not-asker'; my search of this cache showed no owner answer on the A/B/C choice

## 2. Mục tiêu & đề bài

Khi một head đổi tên giữa chừng, nó thành một phiên mới dưới role mới. Kho câu hỏi chỉ cho phiên đã hỏi, hoặc phiên cùng role,
xác nhận đã nhận câu trả lời; nên head mới bị từ chối với chính các câu nó đã hỏi. Đề bài là quyết xem chuyện này có đáng một
cơ chế không, và nếu có thì cơ chế nhỏ nhất nào đủ.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái |
|---|---|
| Lỗi còn trong mã | Rõ: `may_close` trong `packages/questions/rust/src/usecase.rs` chỉ nhận cùng phiên hoặc cùng role |
| Tần suất | Rõ: một lần trong 894 câu hỏi (giới hạn cách tìm ở §1) |
| "Đổi tên head" là gì | Rõ: không có lệnh nào; là dừng phiên cũ và mở phiên mới dưới tên khác |
| Đóng, hay sửa, và sửa kiểu nào | Rõ: đóng, không xây gì. Q1 (`q-bang4uy4bp`), §4 |
| Câu đã trả lời có được tính không | Rõ nếu sửa: có, vì hai câu kẹt đều đã có câu trả lời |
| Phiên kế tiếp mở theo tên cũ | Chưa kiểm bằng cách chạy. Đọc mã: tên cũ không còn khớp thư mục thảo luận nào nên lệnh mở bị từ chối `discussion-not-found` |

## 4. Quyết định đã chốt

Owner chọn phương án A của Q1 (`q-bang4uy4bp`), 2026-12-24: đóng p-siwamt2owf là `wontfix`, không xây cơ chế nào. Không tạo
D-ID vì không có quyết định thiết kế nào.

## 5. Q&A log

- **2026-12-24, vòng 1 (shaper, một mình).** Đo tần suất, đọc luật ack/cancel và lịch sử của nó, hỏi Q1 (`q-bang4uy4bp`).
- **2026-12-24, vòng 2.** Owner trả lời "A" trong khung chat của shaper. Cửa `fgos questions answer` từ chối ghi hộ
  (`answer-not-owner`), nên câu trả lời được ghi ở đây và nhờ thư ký ghi vào kho câu hỏi.

## 6. Thiết kế đã chốt {#design}

Không có: việc được đóng, không có thay đổi mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Phụ lục: việc gốc và điểm mở như discovery ghi

**Outcome (the item as written)**

> A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role
> 
> 
> # Why
> 
> On 2026-12-04 the shaper of ds-3in4yb5thk was renamed from head:shaper-backlog-to-ready-pipeline to head:shaper-work-item-record. Its open questions q-6gwdfa3xdi, q-eyyviqs2e6 and q-5rhicf7jzj keep the old role as asker, so the question store refuses the renamed head's ack and cancel with not-asker (may_close in packages/questions/rust/src/usecase.rs matches the asker's session or head role only). A question-answered successor would also be started under the old, retired name. Today a supervisor or secretary must cancel by hand, and an ack has no route at all.
> 
> # Done when
> 
> Renaming a head session carries its open questions to the new role (or the store resolves the renamed role as the asker), so the renamed head can ack and cancel them and a question-answered successor starts under the new name; the case is proven in packages/questions/rust/tests/store_usecases.rs.
> 
> # Notes
> 
> Found from supervisor help event f1465d8879e0c901 (2026-12-04). The rename was done by the secretary together with the discussion directory and branch (recorded in the discussion ds-3in4yb5thk-work-item-record).
> 
> 2026-12-05, plan 261204-2320 phase 10: nothing was built, because no record maps an old head role to a new one, so there is nothing to resolve through. Checked: `Asker` (`packages/questions/rust/src/record.rs:59-75`) holds `session_id`, `handle`, `roles`, `persona`, `pane` and `machine` fixed at ask time with no predecessor or continuation field; identity session records move roles between sessions (`--take`, `bind_agent_session`, rotation) but never rename a role; `session restore role` re-registers the same name after rotation; and no head-rename verb exists, so the 2026-12-04 rename was simply a new session under a new name. `may_close` (`usecase.rs:163`) therefore cannot match the renamed head, and `successor()` through `StoreAskers` (`apps/fgos/src/wiring/supervision.rs:1459`) names the successor from the old asker role.
> 
> The owner options are in `plans/261204-2320-stabilize-land-heads-units/reports/phase-10-renamed-head-closes-its-questions.md`: A, a rename verb writing an alias record that `may_close` and `StoreAskers` resolve through; B, rewriting open questions' asker roles with a re-asker event; C, no mechanism, with the secretary or supervisor cancelling under the old name and the question re-asked. Each of A and B is a new mechanism, which RUL104 (better, not bigger: no new mechanism without the owner's choice) reserves for the owner, so the choice is the owner's. Default if the owner does not choose: C, since renames are rare (one in the record). The owner question was asked through the secretary (mail `499be8ffba6336ef`). Phase 10 made no code or test change, so acceptance criterion 10 of the plan is `debt-ok` and this row stays open.

**Open point**

> The owner's choice for renamed heads: A, a rename verb writing an alias record that may_close and StoreAskers resolve through; B, rewriting open questions' asker roles with a re-asker event; or C, no mechanism, where the secretary or supervisor cancels under the old name and the question is re-asked. A and B are new mechanisms that RUL104 reserves for the owner. C is the recorded default, but it does not meet the item's current Done-when, so choosing C means closing or rewriting the row rather than building it. If A or B is chosen, shaping must also settle what 'renaming a head session' is (no verb exists) and whether answered questions, which need ack and a successor, are covered as well as open ones.

Source: p-siwamt2owf
