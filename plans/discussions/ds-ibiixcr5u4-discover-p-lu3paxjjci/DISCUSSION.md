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

Vòng 2 (2026-12-24): owner bác đề nghị đóng việc ("chưa kiểm thật sao kêu đóng"). Đã thử thật: lỗi có trong mã. Khi chính fgOS chạy trong vùng PID riêng (ví dụ container) và vùng đó mất đi, run dở bị coi là còn chạy mãi, kể cả sau khi máy khởi động lại. Chưa thấy lần nào xảy ra trên fg-server2. Đề nghị đóng việc của vòng 1 đã rút.

Đang mở: câu hỏi Q2 trong kho câu hỏi (thay q-qja2hnvu5f): sửa phần nào. Chưa có câu trả lời thì không đóng và không sửa gì.

## 2. Mục tiêu & đề bài

Việc p-lu3paxjjci đòi: dọn run có pid ở namespace khác thì không được giải phóng run còn sống, cũng không giữ run đã chết mãi mãi. Thảo luận cần trả lời: đó có phải lỗi thật không, hay chỉ là phần nợ của một ca test bị ghi nhầm.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| 1 | Việc này từ đâu ra | Rõ: đọc nhầm. Bản soát đề nghị "Open one row for the PID-namespace gc case (criterion 11 debt)" của kế hoạch full-gate-green-under-load. "gc" ở đó là `git gc` chạy nền trong ca test nâng cấp. Dòng việc lại ghi kế hoạch land-and-disk-reliability (chỉ có tiêu chí 1-9) và hiểu thành dọn run | `plans/reports/plan-audit-261211-0830-group-a.md` mục 1 (chưa commit, chỉ có ở main checkout); `plans/261208-1033-full-gate-green-under-load/plan.md` tiêu chí 11; `test/rust-host/fgctl-upgrade.test.mjs:721` |
| 2 | Dọn run có giữ mãi run chết vì namespace không | Có (vòng 1 kết luận sai). Agent ở vùng riêng dưới một gate `kernel` đã chết: dọn được. Gate ở vùng PID khác: giữ mãi, cả khi `bootId` đã cũ. Agent `best-effort` ở vùng khác mà không có anchor: giữ mãi | Thử ngày 2026-12-24 bằng `fgos internal adopt --probe-only` của bản đang cài, trên bản chép hồ sơ run thật đã đổi vùng PID; bảng ở mục 3a |
| 3 | Số liệu thật | 5.995 attempt có supervisor binding: mọi gate và supervisor ghi namespace của máy chủ. 2.377 attempt `best-effort`: agent đều ở namespace máy chủ. 3.618 attempt `kernel`: agent ở namespace riêng, nhưng adopt không dùng bản ghi đó | Đọc `.fgos/assignments` của main checkout, fg-server2, 2026-12-24 |
| 4 | Có giải phóng nhầm run còn sống không | Không thấy theo luật: khác namespace mà không có anchor đã chết thì là `unknown`, tức là giữ. Chưa thử với tiến trình còn sống thật | `packages/process/rust/src/facts.rs`, hàm `judge`; `docs/platform/process/spec.md` mục 3 |
| 5 | Nợ của ca test nâng cấp | Còn một phần: bước quét vẫn từ chối khi có tiến trình bị ẩn hoàn toàn. Đã nhẹ đi nhờ quét lại trước khi từ chối (f9e70d6a3d, c6081fa263). Owner đã chọn không thêm tuỳ chọn quét trong kế hoạch 261204-0915 (q-hpop5mji6y). p-k4tf5aerpc đã `done`. Lệnh quét nay nhận `--process-table` (3cb27baa8e), nhưng bước kiểm tra lúc nâng cấp không truyền nó | `packages/holder-lock/rust/src/route.rs`; không có `--process-table` trong `packages/distribution` |
| 6 | Run đã chết mà vẫn mở | Có thật, nguyên nhân khác: 18 attempt từ trước lần khởi động máy gần nhất có `receipt.json` mà không có `closed.json`; 12 cái có host binary đã bị xoá nên bước kết thúc không chạy được. Đã mở việc riêng p-lwl774so4o | Như dòng 3 |
| 7 | Vì sao giữ cả khi máy đã khởi động lại | `judge` xét vùng PID trước `bootId`. `process-facts.judge.v1.json` không có ca nào vừa khác vùng PID vừa khác `bootId` | `judge` trong `facts.rs` |
| 8 | Có gặp ngoài đời chưa | Không thấy trên fg-server2: cả 6.033 attempt có supervisor binding đều có gate và domain ở vùng PID của máy chủ. Không tìm thấy tài liệu nào nói fgOS được chạy trong container | Đọc `.fgos/assignments`, 2026-12-24 |
| 9 | Chưa kiểm | Chưa thử trong container thật. Chưa dò được các run đang mở trên máy chủ: sandbox chỉ đọc nên không mở được khoá. Chưa xem fg-server | |

### 3a. Kết quả thử

Bên dò chạy trong sandbox và đóng vai "máy chủ"; mọi pid trong hồ sơ đều đã chết.

| Ca | Kết quả |
|---|---|
| Đối chứng: tất cả cùng vùng PID | dọn được |
| Đối chứng: cùng vùng PID, `bootId` cũ | dọn được |
| `kernel`, gate cùng vùng, agent vùng khác | dọn được |
| `best-effort`, agent vùng khác, có anchor đã chết | dọn được |
| `best-effort`, agent vùng khác, không anchor | giữ mãi |
| Gate vùng khác (`kernel` và `best-effort`) | giữ mãi |
| Gate vùng khác, `bootId` cũ (`best-effort`) | giữ mãi |

"Dọn được" là `needs-adopt`: phép dò coi run đã chết. Các bước đóng không được chạy.

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1: đã hỏi owner q-qja2hnvu5f: A. Đóng việc (đề nghị); B. Giữ, đổi thành việc cho ca test nâng cấp. Chưa trả lời.
- 2026-12-24, vòng 2: owner không đồng ý: "chưa kiểm thật sao kêu đóng". Đã thử thật, rút đề nghị đóng, hỏi lại bằng Q2: A. Sửa ca máy đã khởi động lại (đề nghị); B. Sửa cả ca container khởi động lại; C. Đóng việc.

## 6. Thiết kế đã chốt {#design}

Chưa có. Hướng của phương án A: cùng máy mà `bootId` khác thì là đã chết, xét trước vùng PID.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có, chờ owner chọn.
