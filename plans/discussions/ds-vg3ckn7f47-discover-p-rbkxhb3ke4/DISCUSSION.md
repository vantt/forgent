---
id: ds-vg3ckn7f47
title: "Discovery: fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load"
status: paused
source:
  - p-rbkxhb3ke4
created: 2026-12-24
case: wf-run-1798096022445-b24712d9
---

# Discovery: fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load

discussion: open

## Hand-off

Không có gì để lập kế hoạch. Owner chọn đóng việc p-rbkxhb3ke4 (2026-12-24): bài test cần sửa đã bị xoá. Thảo luận dừng tại đây.

- Phần còn sống: `seeded_interleavings_smoke` do p-nga3o36bfv lo.
- Mở lại khi: một lệnh thật (không phải bài test) hỏng vì chờ khoá seal quá 5 giây.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24): đã đối chiếu bằng chứng của discovery với mã, lịch sử Git và log chạy thật. Bài test mà việc này đòi sửa đã bị xoá cùng lệnh nó kiểm. Lỗi "chờ khoá seal quá 5 giây" vẫn còn, nhưng ở một bài test khác, và việc p-nga3o36bfv đã nhận bài đó.

Không còn điểm mở. Q1 (q-worrshdigq): owner chọn phương án A, đóng việc; phần còn lại do p-nga3o36bfv lo.

## 2. Mục tiêu & đề bài

Mục tiêu chung (p-nv73qllhlz) là không bài test nào đỏ chỉ vì máy bận. Ngày 2026-12-13 một bài test của lệnh `sync-root` đỏ ba lần khi máy nặng tải, vì bước niêm phong sự kiện (seal) trước khi đưa code lên main chờ khoá quá 5 giây. Việc này đòi tìm nguyên nhân và làm bài test đó xanh khi máy nặng tải. Câu hỏi của thảo luận: khi bài test đó không còn, còn gì phải làm mà chưa việc nào nhận không?

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Tình trạng | Bằng chứng |
|---|---|---|---|
| 1 | Bài test nêu trong việc còn không? | Rõ: không còn | `test/cli/fgos-iron-law-gate.test.mjs` và lệnh `sync-root` bị xoá ở 4b667b497c (2026-12-16); không có trên origin/main a913469eb5 |
| 2 | Bước land hiện nay có chờ khoá seal không? | Rõ: không thấy lời gọi seal nào | `apps/fgos/src/wiring/land.rs` |
| 3 | Tiến trình seal chạy nền có phải thủ phạm không? | Chưa chứng minh, và không dựng lại được vì bài test đã xoá | 3685d1386b (2026-12-13) đã giảm khả năng này: đang có tiến trình giữ khoá thì không mở thêm tiến trình nền (`packages/event-store/rust/src/lifecycle.rs`) |
| 4 | Lỗi "event-seal wait exhausted" còn xảy ra không? | Rõ: còn, ở bài test khác. Discovery ghi là không thấy; điều đó không đúng | `reader_seal_stress::seeded_interleavings_smoke`: 6 đỏ, 22 xanh trong log của các head trên fg-server còn giữ, 2026-12-22 đến 2026-12-24 |
| 5 | Vì sao bài ở dòng 4 đỏ? | Gần rõ, từ đọc mã: chưa đo thời gian giữ khoá | `packages/event-store/rust/tests/reader_seal_stress.rs:240`: bên thứ hai chỉ chờ 5 giây, trong khi bên thứ nhất giữ khoá suốt lúc ghi thêm và đọc qua Git. Máy chậm thì quá 5 giây |
| 6 | Bài ở dòng 4 đã có việc nào nhận chưa? | Rõ: có, p-nga3o36bfv (P1) | "Done when" của việc đó gồm bốn bài test nêu trong ghi chú 2026-12-24, có bài này |
| 7 | Lệnh `events sync` gọi tay cũng chờ 5 giây rồi từ chối: có phải lỗi không? | Chưa thấy lần hỏng thật nào trong log head còn giữ | `apps/fgos/src/wiring/events.rs:359` |
| 8 | Đóng việc hay đổi đề bài? | Rõ: đóng việc, Q1 (q-worrshdigq) | Owner trả lời "A", §5 |

