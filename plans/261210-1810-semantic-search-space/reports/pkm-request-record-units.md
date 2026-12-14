# Yêu cầu cải tiến pkm: phần tử của list trong file dữ liệu thành đơn vị, và tìm kiếm theo độ mịn `unit`

## Vấn đề

pkm v0.8.0 đọc `.yaml`/`.json` thành **một note mỗi file**, cả file là frontmatter, và chỉ có một span gốc phủ cả file
(`docs/DECISIONS.md` mục "Note từ file YAML và JSON (2026-12-10)", `crates/pkm-vault/src/formats.rs`).

Với một file dữ liệu là **danh sách bản ghi**, đơn vị có nghĩa là từng phần tử chứ không phải cả file. Ba hậu quả:

- Gốc là list thì bị coi là note lỗi frontmatter (R0).
- Chunk cắt ngang ranh giới bản ghi.
- Tìm kiếm chỉ xếp hạng được cả file, vì hiện giữ chunk gần nhất mỗi note rồi xếp theo note
  (`crates/pkm-search/src/query/branches.rs`, nhánh vector).

## Bên dùng thật

fgOS có `packages/component-authority/model/components.yaml`. Gốc của file là một list 51 phần tử, khoảng 75 KB. Mỗi
phần tử có các trường `id`, `canonical`, `aliases`, `meaning`, `summary`, `owns`, `paths`…

fgOS cần lệnh "tìm component theo nghĩa": một câu thường, trả về các phần tử xếp theo hybrid BM25 cộng embedding.
fgOS **không** muốn tách file thành n file nhỏ, cũng không muốn tự embed bên ngoài pkm.

## Hướng đề nghị: mở rộng khái niệm đã có, không thêm khái niệm mới

pkm đã có sẵn ba thứ:

- **Đơn vị dưới note** (`units`, khai ở type trong file gói): `docs/DECISIONS.md` mục "Đơn vị dưới note và mã trần
  tách lúc đọc note", `crates/pkm-core/src/schema.rs` (`UnitRule`, `UnitKind`).
- **Mô hình span**.
- **Thiết kế tìm kiếm theo độ mịn** `leaf`/`unit`/`section`/`note` (`docs/spans.md` §6, bước S5.x).

Đề nghị làm ba việc, cả ba đều là cơ chế chung:

1. **Span theo phần tử list.** Trong file dữ liệu, mỗi phần tử của một list thành một span riêng, có địa chỉ theo
   trường id của phần tử, để chunker cắt ở ranh giới phần tử. Gốc là list không còn là R0 khi type của file khai đơn
   vị theo phần tử.
2. **`units` nhận phần tử list.** Ví dụ `units: [{in: entry, id: <trường>}]`, thêm `at: <đường tới list>` nếu list
   không nằm ở gốc. Các trường của phần tử thành props của đơn vị. Mã đơn vị giải được qua mention và link đoạn
   (`[[file.yaml#^<id>]]`) như đơn vị Markdown hiện nay.
3. **Tìm kiếm theo độ mịn `unit`** (S5.x). Kết quả trả span hoặc đơn vị tốt nhất, kèm `span: {addr, kind, lines,
   chain}`, xếp hạng theo đơn vị chứ không gộp về note. Cả nhánh BM25 lẫn nhánh vector đều theo độ mịn này. Việc
   này có ích cả cho Markdown (bullet và hàng bảng có mã).

Phía bên dùng chỉ khai bằng cơ chế sẵn có:

- profile: `vault.formats: [md, yaml]` và
  `vault.types: [{path: "packages/component-authority/model/components.yaml", type: component}]`
- file gói: type `component` với `units: [{in: entry, id: id}]`

## Bất biến phải giữ

- Id note vẫn là đường dẫn file. Phần tử là đơn vị hay span, **không** phải note riêng.
- Keeper và watcher vẫn chạy theo file. Phần tử thêm hay mất thì đơn vị được tính lại theo note, không có bảng ánh xạ
  một file ra nhiều note.
- File dữ liệu vẫn chỉ đọc; pkm không ghi ngược.
- Tính năng bật thêm qua type, nên vault cũ, chữ ký luật chọn file và snapshot giữ nguyên khi không khai.
- Đổi mẫu `units` thì build lại theo cơ chế `meta.codes` sẵn có.

## Ngoài phạm vi

- Biến mỗi phần tử thành một note đầy đủ (truy vấn `select` và kiểm tra theo type như note). Đó là quyết định riêng,
  chỉ làm khi có bên dùng thật cần.
- Khoá mới ở profile kiểu `vault.records`, vì nó lặp việc của `vault.types` và `units`.

## Xong nghĩa là

- Một vault thử có file YAML gốc list (lấy mẫu vài phần tử như trên) và type khai `units in: entry`:
  - không có R0;
  - mỗi phần tử có span và đơn vị riêng;
  - `[[file.yaml#^<id>]]` và mã trần giải tới đúng phần tử.
- Tìm kiếm ở độ mịn `unit` trả các phần tử xếp hạng riêng, kèm địa chỉ span. Ở độ mịn `note`, kết quả giống hệt
  v0.8.0.
- Một bản phát hành có tag, có ghi trong DECISIONS.md và MCP-CHANGELOG nếu đầu ra MCP đổi. fgOS sẽ nâng pin lên tag đó.

Chi tiết cú pháp, tên khoá và cách chia bước là quyết định của pkm theo quy trình của pkm. Ở trên chỉ là đề xuất hình
dạng.
