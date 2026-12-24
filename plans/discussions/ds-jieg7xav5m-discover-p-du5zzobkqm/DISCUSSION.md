---
id: ds-jieg7xav5m
title: "Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load"
status: paused
source:
  - p-du5zzobkqm
created: 2026-12-24
case: wf-run-1798090926396-6b64a45d
---

# Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load

discussion: open

## Hand-off

Không có gì để lập kế hoạch. Owner chọn đóng việc p-du5zzobkqm (2026-12-24): bài test cần sửa đã bị xoá. Thảo luận dừng tại đây; ds-vtpwbarjpr dừng cùng vì trùng.

- Không làm: thêm test cho cảnh ghép ở §3 dòng 6.
- Mở lại khi: có commit làm tay trên main bị mất hoặc bị đẩy lên lén trong lúc land.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24): đã đối chiếu bằng chứng của discovery với mã và lịch sử Git. Bài test mà việc này đòi sửa đã bị xoá cùng đường land cũ viết bằng Node. Đường land Rust hiện nay đã có test cho cảnh nhánh đích bị dời giữa chừng, sắp thứ tự bằng tín hiệu chứ không bằng thời gian chờ. Owner đã chọn đóng việc.

Thảo luận ds-vtpwbarjpr là lượt discovery thứ hai của cùng việc này, với cùng đề xuất; nó được hỏi chung ở đây để owner chỉ trả lời một lần.

Không còn điểm mở. Q1 (q-qmw7pu7nek, thay q-vuruappxhi): phương án A, đóng việc.

## 2. Mục tiêu & đề bài

Cổng kiểm tra đầy đủ không được đỏ vì một bài test phụ thuộc tốc độ máy. Ngày 2026-12-10 một bài test của bước đưa code lên main (land) đỏ hai lần trên một nhánh chỉ sửa tài liệu: nó chờ cố định 1,5 giây rồi mới tạo commit chen ngang, và máy đang nặng tải thì land chưa kịp đọc nhánh đích. Việc này đòi thay thời gian chờ bằng một tín hiệu quan sát được. Câu hỏi của thảo luận: khi bài test đó không còn, còn gì đáng làm không?

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Tình trạng | Bằng chứng |
|---|---|---|---|
| 1 | Bài test hay đỏ còn không? | Rõ: không còn | `test/runner/land-vs-manual-commit.test.mjs` bị xoá cả file ở commit 4b667b497c (2026-12-16), cùng đường land Node mà nó kiểm |
| 2 | Hành vi cũ (land bị từ chối `land-target-changed`) còn đúng không? | Rõ: không, land nay đọc lại nhánh đích và làm lại | `packages/land/rust/src/land.rs:1791-1797` |
| 3 | Cảnh nhánh đích dời trước khi land giữ được lượt có test không? | Rõ: có, chen ngang ngay trước lệnh `merge-tree` của land, không dùng thời gian chờ | `packages/land/rust/tests/land.rs:461`, `:488` |
| 4 | Cảnh nhánh đích dời ngay trước khi ghi có test không? | Rõ: có, chen ngang tại điểm `land-before-cas` | `packages/git/rust/tests/land.rs:499` |
| 5 | Commit làm tay trên main ở máy có bị mất hoặc bị đẩy lên lén không? | Rõ: không, land từ chối `land-target-ahead` | `packages/land/rust/tests/land.rs:1337` |
| 6 | Có test nào ghép 3 và 5, tức commit làm tay chỉ ở máy, chen đúng giữa lúc land đọc và lúc giữ lượt không? | Rõ: không thấy trong hai file test land; từng nửa đã có test riêng | Đọc các test ở dòng 3 và 5. Ở dòng 3 commit chen ngang cũng đã lên remote |
| 7 | Đóng việc hay đổi đề bài sang chỗ trống ở dòng 6? | Rõ: đóng việc, Q1 (q-qmw7pu7nek) | Owner trả lời "A", §5 |

Kết quả chạy thật (đọc từ `.fgos/runtime/test-affected-runs.jsonl` của main checkout trên fg-server, shaper không tự chạy):

- 2026-12-24T02:00Z, bản 778d3f3682: toàn bộ test Rust xanh (`cargoStatus` 0).
- 2026-12-24T05:49Z, bản 50dd7fe689, tải máy 90 lúc bắt đầu: 5 nhóm test khác đỏ, hai nhóm test land (`fgos-land --test land`, `fgos-git --test land`) không nằm trong số đó.
- 2026-12-24T06:44Z, bản 982e94758e: 3 nhóm test khác đỏ, hai nhóm test land không nằm trong số đó.
- Mã và test của `packages/land/rust` và `packages/git/rust` ở ba bản trên giống hệt bản hiện tại của nhánh này.
- Từ 2026-12-19 đến nay hai nhóm test land chỉ đỏ một lần (2026-12-21T05:28Z, cùng 81 nhóm đỏ một lượt); chạy lại cùng bản mã sau 11 phút thì xanh. Các lượt trước 2026-12-19 không ghi tên nhóm đỏ.

