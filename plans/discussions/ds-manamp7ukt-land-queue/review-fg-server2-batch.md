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

## Soát lần hai: 0b02fab5cf (19:44, chưa land, đang verify)

Đọc từng bản sửa và test của nó; không chạy bộ test.

| # | Kết quả | Ghi chú |
|---|---|---|
| R1 | đạt | Lượt chạy mới mang `replacesUnitRunId`; test đi qua `CasePort` thật và sẽ đỏ nếu bỏ bản sửa. Đã kiểm: chỉ unit hỏng vì hạ tầng mới được mở lại, nên lời báo chưa trả lời không lọt qua. Test dùng ca mất bản ghi, chưa dựng đúng ca lỗi giữa lúc resume |
| R2 | đạt | Hai test tự build `fgos` |
| R3 | đạt | So tổng số đỏ với số dòng có tên; test có ca mất tên |
| R4 | **chưa kín, N1** | Runner bị giết nay bị ghi là lỗi guard, nhưng xem N1 |
| R5 | một phần, N2 | Dòng cũ chỉ được thay khi cấp phát worktree |
| job.rs | đạt | Hai chương trình phải thấy nhau cùng chạy |
| plan 1515 | đạt | có `keepOpen`, bỏ `rerunUnnamed`, trần gate giữ 1; trạng thái vẫn `draft` lúc soát trước, chưa kiểm lại |
| plan 1159 tiêu chí 6 | chưa đạt | Họ tự ghi còn nợ |

- **N1, xanh giả, có từ trước.** `domains/coding/rust/src/test/run.rs`, sau `rerun_failed`: lượt Node đỏ vì guard (bị giết, thiếu số đếm, file dừng giữa chừng) mà có
  nêu một file đỏ, thì chỉ file đó chạy lại; file đó xanh thì `code = 0`, cả kiểm tra thành xanh dù các file khác chưa chạy. Sửa nhỏ: có dòng guard thì lượt chạy lại không
  được xoá đỏ.
- **N2.** `point_cargo_at_own_target` chỉ chạy khi cấp phát (`create.rs:65`, `work_create.rs:240, 325`), nên 70 worktree đang có trên fg-server vẫn trỏ thư mục chung cho tới khi tạo lại.
- **N3.** Họ đo build đầy đủ một thư mục là 21 GB, trần mặc định `cleanup.seatTargetBudgetGb` là 20 GB: thư mục build đầy đủ luôn bị cắt khi rảnh, lần sau biên dịch lại một phần.

## Soát lần ba: 511cc0c06f (khoảng 21:00, chưa land)

So với `0b02fab5cf`, đọc bản sửa và test của nó qua GitHub; không chạy bộ test. Không có lỗi nào phải chặn land.

| # | Kết quả | Ghi chú |
|---|---|---|
| N1 | đạt | Runner thoát mã 2 khi đỏ vì guard hoặc báo cáo bộ test; `run.rs` chỉ chạy lại khi mã đúng bằng 1. Test có cả mã 2 và 137 |
| N2 | đạt, cần người chạy | `fgos worktree targets --repoint` đổi worktree cũ sang thư mục riêng, bỏ qua worktree đang build. Phải chạy một lần mỗi project sau khi kích hoạt bản mới |
| N3 | đạt | Trần mặc định 20 lên 30 GB, số đo là 21 GB |
| Test Node bị mất tên | đạt | So số đỏ Node tự đếm với số dòng có tên; thiếu thì tính là đỏ của nhánh. Sai thì sai về phía đỏ oan |

- **N4, nhỏ, không chặn.** `refusedByName` trong `scripts/run-tests.mjs` bắt mọi lỗi ném ra và trả mã 1. Nếu runner ném lỗi sau khi đã ghi file đỏ, lượt chạy lại vẫn có thể
  xoá đỏ như N1 cũ. Hiếm; sửa một dòng: trả thêm `guardFailed: true`. Đợt này không sửa thì đưa vào tiêu chí 11 của ta.

## Soát lần bốn: 4a3f4f67cc (21:17, chưa land, đang verify)

So với `511cc0c06f`, đọc code và test; không chạy bộ test. Không có lỗi nào phải chặn land.

| # | Kết quả | Ghi chú |
|---|---|---|
| N4 | đạt | `refusedByName` trả `guardFailed: true`, nên runner thoát mã 2 và `run.rs` không chạy lại để xoá đỏ; có test |
| Hạn mức test một cửa | đạt | `worktree.rs` từ 7 lên 9 lời gọi `fgos_checkout`, đếm lại đúng 9; hai lời gọi mới là của `--repoint` |
| Phần còn lại | không soát | Gộp từ main: bản sửa thư bị kẹt (`771a19934f`), dòng backlog |

- Soát lần ba ghi N2 đạt nhưng bỏ sót hạn mức này, vì chỉ đọc code mà không chạy kiểm tra một cửa.
- CI `message-bus` đỏ ở `0b02fab5cf`: "package ID specification `fgos-message-bus-link` did not match any packages". Main cũng đỏ cùng lỗi, không do đợt này.

## Lúc land: ffca8e6507 (22:35)

Ngoài `plans/`, không file nào khác `4a3f4f67cc`: bản trên main đúng là bản đã soát.

**Họ làm đã ổn chưa.** Ổn, năm lỗi R và bốn lỗi N đều đã sửa. Còn nợ:

- Land với một test đỏ được owner cho qua theo lời họ: `eight_writers` (hạn 1 giây mỗi lần ghi, đỏ khi tải cao); họ nói sẽ mở dòng backlog.
- Plan 261229-1159 còn nợ tiêu chí 6 (số đo trước và sau), và tiêu chí 8 đo trên bản đã kích hoạt.
- Plan 261229-1515 còn ghi `draft` dù code đã ở main; tiêu chí 5 không làm, có ghi rõ; tiêu chí 8 đo trên bản đã kích hoạt.

Ảnh hưởng tới thiết kế của ta: P13 đến P18 trong [DISCUSSION.md](DISCUSSION.md#peer).
