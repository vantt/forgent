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
| Câu báo lỗi còn ghi `fgos-runner` | đề xuất: sửa bốn câu thành `fgos`; giữ `fgos-runner` ở các danh sách nhận diện hoặc dọn bản cài cũ | sửa: `apps/fgos/src/wiring/dispatch_decide.rs:273`, `:278`, `:284`, `packages/execution/checkout/src/work_remove.rs:252`, cùng bản ghi mẫu `packages/execution/contracts/execution-contract/effective.json`; giữ: `packages/distribution/rust/src/shim.rs:27`, `git_gate.rs:180`, `release_rows.rs:704`, `packages/holder-lock/rust/src/origin.rs:14` |
| Tham chiếu `unit-run:` trong đầu vào của bước workflow | đề xuất: không đổi, cùng lý do với tên trường | là cú pháp của contract, không phải mã; đọc ở `packages/workflow/rust/src/definition/validate.rs:120`, `packages/execution/rust/src/unit/mod.rs:328` và vài nơi khác |
| Hàng khoá `runner` | rõ: không còn mã nào lấy khoá này; để planner xoá hàng hay để yên | chỉ còn hàng khai báo `packages/holder-lock/contracts/lock-registry.v1.json` và test; người lấy khoá cũ là `src/runner/loop.mjs`, đã xoá |

Các con số là số file chứa từ khoá, tính cả test, và có file trùng giữa các nhóm.

**Chỗ mã phụ thuộc hình dạng mã** (tìm trong mã không phải test):

- Nơi sinh mã: case `apps/fgos/src/wiring/workflow_start.rs:447`, unit `packages/execution/engine/src/unit_run/start.rs:581`.
- Nơi đọc tiền tố `unit-run-`, phải hiểu cả mã cũ và mã mới: `packages/run-supervisor/rust/src/controller/sweep.rs:88` (rút gọn mã),
  `packages/run-result/rust/src/unit_summary.rs:194` (lọc thư mục unit; sót chỗ này thì unit mới biến mất khỏi bảng tổng hợp mà
  không báo lỗi), `packages/supervision/rust/src/keeper.rs:426` (phân biệt lượt chạy với phiên; sót thì keeper coi mã unit mới là
  một phiên).

**Chỗ mã nêu thư mục `workflow-runs`:** đường dẫn được dựng ở một nơi, `packages/execution/rust/src/case_paths/mod.rs:38`, nhưng bốn
chỗ khác ghi thẳng tên và phải đổi cùng lúc:

- `packages/execution/engine/src/confinement/policy/roots.rs:22` cùng contract `confinement-policy`: danh sách thư mục bị che với
  worker chạy `hostRead: blind`. Sót chỗ này thì worker đó đọc được hồ sơ của các case khác.
- `packages/questions/rust/src/refcheck.rs:158`: kiểm tra tham chiếu `case:` khi hỏi owner.
- `packages/component-authority/model/doors/list-run-directories.yaml:7`: luật tìm chỗ dựng lại thư mục case theo đúng chữ
  `workflow-runs`. Sót chỗ này thì luật không còn bắt được gì mà không báo.
- `.gitignore:28`: thư mục không được git theo dõi, nên việc chuyển diễn ra ở từng checkout trên từng máy, không đi theo commit.

**Chưa kiểm tra:**

- Bản ghi trên fg-server2. Trên fg-server, `pkm` (4 mục) và `_demo-ps` (3 mục) có cùng thư mục và không bản ghi nào chứa đường dẫn
  thư mục đó.

**Đã kiểm tra, `.gitignore` với thư mục mới `.fgos/cases/`** (`git check-ignore`, fg-server, 2026-12-25): `pkm` và `_demo-ps` đã bỏ
qua sẵn; `forgent` chưa, phải thêm dòng mới cùng lúc đổi thư mục; `skillstation` không bỏ qua cả tên cũ lẫn tên mới và chưa có case
nào, nên việc đổi tên không làm nó khác đi. Không project nào trong bốn project này có case được git theo dõi.

**Ràng buộc cho planner về lúc chuyển thư mục:** ngày 2026-12-25 trên fg-server có 12 case mà sự kiện cuối trong sổ không phải là
kết thúc (11 `binding`, 1 `unit.started`), sự kiện mới nhất cách khoảng 8 giờ; chưa kiểm tra case nào còn tiến trình sống. Việc chuyển phải xử lý được case chưa đóng, và một tiến trình của
bản phát hành cũ còn chạy sẽ ghi tiếp vào đường dẫn cũ.

## 4. Quyết định đã chốt

Chưa có D-ID nào của discussion này. Quyết định đã có từ trước và ràng buộc nó: D-ADR0073 (owner, 2026-10-24).

## 5. Q&A log

- 2026-12-25, shaper: hỏi owner phạm vi (q-h6gb62hxua). Khuyến nghị: đổi case, unit, attempt; giữ `runner`. Lựa chọn khác: đổi cả
  `runner` trong cấu hình và tài liệu; hoặc không đổi gì trong máy và đóng việc. Không có trả lời thì discussion để mở.
- 2026-12-25, shaper (phiên tiếp theo): q-h6gb62hxua vẫn mở. Trong lúc chờ đã kiểm tra các điểm không phụ thuộc phạm vi: hàng khoá
  `runner` không còn ai lấy; thêm hai nơi đọc tiền tố `unit-run-` và ba nơi ghi thẳng tên thư mục, trong đó có danh sách che của
  worker `blind`. Không điểm nào làm đổi các lựa chọn hay khuyến nghị đã gửi owner.
- 2026-12-25, shaper (phiên thứ ba): q-h6gb62hxua vẫn mở. Đã kiểm tra `.gitignore` của bốn project trên fg-server: chỉ `forgent` cần
  thêm dòng cho thư mục mới. Không làm đổi các lựa chọn hay khuyến nghị đã gửi owner.
- 2026-12-25, owner yêu cầu quét lại mã. Quét `origin/main` tại `432e69e156`, 350 commit sau điểm gốc của nhánh này: số file có tên cũ
  không đổi (mã case 12, mã unit 117, thư mục 23, attempt 76), chưa phần nào của việc đổi tên được làm. Thêm một nơi ghi thẳng tên
  thư mục (luật `list-run-directories`) và phân rõ chỗ nào của `fgos-runner` sửa, chỗ nào giữ. Lựa chọn và khuyến nghị của
  q-h6gb62hxua không đổi.

## 6. Thiết kế đã chốt {#design}

Chưa có; viết sau khi q-h6gb62hxua được trả lời.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; viết sau khi phạm vi được chốt.
