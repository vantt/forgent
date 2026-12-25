---
id: ds-xhujxbvtjn
title: "Discovery: Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI"
status: settled
source:
  - p-cjwu5qtesl
created: 2026-12-24
case: wf-run-1798093547485-e9dfc1c6
---

discussion: open

## Hand-off

**Outcome.** Cảnh báo clippy mới bị bắt ở bước kiểm nhánh, trước khi code lên main, không phải đợi GitHub CI báo đỏ.

**Constraints.** D1, D2, D3 (§4), có hiệu lực khi owner chọn `Approve`. Cửa land vẫn không chạy kiểm tra nào. Lệnh clippy giống hệt CI. Không viết cơ chế mới.

**Non-goals.** Đưa cổng kiểm trở lại cửa land. Tự phát hiện main đỏ và báo người chịu trách nhiệm (`p-ch3ylgdvwj`). Clippy cho Windows (`p-pjc36yau3r`). Clippy cho hai crate ngoài workspace, `apps/fgos-gateway` và `herdr-dashboard`. Dạy cổng đóng plan đọc tên lỗi clippy.

**Acceptance criteria.**

1. [core] `verify.checks` có mục `clippy`, đứng trước `tests`, chạy đúng lệnh CI chạy. `release.checks` có cùng lệnh.
2. [core] Trên một nhánh thử có một cảnh báo clippy mới, `fgos coding verify` dừng ở `clippy`, trước khi chạy test. Nhánh sạch thì đi qua `clippy`.
3. [core] Main sạch clippy tại commit mà plan này lên main.
4. [debt-ok] Báo cáo đóng plan ghi thời gian clippy đo được trong một worktree mới và trong một worktree đã build.

Câu "Done when" của item (cổng nằm trong `land.gates`, land từ chối cảnh báo mới) được thay bằng bốn tiêu chí trên, vì `land.gates` không còn.

**Kế hoạch phải kiểm trước khi sửa.** Thời gian clippy trên máy này khi chưa có gì được build sẵn (chưa đo). Clippy gọi thẳng từ `verify.checks` không xin chỗ trong hàng đợi build chung của máy như `fgos coding test run`; đo tải khi vài lead cùng kiểm nhánh. Cách sửa config đúng cửa: `verify.checks` đọc từ main checkout, nên chỉ có hiệu lực sau khi land.

**Rủi ro.** Xem §6, "Giới hạn đã biết".

**Open questions.** Chỉ còn câu duyệt.

**Source.** Item `p-cjwu5qtesl`; thảo luận `ds-xhujxbvtjn`.

# Bắt cảnh báo clippy trước khi code lên main

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-24). Đã tra xong dữ kiện và có một thiết kế đề xuất (§6). Chưa có câu trả lời nào của owner trong thảo luận này. Đang chờ owner duyệt; câu duyệt cũng nêu các hướng khác.

## 2. Mục tiêu & đề bài

Clippy là công cụ soi lỗi của Rust. GitHub CI bắt buộc clippy không có cảnh báo nào, nhưng các bước kiểm tra tại máy trước khi code lên main không chạy clippy. Vì vậy một nhánh qua hết kiểm tra tại máy vẫn làm main đỏ, và khi clippy đỏ thì CI bỏ qua luôn bước chạy test Rust trên Linux. Ngày 2026-12-13 owner chọn ghi việc này thành item `p-cjwu5qtesl`, chưa đổi config. Sau đó cửa land bỏ hết cổng kiểm (plan 261215-1220), nên cách sửa ghi trong item không còn chỗ để đặt. Cần chọn lại: có kiểm clippy trước khi lên main không, và đặt ở đâu.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Lỗi vẫn xảy ra: trong 40 lượt CI gần nhất đã kết thúc xanh hoặc đỏ trên main (từ 2026-12-21 15:01Z), clippy chạy 38 lượt và đỏ 25 | rõ | GitHub Actions, workflow `ci.yml`, bước `cargo clippy` |
| 2 | 25 lượt đỏ liền nhau, từ 2026-12-22 09:25Z đến 2026-12-23 20:01Z, khoảng 35 giờ. Cả 25 lượt bỏ qua bước `cargo test` của job workspace | rõ | cùng nguồn |
| 3 | Ba lỗi, ở hai crate: kiểu `Err` quá lớn (`packages/execution/engine/tests/unit_run.rs:4019`); closure thừa và hàm 8 tham số (`packages/workflow/rust`) | rõ, đọc 3 trong 25 nhật ký | run 51021683819, 51340941837, 51418213333 |
| 4 | Lượt đỏ đầu tiên là commit `d5f7652599` (land của `fast-lane-writes-code-unattended/plan`), có sửa `unit_run.rs` | rõ; việc land này gây ra lỗi là suy từ hai điều đó | `git diff --stat d5f7652599^1 d5f7652599` |
| 5 | Hiện main xanh clippy: bốn lượt gần nhất đều qua, sau bản sửa `f8f1a308ff` | rõ | cùng nguồn dòng 1 |
| 6 | `verify.checks` có plan-contract, authority, fmt, citations, tests; `release.checks` có test Node, test Rust, authority, fmt. Không danh sách nào có clippy | rõ | `.fgos/config.yaml` của main checkout |
| 7 | Bộ kiểm mặc định của fgOS cho project Rust đã có clippy đúng như CI. Repo này không có vì tự khai danh sách riêng | rõ | `domains/coding/rust/src/test/cargo.rs`, `default_checks` |
| 8 | Chi phí trên CI: 22 đến 76 giây mỗi lượt, có cache | rõ | cùng nguồn dòng 1 |
| 9 | Kiểm nhánh hiện mất khoảng 15,6 phút (trung vị của 11 lượt qua hết từ 2026-12-18), gần hết là test | rõ | `.fgos/runtime/coding/verify/` trên máy này |
| 10 | Clippy chưa được build sẵn trên máy này mất bao lâu | chưa đo | để kế hoạch đo |
| 11 | Có bằng chứng `fgos coding verify` cho nhánh ở dòng 4 không | không tìm thấy trên máy này; máy khác chưa xem | cùng thư mục dòng 9 |
| 12 | Phiên bản Rust được ghim (1.99.0), nên cảnh báo mới không tự xuất hiện khi chưa nâng bản | rõ | `rust-toolchain.toml` |

