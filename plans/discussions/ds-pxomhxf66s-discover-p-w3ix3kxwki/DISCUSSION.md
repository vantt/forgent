---
id: ds-pxomhxf66s
title: "Discovery: Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap"
status: open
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

**Non-goals.** Tests for the removed land mechanisms (§3 rows 2 to 4). Adding a mail to a busy `session write` ticket.
Changing the `--wait 30` lines of the release texts: 30 is a valid shorter wait there, not a stale cap.

**Acceptance criteria**

1. `[core]` "Lock refusals" gives `fgos request result <id> --wait 110`, and no `--wait 50` remains under `core/` or `domains/`.
2. `[core]` The same section says that a `land` ticket mails the head when it settles, so the head may end its turn, and
   that a busy `session write` ticket sends no mail, so the head reads the ticket again.
3. `[core]` The derived files (rendered skill copies, the digest of this file in
   `packages/git/contracts/mutation-census.v1.json`) agree with the source, and the closing gate shows no new red.

**Open points.** Only the owner's approval of this narrowed scope (§3 row 6). **Source:** p-w3ix3kxwki.

## 1. Trạng thái hiện tại

Đã kiểm lại từng bằng chứng của lượt discovery trên mã ở nhánh này (2026-12-24). Ba trong bốn điểm của đề bài nói về cơ
chế đã bị xoá khỏi `fgos land`; điểm còn lại chuyển sang file khác và chỉ là sửa chữ. Phát hiện thêm: câu "có thư báo khi
xong" chỉ đúng với phiếu `land`, không đúng với phiếu `session write` chờ khoá. Còn chờ: chủ duyệt đề bài đã thu hẹp.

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
| 3 | Test dọn thư mục biên dịch lấy chỗ số 0 | Hết đối tượng | Việc dọn nay giữ khoá merge của trunk (`trim_land_target`, `apps/fgos/src/wiring/worktree.rs:383`) |
| 4 | Từ chối sửa ngoài file đã khai khi sinh lại | Hết đối tượng | `fgos land` không còn bước sinh lại (`CHANGELOG.md`, mục "`fgos land` is a trunk transaction only") |
| 5 | Phiếu nào gửi thư khi xong | Rõ | Phiếu do host chạy (`land`, `run`) gửi thư (`apps/fgos/src/wiring/head_relay.rs`, khoảng dòng 1730); phiếu `session write` chờ khoá kết thúc trong `wait_busy` (`packages/run-supervisor/rust/src/head_request.rs`) mà không gửi |
| 6 | Thu hẹp hay đóng việc | Chờ chủ | câu hỏi duyệt của thảo luận này (Q1) |

Chưa kiểm: đọc mã, chưa chạy thử một phiếu chờ khoá thật; chưa tìm xem ba hành vi thay thế ở hàng 2 đến 4 có test hay không.

## 4. Quyết định đã chốt

Chưa có D-ID: phạm vi thu hẹp chờ chủ duyệt.

## 5. Q&A log

- 2026-12-24: chưa có trao đổi với chủ. Lượt discovery trả về "unclear" và đề nghị (a) thu hẹp, (b) bỏ việc. Shaper kiểm
  lại, giữ hướng (a), sửa nội dung câu chữ theo §3 hàng 5.

## 6. Thiết kế đã chốt {#design}

Đề xuất, có hiệu lực khi chủ duyệt. Đoạn "Lock refusals" giữ nguyên cấu trúc. Lệnh đọc phiếu đổi sang `--wait 110`. Thêm ý:
phiếu `land` gửi thư khi xong nên head có thể kết thúc lượt; phiếu `session write` không gửi thư nên head đọc lại phiếu
tới khi xong, tối đa 15 phút. Sau đó sinh lại các bản sao.

## 7. Danh mục hạng mục / task {#tasks}

### Sửa đoạn "Lock refusals" {#task-lock-refusal-text}

- Mục tiêu: tiêu chí 1 đến 3 ở Hand-off. Công sức S, rủi ro thấp. Không có task liên quan.
- Kiểm (nháp): `git grep -n -e "--wait 50" -- core domains` không ra dòng nào; rồi các bước "Pre-land verification" của
  `domains/coding/AGENTS.md`.
