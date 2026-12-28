---
id: ds-v34ufhmqlk
title: "Convention holds other components' logic in code, has a broken backlog kind, unread fields and rules that consumers bypass"
status: open
source:
  - p-aq3eeqr7wp
created: 2026-12-28
planner: head:shaper-ds-v34ufhmqlk
host: fg-server2-jdp2bv
---

discussion: open

## Hand-off

- **Outcome:** Convention chạy hoàn toàn theo khai báo, chia ba lớp. Core chỉ giữ bộ máy và quy tắc fgOS cần ở mọi project; domain
  coding khai mặc định theo ngôn ngữ; quy tắc riêng của một project nằm trong project đó. Mọi nơi hỏi Convention, không còn bản
  chép. Agent ở project mới tự xem được quy tắc đang có hiệu lực và biết khai ở đâu.
- **Constraints:**
  - Convention là core: không nhắc tên domain, ngôn ngữ hay project nào. Host đọc và ghép các lớp.
  - Project không đổi được quy tắc core; chỉ ghi đè mặc định của domain và thêm quy tắc mới.
  - Mặc định của domain chỉ mô tả, không chặn. Chỉ project được khai quy tắc chặn.
  - Không đổi tên hay di chuyển file sẵn có; id cũ (`p-<8 hex>`, `STR<n>`, `wf-...`) vẫn đọc được.
  - Kết quả lệnh `classify` không bớt trường nào.
  - Hàng rào file ở gốc repo fgOS không được yếu đi ở bất kỳ bước nào: một commit không thể tự cho phép file của chính nó.
  - Đổi contract thì chuyển mọi nơi gọi và xoá đường cũ trong cùng đợt.
- **Non-goals:** ngôn ngữ ngoài Rust và Node; quy ước theo môi trường (Docker...); mặc định cho domain marketing và council; lệnh ghi
  quy tắc; skill riêng; `fgos init` tạo file mẫu; xoá regex trong JSON Schema của `packages/work-item/contracts/`.
- **Acceptance criteria:**
  1. [core] Đổi mẫu tên hoặc hình dạng id trong dữ liệu thì tên sinh ra và kết quả kiểm đổi theo, không sửa code; test chứng minh bằng
     một bộ quy tắc khác bộ phát hành.
  2. [core] Hình dạng id backlog và thảo luận có đúng một khai báo; không còn hàm nào ngoài Convention tự kiểm hay tự tách. Regex
     trong JSON Schema được một test so với khai báo đó.
  3. [core] Alias `backlog` và `index` không còn trong code; `invalid-kind` liệt kê các loại hợp lệ.
  4. [core] Trình nạp từ chối trường lạ và tên dạng cũ không biết; các trường không ai đọc ở §3 hàng 3 đã xoá.
  5. [core] Ở project không có file quy tắc, `fgos convention check -- docs/x.md tsconfig.json` không báo vi phạm; ở project Node,
     `classify` nhận ra `package.json`.
  6. [core] Ở repo fgOS, `check` và `classify` trên mọi file git đang theo dõi cho cùng kết quả trước và sau khi tách, trừ các khác
     biệt được kế hoạch nêu tên.
  7. [core] Quy tắc trong file của project có hiệu lực; trùng `id` với quy tắc core thì bị từ chối và nêu tên; file hỏng thì lệnh
     báo lỗi và `fgos doctor` báo đỏ.
  8. [core] Hook commit của repo fgOS vẫn từ chối file gốc lạ, kể cả khi commit đó thêm luôn quy tắc cho phép.
  9. [core] Có lệnh đọc liệt kê quy tắc đang có hiệu lực, mỗi quy tắc ghi lớp nó đến; chỉ dẫn `convention-paths` nêu lệnh này và chỗ
     khai.
  10. [debt-ok] Đường dẫn `plans/backlog`, `plans/discussions` viết cứng trong code sản xuất được thay bằng hỏi Convention.
  11. [core] `fgos coding verify --base main` đạt.
- **Open points that block only part:** không có.
- **Domain:** coding (quy trình làm việc). Component: `convention`, domain-scope `core`.
- **Source ids:** p-aq3eeqr7wp.

# Convention: dữ liệu quyết định, mọi nơi hỏi một cửa

## 1. Trạng thái hiện tại

