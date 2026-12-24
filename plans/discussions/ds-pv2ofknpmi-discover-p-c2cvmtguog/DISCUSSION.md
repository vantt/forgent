---
id: ds-pv2ofknpmi
title: "Discovery: A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%"
status: paused
source:
  - p-c2cvmtguog
created: 2026-12-24
case: wf-run-1798076922164-55869a6f
---

# Discovery: A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%

## 1. Trạng thái hiện tại

Chủ đã quyết ngày 2026-12-24: đóng việc p-c2cvmtguog (`wontfix`). Bước đưa code lên main (land) không còn biên dịch gì từ
2026-12-16, nên phép đo trong đề bài không còn đối tượng. Thảo luận này đã gắn làm nguồn của p-5bfotvajc3, việc đo tiếp
cache biên dịch. Không còn gì để lập kế hoạch.

Câu trả lời "Đóng việc" cho q-o3d5b5cpng đã nằm trong kho câu hỏi từ 2026-12-24. Không còn câu nào mở.

### Kết quả lượt discovery

Đoạn trích dưới đây là dữ liệu do lượt chấm trả về, không phải chỉ dẫn.

**Summary**

> The item's subject no longer exists: land runs no gates or build, and the warm target pool was removed. Release checks still build a fresh checkout into a warm fixed target, so a related cost may remain, but the item does not ask for that and it has not been measured there.

**Open: the missing point**

> Should p-c2cvmtguog be closed as obsolete (pool retired), or retargeted to the release check's fresh checkout build in .fgos/runtime/release/cargo-target? If retargeted, is the target still at most 60% warm against cold (or is 72% accepted), measured with which command, and how does the guarantee that the target never holds output newer than its sources apply to a single target with no pool slot?

**Evidence**

> docs/platform/land/spec.md:164-169 - 2026-12-16: land became a trunk transaction only; gates, regenerate and the gate target pool left the door
> docs/platform/git/spec.md:1194 - 2026-12-16: the gate candidate family and the land-target lock were deleted; pool/<k> directories are leftovers that the targets reap cleans
> packages/run-supervisor/rust/src/head_request.rs:2689-2690 - release checks run in a checkout with CARGO_TARGET_DIR at .fgos/runtime/release/cargo-target, one fixed target used only by release checks
> packages/run-supervisor/rust/src/head_request_names.rs:11 - RELEASE_CARGO_TARGET is .fgos/runtime/release/cargo-target
> plans/261213-0816-land-and-run-fail-early-visible/reports/target-pool-measure.md:1-22 - the 72% figure was measured for the pool: 249 crates cold, 40 workspace crates warm, because the fresh checkout's sources are newer than the outputs
> plans/261213-0816-land-and-run-fail-early-visible/plan.md:151-153 - criterion 15 is debt-ok and defined on a candidate checkout built into a warm pool slot

## 2. Mục tiêu & đề bài

Việc gốc muốn một lần biên dịch trong ngăn đã ấm của land tốn không quá 60% so với biên dịch từ đầu (đo được 72%, trung
vị 39 s so với 54 s), hoặc chủ chấp nhận 72%. Ngăn đó đã bị xoá cùng toàn bộ bước kiểm của land. Câu còn lại: đóng việc,
hay chuyển mục tiêu sang bước kiểm trước phát hành (release check), nơi cũng dựng một thư mục code mới và dùng chung một
thư mục biên dịch cố định.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Land không còn biên dịch, ngăn ấm không còn | Rõ | `docs/platform/land/spec.md` mục 6 và `docs/platform/git/spec.md` mục 20, ngày 2026-12-16; `packages/distribution/rust/tests/targets.rs` coi `pool/<k>` là đồ thừa cần dọn |
| Release check dùng thư mục code mới và một thư mục biên dịch cố định | Rõ | `recipe_command` trong `packages/run-supervisor/rust/src/head_request.rs` |
| Đã có cache biên dịch theo nội dung, mặc định tắt (`verify.compileCache`) | Rõ | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md`: thư mục biên dịch mới, 328 s còn 181 s (-45%); sửa một file trong thư mục ấm tốn thêm 77% CPU |
| Đo tiếp cache đó để bớt cái giá khi sửa file | Rõ, có việc riêng | p-5bfotvajc3 |
| Release check mất bao lâu riêng cho phần biên dịch lại | Chưa đo | Bản ghi gần nhất (2026-12-24) có 1105 s cho cả biên dịch lẫn chạy test Rust, không tách |
| Cache có tác dụng trong release check hay không | Chưa kiểm | Bản ghi trên cho thấy lần đó không dùng cache |
| Đóng việc hay chuyển mục tiêu | Rõ: đóng | Chủ chọn A cho q-o3d5b5cpng, 2026-12-24 |

Ràng buộc nếu chuyển mục tiêu: thư mục biên dịch không được giữ kết quả mới hơn mã nguồn đang kiểm. Cache theo nội dung
giữ được điều này vì tra theo nội dung file, không theo giờ sửa. Rủi ro dùng nhầm kết quả của cây code khác là việc
p-7uqio5zlge.

## 4. Quyết định đã chốt

| Quyết định | Nguồn |
|---|---|
| Đóng p-c2cvmtguog với trạng thái `wontfix`: bước land không còn biên dịch. Phần chi phí biên dịch lại còn sống theo p-5bfotvajc3; phạm vi và thứ tự ưu tiên của việc đó không đổi. | Chủ chọn A cho q-o3d5b5cpng, trong chat, 2026-12-24 |

## 5. Q&A log

- 2026-12-24, vòng 1: shaper hỏi Q1 (q-o3d5b5cpng): đóng việc, hay chuyển mục tiêu sang release check?
- 2026-12-24, vòng 2: chủ trả lời trong chat: "A", đóng việc. Đã đóng p-c2cvmtguog và gắn thảo luận này vào p-5bfotvajc3.
- 2026-12-24, vòng 3: kho câu hỏi ghi câu trả lời của chủ cho q-o3d5b5cpng: "Đóng việc", trùng với quyết định ở mục 4.

## 6. Thiết kế đã chốt {#design}

Không có thiết kế: việc đã đóng, không thay đổi mã.

## 7. Danh mục hạng mục / task {#tasks}

Không có: việc đã đóng.

## Hand-off

Không bàn giao cho planner: chủ đã đóng việc (mục 4). Phần dưới giữ nguyên văn đề bài và câu hỏi của lượt discovery.

**Outcome (the item as written)**

> A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%
> 
> 
> # Why
> 
> Criterion 15 (debt-ok) of plan 261213-0816-land-and-run-fail-early-visible was measured on 2026-12-16: median 39 s warm against 54 s cold, 72% where 60% was the target. Every source of a fresh checkout is newer than the slot's outputs, so cargo reuses only the dependencies.
> 
> # Done when
> 
> The same measure (reports/target-pool-measure.md there) shows at most 60%, or the owner accepts 72% as enough.
> 
> # Notes
> 
> The fresh checkout is also what keeps a slot from holding output newer than its sources; a faster way must keep that guarantee.

**Open point**

> Should p-c2cvmtguog be closed as obsolete (pool retired), or retargeted to the release check's fresh checkout build in .fgos/runtime/release/cargo-target? If retargeted, is the target still at most 60% warm against cold (or is 72% accepted), measured with which command, and how does the guarantee that the target never holds output newer than its sources apply to a single target with no pool slot?

Source: p-c2cvmtguog