## 4. Quyết định đã chốt

Ba điểm dưới đây do agent chọn trong phạm vi đề bài và chỉ có hiệu lực khi owner chọn `Approve`.

| ID | Quyết định | Lý do |
|---|---|---|
| D1 | Thêm clippy vào `verify.checks` (kiểm nhánh trước khi land) và `release.checks` (cổng đóng plan và lúc phát hành). Không đưa vào cửa land | `verify.checks` phủ mọi nhánh, kể cả plan nhỏ không chạy cổng đóng. `fmt` đã nằm ở cả hai chỗ. Cửa land bỏ cổng kiểm có chủ đích, để nhanh |
| D2 | Kiểm cả workspace, đúng lệnh của CI: `cargo clippy --locked --workspace --all-targets -- -D warnings` | Kết quả tại máy và trên CI chỉ khớp khi cùng một lệnh. Chỉ kiểm crate bị sửa thì sót crate dùng nó, và phải viết thêm phần chọn crate |
| D3 | Đỏ là đỏ, như `fmt`: không tách cảnh báo cũ và mới | Main đang sạch và bản Rust được ghim, nên cảnh báo thấy ở nhánh gần như luôn là của nhánh. Tách cũ và mới phải viết cơ chế mới |

## 5. Q&A log

- 2026-12-13, owner (ghi ở `plans/261114-2051-rust-verb-migration-program/plan.md`, "Interview (Step 4)"): ghi thành item `p-cjwu5qtesl`, chưa đổi config.
- 2026-12-24, vòng 1: tra dữ kiện; chưa hỏi đáp với owner.

## 6. Thiết kế đã chốt {#design}

Đề xuất, chờ duyệt. Thêm một mục `clippy` vào hai danh sách đã có trong `.fgos/config.yaml`, cùng lệnh với CI. Trong `verify.checks`, mục này đứng trước `tests`: cảnh báo clippy được báo trước khi tốn khoảng 15 phút chạy test. Không sửa code Rust, không thêm verb.

Các hướng không chọn:

- **Chặn ở cửa land.** Chặn chắc nhất, nhưng đảo quyết định bỏ cổng kiểm ở cửa land và làm các land khác phải chờ.
- **Chỉ đặt ở `release.checks`.** Plan nhỏ không chạy cổng đóng plan, nên vẫn lọt.
- **Chỉ kiểm crate bị sửa.** Xem D2.
- **Giữ nguyên, để CI bắt.** Đây là hiện trạng đã cho 35 giờ đỏ. Item `p-ch3ylgdvwj` sẽ báo sớm hơn, nhưng vẫn là sau khi main đã đỏ.

Giới hạn đã biết:

- Cửa land không đòi bằng chứng đã kiểm nhánh. Nhánh nào bỏ qua `fgos coding verify` vẫn làm main đỏ được.
- Nếu main vẫn đỏ clippy vì lý do đó, mọi nhánh dừng ở `clippy` cho tới khi có người sửa main. `fmt` hiện cũng như vậy.
- Cổng đóng plan chỉ đọc tên lỗi từ kết quả test. Khi main đã đỏ clippy, nó xếp cảnh báo mới của nhánh vào loại có sẵn từ trước (`inherited`; `mark_origins` trong `packages/session-host/rust/src/release.rs`). `verify.checks` không bị điểm này.
- Hai nhánh sạch gộp lại vẫn có thể sinh cảnh báo mới. Hiếm; CI bắt.

## 7. Danh mục hạng mục / task {#tasks}

### Thêm clippy vào hai danh sách kiểm {#task-clippy-in-verify-and-release-checks}

- **Mục tiêu:** bốn tiêu chí ở Hand-off. Quyết định: D1, D2, D3. Item: `p-cjwu5qtesl`.
- **Chạm tới:** `.fgos/config.yaml` (`verify.checks`, `release.checks`); câu liệt kê các kiểm tra trong `domains/coding/AGENTS.md`, bước 3 của "Pre-land verification".
- **Kiểm (nháp):** `fgos config show --path verify.checks`; `fgos coding verify --base main` trên một nhánh sạch và một nhánh có cảnh báo cố ý, nhánh sau bỏ đi, không land.
