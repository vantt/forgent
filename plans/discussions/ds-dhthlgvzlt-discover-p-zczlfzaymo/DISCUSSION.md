---
id: ds-dhthlgvzlt
title: "Discovery: Make the root-into-main merge-gate test independent of wall-clock under load"
status: open
source:
  - p-zczlfzaymo
created: 2026-12-24
case: wf-run-1798093145749-116aa347
---

# Discovery: Make the root-into-main merge-gate test independent of wall-clock under load

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24): đã đối chiếu bằng chứng của discovery với mã, lịch sử Git và bản ghi các lần chạy test. Bài test mà việc này đòi sửa đã bị xoá cùng đường đưa code lên main (land) cũ viết bằng Node. Điều nó kiểm nay có test Rust riêng, không chờ theo đồng hồ. Shaper đề xuất đóng việc.

Còn mở: Q1 (q-kz2ag7jzdm), đóng việc hay đổi đề bài.

## 2. Mục tiêu & đề bài

Một lần phát hành từ main không được dừng vì một bài test phụ thuộc tốc độ máy. Bài test `test/direct/merge-gate.test.mjs:131` kiểm rằng trong lúc land chạy bước kiểm tra lâu, nó giữ lượt đưa code lên main (merge slot) nhưng không khoá thư mục làm việc chính (main checkout), để các lệnh fgos khác vẫn chạy được. Bài test chờ tối đa 20 giây cho bước kiểm tra khởi động; máy nặng tải hoặc gần đầy đĩa thì quá giờ và báo 'verify never started'. Câu hỏi của thảo luận: khi bài test đó không còn, còn gì đáng làm không?

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Tình trạng | Bằng chứng |
|---|---|---|---|
| 1 | Bài test hay đỏ còn không? | Rõ: không còn | Cả file bị xoá ở commit 4b667b497c (2026-12-16), cùng `src/runner/merge.mjs` mà nó gọi |
| 2 | Land còn chạy bước kiểm tra lâu trong lúc giữ lượt không? | Rõ: không | `packages/land/rust/src/land.rs:1886`; test `packages/land/rust/tests/land.rs:272` |
| 3 | Land đang giữ lượt thì main checkout có rảnh không, và có test không? | Rõ: có. Test lấy khoá main checkout với thời gian chờ bằng 0 trong khi một land đang giữ lượt, và lấy được | `packages/git/rust/tests/land.rs:296` |
| 4 | Lượt có thật sự chặn land thứ hai không, và có test không? | Rõ: có, chờ bằng 0 | `packages/git/rust/tests/land.rs:219`, `:250` |
| 5 | Các test thay thế có xanh khi chạy thật không? | Rõ trong phạm vi bản ghi, xem dưới bảng | `.fgos/runtime/test-affected-runs.jsonl` của main checkout |
| 6 | Còn test land nào khác hay đỏ khi nặng tải không? | Rõ: có một, đã là việc riêng p-nnb5zlde5n; không thuộc việc này | `packages/land/rust/tests/land.rs:1539` |
| 7 | Đóng việc hay đổi đề bài? | Mở: Q1 (q-kz2ag7jzdm) | |

Kết quả chạy thật (đọc từ bản ghi, shaper không tự chạy). Mã và test của `packages/land/rust` và `packages/git/rust` ở cả ba bản dưới đây giống hệt nhánh này:

- 2026-12-23T22:10Z, bản 8a5d07b227, tải máy 21 lúc bắt đầu: toàn bộ test Rust xanh.
- 2026-12-24T02:00Z, bản 778d3f3682, tải máy 6: toàn bộ test Rust xanh.
- 2026-12-24T05:49Z, bản 50dd7fe689, tải máy 90: 5 nhóm test khác đỏ; `fgos-git --test land` và `fgos-land --test land` không nằm trong số đó.

Chưa kiểm: phiếu phát hành c-459533-1796938425997 không có ở main checkout trên máy này, nên lỗi gốc chỉ biết qua lời ghi trong đề bài và trong kết quả discovery.

Thành phần sở hữu hành vi này: `land` (`fgos coding authority locate`).

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1: gửi Q1 (q-kz2ag7jzdm). Thảo luận ds-jieg7xav5m (p-du5zzobkqm) hỏi một câu cùng dạng về một bài test khác bị xoá trong cùng commit; hai việc khác nhau nên hai câu riêng.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.

## Phụ lục: kết quả discovery (nguyên văn, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test named by the item, test/direct/merge-gate.test.mjs, was deleted with approve after the row was opened. Land runs no verify, and no successor test was found by text search.

**Open: the missing point**

> Whether the row has any remaining work: close it as obsolete (recommended), or name a currently existing flaky test or behaviour it should be retargeted to.

**Evidence**

> plans/backlog/p-zczlfzaymo-make-the-root-into-main-merge-gate-test-independent-of-wall-clock-under-load.md:16 - the item targets test/direct/merge-gate.test.mjs:131
> .fgos/runtime/head-tickets/supervisor-forgent/c-459533-1796938425997.log:6636 - the recorded failure is 'verify never started'
> git show 4b667b497c (2026-12-16, ancestor of HEAD) - deletes test/direct/merge-gate.test.mjs, src/verbs/merge/approve.mjs and src/runner/merge.mjs
> packages/land/rust/src/land.rs:1886 - land verifies nothing, so no gate run is part of it

**Hand-off của discovery**

**Outcome (the item as written)**

> Make the root-into-main merge-gate test independent of wall-clock under load
> 
> 
> # Why
> 
> test/direct/merge-gate.test.mjs:131 (verify runs under the trunk merge slot without the main checkout mutex) fails with 'verify never started' after 21 s under load or low disk, and stops releases from main. Same flaky-timing family as done row p-3s3x2sjk7e.
> 
> # Done when
> 
> The test proves the behaviour without a wall-clock wait, and passes under load.
> 
> # Notes
> 
> Evidence: release ticket c-459533-1796938425997, log .fgos/runtime/head-tickets/supervisor-forgent/ line 6630.

**Open point**

> Whether the row has any remaining work: close it as obsolete (recommended), or name a currently existing flaky test or behaviour it should be retargeted to.

Source: p-zczlfzaymo