Vòng 5 (2026-12-28 11:42). Chủ dự án chọn A: mặc định của domain chỉ mô tả, không chặn. Thiết kế đầy đủ ở §6, tiêu chí ở Hand-off. Còn một
việc: chủ dự án duyệt cả thiết kế, gồm ba điểm shaper chọn (S1 đến S3 ở §6).

## 2. Mục tiêu & đề bài

Convention là phần của fgOS giữ quy tắc đặt tên và nơi đặt file. Quy tắc phải nằm trong một file dữ liệu
(`packages/convention/contracts/convention.rules.v1.json`), và nơi nào cần thì hỏi Convention. Hiện nay một phần quy tắc của
backlog và thảo luận nằm cứng trong code, loại `backlog` trả lời sai, có trường khai ra mà không ai đọc, và nhiều nơi tự
chép lại quy tắc. Hậu quả: sửa file dữ liệu thì hành vi không đổi theo, hoặc đổi một nơi mà nơi khác vẫn chạy theo bản cũ.
Kết quả mong muốn: mỗi quy tắc có đúng một chỗ khai, chỗ đó thật sự điều khiển hành vi, và không còn bản chép. Đây là việc
dọn, không thêm tính năng.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Bằng chứng đã kiểm | Hướng đề xuất (tạm, chưa chốt) |
|---|---|---|---|
| 1 | Hình dạng id của backlog và thảo luận nằm cứng trong code Convention | `operations.rs:111,119` viết cứng tiền tố, độ dài, bảng chữ; `operations.rs:635` chỉ nhận đúng chuỗi `{id}-{slug}.md`. File dữ liệu cũng khai `backlog-id` và `discussion-id` nhưng lỏng hơn, và chỉ test đọc | Thêm tiền tố và độ dài cố định vào khai báo id trong file dữ liệu; mẫu tên trỏ tới khai báo đó; code khớp mẫu chung, không rẽ nhánh theo loại |
| 2 | `--kind backlog` trả `invalid-kind` | Đã chạy lại. Tên `backlog` thuộc về dòng `doc-backlog-1` (file `docs/backlog.md`, nay chỉ còn là trang chỉ đường), nên đoạn alias ở `operations.rs:135` không bao giờ chạy tới | Bỏ alias `backlog` và `index` trong code; dùng hai tên đang chạy đúng là `backlog-item`, `backlog-index`; lỗi `invalid-kind` liệt kê các loại hợp lệ |
| 3 | Trường không ai đọc | `requiredMetadataFields` có ở 9 quy tắc, đều rỗng; `roots` có ở cả 102 quy tắc vị trí nhưng code chỉ đọc `roots` của quy tắc tên | Xoá các trường này, và cho trình nạp từ chối trường lạ để lỗi không quay lại |
| 4 | Nơi dùng đi vòng | Quy tắc id bị chép ở ít nhất 8 chỗ trong 5 file (vòng 2 thấy thêm 4 file tự tách tiền tố `ds-` hoặc `p-`: `discussion_source.rs`, `backlog_checkpoint.rs`, `refcheck.rs`, `authority/model.rs`; kế hoạch phải đếm lại): `portfolio.rs` (2), `head_relay.rs` (3), `head_claim.rs`, `standing_order_source.rs`, `domains/coding/rust/src/plan/rules.rs`. Đường dẫn `plans/backlog`, `plans/discussions` viết cứng ở nhiều file nữa | Chuyển mọi chỗ sang hỏi Convention và xoá bản chép trong cùng đợt |
| 5 | Phải hỏi mẹo vì thiếu hàm | `packages/execution/rust/src/hosts.rs:60` dựng một báo cáo giả để kiểm tên thư mục kế hoạch; `domains/coding/rust/src/host.rs` hỏi đường dẫn với slug `x` chỉ để biết thư mục gốc | Convention có hàm kiểm tên thư mục kế hoạch và hàm trả thư mục gốc theo loại; bỏ hai chỗ mẹo |
| 6 | `classify` trả `cardinality`, `scope`, `generated` mà không nơi nào trong repo đọc | Đã tìm trong `scripts`, `.githooks` và crate Convention. Không biết project ngoài có đọc không | Giữ nguyên đầu ra, vì đây là lệnh công khai |
| 8 | Quy tắc riêng của repo fgOS nằm trong thành phần core và được phát hành cho mọi project | Cả 102 quy tắc vị trí là của repo này: 83 cho `docs/`, 16 cho file ở gốc repo, 1 cho `packages/component-authority/model/`, 2 chỉ phục vụ test. Chỉ 7 quy tắc tên là chung. Lệnh `check` chỉ xét chuỗi đường dẫn nên ở project khác cũng báo `docs/x.md` bị cấm. Mức hại hiện thấp vì hook commit chỉ chạy các cổng này trong repo fgOS | Tách 102 quy tắc ra khỏi core. Chuyển vào lớp domain và lớp project (hàng 13, 14) |
| 9 | Hiểu biết khác còn nằm cứng trong code | `check_path` viết cứng loại `report` cho lỗi `wrong-location`; tên dạng cũ (`legacy-backlog-name`...) là nhánh trong code, gõ sai trong dữ liệu thì im lặng không khớp | Trình nạp từ chối tên dạng cũ không biết; gộp cùng hàng 1 |
| 10 | Quy tắc hứa nhiều hơn làm | Đã chạy lại: `plans/not-a-date/plan.md` không bị báo (quy tắc `plan` có `scope` rỗng); `docs/platform/convention/anything-new/README.md` được nhận | Kiểm thật tên thư mục kế hoạch, mức cảnh báo; siết quy tắc README theo danh sách thư mục đã có tên |
| 11 | Bản chép quy tắc tên khác | `persona.rs` tự kiểm tên persona; `head_session/mod.rs` tự kiểm persona và tên phiên; `scripts/convention-conformance.mjs` viết lại thuật toán khớp đường dẫn; `.githooks/pre-commit` tự đọc file quy tắc | Gộp vào hàng 4 |
| 12 | Danh sách từ giữ chỗ của `seat-id` là bố cục thư mục chạy của Execution | `convention.rules.v1.json`, mục `seat-id.reserved` | Giữ: đây là dữ liệu, không phải logic; ghi rõ Execution là bên quyết định |
| 13 | Mặc định theo ngôn ngữ, môi trường của domain coding | Đã có tiền lệ: `domains/coding/checks.yaml` khai các bước kiểm mặc định dưới `languages:`; `packages/config/contracts/detected.v1.json` nhận ra `rust` (`Cargo.toml`) và `node` (`package.json`); project ghi đè theo tên. Quy ước chưa có gì tương tự | Khai theo đúng mẫu đó. Chỉ khai ngôn ngữ có nơi dùng thật: `rust` và `node`, vì chính repo fgOS dùng cả hai. "Môi trường" (Docker...) dùng cùng cách, thêm khi có project cần. Chốt: mặc định chỉ mô tả, không chặn (D4) |
| 14 | File quy tắc của project nằm ở đâu (Q13) | Worktree này không có `.fgos/config.yaml`, nên quy tắc đặt trong `.fgos/` có thể không theo nhánh; bước kiểm quy ước lại chạy trên từng nhánh | Theo mẫu `authority.modelDir`: khoá cấu hình trỏ tới file (S1 ở §6) |
| 15 | Agent của project mới biết dùng và khai quy ước bằng cách nào | Đã kiểm: chỉ dẫn `convention-paths` chỉ dạy lấy tên và đường dẫn; `fgos convention` không có lệnh liệt kê loại hay xem quy tắc; `invalid-kind` không nói loại nào hợp lệ; `doctor` và `init` không nhắc tới quy ước. Config đã có mẫu tốt: `show` nói giá trị đến từ lớp nào, `explain`, `check`, `set` kèm lý do | Cần, nhưng nhỏ: (1) một lệnh đọc liệt kê quy tắc đang có hiệu lực và lớp của từng quy tắc; (2) lỗi kèm danh sách hợp lệ và cách khai; (3) thêm một hai câu vào chỉ dẫn sẵn có; (4) `doctor` báo file quy tắc của project bị lỗi. `init` không tạo file: không khai gì thì mặc định vẫn chạy |
| 16 | Siết quy tắc ở hàng 10 ảnh hưởng gì | Đo ở vòng 5: 2 trên 452 thư mục trong `plans/` có tên lệch (`260925-documentation-authority-unification`, `handoffs`); một `README.md` ngoài danh sách tên, vẫn hợp lệ theo quy tắc lịch sử | Làm; tên thư mục kế hoạch chỉ cảnh báo |
| 7 | Spec lệch code | Spec §3.1 liệt kê 5 loại tên, file dữ liệu có 7; §3.1 nói `docs/journals/` bị báo sai chỗ, trong khi một quy tắc nhận thư mục này | Sửa spec trong cùng đợt |

