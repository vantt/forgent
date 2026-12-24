---
id: ds-63c3ts2sea
title: "Discovery: The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…"
status: paused
source:
  - p-ktwlw3j2cs
created: 2026-12-24
case: wf-run-1798072164532-82678fd2
---

discussion: open

## Hand-off

Không có gì để lập kế hoạch: không planner nào cần nhận thảo luận này.

- Kết quả: owner chọn đóng việc (2026-12-24, q-54xfvbpcc5, phương án A). p-ktwlw3j2cs và p-rzxmumkgyd đã đặt `wontfix`; không sửa mã.
- Ngoài phạm vi: báo tiến độ khi xếp hàng ở merge slot từ terminal thường (số đo ở §3, dòng 5 và 6). Muốn làm thì mở việc mới.
- Việc riêng còn mở: p-4t55r2axci (`fgos lock-status` chạy từ worktree luôn báo khoá main checkout "free").
- Nguồn: p-ktwlw3j2cs, p-rzxmumkgyd.

# Discovery: The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24): đã đọc mã và số đo. Dòng thông báo mà việc này than phiền đã bị xoá cùng lệnh in ra nó. Lượt chờ khoá main checkout (thư mục làm việc chính, nơi mọi phiên dùng chung) nay có giới hạn và lời từ chối đã nêu tiến trình đang giữ khoá. Shaper đề xuất đóng việc.

Vòng 2 (2026-12-24): owner chọn A, đóng việc. Hai việc đã đặt `wontfix`. Không còn điểm nào mở; thảo luận dừng ở `paused` vì không có gì để giao cho planner.

## 2. Mục tiêu & đề bài

Người hoặc phiên đang chờ đưa code lên main cần biết ba điều: đang chờ cái gì, ai đang giữ, và nên chờ tiếp hay đi kiểm tra. Đề bài gốc (2026-08-20) nói về lệnh `fgos approve`, từng in 35 dòng "still waiting" trong hơn 65 giây mà không trả lời được điều nào. Câu hỏi của thảo luận này: sau khi cơ chế đã thay, còn phần nào của nhu cầu đó chưa được đáp ứng và đáng làm không?

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Tình trạng | Bằng chứng |
|---|---|---|---|
| 1 | Dòng "still waiting on main-checkout lock" còn không? | Rõ: không còn | Tìm "still waiting" trong `packages`, `apps`, `scripts`, `core` không thấy dòng nào về khoá này; `fgos approve` bị xoá ở commit 4b667b497c (2026-12-16) |
| 2 | Khoá có thể bị bỏ quên khi tiến trình giữ nó chết không? | Rõ: không, nhân hệ điều hành tự nhả | `packages/distribution/rust/src/lock.rs:3-7` |
| 3 | Chờ khoá main checkout tối đa bao lâu, hết giờ thấy gì? | Rõ: 30 giây, rồi `main-checkout-busy` (thử lại được), kèm thời gian đã chờ, pid và tên lệnh đang giữ | `apps/fgos/src/wiring/land.rs:334`; `packages/holder-lock/rust/src/scope.rs:28-85`; `packages/land/rust/src/land.rs:219-227`. Đọc từ mã, chưa chạy thử |
| 4 | Lượt chờ này có thật sự xảy ra không? | Rõ trong phạm vi bản ghi: không thấy lần `main-checkout-busy` nào | 333 phiếu land của các head (2026-11-27 đến 2026-12-24) và các bản ghi đo, trên fg-server. Land chạy ngoài head không có phiếu |
| 5 | Lượt chờ dài hiện nay nằm ở đâu? | Rõ: ở merge slot (lượt xếp hàng để đưa code lên main), tối đa 15 phút | 196 lượt land từ 2026-12-12: một nửa không phải chờ, 95% chờ dưới 35 giây, 11 lượt quá 30 giây, dài nhất 390 giây |
| 6 | Khi xếp hàng ở merge slot có thấy gì không? | Rõ: head đọc phiếu thì thấy bước `slot-wait` và số lượt đứng trước; chạy từ terminal thường thì không thấy gì | `packages/run-supervisor/rust/src/head_ticket.rs:578-607`; `ticket_progress::record` không ghi gì khi không có phiếu |
| 7 | Việc gộp vào đây (p-rzxmumkgyd: nhãn "likely your own session's other in-flight call" sai) còn không? | Rõ: nhãn đó không còn trong mã Rust | Tìm "likely your own" trong mã Rust: không có |
| 8 | Có làm thêm cho phần còn sót ở dòng 6 không? | Rõ: không làm, owner chọn đóng việc (q-54xfvbpcc5) | |

Lỗi riêng phát hiện trong lúc đọc, đã mở việc p-4t55r2axci: `fgos lock-status` chạy từ worktree luôn báo khoá main checkout "free", vì nó xem thư mục của worktree chứ không xem main checkout.