Chưa kiểm: shaper không chạy test nào; log cũ hơn 2026-12-22 của bài ở dòng 4 không còn trong thư mục log của head.

## 4. Quyết định đã chốt

Owner chọn phương án A của Q1 (q-worrshdigq), 2026-12-24: đóng p-rbkxhb3ke4 là `wontfix`. Không tạo D-ID vì không có quyết định thiết kế nào.

## 5. Q&A log

- 2026-12-24, vòng 1: chưa có trao đổi với owner. Shaper kiểm lại bằng chứng của discovery, tìm thấy lỗi còn sống ở dòng 4 và việc đã nhận nó ở dòng 6. Gửi Q1 (q-worrshdigq).
- 2026-12-24, vòng 2: owner trả lời "A" trong khung chat của shaper. Cửa `fgos questions answer` từ chối ghi hộ (`answer-not-owner`), nên câu trả lời được ghi ở đây.

## 6. Thiết kế đã chốt {#design}

Không có: việc được đóng, không có thay đổi mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Phụ lục: kết quả discovery (nguyên văn, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The reported case (sync-root with --acknowledge-iron-law in test/cli/fgos-iron-law-gate.test.mjs) no longer exists. Commit 4b667b497c deleted the sync-root verb, the test and the Node step sealProjectBeforeLand, which called a waiting seal and turned its refusal into the reported message. No seal call was found in the current Rust land wiring. The holder of the seal lock under load was never proven, and the deleted case cannot be run to prove it.

**Open: the missing point**

> A decision on the item's scope: close it as made obsolete by 4b667b497c, or retarget it to seal-lock waits that remain (for example an explicit `events sync`, which waits 5000 ms on event-seal and then refuses event-store-lock-timeout). No failure of a remaining path has been observed in the item or found in this research, so a retargeted item has no failing case or verify command.

**Evidence**

> test/cli/fgos-iron-law-gate.test.mjs - deleted by 4b667b497c (2026-12-16, 'delete approve, sync-root and merge'); the path is not tracked at HEAD 44d43b136a
> src/runner/merge.mjs (removed by 4b667b497c) - sealProjectBeforeLand ran store.seal('project', []) before Land and raised "sealing Work's events before the land failed"
> apps/fgos/src/wiring/land.rs - a search for seal calls in the land wiring found none
> packages/event-store/rust/src/locks.rs:16 - APPEND_WAIT_MS is 5000 ms, also the wait of a non-opportunistic acquire_seal, which refuses 'event-seal wait exhausted'
> apps/fgos/src/wiring/events.rs:483 - `events seal` now answers {busy:true} on event-store-lock-timeout instead of failing
> apps/fgos/src/wiring/events.rs:359 - an explicit `events sync` still waits for the seal lock and passes the refusal on
> apps/fgos/src/invocation_doors.rs:102-107 - a command's end can start a detached `events sync --opportunistic` child, which takes the seal lock; this fits the item's suspected holder but was not reproduced

**Hand-off của discovery**

**Outcome (the item as written)**

> fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load
> 
> 
> # Why
> 
> Trunk flake reported 2026-12-13 at the close of plan 261114-2051: test/cli/fgos-iron-law-gate.test.mjs case 'sync-root with --acknowledge-iron-law on a gated root (no parent) proceeds' (line 283) fails with 'sealing Work's events before the land failed (event-store-lock-timeout: event-seal wait exhausted)' from packages/event-store/rust/src/locks.rs:101-104. Seen twice in full runs under load and once alone at load 29; passes 12/12 alone at low load.
> 
> # Done when
> 
> The cause is established (likely a detached seal child of the previous command holding the seal lock past APPEND_WAIT_MS) and the case passes in a full run under load.
> 
> # Notes
> 
> Cause not established yet. Code is origin/main as of 2026-12-13.

**Open point**

> A decision on the item's scope: close it as made obsolete by 4b667b497c, or retarget it to seal-lock waits that remain (for example an explicit `events sync`, which waits 5000 ms on event-seal and then refuses event-store-lock-timeout). No failure of a remaining path has been observed in the item or found in this research, so a retargeted item has no failing case or verify command.

Source: p-rbkxhb3ke4
