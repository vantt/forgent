---
id: ds-ibiixcr5u4
title: "Discovery: Gc of dead runs does not handle the PID-namespace case"
status: settled
source:
  - p-lu3paxjjci
created: 2026-12-24
case: wf-run-1798109410932-37db2b2f
---

discussion: open

# Discovery: Gc of dead runs does not handle the PID-namespace case

## Hand-off

**Kết quả.** Khi vùng PID chứa một run đã mất (container khởi động lại hoặc bị thay, hay máy đã khởi động lại), lần dọn kế tiếp đóng được run đó. Run còn sống không bao giờ bị đóng nhầm.

**Ràng buộc.**
- Không thêm cơ chế, file trạng thái hay khoá cấu hình mới: dùng khoá `attempt.lock` đã có.
- Không chứng minh được thì vẫn giữ. Máy khác (khác cả tên máy và `bootId`) vẫn là `unknown`.
- Chỉ áp dụng cho Linux; Windows và macOS giữ nguyên hành vi.

**Ngoài phạm vi.** Run có host binary đã bị xoá (p-lwl774so4o); bản ghi phiên và các khoá không thuộc một run; ca test nâng cấp; hỗ trợ chính thức việc chạy fgOS trong container.

**Tiêu chí nghiệm thu.**
1. [core] Cùng tên máy, `bootId` đã cũ: run được coi là đã chết dù bản ghi ở vùng PID nào. Có ca trong `process-facts.judge.v1.json`.
2. [core] Cùng `bootId`, vùng PID của gate đã mất, `attempt.lock` trống: lần dọn đóng được run, cả khi tên máy đã đổi, với cả `linux-gate` và `linux-pgroup`. Chứng minh bằng test dùng hai vùng PID thật.
3. [core] Gate ở vùng PID khác còn sống: run được giữ và không tiến trình nào bị dừng. Chứng minh bằng test với gate sống thật.
4. [core] Khác cả tên máy và `bootId`: vẫn giữ.
5. [core] Trước khi land, thử với container thật trên một project thử: bắt đầu run, khởi động lại container, rồi thay container; cả hai lần run cũ được đóng. Khi container cũ còn chạy thì run của nó được giữ. Kết quả ghi vào báo cáo của plan.

**Điểm còn mở cho planner.** Ai được chạy phép thử Docker ở tiêu chí 5 (sandbox của shaper không dùng được Docker); chỗ đặt luật để `adopt` và luật miền của holder trước (`predecessor.rs`) dùng chung một phán đoán.

**Nguồn.** p-lu3paxjjci.

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-24): owner chọn sửa cả ca container khởi động lại (q-qkgrnpxv6a). Thiết kế đã xong, dùng khoá sẵn có. Đang chờ owner duyệt kết quả và tiêu chí ở phần Hand-off.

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
| 10 | Có dấu hiệu nào chứng minh gate ở vùng PID khác đã chết | Có: gate giữ `attempt.lock` tới khi nó thoát, và khoá của nhân thấy được qua mọi vùng PID trên cùng máy. Từ sandbox (vùng PID khác): khoá của run đang sống báo đang giữ, khoá của hai run đã chết báo trống | `packages/run-supervisor/rust/src/gate/unix.rs`, `held_locks`; thử 2026-12-24 |
| 11 | Khoá trống có đủ cho mức `best-effort` không | Gần đủ. Gate chết thì agent bị nhân dừng theo (`die_with_parent`). Lệnh con mà agent đã gọi có thể còn chạy nếu gate chết đột ngột trong lúc container cũ vẫn chạy | `gate/unix.rs`, `MappedControl` |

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

- **D1 (owner, q-qkgrnpxv6a, 2026-12-24).** Sửa cả ca container khởi động lại, không chỉ ca máy khởi động lại. Lý do: có run bị giữ mãi khi dùng fgOS trong container.
- **D2 (shaper).** Cùng tên máy mà `bootId` khác là đã chết, xét trước vùng PID. Lý do: không tiến trình nào sống qua lần khởi động lại máy.
- **D3 (shaper).** Trên Linux, cùng `bootId` và `attempt.lock` trống là bằng chứng gate đã chết, dù khác vùng PID hay tên máy. Lý do: gate giữ khoá tới khi thoát, và cùng `bootId` nghĩa là cùng một nhân. Đã loại cách quét inode vùng PID: container mới không thấy tiến trình của container cũ.
- **D4 (shaper, chờ owner duyệt).** Áp dụng D3 cho cả `best-effort`, chấp nhận rủi ro ở mục 3 dòng 11. Lý do: container thường không cho tạo vùng PID con nên rơi vào mức này; bỏ nó thì D1 gần như không có tác dụng.

## 5. Q&A log

- 2026-12-24, vòng 1: đã hỏi owner q-qja2hnvu5f: A. Đóng việc (đề nghị); B. Giữ, đổi thành việc cho ca test nâng cấp. Chưa trả lời.
- 2026-12-24, vòng 2: owner không đồng ý: "chưa kiểm thật sao kêu đóng". Đã thử thật, rút đề nghị đóng, hỏi lại bằng Q2: A. Sửa ca máy đã khởi động lại (đề nghị); B. Sửa cả ca container khởi động lại; C. Đóng việc.
- 2026-12-24, vòng 3: owner chọn B, "Sửa cả ca container khởi động lại". Phương án B có hứa thử trong container thật trước khi lập kế hoạch; shaper không dùng được Docker nên việc đó thành tiêu chí 5, phải đạt trước khi land.

## 6. Thiết kế đã chốt {#design}

Khi dọn một run Linux, sau khi đã thấy `attempt.lock` trống:

| Bản ghi của gate so với bên dọn | Kết luận |
|---|---|
| Cùng tên máy, khác `bootId` | đã chết |
| Cùng `bootId`, cùng vùng PID | như hiện nay |
| Cùng `bootId`, khác vùng PID hoặc khác tên máy | đã chết, vì khoá trống |
| Khác tên máy và khác `bootId` | không biết: giữ |

Khoá đang có người giữ thì run còn chạy, như hiện nay. Luật khoá chỉ dùng ở nơi đang xét khoá của chính run đó; hàm `judge` chung chỉ đổi thứ tự xét `bootId`.

Trường hợp xấu nhất: hai container cùng mở một project, gate trong container cũ bị dừng đột ngột (ví dụ hết RAM) mà container đó vẫn chạy. Khi đó run bị đóng trong lúc một lệnh con của agent có thể còn ghi file.

## 7. Danh mục hạng mục / task {#tasks}

- Luật `bootId` và ca kiểm hợp đồng (tiêu chí 1, 4).
- Luật khoá trống khi dọn run (tiêu chí 2, 3).
- Thử với container thật (tiêu chí 5).
