---
id: ds-leptpmztsc
title: "Discovery: A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c"
status: open
source:
  - p-cf1280a6
created: 2026-12-24
case: wf-run-1798124120107-a97491cc
---

# Discovery: A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c

## 1. Trạng thái hiện tại

Cập nhật 2026-12-28 10:30 (+07), trên máy fg-server2. Miền: coding.

- **Vừa có:** chủ dự án trả lời q-iatdxqpqcq (có đóng việc này vì lỗi đã được sửa không): "Chạy thử một lượt thật rồi mới đóng".
- **Lượt thử đã qua:** chủ dự án tự chạy lúc 10:21, unit-run-1798428096307-bb0d5da8 (chi tiết ở mục 7).
- **Đang chờ:** đóng p-cf1280a6. Cửa backlog từ chối (`transition-not-allowed`, điều kiện `plan-closed`) cho tới khi plans/261014-1710-herdr-inline-prompt-delivery/plan.md ghi p-cf1280a6 ở `source`. Người viết thảo luận không được sửa file đó, nên đã nhờ phiên giám sát.
- **Không còn câu hỏi nào chờ chủ dự án.**
- **Thiếu hồ sơ:** vòng thảo luận trước nằm ở commit 45ec67b0 của nhánh này trên máy fg-server. Commit đó không có trên fg-server2, và origin không có nhánh này. Phần dựng lại bên dưới lấy từ nội dung câu hỏi trong kho câu hỏi, không phải từ bản gốc. Khi land phải so với bản ở fg-server nếu nó còn.

### Kết quả của bước discovery (2026-12-24)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A later plan records codex blocking on `WARNING: TERM is set to "dumb". Continue anyway? [y/N]:` in confined panes, and current code gives a terminal agent the pane's own TERM. That is a likely explanation of the 2026-10-09 stop, not a proven one, and no missing-hooks cause was found. The item's Done-when still asks for the dialog text from a real recurrence.

**Open: the missing point**

> Whether the 2026-10-09 stop was the TERM=dumb warning. Either capture the dialog text from a real recurrence, or have the owner decide to close the row as covered by the pane TERM handling, which does not meet the current Done-when. Also, the row tells the reader to open the failure record's `screen` field, and no such field or 40-line tail was found in the current code.

**Evidence**

> plans/backlog/p-cf1280a6-a-codex-council-seat-in-a-worktree-without.md:14 - seen once on 2026-10-09, not reproduced, cause unknown; open on recurrence and read the `screen` field
> plans/261014-1710-herdr-inline-prompt-delivery/plan.md:18 - launcher exported TERM=dumb into confined panes, causing codex to block on `TERM is set to "dumb". Continue anyway? [y/N]:`
> plans/261014-1710-herdr-inline-prompt-delivery/plan.md:57 - plan status done; criterion 'confined launches preserve the pane's own TERM' is checked
> packages/run-supervisor/rust/src/gate/unix.rs:667-676 - a terminal launch appends the pane's own TERM, COLORTERM and HERDR_* after the configured env
> packages/execution/engine/src/transport_round/round.rs:45-64 - the controller's TERM and HERDR_* are removed from the agent env
> packages/agent-protocol/contracts/fixtures/terminal/codex/hooks-review.txt:1-7 - the recorded codex hooks dialog is a numbered menu and has no `Continue anyway? [y/N]`
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:271-273 - the 40-line capture was `screenTail` in src/runner/dispatch/herdr-round.mjs, commit 0eb9dfe64; that path no longer exists and a search of packages found no `screenTail`
> packages/execution/engine/src/steps/settle_attempt.rs:241-246 - the stop message keeps the last 6 non-empty screen lines
> packages/execution/engine/src/steps/settle_attempt.rs:727-740 - the visible screen stands in for stdout when the stdout capture is empty
> packages/execution/engine/src/transport_round/round.rs:9 - a failed attempt keeps its pane

## 2. Mục tiêu & đề bài

Ngày 2026-10-09 một ghế codex của lượt council-lite, chạy trong worktree không có hook của dự án, dừng ở `Continue anyway? [y/N]` và không chạy tiếp. Cần biết điều gì đã hỏi câu đó, và có một lượt chạy có tên chứng minh ghế codex không còn dừng ở đó, để đóng được p-cf1280a6 mà không phải chờ vô hạn một lần tái diễn.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Câu hỏi đến từ cảnh báo `TERM is set to "dumb"` của codex | Gần chắc, chưa chứng minh cho đúng lần 2026-10-09 | plans/261014-1710-herdr-inline-prompt-delivery/plan.md:18; vòng trước báo đã dựng lại được câu này (theo q-iatdxqpqcq, chưa kiểm lại ở vòng này) |
| Mã hiện tại không đưa TERM của phiên gọi vào agent trong pane | Rõ | packages/execution/engine/src/transport_round/round.rs:57; packages/run-supervisor/rust/src/gate/unix.rs:667; bài kiểm packages/execution/engine/tests/transport_round.rs:772 |
| Một lượt codex thật trong pane, gọi từ phiên có TERM=dumb, chạy hết | Rõ: qua, không có câu hỏi nào | unit-run-1798428096307-bb0d5da8 |
| Worktree không có hook của dự án | Rõ: `.codex/` không được git theo dõi, nên worktree liên kết không có nó | `git ls-files .codex` rỗng; worktree này không có `.codex/` |
| Codex trong pane có thể dừng vì hộp thoại khác (duyệt hook) | Không xảy ra ở lượt thử; fgOS đã ghi sẵn 32 mục tin cậy hook | `visibility.json` của lượt chạy: `hookTrustSeeded: 32` |

