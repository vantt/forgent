---
id: ds-2zp4wajcnj
title: "A new Claude CLI version closes session type and mail wake: what is being protected, and how should a new version be accepted"
status: settled
source:
  - p-7r4yxkqx3e
created: 2026-12-24
---

discussion: open

## Hand-off

**Outcome.** fgOS đánh thức được phiên agent rảnh ngay cả khi CLI vừa lên bản mới, không cần ai thêm số bản vào code.

**Constraints.** D1, D2, D3 (§4). Các bước kiểm màn hình hiện có không được nới. Bỏ đường cũ cùng đợt (L10). Bản ghi theo máy, không vào Git; mất bản ghi không làm hỏng việc gõ.

**Non-goals.** Đường socket của Claude, hàng đợi của Codex, hook nhận thư, 89 lần `unknown` cũ, việc CLI tự lên bản.

**Acceptance criteria.**

1. [core] Bản lạ, ô nhập trống: dòng được gửi, không cần sửa code.
2. [core] Bản lạ, đọc lại thấy chữ khác trong ô: không bấm Enter, trả lỗi có tên kèm số bản.
3. [core] Bận, hộp thoại, ô có chữ, màn hình không nhận ra: không gõ, ở mọi bản.
4. [core] Gửi thành công thì bản được ghi; lần sau không đọc lại; mỗi CLI giữ tối đa 5 bản.
5. [core] Không còn danh sách số bản ghi cứng nào quyết định việc gõ lúc chạy.
6. [core][live-proof: supervisor] Trên bản fgOS đã kích hoạt, `session type` đánh thức được một phiên rảnh chạy bản Claude đang cài.

**Kế hoạch phải kiểm trước khi viết code.** Màn hình thật của Claude 2.1.354 trở lên; nơi lưu bản ghi và việc ghi được khi lệnh được gọi từ phiên bị giới hạn quyền; đọc đúng dòng bị ngắt trên màn hình hẹp.

**Rủi ro đã nêu với owner.** Đọc lại không khớp thì dòng đánh thức nằm lại trong ô nhập. Hộp thoại kiểu mới mà fgOS không nhận ra vẫn có thể nhận chữ đã gõ.

**Open questions.** `q-go4um6cucd`: đã trả lời trong chat (D1, D2), kho chưa ghi được; không chặn phần nào.

**Source.** Item `p-7r4yxkqx3e`; thảo luận `ds-2zp4wajcnj`.

# Đánh thức phiên agent khi CLI lên bản mới

## 1. Trạng thái hiện tại

Vòng 4 (2026-12-24). Đã chốt D1, D2, D3; thiết kế ở §6. Bước tiếp theo là owner duyệt chính thức qua kho câu hỏi. Kho vẫn ghi `q-go4um6cucd` (Q1) là mở vì cửa từ chối shaper ghi hộ câu trả lời (§5); câu trả lời đã nằm trong D1 và D2.

## 2. Mục tiêu & đề bài