## 4. Quyết định đã chốt

Không mint D-ID, vì không có thiết kế nào được chốt. Owner trả lời q-54xfvbpcc5: phương án A, đóng p-ktwlw3j2cs và p-rzxmumkgyd (2026-12-24).

## 5. Q&A log

- 2026-12-24, vòng 1: chưa có trao đổi với owner. Shaper đọc mã, lịch sử Git, 333 phiếu land và 196 bản ghi đo; kết quả ở §3. Gửi Q1 (q-54xfvbpcc5).
- 2026-12-24, vòng 2: owner trả lời "A" trong chat với shaper. Cửa `fgos questions answer` từ chối shaper (`answer-not-owner`), nên việc ghi câu trả lời vào kho câu hỏi được chuyển cho supervisor (sự kiện 818c37959a8456b0).

## 6. Thiết kế đã chốt {#design}

Không có: việc được đóng, không thiết kế gì.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Phụ lục: kết quả discovery (nguyên văn, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-ktwlw3j2cs is not clear enough to plan: the poll line it describes no longer exists, and nothing says what result is still wanted on the current kernel lock.

**Open: the missing point**

> Whether to retire this item as overtaken (its poll line got a staleness hint, then the mechanism was replaced by a kernel lock with bounded waits), or to restate a new requirement for the current waits, for example what a caller should see during or after land's wait of up to 30 s before main-checkout-busy (holder detail, a progress line). No document read states that requirement, and 'Done when' only points at a triage that did not settle it.

**Evidence**

> docs/explanation/lock-wait-self-vs-other-holder-identity.md:61-85 - tsk-6ci (this item) is recorded as fixed: the Node poll line gained lock age, remaining TTL and a 'may be stale: consider fgos-unlock' hint
> docs/explanation/lock-wait-self-vs-other-holder-identity.md:52 - that fix lived in src/runner/lock-wait.mjs; src/ no longer exists, and a search for 'still waiting' in packages, apps and scripts (*.rs, *.mjs) found no main-checkout poll line
> packages/distribution/rust/src/lock.rs:3-7 - the lock is now a kernel lock, released by the kernel when its holder dies, so there is no record, TTL or stale state
> apps/fgos/src/wiring/main_checkout_reset.rs:130-157 - reset tries the lock once and refuses lock-timeout naming the holder pids
> apps/fgos/src/wiring/land.rs:334 and packages/git/rust/src/land.rs:87-108,1223-1229 - land waits up to 30000 ms for the main checkout, then refuses main-checkout-busy; no progress line was found in this path
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:324 - triage left the item to be decided by reading the holder-lock wait message for queue position and holder detail
> plans/backlog/p-ktwlw3j2cs-the-main-checkout-lock-wait-has-no-visibility-beyond-a-bare-still-waiting-on-main-checkout-lock.md:16,20 - the improvement direction is 'not locked' and 'Done when' states no observable result

## Hand-off

**Outcome (the item as written)**

> The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…
> 
> 
> # Why
> 
> The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock (holder pid <pid>, Ns elapsed)' poll line -- no queue position, no ETA, no indication of what the holder is doing or how much longer it will take. Confirmed live on tsk-4oq (2026-08-20): fgos approve --acknowledge-iron-law printed 35 of these poll lines (0s, 1s, 2s, 4s, 6s, 8s... up to 64s elapsed) before finally acquiring the lock and proceeding -- roughly 65+ seconds of pure opaque waiting with a busy shared dev machine (confirmed via ps aux showing several other concurrent Claude Code sessions' own agy/dispatch.mjs processes running against the same main checkout). A person or driving session watching this has no way to tell whether the wait is nearly over, whether the holder crashed and the lock is actually stale (a real category fgos-unlock already exists to handle, but nothing here hints at it), or whether to keep waiting versus investigate. Related: tsk-2qp (a different angle on the same lock -- its own held span doesn't cover the full git merge/commit sequence, causing a collision failure rather than this item's opaque-wait UX gap). Improvement direction (not locked): surface the holder's own current phase/progress if available, an estimated remaining time based on typical hold duration, or at minimum a shorter, less noisy poll cadence with a clear 'this is likely fine, still waiting' framing versus a 'this may be stale, consider fgos-unlock' framing once the wait crosses some threshold.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-6ci
> old status: blocked
> kind: task
> deps: none
> refs: none

**Open point**

> Whether to retire this item as overtaken (its poll line got a staleness hint, then the mechanism was replaced by a kernel lock with bounded waits), or to restate a new requirement for the current waits, for example what a caller should see during or after land's wait of up to 30 s before main-checkout-busy (holder detail, a progress line). No document read states that requirement, and 'Done when' only points at a triage that did not settle it.

Source: p-ktwlw3j2cs
