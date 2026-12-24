---
id: ds-pxomhxf66s
title: "Discovery: Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap"
status: settled
source:
  - p-w3ix3kxwki
created: 2026-12-24
case: wf-run-1798079393894-cd471b17
---

<!-- discussion: open -->

# Discovery: Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap

## Hand-off

**Outcome.** The shared text that tells a head what to do after a `lock-busy` refusal (`core/skills/_shared/head-doors.md`,
section "Lock refusals") matches the running system: one read waits up to 110 seconds, and the text says which tickets
mail the head when they settle and which do not.

**Constraints.** Text only; no change to a verb, a wait cap or a mail. The source is edited, never the rendered copies.
A fast-lane plan (`lane: fast`) fits: one phase, one source file plus what is derived from it.

**Non-goals.** Tests for the removed land mechanisms (§3 rows 2 and 4). The missing trim test (§3 row 3), which is its own
backlog row (p-5ao6esh7ri). Adding a mail to a busy `session write` or `questions answer` ticket.
Changing the `--wait 30` lines of the release texts: 30 is a valid shorter wait there, not a stale cap.

**Acceptance criteria**

1. `[core]` "Lock refusals" gives `fgos request result <id> --wait 110`, and no `--wait 50` remains under `core/` or `domains/`.
2. `[core]` The same section says that a `land` ticket mails the head when it settles, so the head may end its turn, and
   that a busy `session write` or `questions answer` ticket sends no mail, so the head reads the ticket again.
3. `[core]` The derived files (rendered skill copies, the digest of this file in
   `packages/git/contracts/mutation-census.v1.json`) agree with the source, and the closing gate shows no new red.

**Open points.** None. The owner approved the narrowed scope (q-5v42crdcyn, §4). **Source:** p-w3ix3kxwki.

## 1. Trạng thái hiện tại

Chủ đã duyệt phạm vi thu hẹp (q-5v42crdcyn, §4); việc còn lại là lập kế hoạch làn nhanh. Lượt quét lại trên main ngày
2026-12-24 giữ nguyên hướng này và sửa hai bằng chứng: hai trong bốn điểm của đề bài hết đối tượng, điểm về test dọn thư
mục biên dịch vẫn là một chỗ thiếu thật và tách thành việc riêng (§3 hàng 3); phiếu `questions answer` chờ khoá cũng không
gửi thư, giống phiếu `session write` (§3 hàng 5).

## 2. Mục tiêu & đề bài

Việc p-w3ix3kxwki gom các điểm sót sau đợt review ngày 2026-12-16 của kế hoạch 261213-0816. Từ đó `fgos land` đã được rút
gọn thành một giao dịch với trunk: không chạy gate, không sinh lại file, không còn nhóm chỗ biên dịch riêng. Đề bài cũ vì
vậy phần lớn hết đối tượng. Đề bài mới chỉ còn: đoạn hướng dẫn chung cho các phiên head khi gặp khoá bận phải nói đúng
thời gian chờ và đúng việc có thư báo hay không.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| 1 | Chữ `--wait` cũ | Còn, ở file khác | `core/skills/_shared/head-doors.md:17` ghi `--wait 50`; trần thật là 110 (`CONFINED_WAIT_CAP_SECS`, `apps/fgos/src/wiring/supervision.rs:7120`); `leading-a-plan.md:121` đã ghi 110 |
| 2 | Test cho `land-target-busy` và nhả chỗ | Hết đối tượng | Mã từ chối đã nghỉ (`docs/platform/land/spec.md`, đoạn "Retired with this split"); không còn trong mã Rust |
| 3 | Test dọn thư mục biên dịch khi có lượt land | Còn thiếu, tách thành p-5ao6esh7ri | Chỗ số 0 đã bỏ, nhưng việc dọn vẫn phải tránh lượt land bằng khoá merge của trunk (`hold_land_slot`, `trim_land_target`, `apps/fgos/src/wiring/worktree.rs:318` và `:383`); tìm trong mã không thấy test nào chạy cảnh khoá đang bị giữ (`kept: land in progress`) |
| 4 | Từ chối sửa ngoài file đã khai khi sinh lại | Hết đối tượng | `fgos land` không còn bước sinh lại (`CHANGELOG.md`, mục "`fgos land` is a trunk transaction only") |
| 5 | Phiếu nào gửi thư khi xong | Rõ | Phiếu do host chạy (`land`, `run`) gửi thư (`apps/fgos/src/wiring/head_relay.rs`, khoảng dòng 1730); phiếu `session write` và `questions answer` chờ khoá kết thúc trong `wait_busy` (`packages/run-supervisor/rust/src/head_request.rs`) mà không gửi |
| 6 | Thu hẹp hay đóng việc | Đã chốt: thu hẹp | câu hỏi q-5v42crdcyn, §4 |

Chưa kiểm: mới đọc mã, chưa chạy thử một phiếu chờ khoá thật. Khoá merge thay cho hàng 2 đã có test
(`packages/git/rust/tests/land.rs`, `a_held_merge_slot_excludes_a_land_of_its_target_and_a_live_land_excludes_the_slot`).

## 4. Quyết định đã chốt

Không có D-ID; hai quyết định của chủ về phạm vi, ngày 2026-12-24:

- Approve q-5v42crdcyn: bỏ các điểm cũ, chỉ sửa đoạn "Lock refusals" và các bản sao của nó.
- Sau lượt quét lại, chọn A: đoạn sửa nói thêm về `questions answer`; test còn thiếu ở §3 hàng 3 thành một dòng backlog
  riêng (p-5ao6esh7ri), ưu tiên thấp, không gộp vào việc này.

## 5. Q&A log

- 2026-12-24: chưa có trao đổi với chủ. Lượt discovery trả về "unclear" và đề nghị (a) thu hẹp, (b) bỏ việc. Shaper kiểm
  lại, giữ hướng (a), sửa nội dung câu chữ theo §3 hàng 5.
- 2026-12-24: chủ trả lời Approve cho q-5v42crdcyn.
- 2026-12-24: chủ hỏi đã quét lại cho chính xác chưa. Shaper quét lại trên main, thấy §3 hàng 3 kết luận sai và hàng 5
  thiếu `questions answer`, rồi hỏi cách xử lý. Chủ chọn A: sửa bằng chứng, tách test thành việc riêng.

## 6. Thiết kế đã chốt {#design}

Đã được chủ duyệt. Đoạn "Lock refusals" giữ nguyên cấu trúc. Lệnh đọc phiếu đổi sang `--wait 110`. Thêm ý:
phiếu `land` gửi thư khi xong nên head có thể kết thúc lượt; phiếu `session write` và phiếu
`questions answer` chờ khoá không gửi thư nên head đọc lại phiếu tới khi xong, tối đa 15 phút. Sau đó sinh lại các bản sao.

## 7. Danh mục hạng mục / task {#tasks}

### Sửa đoạn "Lock refusals" {#task-lock-refusal-text}

- Mục tiêu: tiêu chí 1 đến 3 ở Hand-off. Công sức S, rủi ro thấp. Không có task liên quan.
- Kiểm (nháp): `git grep -n -e "--wait 50" -- core domains` không ra dòng nào; rồi các bước "Pre-land verification" của
  `domains/coding/AGENTS.md`.