fgOS đánh thức một phiên agent đang rảnh bằng cách gõ một dòng vào màn hình của nó, qua `fgos session type` hoặc `fgos mailbox send --wake`. Trước khi nhìn màn hình, cả hai so số bản của CLI với một danh sách ghi cứng, và từ chối bản không có trong danh sách. Claude Code tự lên bản mới liên tục, nên sau mỗi lần lên bản, việc đánh thức hỏng cho tới khi có người ghi hình, thêm số bản, phát hành và kích hoạt lại. Mục tiêu theo item nguồn `p-7r4yxkqx3e`: đánh thức được phiên rảnh đang chạy bản CLI đã cài, không cần người sửa danh sách theo từng bản. Owner nêu đề bài khi mở thảo luận (qua phiên supervisor): vì sao cấm gõ vào phiên chạy bản CLI chưa ai thử, và cần bảo vệ cái gì.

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
| 8 | Luật "bản chưa thử thì tắt đường đánh thức chưa được kiểm" là owner duyệt ngày 2026-10-20; nới luật cần owner | owner đã cho hướng trong chat: dùng cả hai, màn hình nặng hơn (D1) | `docs/platform/agent-mailbox/spec.md:816` |
| 9 | CLI khác: agy cài 1.6.3 còn danh sách là 1.5.18, nên cũng lệch (suy từ code, chưa thử gõ). codex 0.166.0, omp 18.11.2, pi 1.3.0 đang khớp | rõ | lệnh `--version`; `terminal/{agy,codex,omp,pi}.rs` |
| 10 | 89 lần khác trả `unknown`: không thuộc nguyên nhân số bản theo tên mã, chưa xem từng lần. Trước commit `ae0a0bdf5f` (2026-12-07), bản lạ cũng trả `unknown` | chưa rõ, ngoài đề bài trừ khi thiết kế chạm tới | cùng nguồn dòng 2 |
| 11 | Các đường đẩy (socket của Claude, hàng đợi của Codex) có danh sách bản riêng, được đo riêng | giả định: ngoài phạm vi | `packages/mailbox/contracts/adapters.v1.json` |
| 12 | Ai phát hiện bản lệch, khi nào | chưa có vai nào được giao: không tìm thấy bộ quan sát định kỳ hay skill nào nêu việc này. Trên thực tế supervisor phát hiện sau khi gõ hỏng: cả 18 ghi nhận trở ngại đều do supervisor ghi. Việc thêm bản làm bằng tay | `core/watcher/definitions/`, `core/skills/`; `.fgos/observe/records`; ba commit thêm bản 2026-12-07, 12-08, 12-20 |
| 13 | Số bản được ghi vào danh sách khi nào, do ai | rõ: ghi tay bằng commit code, sau khi việc đánh thức đã hỏng hoặc trong một đợt thử lại; không có chương trình nào tự ghi. Claude: 2.1.302 (11-25), 332 (11-28), 334 (12-03), 337 (12-07), 339 (12-08), 353 (12-20). Ba commit cuối ghi đồng tác giả Claude Sonnet 5.5; các commit trước không ghi. Căn cứ thêm 339 và 353: một khung màn hình rảnh mỗi bản, chụp bằng tmux | `git log -G'pinned_version'` trên `terminal/claude.rs`; `vectors.json` |
| 14 | Ai giữ danh sách bản đã dùng được | owner chọn: fgOS tự ghi trên từng máy sau khi gõ thành công | D2 |
| 15 | Giữ bao nhiêu bản | chốt (D3): 5 bản dùng gần nhất cho mỗi CLI. Quên một bản chỉ tốn thêm một lần kiểm kỹ, không gây từ chối | thư mục cài Claude trên fg-server2 đang có 5 bản (2.1.353 đến 2.1.357); phiên cũ còn chạy bản cũ |
| 16 | Nơi lưu | để kế hoạch chọn: phải theo máy, không vào Git; chưa kiểm lệnh gọi từ phiên bị giới hạn quyền có ghi được không. File cũ `.fgos/runtime/tool-status.local.json` đã bị bỏ, không dùng lại | `docs/platform/work-state/spec.md:770` |
| 17 | Cần bảo vệ cái gì | ba điều: không trộn vào chữ người đang gõ, không bấm Enter trúng hộp thoại, không chen lúc agent bận. Cả ba đều đọc từ màn hình, không từ số bản; số bản chỉ cho biết cách đọc màn hình đã được thử hay chưa | `pane_io.rs`; `docs/platform/agent-mailbox/spec.md` mục 15.8 |
| 18 | Đã có lần nào đọc sai thật trên bản chưa thử chưa | không tìm thấy ghi nhận nào. Bằng chứng yếu, vì bản chưa thử luôn bị chặn trước khi đọc màn hình | tìm trong `plans/backlog*` và lịch sử `claude.rs`, `pane_io.rs` |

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
| D1 | Quyết định gõ dùng cả màn hình và số bản; màn hình nặng hơn. Màn hình không cho phép thì không gõ ở mọi bản; số bản lạ không tự nó gây từ chối, chỉ làm bước kiểm kỹ hơn. Thay luật 2026-10-20 cho riêng đường gõ vào màn hình | 2026-12-24 |
| D2 | fgOS tự ghi trên từng máy những bản CLI đã gõ thành công; danh sách ghi cứng trong code không còn quyết định việc gõ lúc chạy | 2026-12-24 |
| D3 | Bản ghi giữ 5 bản dùng gần nhất cho mỗi CLI; bản bị bỏ chỉ phải qua bước kiểm kỹ một lần nữa | 2026-12-24 |

## 5. Q&A log

