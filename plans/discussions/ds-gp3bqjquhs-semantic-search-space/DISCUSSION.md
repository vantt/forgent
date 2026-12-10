---
id: ds-gp3bqjquhs
title: "Search space là khái niệm chung cho mọi tìm kiếm dựa trên pkm (hướng C của owner)"
status: paused
source:
  - owner, 2026-12-10 (hướng C)
  - p-peokivdmox (người dùng đầu tiên cần đánh giá, KHÔNG phải phạm vi của discussion này)
created: 2026-12-10
---

discussion: paused

```txt
HAND-OFF (planner)  -- chưa settled; điền khi owner trả lời Q1-Q6
discussion: paused
source: owner 2026-12-10 (hướng C); p-peokivdmox giữ nguyên, không mở rộng (RUL104)
outcome: một crate tầng thấp (tên tạm fgos-semantic-search) là crate DUY NHẤT link pkm; mỗi search space khai báo một lần (id, component chủ, mục đích, corpus, ngưỡng và cách chấm riêng, kiểu worker); đường dẫn index suy ra từ SpaceId, người gọi không truyền đường dẫn; chỉ model embedding dùng chung; truy vấn nhận một SpaceId.
constraints: nguyên tắc 2 (authority T1 không phụ thuộc documentation T8); crate chung kéo pkm + ONNX tĩnh nên cần cargo feature gate chặt (test binary pkm 114-214 MB); pin pkm đổi một lần cho cả hai crate; C gom code, không gom dữ liệu (mỗi space vẫn một db); recall gate của doc locate không được hồi quy; RUL104 (tốt hơn, không to hơn); L10 (chuyển hết consumer, xoá đường cũ cùng đợt).
non-goals: truy vấn xuyên space (Q2, thiên về cấm); đổi hàng p-peokivdmox; đổi pin pkm; mở rộng pkm sang nguồn không phải Markdown (Q6 C).
acceptance: xem §6 và §7; tiêu chí [core]/[debt-ok] đánh dấu khi owner chốt.
open (Q1-Q6, mỗi q- id ở §1): chặn phần nào xem §3.
authority: component-authority (mô hình sở hữu); cần một `fgos authority declare` cho component mới (Q4, beyond-the-rule).
```

# Search space: một khái niệm chung cho tìm kiếm ngữ nghĩa qua pkm

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-10): đã quét nguồn, ghi sự thật có nguồn (§3), đề xuất hình dạng (§6) và đặt sáu câu hỏi cho owner. Chưa có quyết định nào chốt (§4 trống: không mint D-ID từ một vòng).

Câu hỏi đang chờ owner (sổ câu hỏi owner, đã gom một bộ):