Ngoài phạm vi (đề xuất):
- Mẫu regex trong các file JSON Schema của `packages/work-item/contracts/`: schema phải tự đủ. Cần một test so chúng với
  Convention, không phải xoá.
- Đổi tên hay di chuyển file đã có trên đĩa. Các id cũ (`p-<8 hex>`, `STR<n>`, `wf-...`) vẫn phải đọc được.

Chưa kiểm: số chính xác các chỗ viết cứng đường dẫn (bản audit ước tối đa khoảng 168 dòng trong 44 file, có lẫn test và chú
thích); ảnh hưởng tới project ngoài.

## 4. Quyết định đã chốt

| ID | Quyết định | Căn cứ |
|---|---|---|
| D1 | Convention chạy theo khai báo: quy tắc nằm trong dữ liệu, code chỉ đọc và khớp, không rẽ nhánh theo từng loại | Đề xuất vòng 1; chủ dự án đồng ý vòng 3 |
| D2 | Convention là thành phần core. Khai báo chỉ đúng với repo fgOS rời khỏi core và không được phát hành cho project khác | Chủ dự án nêu vòng 2, khẳng định lại vòng 3 |
| D3 | Ba lớp: core, mặc định của domain (khai theo ngôn ngữ), project | Chủ dự án gợi ý vòng 3, dùng tiếp ở vòng 4 và 5 |
| D4 | Mặc định của domain chỉ mô tả, không chặn; muốn chặn thì project tự khai | Đề xuất vòng 3, nhắc lại vòng 4; chủ dự án chọn A vòng 5 |

