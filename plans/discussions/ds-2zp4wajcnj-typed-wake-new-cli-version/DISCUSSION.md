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

Vòng 2 (2026-12-24). Trong chat, owner trả lời Q1 (`q-go4um6cucd`): dùng cả màn hình lẫn số bản để quyết định, tin màn hình hơn. Hướng D ở §3 là cách shaper đề xuất để làm việc đó; chưa chốt D-ID. Owner hỏi thêm ai và khi nào đang phát hiện việc CLI lên bản mới: xem §3 dòng 12. Kho câu hỏi vẫn ghi `q-go4um6cucd` là mở, vì cửa từ chối shaper ghi hộ (§5).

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
| 8 | Luật "bản chưa thử thì tắt đường đánh thức chưa được kiểm" là owner duyệt ngày 2026-10-20; nới luật cần owner | owner đã cho hướng trong chat: dùng cả hai, màn hình nặng hơn; chưa chốt | `docs/platform/agent-mailbox/spec.md:816` |
| 9 | CLI khác: agy cài 1.6.3 còn danh sách là 1.5.18, nên cũng lệch (suy từ code, chưa thử gõ). codex 0.166.0, omp 18.11.2, pi 1.3.0 đang khớp | rõ | lệnh `--version`; `terminal/{agy,codex,omp,pi}.rs` |
| 10 | 89 lần khác trả `unknown`: không thuộc nguyên nhân số bản theo tên mã, chưa xem từng lần. Trước commit `ae0a0bdf5f` (2026-12-07), bản lạ cũng trả `unknown` | chưa rõ, ngoài đề bài trừ khi thiết kế chạm tới | cùng nguồn dòng 2 |
| 11 | Các đường đẩy (socket của Claude, hàng đợi của Codex) có danh sách bản riêng, được đo riêng | giả định: ngoài phạm vi | `packages/mailbox/contracts/adapters.v1.json` |
| 12 | Ai phát hiện bản lệch, khi nào | chưa có vai nào được giao: không tìm thấy bộ quan sát định kỳ hay skill nào nêu việc này. Trên thực tế supervisor phát hiện sau khi gõ hỏng: cả 18 ghi nhận trở ngại đều do supervisor ghi. Việc thêm bản làm bằng tay | `core/watcher/definitions/`, `core/skills/`; `.fgos/observe/records`; ba commit thêm bản 2026-12-07, 12-08, 12-20 |
| 13 | Số bản được ghi vào danh sách khi nào, do ai | rõ: ghi tay bằng commit code, sau khi việc đánh thức đã hỏng hoặc trong một đợt thử lại; không có chương trình nào tự ghi. Claude: 2.1.302 (11-25), 332 (11-28), 334 (12-03), 337 (12-07), 339 (12-08), 353 (12-20). Ba commit cuối ghi đồng tác giả Claude Sonnet 5.5; các commit trước không ghi. Căn cứ thêm 339 và 353: một khung màn hình rảnh mỗi bản, chụp bằng tmux | `git log -G'pinned_version'` trên `terminal/claude.rs`; `vectors.json` |

Các hướng đã cân nhắc:

- **A (khuyến nghị). Tin màn hình, không tin số bản.** Bỏ từ chối theo số bản; số bản chỉ được ghi vào kết quả. Rủi ro còn lại: một bản mới vẽ ô nhập sao cho chữ gõ dở trông như ô trống.
- **B. Máy tự thử bản mới.** Giữ luật cũ, thêm cơ chế và nơi lưu mới; vẫn từ chối trong lúc chờ thử.
- **C. Nhận mọi bản cùng nhánh 2.1.** Sửa ít nhất; lỗi quay lại khi sang 2.2.

- **D (đề xuất vòng 2, theo ý owner). Màn hình quyết định, số bản chọn mức kiểm.**
  - Màn hình không cho phép (bận, có hộp thoại, ô nhập có chữ, không nhận ra): không gõ, ở mọi bản.
  - Màn hình cho phép và bản đã thử: gõ như hiện nay.
  - Màn hình cho phép và bản lạ hoặc không đọc được số bản: gõ dòng chữ nhưng chưa bấm Enter, đọc lại ô nhập, chỉ bấm Enter khi trong ô có đúng một mình dòng đó. Không đúng thì dừng, báo lỗi có tên kèm số bản.
  - Số bản không tự nó gây từ chối; bản lạ được ghi vào kết quả.
  - Phát hiện: chính lần gõ đầu tiên vào bản lạ là lúc phát hiện, do fgOS làm. Chỉ khi bước đọc lại không khớp mới cần báo cho supervisor.
  - Rủi ro còn lại: đọc lại không khớp thì dòng đánh thức nằm lại trong ô nhập; hộp thoại mới mà fgOS không nhận ra vẫn có thể nhận chữ đã gõ; dòng dài bị ngắt trên màn hình hẹp phải đọc đúng.

Lý do khuyến nghị A ở vòng 1 (nay thay bằng D): thứ cần an toàn là ô nhập, và fgOS đã đọc trực tiếp nó. A cũng bớt cơ chế thay vì thêm (RUL104).

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày |
|---|---|---|

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1. Phiên mở chỉ có tên chủ đề, không có đề bài viết sẵn; đề bài lấy từ item `p-7r4yxkqx3e`, item này đã ghi `source: discussion:ds-2zp4wajcnj`. Tra code, lịch sử và số liệu. Hỏi owner Q1 = `q-go4um6cucd`: chọn A, B hay C.
- 2026-12-24, vòng 2. Owner, trong chat: "sao không dùng cả 2 thông tin để ra quyết định. tất nhiên phải tin màn hình hơn." Đề xuất hướng D. `questions answer` từ chối ghi: có `--dir` thì `answer-not-owner`, không có thì từ chối vì worktree liên kết, dù `can-i` trả `allow`.
- 2026-12-24, vòng 2. Owner, trong chat: "ai, khi nào đang đảm nhận trách nhiệm phát hiện và bảo an này". Trả lời ở §3 dòng 12.
- 2026-12-24, vòng 2. Owner nói rõ câu hỏi: các số bản được hỗ trợ đang ghi nhận khi nào, ai làm. Trả lời ở §3 dòng 13.
- Đính chính vòng 1: 721 là tổng mọi lần gõ được ghi, không lọc theo ngày, nên 85/721 không phải tỉ lệ của riêng giai đoạn 08/12 đến 24/12.

## 6. Thiết kế đã chốt {#design}

Chưa có; viết sau khi có hướng.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