## 4. Quyết định đã chốt

| Id | Quyết định | Nguồn |
|---|---|---|
| (chưa cấp D-ID) | Chạy thử đúng một lượt codex thật trong pane, gọi từ phiên có TERM=dumb, rồi mới đóng p-cf1280a6. Không đổi mã, không đổi cấu hình chạy codex. | Chủ dự án, q-iatdxqpqcq, 2026-12-28 09:20 (+07) |

## 5. Q&A log

- **Q1** (q-iatdxqpqcq, hỏi 2026-12-24 22:17 +07): Đóng việc "codex dừng ở câu hỏi Continue anyway" vì lỗi đã được sửa từ 15/10? Lựa chọn: đóng luôn (đề xuất); chạy thử một lượt thật rồi mới đóng; giữ nguyên chờ tái diễn.
- **A1** (2026-12-28 09:20 +07, chủ dự án, qua thư ký): Chạy thử một lượt thật rồi mới đóng.

## 6. Thiết kế đã chốt {#design}

Không cần thay đổi mã. Lượt thử đã qua; bản sửa của kế hoạch 261014-1710-herdr-inline-prompt-delivery là đủ.

## 7. Danh mục hạng mục / task {#tasks}

### Lượt thử codex trong pane {#task-codex-pane-trial}

Người chạy: phiên giám sát, ngoài sandbox, một lần, không chạy lại. Chạy từ worktree của thảo luận này, vì nó không có `.codex/`:

```bash
TERM=dumb fgos run "Reply with the single word ok. Do not edit any file." --provider openai --override '{"executor":"openai","invocation":"codex-herdr-bwrap"}' --dir /home/vantt/projects/forgent --json
```

- **Qua:** kết quả `pass`, và bản ghi cho thấy invocation `codex-herdr-bwrap`, adapter `herdr-spawn`. Nếu lượt chạy đi đường khác thì không tính.
- **Dừng ở một câu hỏi:** giữ pane, chép nguyên chữ trên màn hình, không trả lời câu hỏi đó.
- **Hỏng trước khi codex mở (chưa cài, hết hạn mức, lỗi đăng nhập):** không phải bằng chứng cho bên nào; báo lại, không tự chạy lần hai.
- **Trả về:** unitRunId, kết quả, invocation, adapter, phiên bản codex, và chữ trên màn hình nếu dừng.

**Kết quả (2026-12-28 10:21 +07, chủ dự án chạy, thêm `--account openai/tetnu`):**

- unit-run-1798428096307-bb0d5da8: `pass`, `completed-pass`, 14,6 giây, invocation `codex-herdr-bwrap`, chạy trong pane w6:p54A, có sandbox, account `tetnu`.
- `TERM=dumb` của phiên gọi có trong bản ghi (`prepared-invocation`, `workerInvocation.env`), nên điều kiện thử là thật.
- Bản ghi của lượt chạy không có chữ "Continue anyway" hay cảnh báo TERM. Bản ghi màn hình chỉ giữ phần cuối; bằng chứng chính là codex tự chạy hết và trả lời.
- Lượt 10:20 (unit-run-1798428051089-a9feb9bb) đi qua `pi-herdr-bwrap`, không tính.
- Chưa có: phiên bản codex; và bằng chứng trực tiếp rằng lần dừng 2026-10-09 là do TERM.

## Hand-off

**Outcome (the item as written)**

> A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c
> 
> 
> # Why
> 
> A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (council-lite, 2026-10-09); not reproduced, cause unknown. A failed round that closes its pane now keeps the last 40 screen lines in its failure record, so the next occurrence has evidence. Open it when it recurs: read the `screen` field of the failure record, find what asked, then decide the fix.
> 
> # Done when
> 
> The dialog's full text is captured from a real recurrence and the seat no longer stops on it, proven by one named run
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Whether the 2026-10-09 stop was the TERM=dumb warning. Either capture the dialog text from a real recurrence, or have the owner decide to close the row as covered by the pane TERM handling, which does not meet the current Done-when. Also, the row tells the reader to open the failure record's `screen` field, and no such field or 40-line tail was found in the current code.

Source: p-cf1280a6
