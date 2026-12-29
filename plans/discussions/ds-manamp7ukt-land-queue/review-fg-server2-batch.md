# Soát nhánh batch/verify-land-unblock ở 234f3b2143

Discussion: [DISCUSSION.md](DISCUSSION.md), 2026-12-29. Ba người soát độc lập, mỗi người một mảng; shaper kiểm lại các lỗi ghi "đã kiểm".
Chỉ đọc code và chạy thử nhỏ; không chạy bộ test hay cargo build của repo. Phải soát lại theo bản đã land.

## Do nhánh này gây ra, nên sửa trước khi land

| # | Lỗi | Nơi | Đã kiểm |
|---|---|---|---|
| R1 | Bước playbook đã được lead trả lời vẫn kẹt hẳn nếu lượt resume lỗi trước lần ghi đầu (tài khoản ghim không dùng được, attempt cũ còn chạy). Lần chạy sau không mang `replacesUnitRunId`, nên `guard_wrong_brief` từ chối. Trên main ca này đi qua được | `packages/workflow/rust/src/proposer.rs:715-755, 874`; `admission/rules.rs:287` | đọc code, khớp; chưa chạy lại |
| R2 | Xanh giả: hai test của run-supervisor cần binary `fgos` nhưng crate không phụ thuộc `fgos`. Lượt ở điểm rẽ nhánh nay chỉ build crate đã chọn, nên test hỏng vì thiếu binary, trùng tên với lỗi mới, và lỗi mới thành "đỏ sẵn của main" | `domains/coding/rust/src/test/plan.rs:195-212`; `packages/run-supervisor/rust/tests/head_request.rs:3998, 4135` | đọc code, khớp; chưa chạy lại |

Cách sửa nhỏ: R1, khi chạy lại một unit còn `unitRunId` mà không có `resume`, gửi `replacesUnitRunId`; thêm test đi qua `CasePort` thật. R2, hai test tự build
host như `packages/distribution/rust/tests/daemon_support/mod.rs:25`.

## Có từ trước, nhánh này chưa bắt được

| # | Lỗi | Nơi | Đã kiểm |
|---|---|---|---|
| R3 | Xanh giả: test Rust có tiến trình con in chữ không xuống dòng thì dòng kết quả dính vào chữ đó (`child says hitest old_red ... FAILED`), tên bị mất; nếu có test khác đỏ sẵn, lỗi mới bị che | `packages/session-host/rust/src/release.rs:1013, 1040` | chạy lại được dạng in |
| R4 | Xanh giả: `node --test` bị giết giữa chừng chỉ để lại các test đỏ đã in; phần chưa chạy không ai biết | `scripts/run-tests.mjs:233, 1027` | chạy lại được dạng in |
| R5 | 70 trong 93 worktree trên fg-server còn trỏ thư mục build chung cũ; lệnh chạy không có `CARGO_TARGET_DIR` vẫn dùng nhầm code của nhau | `packages/execution/checkout/src/provision.rs:427` | đếm và đọc code |

Cách sửa nhỏ: R3, tổng `N failed` lớn hơn số dòng `test ... FAILED` thì coi là chưa đủ tên. R4, runner chết vì tín hiệu hoặc thiếu file đếm thì gọi `failByGuard`.
R5, sửa dòng cũ khi nó đúng là đường dẫn chung cũ.

## Bằng chứng còn thiếu

- Plan 261229-1159, tiêu chí 6 `[core]` chưa đạt: báo cáo tự ghi chưa đo build cả workspace, chưa đo trước khi đổi, chưa đo phần ONNX.
- Plan 261229-1159, tiêu chí 2: test "chạy cùng lúc" thật ra chạy lần lượt (`packages/execution/engine/src/unit_run/job.rs:173`).
- Plan 261229-1515: còn `draft`, tiêu chí 1 nhắc khoá `rerunUnnamed` đã bỏ, thiếu `keepOpen: [p-ly3lpnt4xk]`.
- Plan 261229-1230: xoá lời gọi dọn trong `World::new` thì mọi test vẫn xanh; rác có trước thay đổi không được dọn.

## Làm sau được

- Trần 20 GB mỗi thư mục build: build đầy đủ ước 14 GB trở lên (chưa tính ONNX) có thể bị cắt phần thư viện ngoài, lần sau biên dịch lại. Cần đo.
- Chưa có trần tổng đĩa: 30 worktree nhân 2 thư mục có thể vượt đĩa. Giữ `release.gate.ceiling: 1` tới khi có.
- `CARGO_BUILD_BUILD_DIR` hoặc `build.build-dir` trong cấu hình Cargo của người dùng vượt qua việc tách thư mục.
- Tên test không kèm crate: trùng tên ở hai crate bị coi là một. nextest không có `--no-fail-fast`. Chữ màu của Cargo che lỗi biên dịch. JUnit theo từng test giải quyết nhóm này.
- Lời chỉ dẫn gỡ checkout cũ thiếu `--delivered-to`; thư mục giữ sẵn luôn lạnh trên Windows; bước chờ của playbook không có ai nhắc.

## Phần tốt

Dọn dẹp không theo symlink và không xoá thư mục đang dùng; agent bị nhốt không ghi được thư mục gate; suất gate không đổi giữa chừng; đếm dispatch đúng; không test nào bị nới lỏng.
