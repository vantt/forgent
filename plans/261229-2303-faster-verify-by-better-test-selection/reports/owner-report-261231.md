# Báo cáo sáng 2026-12-31

## Chuyện gì đang xảy ra

Đợt 1 (phase 1–8) **chưa land và chưa kích hoạt**. Kể cả khi đã lưu được danh sách file, bản mới vẫn chậm hơn bản đang
chạy ở cả 10 thay đổi thử. `main` và release đang chạy không đổi.

| Thay đổi (giây) | Bản cũ | Bản mới, ước tính | Nếu làm thêm hai cải tiến, ước tính |
|---|---|---|---|
| Chỉ sửa tài liệu | 210 (đo) | 2.580 | 1.370 |
| Một script Node và test | 63 (đo) | 2.580 | 1.370 |
| Một crate lõi | 1.650 | 2.600 | 2.590 |
| `Cargo.lock` | 1.750 | 2.670 | 2.670 |

Số đầy đủ: `reports/selection-measure/result.md`.

## Nguyên nhân (đã đo)

- 112/233 binary test Rust không lấy được danh sách file. Chúng chiếm 1.611 trong 1.757 giây chạy thường, nên thay đổi nào
  cũng phải chạy chúng. Lý do chính: test dùng `git --git-dir`/`--work-tree` (59), đọc file ngoài dự án (27), chạy chương
  trình không theo dõi được (14).
- Theo dõi bằng `strace` làm lượt Rust đầu tiên chậm hơn 52–54%.
- Danh sách Rust không dùng lại được giữa các worktree có `.cargo/config.toml` khác nhau, mà worktree nào của `fgos` cũng
  thêm một dòng riêng.
- Phần Node chỉ 47/176 file có danh sách.

## Đang ở đâu

- Đã xong và đã push lên nhánh plan: phase 1, 3, 4, 5, 6.
- Phase 7 và 8: code và test xong, nằm ở nhánh `.../p07` và `.../p08` **chỉ trên máy này**, chưa gộp, chưa push. Bản sửa
  cuối của phase 8 chưa được review lại.
- Lượt kiểm tra cuối của phase 8: 8.861 test, chỉ đỏ một test vốn đỏ trên `main` (`p-drgduss52o`).

## Các lựa chọn

| | Làm gì | Lợi | Hại | Giá |
|---|---|---|---|---|
| **A** | Dừng sửa phase 8, điều tra trước: đo xem thời gian nằm ở đâu, chạy song song (phase 11) giảm được bao nhiêu, có nên tắt theo dõi Rust mặc định không | Chọn hướng dựa trên số đo | Chưa có gì dùng ngay | Khoảng nửa ngày máy, không sửa code sản phẩm |
| B | Sửa tiếp danh sách: dòng `target-dir`, không theo dõi lại binary không ra danh sách, chấp nhận git trong thư mục tạm | Tận dụng code đã viết | Ước tính tốt nhất vẫn 1.370 giây so với 63 giây cho một script Node | Khoảng một đêm, kết quả không chắc |
| C | Đóng plan ở đây, không land gì | Không tốn thêm | Mất cả các sửa lỗi "xanh giả" ở phase 4–7 | Không |

## Khuyến nghị

**A.** Cách "theo dõi từng binary để biết nó đọc file nào" không hợp với phần lớn test của repo này. Sửa thêm trước khi đo
hướng khác dễ tốn thêm một đêm mà vẫn trượt. Mặc định khi anh chưa trả lời: giữ nguyên, không chạy thêm gì.

## Phạm vi của câu trả lời

Đồng ý A: em đo và thử trên worktree riêng, rồi đưa phương án. Không land, không kích hoạt, không đổi cấu hình.

## Việc phụ cần biết

- Trên `main` còn test đỏ không phải do plan này: `p-drgduss52o`, `p-kgrxu2dkd2`.
- Các lượt đo đã ghi thêm dữ liệu vào `.fgos/runtime/coding/test-results.db` (chỉ là cache) và vài dòng vào
  `.fgos/runtime/test-affected-runs.jsonl` của checkout chính; loại các dòng này khi thống kê.
- Em đã xoá các thư mục build của em; `/` còn 128 GiB.
