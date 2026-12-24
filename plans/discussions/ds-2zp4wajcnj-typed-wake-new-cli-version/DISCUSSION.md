---
id: ds-2zp4wajcnj
title: "An idle agent session on a CLI version nobody has tested cannot be woken by typing into its pane"
status: open
source:
  - p-7r4yxkqx3e
created: 2026-12-24
---

discussion: open

# Đánh thức phiên agent khi CLI lên bản mới

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24). Đã tra xong hiện trạng. Chưa chốt điểm nào. Đang chờ owner chọn hướng: `q-go4um6cucd` (Q1). Nếu câu hỏi tới hạn mặc định mà chưa có trả lời, phương án A là hướng tạm để viết tiếp, không phải quyết định.

## 2. Mục tiêu & đề bài

fgOS đánh thức một phiên agent đang rảnh bằng cách gõ một dòng vào màn hình của nó, qua `fgos session type` hoặc `fgos mailbox send --wake`. Trước khi nhìn màn hình, cả hai so số bản của CLI với một danh sách ghi cứng, và từ chối bản không có trong danh sách. Claude Code tự lên bản mới liên tục, nên sau mỗi lần lên bản, việc đánh thức hỏng cho tới khi có người ghi hình, thêm số bản, phát hành và kích hoạt lại. Mục tiêu theo item nguồn `p-7r4yxkqx3e`: đánh thức được phiên rảnh đang chạy bản CLI đã cài, không cần người sửa danh sách theo từng bản.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Bản đang cài trên fg-server2 không được nhận: Claude 2.1.357, danh sách tới 2.1.353 | rõ | `claude --version`; `packages/agent-protocol/rust/src/terminal/claude.rs` |
| 2 | Mức độ: 85 trên 721 lần `session type` được ghi lại bị từ chối `untested-cli-version`, từ 2026-12-08 đến 2026-12-24 (tổng 721 không lọc theo ngày) | rõ | `.fgos/observe/records`, `fgos.coordination.act` = `type` |
| 3 | Lỗi lặp lại, vá từng bản không giữ được: `p-ljatpf2sfr` (2.1.333), `p-hegep72cd2` (2.1.337), rồi 2.1.339, 2.1.353 | rõ | hai item đã đóng; commit `1417d10765`, `1690aef179` |
| 4 | Số bản bị chặn ở ba chỗ: `PaneIo::typed_wake`, `Terminal::composer_state` (khi banner còn trên màn hình), `nudge_channels_for` của mailbox | rõ | `pane_io.rs:104`, `terminal/mod.rs:392`, `adapters/mod.rs:463` |
| 5 | Sau bước so số bản vẫn còn: hai lần nhìn thấy phiên rảnh, không hộp thoại, ô nhập trống; gõ; xác nhận đã gửi. Màn hình không nhận ra thì `unknown`, không gõ | rõ | `pane_io.rs`, `claude.rs` |
| 6 | Khung ô nhập giống nhau ở 5 bản đã ghi hình (2.1.332, 334, 337, 339, 353) | rõ | `packages/agent-protocol/contracts/fixtures/terminal/claude/idle-empty-*.txt` |
| 7 | Màn hình 2.1.354 đến 2.1.357 có đọc đúng không | chưa kiểm | chưa có bản ghi hình nào; kế hoạch phải ghi |
| 8 | Luật "bản chưa thử thì tắt đường đánh thức chưa được kiểm" là owner duyệt ngày 2026-10-20; nới luật cần owner | chờ `q-go4um6cucd` | `docs/platform/agent-mailbox/spec.md:816` |
| 9 | CLI khác: agy cài 1.6.3 còn danh sách là 1.5.18, nên cũng lệch (suy từ code, chưa thử gõ). codex 0.166.0, omp 18.11.2, pi 1.3.0 đang khớp | rõ | lệnh `--version`; `terminal/{agy,codex,omp,pi}.rs` |
| 10 | 89 lần khác trả `unknown`: không thuộc nguyên nhân số bản theo tên mã, chưa xem từng lần. Trước commit `ae0a0bdf5f` (2026-12-07), bản lạ cũng trả `unknown` | chưa rõ, ngoài đề bài trừ khi thiết kế chạm tới | cùng nguồn dòng 2 |
| 11 | Các đường đẩy (socket của Claude, hàng đợi của Codex) có danh sách bản riêng, được đo riêng | giả định: ngoài phạm vi | `packages/mailbox/contracts/adapters.v1.json` |

Các hướng đã cân nhắc:

- **A (khuyến nghị). Tin màn hình, không tin số bản.** Bỏ từ chối theo số bản; số bản chỉ được ghi vào kết quả. Rủi ro còn lại: một bản mới vẽ ô nhập sao cho chữ gõ dở trông như ô trống.
- **B. Máy tự thử bản mới.** Giữ luật cũ, thêm cơ chế và nơi lưu mới; vẫn từ chối trong lúc chờ thử.
- **C. Nhận mọi bản cùng nhánh 2.1.** Sửa ít nhất; lỗi quay lại khi sang 2.2.

Vì sao khuyến nghị A: thứ cần an toàn là ô nhập, và fgOS đã đọc trực tiếp nó. A cũng bớt cơ chế thay vì thêm (RUL104).

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày |
|---|---|---|

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1. Phiên mở chỉ có tên chủ đề, không có đề bài viết sẵn; đề bài lấy từ item `p-7r4yxkqx3e`, item này đã ghi `source: discussion:ds-2zp4wajcnj`. Tra code, lịch sử và số liệu. Hỏi owner Q1 = `q-go4um6cucd`: chọn A, B hay C.

## 6. Thiết kế đã chốt {#design}

Chưa có; viết sau khi có hướng.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
