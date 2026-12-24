---
id: ds-ibiixcr5u4
title: "Discovery: Gc of dead runs does not handle the PID-namespace case"
status: open
source:
  - p-lu3paxjjci
created: 2026-12-24
case: wf-run-1798109410932-37db2b2f
---

discussion: open

# Discovery: Gc of dead runs does not handle the PID-namespace case

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24): đã rõ việc này được ghi do đọc nhầm, và không tìm thấy trường hợp thật nào của lỗi mà nó mô tả. Đề nghị đóng việc, không sửa mã.

Đang mở: q-qja2hnvu5f (đóng việc, hay đổi nó thành việc cho ca test nâng cấp). Chưa có câu trả lời thì không đóng gì.

Khi trả lời là đóng: đặt p-lu3paxjjci `wontfix`, ghi quyết định vào §4, land, đặt thảo luận `paused` (không có gì để giao planner).

## 2. Mục tiêu & đề bài

Việc p-lu3paxjjci đòi: dọn run có pid ở namespace khác thì không được giải phóng run còn sống, cũng không giữ run đã chết mãi mãi. Thảo luận cần trả lời: đó có phải lỗi thật không, hay chỉ là phần nợ của một ca test bị ghi nhầm.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| 1 | Việc này từ đâu ra | Rõ: đọc nhầm. Bản soát đề nghị "Open one row for the PID-namespace gc case (criterion 11 debt)" của kế hoạch full-gate-green-under-load. "gc" ở đó là `git gc` chạy nền trong ca test nâng cấp. Dòng việc lại ghi kế hoạch land-and-disk-reliability (chỉ có tiêu chí 1-9) và hiểu thành dọn run | `plans/reports/plan-audit-261211-0830-group-a.md` mục 1 (chưa commit, chỉ có ở main checkout); `plans/261208-1033-full-gate-green-under-load/plan.md` tiêu chí 11; `test/rust-host/fgctl-upgrade.test.mjs:721` |
| 2 | Dọn run có giữ mãi run chết vì namespace không | Không thấy trường hợp nào. Adopt chỉ hỏi bản ghi của agent khi domain là `best-effort`; domain `kernel` được phán qua gate | `packages/run-supervisor/rust/src/adopt.rs`: `adopt_one`, `best_effort_agent` |
| 3 | Số liệu thật | 5.995 attempt có supervisor binding: mọi gate và supervisor ghi namespace của máy chủ. 2.377 attempt `best-effort`: agent đều ở namespace máy chủ. 3.618 attempt `kernel`: agent ở namespace riêng, nhưng adopt không dùng bản ghi đó | Đọc `.fgos/assignments` của main checkout, fg-server2, 2026-12-24 |
| 4 | Có giải phóng nhầm run còn sống không | Luật hiện tại: khác namespace mà không có anchor đã chết thì là `unknown`, tức là giữ | `packages/process/rust/src/facts.rs`, hàm `judge`; `docs/platform/process/spec.md` |
| 5 | Nợ của ca test nâng cấp | Còn một phần: bước quét vẫn từ chối khi có tiến trình bị ẩn hoàn toàn. Đã nhẹ đi nhờ quét lại trước khi từ chối (f9e70d6a3d, c6081fa263). Owner đã chọn không thêm tuỳ chọn quét trong kế hoạch 261204-0915 (q-hpop5mji6y). p-k4tf5aerpc đã `done`. Lệnh quét nay nhận `--process-table` (3cb27baa8e), nhưng bước kiểm tra lúc nâng cấp không truyền nó | `packages/holder-lock/rust/src/route.rs`; không có `--process-table` trong `packages/distribution` |
| 6 | Run đã chết mà vẫn mở | Có thật, nguyên nhân khác: 18 attempt từ trước lần khởi động máy gần nhất có `receipt.json` mà không có `closed.json`; 12 cái có host binary đã bị xoá nên bước kết thúc không chạy được. Đã mở việc riêng p-lwl774so4o | Như dòng 3 |
| 7 | Chưa kiểm | Số liệu đọc từ file, trong sandbox; chưa chạy adopt thật trên máy chủ. Chưa xem fg-server và các project khác | |

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1: đã hỏi owner q-qja2hnvu5f: A. Đóng việc (đề nghị); B. Giữ, đổi thành việc cho ca test nâng cấp. Chưa trả lời.

## 6. Thiết kế đã chốt {#design}

Không có thiết kế: phương án đề nghị là không sửa mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có, trừ khi owner chọn B.
