# Bàn giao cho bên store: `fgos backlog checkpoint` chạy hàng chục phút

Row: `p-tzxd6f6fde`. Liên quan: `p-b2gs5epuy2` (checkpoint bị cắt ở 60 giây), `p-xyznocwbz2` (bị cắt giữa chừng thì để lại file dở trong main checkout).

## Triệu chứng

- Chạy rất lâu trên cả máy này và `fg-server`. Trên máy này em dừng tay sau khoảng 7 phút, chưa xong.
- Giữ slot merge của main suốt lúc chạy, nên mọi lần land phải đợi.
- Agent bị cắt ở 60 giây thì không bao giờ xong.

## Đã đo

- Khoảng 13 tiến trình git trong sandbox mỗi giây (`cat-file --batch` và `cat-file --batch -Z`), CPU thấp, tổng hơn 5.000.
- `TipFiles::created_text` (`apps/fgos/src/wiring/backlog_checkpoint.rs:501`, có từ `c47f5bfe3c`) duyệt cả 27.537 commit bằng `walk_commits`, đọc file ở từng commit bằng `read_paths_at_many` (nhóm 64), để tìm commit tạo file. Làm lại cho mỗi file được hỏi.
- `git log --diff-filter=A -- <path>` trả lời trong 0,6 giây.

## Chưa đo

- Theo thiết kế, một file chỉ cần khoảng 800 tiến trình, mà thực tế hơn 5.000. Nghi `walk_commits` (`packages/git/rust/src/driver.rs`) thay mới cache commit mỗi lần trượt nên đọc lại cùng commit. Cũng có thể do nhiều file cùng phải duyệt. Cần đo.
- Giới hạn 60 giây nằm ở đâu: em chưa xem.

## Hướng sửa đề nghị

Hỏi git một lần "commit nào thêm file này" qua cổng Git, giữ nguyên nghĩa và mã từ chối của `created_text`. Đo lại, nếu cache đúng là lỗi thì sửa luôn.

Khi thử, đừng chạy checkpoint thật trên repo đang dùng: nó ghi và land main.

## Hai thứ còn kẹt cùng lúc

- `checkpoint-row-invalid`, `unknown-source`: row `p-bxrrowpwra` tạo trên `fg-server` không có file row ở máy này, mà `plans/261106-1216-doctor-readiness-only` đang trỏ tới. Cùng lần đó báo `plans/discussions/ds-2codhmcri4-.../DISCUSSION.md` (chưa commit) có trạng thái `discussing` không hợp lệ.
- `plans/261226-1648-fast-p-elpp5kv3nx/plan.md` đang sửa dở trong main checkout máy này (thêm footprint, ghi lúc 11:01 ngày 28/12). Có thể là trường hợp của `p-xyznocwbz2`. Chưa đụng vào.

## Việc chờ checkpoint chạy được

Ba kế hoạch `261227-1520-disk-floor-per-filesystem`, `261226-2245-click-in-asking-session`, `261226-2242-keeper-closes-noise` đã ghi `done` trong store. Checkpoint thành công sẽ render frontmatter và đóng `p-4rx4bdlmka`, `p-woywttax5c`.