## 5. Q&A log

- 2026-12-28 11:30, chủ dự án hỏi: "thảo luận này về việc gì?" Shaper trả lời: sửa Convention, bốn lỗi, chưa chốt gì.
- 2026-12-28 11:33, chủ dự án: "component này đúng phải là core, không phải coding, em thấy sao?" và yêu cầu đọc bản audit. Shaper: đồng ý;
  mô hình thành phần đã ghi core; rút lại đề xuất vòng 1 là để hàng 8 ra ngoài phạm vi; hỏi lại phạm vi.
- 2026-12-28 11:37, chủ dự án: "điều quan trọng là convention nên sử dụng khai báo này anh đồng ý. thực chất bối cảnh chúng ta là fgos đang
  develop fgos nên mấy khai báo này nếu đi qua projects khác đúng sẽ không còn, nhưng với coding domain, có thể có default
  convention cho các loại ngôn ngữ, env khác nhau?" Shaper: đồng ý; đề xuất ba lớp, theo mẫu `checks.yaml` sẵn có.
- 2026-12-28 11:40, chủ dự án: "như vậy có cần thêm gì để khi agent của project mới nó cũng biết cách dùng/config cho convention?" Shaper:
  có, bốn thứ nhỏ ở hàng 15; không thêm skill hay trình hướng dẫn riêng. Câu về mặc định chặn hay mô tả chưa được trả lời, giữ
  "chỉ mô tả" là tạm.
- 2026-12-28 11:42, chủ dự án: "A" (mặc định chỉ mô tả). Shaper sửa lời đã nói ở vòng 3: project không được ghi đè quy tắc core.

## 6. Thiết kế đã chốt {#design}

**Ba lớp.**