- 2026-12-24, vòng 1. Phiên mở chỉ có tên chủ đề, không có đề bài viết sẵn; đề bài lấy từ item `p-7r4yxkqx3e`, item này đã ghi `source: discussion:ds-2zp4wajcnj`. Tra code, lịch sử và số liệu. Hỏi owner Q1 = `q-go4um6cucd`: chọn A, B hay C.
- 2026-12-24, vòng 2. Owner, trong chat: "sao không dùng cả 2 thông tin để ra quyết định. tất nhiên phải tin màn hình hơn." Đề xuất hướng D. `questions answer` từ chối ghi: có `--dir` thì `answer-not-owner`, không có thì từ chối vì worktree liên kết, dù `can-i` trả `allow`.
- 2026-12-24, vòng 2. Owner, trong chat: "ai, khi nào đang đảm nhận trách nhiệm phát hiện và bảo an này". Trả lời ở §3 dòng 12.
- 2026-12-24, vòng 2. Owner nói rõ câu hỏi: các số bản được hỗ trợ đang ghi nhận khi nào, ai làm. Trả lời ở §3 dòng 13.
- 2026-12-24, vòng 3. Shaper hỏi ai giữ danh sách số bản: A fgOS tự ghi, B ghi tay trong code. Owner: "A".
- 2026-12-24, vòng 3. Owner: "giữ bao nhiêu versions ?". Đề xuất 5 bản gần nhất mỗi CLI, §3 dòng 15.
- 2026-12-24, vòng 4. Shaper trình lại cách chạy và con số 5. Owner: "ok". Chốt D2, D3.
- 2026-12-24, vòng 4. Lần land đầu bị từ chối `land-conflict-aborted`: main có bản mở đầu của thảo luận này (`25276cfc93`), viết sau khi worktree được tạo. Nội dung bản đó đã gộp vào §2 và §3 dòng 17, 18.
- 2026-12-24, vòng 4. Owner, trong chat, sau khi nghe tóm tắt D1, D2, D3 và mức rủi ro cao: "Approve". Nhánh chưa lên main lúc đó, nên trạng thái vẫn là open.
- Đính chính vòng 1: 721 là tổng mọi lần gõ được ghi, không lọc theo ngày, nên 85/721 không phải tỉ lệ của riêng giai đoạn 08/12 đến 24/12.
- 2026-12-24, đính chính kho. Câu trả lời của `q-go4um6cucd` trong kho ghi phương án A ("Tin màn hình, không tin số bản"), do một phiên agent ghi hộ và chọn nhầm. Owner xác nhận lại trong chat: tin màn hình **và** có dùng số bản để quyết định, tức D1. Kho không cho trả lời lần hai; D1 và §6 là quyết định hiệu lực.

## 6. Thiết kế đã chốt {#design}

Theo D1, D2, D3.

`fgos session type` và đường gõ của mailbox đi chung một cửa, `PaneIo::typed_wake`. Cửa này bỏ việc so số bản trước khi nhìn màn hình. Nó nhìn màn hình hai lần như hiện nay; bận, có hộp thoại, ô nhập có chữ hay không nhận ra đều dừng, không gõ gì. Nếu màn hình cho phép, nó hỏi bản ghi trên máy xem bản CLI này đã gõ thành công lần nào chưa. Đã có thì gõ và bấm Enter như hiện nay. Chưa có, hoặc không đọc được số bản, thì gõ chữ, đọc lại ô nhập, và chỉ bấm Enter khi trong ô có đúng một mình dòng vừa gõ. Khi CLI xác nhận đã nhận dòng, fgOS ghi bản đó vào bản ghi. Không khớp thì dừng, trả lỗi có tên kèm số bản, để chữ nguyên trong ô vì xoá có thể mất chữ của người dùng.

Bản ghi giữ 5 bản dùng gần nhất cho mỗi CLI; bản cũ hơn bị bỏ, lần sau gặp lại thì kiểm kỹ một lần nữa. Mất bản ghi hoặc không ghi được không làm hỏng việc gõ. Không đọc được số bản thì không ghi gì.

Danh sách ghi cứng không còn quyết định lúc chạy: bước so ở cửa gõ, bước so theo banner trong `composer_state` và danh sách `typedNudges.*.versions` của mailbox đều bỏ trong cùng đợt. Số bản trong code chỉ còn là nhãn của các khung màn hình dùng để test.

```mermaid
flowchart TD
  A[Yêu cầu gõ] --> B{Màn hình rảnh, ô trống, không hộp thoại?}
  B -- không --> X[Không gõ, trả tên lý do]
  B -- có --> C{Bản này đã gõ thành công trên máy?}
  C -- rồi --> E[Gõ, bấm Enter]
  C -- chưa hoặc không rõ --> D[Gõ, chưa bấm Enter, đọc lại]
  D -- chỉ có dòng vừa gõ --> F[Bấm Enter]
  D -- khác --> Y[Dừng, báo lỗi kèm số bản]
  E --> G{CLI đã nhận?}
  F --> G
  G -- rồi --> H[Ghi bản này, giữ 5 bản gần nhất]
  G -- không rõ --> Z[delivery-unknown, không ghi]
```

Tiêu chí nghiệm thu và phần ngoài phạm vi: xem khối Hand-off.

## 7. Danh mục hạng mục / task {#tasks}

### Cửa gõ dùng màn hình và bản ghi trên máy {#task-typed-wake-gate}

Item `p-7r4yxkqx3e`. Một mảnh duy nhất: cửa gõ, đọc lại ô nhập, bản ghi 5 bản, bỏ danh sách cũ. Theo D1 và §6. Dùng lại phép đọc chữ còn trong ô (`draft_still_in_composer`), nhưng hàm này chỉ báo dòng có mặt, chưa báo có đúng một mình nó; phần đó phải làm thêm, kể cả khi dòng bị ngắt trên màn hình hẹp. Kiểm nháp: `cargo test -p fgos-agent-protocol -p fgos-session-host`, cùng test của crate mailbox.
