---
id: ds-vglcrs66bb
title: "Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan"
status: open
source:
  - p-oyp6kke6dh
created: 2026-12-24
case: wf-run-1798152840845-f65ecb00
---

# Đổi tên vật lý của case, unit và lượt chạy theo D-ADR0073 (một chữ cho một tầng)

discussion: open

## 1. Trạng thái hiện tại

Chờ owner trả lời một câu: **q-h6gb62hxua** (#Q1, hỏi 2026-12-25), phạm vi đổi tên. Các điểm còn lại đã có đề xuất ở mục 3
và không cần owner trả lời riêng.

- Nửa "runner" của việc đã hết đối tượng: ba phần mã Node từng cùng tên "runner" đều đã xoá.
- Nửa D-ADR0073 (đổi mã, thư mục, chữ "attempt") owner đã chốt ngày 2026-10-24 và chưa làm.
- Dòng này có hai discussion do hai máy cùng discovery: `ds-bgbsashskw` (tạo trên fg-server2) nêu cùng một điểm mở. Nội dung
  của nó đã được gộp vào đây; supervisor đã được báo để không mở shaper thứ hai. Lỗi gốc đã có dòng riêng: p-cqzv55d2w6 và
  p-pfp2bf5vtp.

## 2. Mục tiêu & đề bài

D-ADR0073 (bộ từ workflow / case / unit / pattern / run) chốt mỗi tầng một chữ: case là một lần chạy của một workflow, unit là
một việc giao cho cửa chạy, run là một ghế chạy một lần, và bỏ chữ "attempt". Mã trong máy vẫn mang tên cũ, nên chữ "run" đang
gọi cả ba tầng: `wf-run-…` là case, `unit-run-…` là unit, `runs/NN` là một lượt. Việc này đưa mã, thư mục và tên bước về đúng bộ
từ đó, không đổi lệnh nào (`fgos run`, `fgos workflow …`), và bản ghi cũ của mọi project vẫn đọc được. Điều kiện hoàn thành đang
ghi trên dòng chỉ nói về chữ "runner", nên phải viết lại theo phạm vi owner chọn.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Phạm vi: chỉ bộ tên D-ADR0073, hay thêm cả `runner.*`, `docs/platform/runner/`, hàng khoá `runner`, hay bỏ hẳn | **mở, q-h6gb62hxua** | `docs/platform/workflow/spec.md:104` giữ các tên này tới khi owner duyệt |
| Ba nghĩa của "runner" | rõ: đã hết | `docs/platform/workflow/spec.md:102`; `git ls-files src bin` rỗng |
| Tên trường trong bản ghi (`unitRunId`, `workflowRunId`) | đề xuất: không đổi | D-ADR0073 chỉ nêu mã, thư mục và "attempt"; trường nằm trong contract có phiên bản: khoảng 138 file có `unitRunId`/`unit_run_id`, 28 file có `workflowRunId`/`workflow_run_id` |
| Mã cũ trong lịch sử | đề xuất: giữ nguyên, vẫn đọc được; chỉ mã mới mang tiền tố mới | 1118 file được git theo dõi đang nhắc mã cũ; sửa lại sẽ làm hỏng trích dẫn. `is_case_id` nhận mọi tiền tố (`packages/execution/rust/src/case_paths/mod.rs:28`) |
| Chuyển thư mục `.fgos/workflow-runs/` | đề xuất: chuyển cả thư mục, không sửa nội dung | tìm trong 212 case trên fg-server: chỉ một case chứa đường dẫn thư mục, và đó là phần trích lời của chính dòng này |
| Tên file `attempt*` trong bản ghi cũ (`attempt.lock`, `attempt-intent.json`) | để planner: đọc cả tên cũ hay chuyển tên lúc migration | khoảng 76 file mã và contract có các tên này |
| Câu báo lỗi còn ghi `fgos-runner` | đề xuất: sửa thành `fgos` | `apps/fgos/src/wiring/dispatch_decide.rs:273`, `packages/execution/checkout/src/work_remove.rs:252` |

Các con số là số file chứa từ khoá, tính cả test, và có file trùng giữa các nhóm.

**Chỗ mã phụ thuộc hình dạng mã** (tìm thấy trong mã không phải test): nơi sinh mã case `apps/fgos/src/wiring/workflow_start.rs:447`,
nơi sinh mã unit `packages/execution/engine/src/unit_run/start.rs:512`, và nơi rút gọn mã unit
`packages/run-supervisor/rust/src/controller/sweep.rs:88`, phải hiểu cả hai tiền tố.

**Chưa kiểm tra:**

- Bản ghi trên fg-server2 và ở các project khác (trên fg-server có `pkm` và `_demo-ps` mang cùng thư mục).
- Việc chuyển thư mục khi có case đang chạy, và khi hai máy chạy hai bản phát hành khác nhau.
- Hàng khoá `runner` có còn ai dùng: tìm `runner.lock` trong Rust chỉ thấy test.

## 4. Quyết định đã chốt

Chưa có D-ID nào của discussion này. Quyết định đã có từ trước và ràng buộc nó: D-ADR0073 (owner, 2026-10-24).

## 5. Q&A log

- 2026-12-25, shaper: hỏi owner phạm vi (q-h6gb62hxua). Khuyến nghị: đổi case, unit, attempt; giữ `runner`. Lựa chọn khác: đổi cả
  `runner` trong cấu hình và tài liệu; hoặc không đổi gì trong máy và đóng việc. Không có trả lời thì discussion để mở.

## 6. Thiết kế đã chốt {#design}

Chưa có; viết sau khi q-h6gb62hxua được trả lời.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; viết sau khi phạm vi được chốt.