| Lớp | Nằm ở đâu | Chứa gì |
|---|---|---|
| Core | `packages/convention/contracts/` | Bộ máy; 7 quy tắc tên (báo cáo, kế hoạch, nhật ký, thảo luận, dòng backlog, chỉ mục backlog, chủ đề chiến lược); hình dạng id; thư mục build fgOS tạo ra |
| Domain | một file dữ liệu trong `domains/coding/`, khai dưới `languages:` như `checks.yaml` | `rust`: `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `rustfmt.toml`; `node`: `package.json`, `package-lock.json` |
| Project | một file của project | Repo fgOS: 83 quy tắc `docs/`, phần còn lại của gốc repo kể cả quy tắc cấm file lạ, quy tắc cho mô hình thành phần |

Host nhận ra ngôn ngữ bằng bảng có sẵn của Config (`languageMarkers`), ghép các lớp theo `id`, rồi đưa bộ quy tắc cho Convention.
Hai quy tắc chỉ phục vụ test chuyển vào dữ liệu test.

**Ai thắng.** Project ghi đè mặc định của domain và thêm quy tắc mới. Trùng `id` hoặc loại với quy tắc core thì bị từ chối: code
fgOS đọc kế hoạch, thảo luận, backlog theo quy tắc core, nên đổi riêng ở project sẽ làm fgOS tìm sai chỗ. Điều này thay câu
"project thắng mọi quy tắc đóng gói" ở spec §3.3.

**Shaper chọn, duyệt cùng thiết kế:**
- **S1. Chỗ đặt file của project (đóng Q13).** Khoá cấu hình `convention.rulesFile`, theo mẫu `authority.modelDir`: mặc định trong
  `.fgos/` (đọc từ checkout chính), hoặc một đường dẫn khác thì đi cùng nhánh. Repo fgOS dùng cách thứ hai, để thay đổi quy tắc
  được xét trên cùng nhánh với phần việc cần nó.
- **S2. Cách sửa.** Sửa file như mọi file khác, có git ghi lại; `fgos convention` và `fgos doctor` báo khi khai sai. Không thêm
  lệnh ghi.
- **S3. Hàng rào file gốc của repo fgOS.** Hook xét bằng quy tắc đã có ở HEAD, không phải quy tắc đang chờ commit. Nhờ đó thêm
  quy tắc không còn phải đợi một bản phát hành mới được kích hoạt.

**Khớp theo dữ liệu.** Khai báo id có tiền tố và độ dài cố định; mẫu tên trỏ tới khai báo đó. Code khớp mọi mẫu bằng một đường
chung. Tên dạng cũ không biết thì trình nạp từ chối.

**Agent biết dùng.** Lệnh đọc liệt kê quy tắc và lớp; lỗi kèm danh sách hợp lệ; chỉ dẫn sẵn có thêm một hai câu; doctor kiểm file.

```mermaid
flowchart LR
  C[Core: quy tắc chung] --> H[Host ghép theo id]
  L[Domain coding: mặc định theo ngôn ngữ] --> H
  P[Project: quy tắc riêng] --> H
  H --> V[Convention: tên, kiểm, phân loại, liệt kê]
  V --> U[Hook, bước kiểm, agent, code fgOS]
```

**Trường hợp xấu nhất.** Lúc chuyển 102 quy tắc ra ngoài, hook của repo fgOS chạy với bản phát hành cũ hoặc thiếu file quy tắc: hoặc
chặn nhầm mọi commit thêm file gốc, hoặc bỏ lọt file lạ. Hướng hỏng phải là chặn nhầm. Đường lùi: hoàn tác một commit đã land, không
đụng trạng thái ngoài repo.

## 7. Danh mục hạng mục / task {#tasks}

Một kế hoạch, năm phần; phần 1 và 2 đứng được một mình.

### Dọn core {#task-clean-core}
D1; tiêu chí 1, 3, 4. Kiểm: `cargo test -p fgos-convention`.

### Gom nơi dùng {#task-one-door}
D1; tiêu chí 2, 10; cần phần dọn core. Thêm hàm kiểm tên thư mục kế hoạch và hàm trả thư mục gốc theo loại, bỏ hai chỗ hỏi mẹo (§3
hàng 5). Kế hoạch đếm lại số bản chép trước khi sửa.

### Ghép ba lớp {#task-layers}
D2, D3, D4, S1; tiêu chí 5, 7; cần phần dọn core.

### Chuyển quy tắc của repo fgOS {#task-move-repo-rules}
D2, S3; tiêu chí 6, 8; cần phần ghép ba lớp. Rủi ro cao nhất: hook và bộ quy tắc đổi cùng lúc.

### Cho agent biết dùng, sửa spec {#task-agent-surface}
S2; tiêu chí 9; cần phần ghép ba lớp. Sửa spec Convention §1, §2, §3, §9 và dòng `convention` trong mô hình thành phần nếu trách
nhiệm đổi.

## Nguồn

- Dòng backlog p-aq3eeqr7wp; lượt khảo sát unit-run-1798431840140-ea55684a.
- `plans/reports/research-261227-1449-convention-data-audit.md`: bản audit ngày 2026-12-27, hiện chỉ có ở checkout chính, chưa
  commit; các phát hiện cần dùng đã chép vào §3.
- `docs/platform/convention/spec.md`; `domains/coding/checks.yaml`; `packages/config/contracts/detected.v1.json`;
  `core/config-standard/authority.yaml`.