Chưa kiểm: cảnh ghép ở dòng 6 chưa từng được chạy thử; kết luận về nó là từ đọc mã.

## 4. Quyết định đã chốt

Owner chọn phương án A của Q1 (q-qmw7pu7nek), 2026-12-24: đóng p-du5zzobkqm là `wontfix`, dừng ds-jieg7xav5m và ds-vtpwbarjpr. Không tạo D-ID vì không có quyết định thiết kế nào.

## 5. Q&A log

- 2026-12-24, vòng 1: chưa có trao đổi với owner. Supervisor nhắn rằng việc này có hai thảo luận mở và đề nghị hỏi chung một câu. Gửi Q1 (q-vuruappxhi).
- 2026-12-24, vòng 1, owner hỏi lại: "đã kiểm tra chắc chắn chưa mà yêu cầu đóng". Lúc gửi Q1 shaper mới đọc mã. Đã bổ sung kết quả chạy thật ở §3; đề xuất không đổi. Owner chưa chọn phương án.
- 2026-12-24, vòng 1: câu hỏi trong kho vẫn ghi "chưa chạy các test này", nên thay q-vuruappxhi bằng q-qmw7pu7nek, có kết quả chạy thật; phương án và đề xuất giữ nguyên.
- 2026-12-24, vòng 2: owner trả lời "A" trong khung chat của shaper. Cửa `fgos questions answer` từ chối ghi hộ (`answer-not-owner`), nên câu trả lời được ghi ở đây.

## 6. Thiết kế đã chốt {#design}

Không có: việc được đóng, không có thay đổi mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Phụ lục: kết quả discovery (nguyên văn, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test the item asks to fix was deleted with the Node Land runner, and Rust tests now cover a target that moves before the slotted prepare without a timed wait. Recommend closing the row as obsolete.

**Open: the missing point**

> What p-du5zzobkqm should become now that its test is gone: close the row as obsolete (recommended), or re-scope it to a named gap in the Rust land proofs. The tree has no test that its 'Done when' can be applied to.

**Evidence**

> test/runner/land-vs-manual-commit.test.mjs - does not exist at HEAD 53949ad407
> commit 4b667b497c (2026-12-16) - deleted that test while removing the Node Land runner and the approve/merge verbs; the item was created 2026-12-10
> packages/land/rust/tests/land.rs:441 - a before-merge-tree script moves the target between the attempt's read and its slotted prepare, ordered by the land itself and not by a sleep
> packages/land/rust/tests/land.rs:461 - a target that moves once is read again and the land is delivered
> packages/land/rust/tests/land.rs:488 - a target that moves on every attempt ends in land-retries-exhausted with nothing landed
> packages/land/rust/src/land.rs:1795 - the current land treats land-target-changed as TargetMoved and retries, so the old test's expected rejection is no longer the behaviour

**Hand-off của discovery**

**Outcome (the item as written)**

> The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load
> 
> 
> # Why
> 
> test/runner/land-vs-manual-commit.test.mjs 'without the hook (raw git outside fgOS), a manual commit that slips in before the land is detected by the CAS' commits after sleep(1500) and expects the land to have read the trunk tip first. In the full gate ticket c-1063-1796870563500 (2026-12-10, tip 01fe354d1e, a docs-only branch) it failed twice with 'Missing expected rejection' at 10.9 s and 5.0 s, against about 1.75 s in the 20 earlier passing gates; no land-path code changed between them. Under load the land reads the tip after the manual commit, sees no change and merges, so a docs-only branch's full gate goes red.
> 
> # Done when
> 
> The test orders the manual commit after the land has read the trunk tip by an observable signal (not a wall-clock sleep), and passes under the full gate at --test-concurrency=6 on a loaded machine.
> 
> # Notes
> 
> Found by the heads-records-and-doctor lead while closing phase 6. Gate log: .fgos/runtime/head-tickets/lead-forgent-261209-0854-heads-ece48/c-1063-1796870563500.log.

**Open point**

> What p-du5zzobkqm should become now that its test is gone: close the row as obsolete (recommended), or re-scope it to a named gap in the Rust land proofs. The tree has no test that its 'Done when' can be applied to.

Source: p-du5zzobkqm