| Câu | q- id | Chặn |
|---|---|---|
| Q1 Nơi khai báo space | q-lt67lzxqcw | hình dạng sổ đăng ký |
| Q2 Truy vấn xuyên space | (id: `fgos questions list`, ref #Q) | API crate (không chặn gì khác) |
| Q3 Thứ tự: đo trước hay dựng trước | (id: `fgos questions list`, ref #Q) | thứ tự task |
| Q4 Tên và tầng component mới | (id: `fgos questions list`, ref #Q) | lệnh declare |
| Q5 Ngưỡng riêng mỗi space, hết mượn ngưỡng rules | (id: `fgos questions list`, ref #Q) | trường ngưỡng + gỡ ghép nối |
| Q6 Ánh xạ hàng authority thành note pkm | (id: `fgos questions list`, ref #Q) | chỉ space authority |

Khuyến nghị thứ tự (cũng là mặc định nếu im lặng): (1) đo recall hàng authority trước, ngoài cây repo, quyết giữ hay bỏ p-peokivdmox; (2) gom glue hai consumer vào crate chung đi như một task đứng một mình (Q3 A); (3) khai báo space và gỡ ghép nối ngưỡng (Q1, Q5); (4) space authority chỉ khi (1) cho thấy lợi. Authority (T1) chỉ là consumer thứ ba nếu (1) dương.

authority: `fgos authority locate` cho câu mô tả này không có hàng nào sở hữu một "crate tìm kiếm ngữ nghĩa dùng chung" (26 kết quả, đều là cửa/hợp đồng không liên quan); nên cần `fgos authority declare` cho component mới sau khi Q4 được trả lời.

## 2. Mục tiêu & đề bài

Hôm nay pkm được link làm thư viện ở hai crate (documentation cho `fgos doc locate`, agent-context-engine cho rules và backlog rows), mỗi chỗ tự dựng SearchOptions/SessionConfig, vòng chờ ready, ánh xạ lỗi và quy tắc đường model; cùng một lần nâng pin phải sửa hai nơi. Backlog row p-peokivdmox muốn authority locate tìm theo nghĩa, tức là sẽ thành consumer thứ ba và index thứ tư. Owner chọn hướng C: một khái niệm "search space" hạng nhất. Một crate nhỏ tầng thấp là nơi duy nhất link pkm và mở db index; mỗi space khai báo một lần với mục đích (một câu hỏi nó trả lời), corpus, ngưỡng và cách chấm riêng, đường dẫn index suy từ id; chỉ model embedding dùng chung; truy vấn nhận SpaceId và không có truy vấn xuyên space; một test kiến trúc giữ cho crate khác không link pkm hay mở db index. Yêu cầu then chốt: các mục đích tìm kiếm không bao giờ nhoè vào nhau. Discussion này giữ riêng khỏi p-peokivdmox để hàng đó không phình; hàng đó chỉ là consumer đầu tiên được đánh giá.

## 3. Vấn đề rõ / chưa rõ

Sự thật đã kiểm với nguồn (đọc 2026-12-10):

| # | Sự thật | Nguồn |
|---|---|---|
| F1 | pkm tag v0.7.1 link làm thư viện ở hai crate; hai Cargo.toml cùng tag, feature `search` | `packages/documentation/rust/Cargo.toml` (dòng 11-14), `packages/agent-context-engine/rust/Cargo.toml` (dòng 19-20) |
| F2 | Pin phải đổi một lần cho cả hai crate; model và doctor fix `doc-locate-model-fetch` dùng chung | `docs/platform/documentation/subcomponents/document-identity/spec.md` (mục "Pin v0.7.1"), `docs/platform/agent-context-engine/spec.md` (dòng 131) |
| F3 | documentation dùng worker ngoài (`WorkerChoice::External`, fgOS khởi động qua cửa process), index trong `.fgos/runtime/doc-locate/` ngoài vault | `packages/documentation/rust/src/pkm.rs` dòng 42-50; spec document-identity mục "Every path is passed" |
| F4 | ACE dùng `WorkerChoice::Thread` và `SearchScope::Profile`; store sau cargo feature `store`, reader không link pkm | `packages/agent-context-engine/rust/src/store.rs` dòng 259, 263; `packages/agent-context-engine/rust/Cargo.toml` dòng 9-12 |
| F5 | Ba nhóm index riêng, view dưới `.fgos/runtime`: doc locate (graph_db, search_db), ACE rules (rules.db, search.db), ACE rows (rows.db, rows-search.db); authority sẽ là cái thứ tư | `pkm.rs` LocatePaths; `store.rs` StorePaths, `nearest_rows` |
| F6 | Glue trùng lặp: dựng SearchOptions/SessionConfig, vòng wait-ready có timeout (`BUILD_WAIT` 120 s, `SEARCH_WAIT` 180 s ở ACE; `wait_ready` ở documentation), ánh xạ lỗi pkm, đường model | `store.rs` dòng 20-31; `pkm.rs` dòng 103-115, 231 |
| F7 | Ghép nối chéo: `nearest_rows` dựng profile runtime `backlog-rows` và lấy ngưỡng từ profile RULES (`refuse_threshold(&paths.rule_profile)`, 0.93). Chưa từng đo trên rows: kế hoạch ghi "đo trên văn bản rules; rows dài hơn" và chỉ hứa ghi điểm thấy ở báo cáo phase 5 để chỉnh sau | `store.rs` dòng 611, 665; `plans/261130-0940-any-agent-row-and-planner-claim/plan.md` mục "Threshold carried over (D5)"; commit `5aa1ac01b2` |
| F8 | Tầng: component-authority T1-identity; yaml-document T0-native (lá native); ACE chỉ được phụ thuộc "tầng 3 trở xuống cộng pkm"; documentation T8-delivery; nguyên tắc 2 cấm authority phụ thuộc documentation | `packages/component-authority/model/components.yaml`; `docs/platform/agent-context-engine/spec.md` dòng 46; AGENTS.md "Design Principles" |
| F9 | `locate` của authority xếp hạng chỉ bằng chữ; đầu file ghi tìm theo nghĩa chờ cửa search của documentation; spec ghi ý định tích hợp (dòng 222). Mô hình có 51 hàng `- id:` | `packages/component-authority/rust/src/locate.rs` dòng 1-6; `docs/platform/component-authority/spec.md` dòng 222; đếm trên `components.yaml` |
| F10 | Cargo.toml gốc ghi: closure của pkm làm test binary 214 MB -> 114 MB sau khi cắt debug info; ACE đã chặn pkm sau feature `store` | `Cargo.toml` dòng 64; ACE Cargo.toml |
| F11 | doc locate có recall gate trên corpus ghim (91.7% / 95.8% và 67.0% / 92.0% tại top 3 / 10 trên pkm v0.7.0); đổi tầng thấp của nó có rủi ro hồi quy | spec document-identity mục "Regression set" |
| F12 | pkm index Markdown: crate đọc chỉ nhận đuôi `.md` (cần kiểm lại ở đúng tag v0.7.1 trước khi dựa vào) | `~/.cargo/git/checkouts/pkm-*/*/crates/pkm-core/src/vault/resolve.rs` dòng 47 |
| F13 | Prior art về "search space": `git log -S'row_thresholds'`/`'nearest_rows'` chỉ ra `5aa1ac01b2` (thêm tìm rows) và `bd54bb0168` (sửa rows bị hàng đóng chen). Không tìm thấy một khái niệm "space"/registry nào từng tồn tại rồi bị bỏ | git log |

Tái dùng: model dir và doctor fix chung; luật "một pin hai crate"; cách chặn feature `store` của ACE (mẫu cho feature gate); ý "hỏi theo note, không theo text" của `nearest_rows`. Còn thiếu: không có chỗ nào khai báo mục đích/corpus/ngưỡng của một index; không có test kiến trúc chặn crate khác link pkm; chưa đo recall hàng authority; chưa đo ngưỡng rows.

Điểm chưa rõ (bảng sống):

| # | Điểm | Trạng thái | Chặn |
|---|---|---|---|
| U1 | Nơi khai báo registry (q-lt67lzxqcw) | mở; tạm A (mô hình authority) | task khai báo |
| U2 | Truy vấn xuyên space ((id: `fgos questions list`, ref #Q)) | mở; tạm A (cấm) | không chặn |
| U3 | Đo trước hay dựng trước ((id: `fgos questions list`, ref #Q)) | mở; tạm đo trước | thứ tự |
| U4 | Tên/tầng component ((id: `fgos questions list`, ref #Q)) | mở; tạm T0-native `semantic-search` | lệnh declare |
| U5 | Ngưỡng riêng mỗi space ((id: `fgos questions list`, ref #Q)) | mở; tạm A, rows provisional 0.93 | gỡ ghép nối |
| U6 | Hàng authority thành note ((id: `fgos questions list`, ref #Q)) | mở; tạm A, chỉ khi đo có lợi | chỉ space authority |
| U7 | Crate chung phải hỗ trợ worker ngoài và thread mà không rò ra ngoài | rủi ro thiết kế, planner xử lý; cần một cổng "kiểu worker" trong khai báo | task crate |
| U8 | Kiểm lại F12 ở tag v0.7.1 | việc nhỏ cho planner/đo | Q6 |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng | Ngày |
|---|---|---|---|
| (chưa có) | | | |

## 5. Q&A log

- 2026-12-10 17:0x (Asia/Saigon), vòng 1. Shaper đọc: reading-map không cần (nguồn đã đủ chỉ rõ), hai spec, store.rs, pkm.rs, locate.rs, p-peokivdmox, kế hoạch 261130, lịch sử git của `nearest_rows`. Đặt sáu câu hỏi vào sổ owner (xem §1). Chưa có trả lời.

## 6. Thiết kế đã chốt {#design}

(Chưa chốt; đây là hình dạng đề xuất, sẽ viết lại đầy đủ sau câu trả lời.)

```mermaid
flowchart TD
  M[Mo hinh: khai bao space] --> S[crate semantic-search T0]
  S -->|duy nhat link pkm| P[pkm + model embedding dung chung]
  D[documentation T8] -->|SpaceId doc-locate| S
  A[agent-context-engine T3] -->|SpaceId rules, rows| S
  C[component-authority T1] -.->|SpaceId authority-rows, neu do co loi| S
  S --> I1[(doc-locate db)]
  S --> I2[(rules db)]
  S --> I3[(rows db)]
  S -.-> I4[(authority-rows db)]
```

- Một space = id, component chủ, mục đích (một câu), corpus (vault + include + loại note), ngưỡng và cách chấm riêng kèm nguồn đo (hoặc nhãn provisional), kiểu worker (External hoặc Thread). Đường dẫn index suy ra từ id dưới `.fgos/runtime/search-spaces/<id>/`; người gọi không truyền đường dẫn.
- Cửa truy vấn nhận SpaceId; không có hàm nhiều space.
- Crate T0-native, pkm + ONNX sau cargo feature; consumer không bật feature thì không link pkm (như ACE `store`).
- Test kiến trúc: không crate nào ngoài crate này có pkm trong dependency, không mở db index.
- Hợp nhất code, không hợp nhất dữ liệu: vẫn một db mỗi space. Db đã có sẵn đổi vị trí khi chuyển consumer thì index dựng lại (là view, L3).
- Vì sao khác "một index lớn": cosine chỉ có nghĩa trong corpus đã đo; trộn corpus làm ngưỡng mất nghĩa (F7 là ví dụ).

## 7. Danh mục hạng mục / task {#tasks}

Đều là đề xuất; hàng backlog do owner chọn, shaper không ghi. Tất cả KHÔNG thuộc p-peokivdmox.

### Task: đo recall hàng authority {#task-measure-authority-recall}
Mục tiêu: bộ câu hỏi vàng trên 51 hàng, so locate chữ với hybrid trên profile tạm ngoài cây repo; kết luận giữ hay bỏ p-peokivdmox. D-ID: chờ Q3, Q6. Verify nháp: báo cáo đo có top-3/top-10 cạnh nhau. Là đầu vào cho các task sau.

### Task: gom glue hai consumer vào crate chung {#task-gather-pkm-glue}
Mục tiêu: crate T0-native chỉ nó link pkm; documentation và ACE chuyển sang; xoá glue trùng; recall gate doc locate giữ nguyên số. Chờ Q4 (declare), Q1. Verify nháp: `cargo test --workspace`, `fgos doc locate --eval` trên corpus ghim không giảm, test kiến trúc mới. Hàng backlog đề xuất: "Gom mọi glue pkm vào một crate semantic-search; documentation và ACE là consumer (area: component-authority hoặc documentation)".

### Task: sổ khai báo space và test kiến trúc {#task-space-registry}
Mục tiêu: file khai báo + loader + luật "không crate nào khác link pkm / mở db". Chờ Q1, Q2. Hàng đề xuất: "Khai báo search space một lần, đường dẫn index suy từ id".

### Task: gỡ ghép nối ngưỡng rows-dùng-rules và đo rows {#task-row-threshold}
Mục tiêu: rows khai ngưỡng riêng (provisional 0.93 đến khi đo), `nearest_rows` hết đọc profile rules. Chờ Q5. Hàng đề xuất: "Đo ngưỡng near-duplicate của backlog rows trên backlog thật và gỡ mượn ngưỡng rules".

### Task: space authority-rows {#task-authority-space}
Mục tiêu: nếu đo dương, sinh note từ mô hình (Q6 A), space thứ tư, `authority locate` hybrid. Đây chính là p-peokivdmox làm trên nền C; chỉ làm khi task đo dương. Chờ Q3, Q6.

Quan hệ: task đo độc lập; gom glue và sổ khai báo cùng nằm trên crate, chạy theo thứ tự crate trước, sổ sau; ngưỡng rows sau sổ; space authority cuối. Pin pkm không đổi ở bất kỳ task nào.

## Còn mở cho owner

Q1-Q6 như §1. Mỗi câu có mặc định; im lặng thì áp mặc định và ghi tạm thời (provisional).
