---
id: ds-v34ufhmqlk
title: "Convention holds other components' logic in code, has a broken backlog kind, unread fields and rules that consumers bypass"
status: open
source:
  - p-aq3eeqr7wp
created: 2026-12-28
---

# Convention: dữ liệu quyết định, mọi nơi hỏi một cửa

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-28 11:33). Chủ dự án nêu: Convention là thành phần **core**, không phải coding. Đúng, và mô hình thành phần đã ghi như
vậy (`convention`: domain-scope `core`, stack `T1-identity`). Chữ "coding" ở dòng backlog chỉ nói cách làm việc này (sửa code
nên dùng quy trình và bước kiểm của domain coding); không có domain `core` để ghi vào đó. Hệ quả cho thiết kế: core không
được mang hiểu biết riêng của một repo hay một domain, nên phần quy tắc riêng của repo fgOS (hàng 8) trở thành câu hỏi chính.
Bản audit ngày 2026-12-27 đã được đưa đủ vào §3. Chưa điểm nào được chốt.

Đang mở: có đưa hàng 8 vào thảo luận này không (hỏi trong chat ở vòng 2).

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
| 8 | Quy tắc riêng của repo fgOS nằm trong thành phần core và được phát hành cho mọi project | Cả 102 quy tắc vị trí là của repo này: 83 cho `docs/`, 16 cho file ở gốc repo, 1 cho `packages/component-authority/model/`, 2 chỉ phục vụ test. Chỉ 7 quy tắc tên là chung. Lệnh `check` chỉ xét chuỗi đường dẫn nên ở project khác cũng báo `docs/x.md` bị cấm. Mức hại hiện thấp vì hook commit chỉ chạy các cổng này trong repo fgOS | Tách 102 quy tắc ra khỏi core. Cần chọn nơi đặt quy tắc theo project (Q13 của spec, đang để ngỏ). Chờ chủ dự án |
| 9 | Hiểu biết khác còn nằm cứng trong code | `check_path` viết cứng loại `report` cho lỗi `wrong-location`; tên dạng cũ (`legacy-backlog-name`...) là nhánh trong code, gõ sai trong dữ liệu thì im lặng không khớp | Trình nạp từ chối tên dạng cũ không biết; gộp cùng hàng 1 |
| 10 | Quy tắc hứa nhiều hơn làm | Đã chạy lại: `plans/not-a-date/plan.md` không bị báo (quy tắc `plan` có `scope` rỗng); `docs/platform/convention/anything-new/README.md` được nhận | Kiểm thật tên thư mục kế hoạch, mức cảnh báo; siết quy tắc README theo danh sách thư mục đã có tên |
| 11 | Bản chép quy tắc tên khác | `persona.rs` tự kiểm tên persona; `head_session/mod.rs` tự kiểm persona và tên phiên; `scripts/convention-conformance.mjs` viết lại thuật toán khớp đường dẫn; `.githooks/pre-commit` tự đọc file quy tắc | Gộp vào hàng 4 |
| 12 | Danh sách từ giữ chỗ của `seat-id` là bố cục thư mục chạy của Execution | `convention.rules.v1.json`, mục `seat-id.reserved` | Giữ: đây là dữ liệu, không phải logic; ghi rõ Execution là bên quyết định |
| 7 | Spec lệch code | Spec §3.1 liệt kê 5 loại tên, file dữ liệu có 7; §3.1 nói `docs/journals/` bị báo sai chỗ, trong khi một quy tắc nhận thư mục này | Sửa spec trong cùng đợt |

Ngoài phạm vi (đề xuất):
- Mẫu regex trong các file JSON Schema của `packages/work-item/contracts/`: schema phải tự đủ. Cần một test so chúng với
  Convention, không phải xoá.
- Đổi tên hay di chuyển file đã có trên đĩa. Các id cũ (`p-<8 hex>`, `STR<n>`, `wf-...`) vẫn phải đọc được.

Chưa kiểm: số chính xác các chỗ viết cứng đường dẫn (bản audit ước tối đa khoảng 168 dòng trong 44 file, có lẫn test và chú
thích); ảnh hưởng tới project ngoài.

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-28 11:30, chủ dự án hỏi: "thảo luận này về việc gì?" Shaper trả lời: sửa Convention, bốn lỗi, chưa chốt gì.
- 2026-12-28 11:33, chủ dự án: "component này đúng phải là core, không phải coding, em thấy sao?" và yêu cầu đọc bản audit. Shaper: đồng ý;
  mô hình thành phần đã ghi core; rút lại đề xuất vòng 1 là để hàng 8 ra ngoài phạm vi; hỏi lại phạm vi.

## 6. Thiết kế đã chốt {#design}

Chưa có; viết khi §4 có quyết định.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; viết khi §6 rõ hình.

## Nguồn

- Dòng backlog p-aq3eeqr7wp; lượt khảo sát unit-run-1798431840140-ea55684a.
- `plans/reports/research-261227-1449-convention-data-audit.md`: bản audit ngày 2026-12-27, hiện chỉ có ở checkout chính,
  chưa commit.
- `docs/platform/convention/spec.md`.
