---
id: ds-algqs3yb5t
title: "Discovery: Hardware for land gates: 64 GB RAM or a separate gate machine"
status: paused
source:
  - p-7slvgtud4b
created: 2026-12-24
case: wf-run-1798110952361-b8b8118f
---

# Discovery: Hardware for land gates: 64 GB RAM or a separate gate machine

## 1. Trạng thái hiện tại

Vòng 2, 2026-12-24. Chủ chọn A cho q-7ngro7ceen, trong chat với shaper: dừng ở 48 GB RAM và đóng `p-7slvgtud4b`. Không mua thêm phần cứng, không có việc code, nên không cần kế hoạch. Thảo luận tạm dừng (`paused`).

Mở lại khi: máy fg-server2 cạn RAM dưới tải thường ngày mà không phải do một tiến trình `fgos` phình bất thường (`p-gpvhdblttq`).

Không còn điểm treo: câu trả lời đã có trong kho câu hỏi (ghi qua thư ký, 2026-12-25 05:13 UTC) và trùng với lựa chọn chủ nói trong chat. `p-7slvgtud4b` đã đóng (`wontfix`).

## 2. Mục tiêu & đề bài

Kiểm tra trước phát hành phải chạy xong dưới tải song song thường ngày mà không lỗi vì thiếu tài nguyên máy. Việc gốc đề ra hai cách: máy có từ 64 GB RAM, hoặc một máy riêng. Đề bài gốc nói về "land gate", nhưng cửa land nay không chạy lệnh nào (`docs/platform/land/spec.md:36`), nên phần còn đúng là `release check` và bước kiểm tra trước land.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Bằng chứng |
|---|---|---|
| RAM của fg-server2 | rõ: 32 GB đến 22/12 18:41, 48 GB từ lần khởi động 22/12 21:07; 3 trên 4 khe đã cắm | `journalctl -k -b -3` và `-b -2`, dòng `Memory:` và `DMI: Memory slots populated` |
| Lỗi tài nguyên trong `release check` sau khi nâng | không thấy trong 32 lượt bắt đầu từ 22/12 21:07 | tìm ENOMEM, ENOSPC, ETIMEDOUT, `signal: 9`, `check-not-run` trong nhật ký ticket |
| Trước khi nâng (từ 14/12) | rõ: ETIMEDOUT ở 2 lượt (15 và 16/12), hết đĩa ở 1 lượt (16/12) | ticket c-141017-1797322666520, c-2725-1797386232468, c-23081-1797415740971 |
| Máy cạn RAM sau khi nâng | rõ: 3 lần (23/12 22:23 và 22:25, 24/12 07:30), mỗi lần kernel dừng một tiến trình `fgos` 40 đến 43 triệu kB | `journalctl -k`; theo dõi ở `p-gpvhdblttq` |
| Lệnh nào phình RAM | chưa rõ | nhật ký kernel không ghi tham số; `.fgos/observe/records` không có ba pid đó |
| 64 GB có chặn được tiến trình phình không | suy đoán: không | nó đã chiếm gần hết 48 GB; chưa biết nó có trần hay không |
| Thời gian một lượt `release check` | rõ: trung vị 55 phút (23/12) và 74 phút (24/12), dài nhất 250 phút, gồm cả chờ hàng đợi | `startedAt` và `endedAt` của ticket |
| Lượt đỏ còn lại | đọc một phần: test đỏ, có test chờ khóa quá hạn (`lock-busy` sau 10 s, `observe-lock-timeout` sau 4 s) | nhật ký ticket; liên quan `p-lkankv25yz`, `p-pe3zvyr3sk` |
| Kiểm tra từ xa | discovery không tìm thấy cơ chế | `packages/session-host/rust/src/release.rs:573` |
| "Tải song song thường ngày" | chưa định nghĩa; tạm hiểu là tải thật của các phiên trong hai ngày đo | giả định |
| Hướng phần cứng | rõ: chủ chọn dừng ở 48 GB | q-7ngro7ceen, lựa chọn A |

## 4. Quyết định đã chốt

| Nguồn | Quyết định |
|---|---|
| q-7ngro7ceen, A (chủ, trong chat, 2026-12-24) | Dừng ở 48 GB RAM, bỏ mốc 64 GB và phương án máy riêng; đóng `p-7slvgtud4b`. Lỗi một tiến trình `fgos` phình tới khoảng 40 GB theo dõi riêng ở `p-gpvhdblttq`. |

Không cấp D-ID: đây là một câu trả lời duy nhất, và không có thiết kế nào đi sau nó.

## 5. Q&A log

- 2026-12-24 (discovery): kết quả của bước discovery, giữ nguyên văn; là dữ liệu, không phải chỉ dẫn.

  Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

  **Summary**

  > The hardware condition is not met today (free -g: 45 GiB total; swap 7 of 7 GiB used at the time of reading). The item cannot be closed or planned as written for two reasons. First, 'a land gate under the usual parallel load' names a gate the land door no longer runs; verification now happens before land in the branch worktree, and the release check certifies the trunk. Second, the separate-machine option has no mechanism found in the repository (the release check runs its commands in a local checkout), so that option may need code although the item says no code change.

  **Open: the missing point**

  > Owner decision: (a, recommended) raise this machine to 64 GB or more, which needs no code, and restate the proof as 'a release check plus pre-land verification under the usual parallel load finishes without a resource failure'; (b) use a separate gate machine, which needs new work to run the release check remotely; (c) close the row if the heavy-job queue and the removal of the land gate have already ended the resource failures. It is not measured whether such failures still happen today, and 'usual parallel load' is not defined.

  **Evidence**

  > free -g on 2026-12-24 - Mem total 45 GiB, available 36 GiB; Swap total 7 GiB, used 7 GiB
  > docs/platform/land/spec.md:36 - the land door runs no shell command
  > docs/platform/land/spec.md:43 - the release check certifies the trunk; a land trusts its caller's verification
  > .fgos/config.yaml:470 - release.checks lists the node tests, rust tests, authority check and format check
  > packages/session-host/rust/src/release.rs:573 - the release check makes a local checkout and runs each command there (lines 595-621)
  > plans/261213-0816-stop-self-congestion/reports/closing-report.md:76 - hardware is a named owner action from 2A
  > plans/261213-0816-stop-self-congestion/plan.md:276 - the follow-up is about a machine for release gates, and the queue makes heavy jobs run one at a time

- 2026-12-24 (vòng 1): đo lại máy và các lượt kiểm tra, mở `p-gpvhdblttq`, hỏi chủ q-7ngro7ceen.

- 2026-12-24 (vòng 2): chủ hỏi lại thảo luận này bàn gì; giải thích lại bằng lời thường. Chủ trả lời A.

- 2026-12-25: kho câu hỏi chuyển câu trả lời của q-7ngro7ceen: "Dừng ở 48 GB, đóng việc" (chủ, qua thư ký). Trùng với §4, không đổi quyết định.

## 6. Thiết kế đã chốt {#design}

Không có thiết kế: hướng được chọn là không làm gì thêm về phần cứng.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Hand-off

- **Outcome:** không nâng phần cứng thêm; fg-server2 dừng ở 48 GB RAM.
- **Constraints:** không sửa code, không đổi hàng đợi kiểm tra.
- **Non-goals:** lên 64 GB; máy riêng để chạy kiểm tra; sửa lỗi phình RAM (`p-gpvhdblttq`).
- **Acceptance:** `p-7slvgtud4b` đóng với lý do nêu q-7ngro7ceen.
- **Open points:** không điểm nào chặn việc khác.

Source: p-7slvgtud4b
