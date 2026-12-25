---
id: ds-epgrfbmv36
title: "Discovery: The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)"
status: paused
source:
  - p-zyxiffe2kh
created: 2026-12-24
case: wf-run-1798115969947-84ece701
---

# Discovery: The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)

## 1. Trạng thái hiện tại

Chủ đã quyết ngày 2026-12-24, trong chat: đóng việc p-zyxiffe2kh (`wontfix`), không xây gì. Tiền đề "bản sao kẹt vì đổi tên
nhà cung cấp" không đúng với mã nguồn, và luật "fgOS không tự xoá bản sao đăng nhập có thể là bản duy nhất còn dùng được" giữ
nguyên. Không còn gì để lập kế hoạch. Nếu gặp lại thì mở việc mới theo hướng chỉ sửa lời báo của doctor cho tài khoản bị tắt.

Phần dưới đây là kết quả của bước discovery, giữ nguyên văn.

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A copy stranded by a provider rename or a removed account is kept and reported on purpose (RUL80): it is never applied, moved or dropped, and may hold the only valid login. The item's 'Done when' asks the fix to drop it, and also to drop copies of a disabled account. The item records no decision to reverse that rule. The doctor fix today also drops no pending copy for any account: it only settles held homes and removes interrupted stagings.

**Open: the missing point**

> A product decision: may 'fgos doctor --fix' destroy (or move aside) a pending login copy that may be the only valid login, reversing RUL80's hand-recovery rule, when (a) the provider or account is absent from the inventory, for example after a rename, and (b) the account is only disabled, which is reversible? 'Lets go of' could mean delete, move aside and stop failing the row, or carry over to the renamed provider; these differ in whether a login can be lost.

**Evidence**

> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:178 - RUL80: a copy the account's current layout does not read, including an account the inventory no longer lists, is never applied, moved or dropped; the check fails on it at any age and names the directory for hand recovery.
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:172 - RUL75: a pending copy that cannot be shown redundant, or obsolete by the source, is never dropped.
> docs/platform/packaging-distribution/spec.md:697 - the doctor-check row states that stranded copies fail and are left for hand recovery; line 698 states the fix never removes on age.
> apps/fgos/src/wiring/doctor/confinement.rs:536 - the row's message says these copies are never applied or dropped automatically.
> apps/fgos/src/wiring/doctor/confinement.rs:958-1018 - fix_copies_in only sweeps interrupted stagings and settles held private homes; it removes no pending copy.
> apps/fgos/src/wiring/doctor/confinement.rs:873-886 - an account absent from the inventory is judged Stranded; 'disabled' is not consulted.
> apps/fgos/src/wiring/doctor/confinement.rs:801-823 - the inventory passed to the copies row keeps only each account's store CLIs, not whether it is disabled.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Có cho `fgos doctor --fix` xoá bản sao của tài khoản vắng mặt hoặc bị tắt không? | Rõ: không | Chủ chọn A cho Q1 (`q-mfyuemk43y`), trong chat, 2026-12-24 |
| 2 | `openai-codex` có phải tên cũ còn sót sau đổi tên không? | Rõ: không | `packages/execution/rust/src/accounts.rs:16-20` (`legacy_state_key`): nhóm `openai` dùng thư mục `openai-codex`, hôm nay và cả ở bản `b91c1436e` đang chạy lúc sự cố. Kiểm kê tài khoản dùng đúng khoá đó |
| 3 | Vì sao hai bản sao nằm lại? | Suy luận | Tài khoản bị tắt từ 2026-11-17 (nhật ký chương trình, dòng 2026-11-19 22:23). Tài khoản bị tắt không được cấp cho lượt chạy nào (`packages/execution/engine/src/accounts/state.rs:793`), mà bản sao chỉ được áp dụng khi có lượt chạy |
| 4 | Dòng kiểm tra lúc đó có thật sự đỏ không? | Chưa rõ | Nếu tài khoản còn khai kho `pi` thì mã lúc đó chỉ cảnh báo; nếu không khai thì báo lỗi. Hai bản sao đã xoá, không kiểm lại được |
| 5 | Lời báo với tài khoản bị tắt | Rõ: sai | Doctor viết "a dispatch for that account applies them", nhưng tài khoản bị tắt không có lượt chạy. Bản kiểm kê đưa vào dòng này không mang cờ `disabled` (`apps/fgos/src/wiring/doctor/confinement.rs:801-823`) |
| 6 | Có lặp lại không? | Chỉ thấy một lần | Một dòng nhật ký 2026-11-19. Trên máy của phiên này, doctor không báo bản sao nào kẹt hay chờ; dòng đó đang đỏ vì 5 thư mục tạm của các lần chạy thử, là chuyện khác. Máy còn lại chưa kiểm |

## 4. Quyết định đã chốt

| Quyết định | Nguồn |
|---|---|
| Đóng p-zyxiffe2kh với trạng thái `wontfix`, không xây gì. `fgos doctor --fix` không tự xoá bản sao đăng nhập của tài khoản vắng mặt hoặc bị tắt; RUL75 và RUL80 giữ nguyên. | Chủ chọn A cho Q1 (`q-mfyuemk43y`), trong chat, 2026-12-24 |

## 5. Q&A log

- 2026-12-24, vòng 1, shaper: đọc mã, luật RUL75 và RUL80 (bản sao chưa chứng minh được là thừa thì không bao giờ tự xoá), nhật ký sự cố;
  gửi chủ câu Q1 (`q-mfyuemk43y`) với ba hướng: đóng việc; chỉ sửa lời báo cho tài khoản bị tắt; cho phép tự xoá như việc đã viết.
- 2026-12-24, vòng 2: chủ hỏi việc này bàn gì, shaper giải thích lại; chủ trả lời trong chat: "đóng".

## 6. Thiết kế đã chốt {#design}

Không có thiết kế: việc đã đóng, không thay đổi mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có: việc đã đóng.

## Hand-off

Không bàn giao cho planner: chủ đã đóng việc (mục 4). Phần dưới giữ nguyên văn đề bài và câu hỏi của lượt discovery.

**Outcome (the item as written)**

> The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)
> 
> 
> # Why
> 
> `fgos doctor --fix` judges retained login copies against the account inventory. After the openai provider rename, two pending copies under the old provider id's runtime dir (`provider-capacity/account-locks/openai-codex/tetcu72/stores/pi/pending`) matched no inventory entry, so the fix could never drop them and the row stayed red until lead:OPC removed them by hand.
> 
> # Done when
> 
> The copies fix also lets go of copies whose provider or account is absent from the inventory or disabled; an owning test renames a provider with a pending copy and shows the fix drops it.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> A product decision: may 'fgos doctor --fix' destroy (or move aside) a pending login copy that may be the only valid login, reversing RUL80's hand-recovery rule, when (a) the provider or account is absent from the inventory, for example after a rename, and (b) the account is only disabled, which is reversible? 'Lets go of' could mean delete, move aside and stop failing the row, or carry over to the renamed provider; these differ in whether a login can be lost.

Source: p-zyxiffe2kh
