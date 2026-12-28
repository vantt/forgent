# Quan sát lead allocator và soát tài liệu các vai, 2026-12-28

## Lead `261226-1826-allocator-ledger-and-board` (đọc màn hình lúc khoảng 18:08, máy fg-server2)

- Đang chờ run `c-14814-1798454038679` (verify) hơn 34 phút; model Opus, context 60%.
- Theo chính nó kể với owner: một lần kiểm đầy đủ bị cắt ở 90 phút, hai lần bị cắt vì test quá 35 phút, lần gần nhất
  chạy hết 75 phút rồi đỏ vì lỗi có sẵn trên main; trong đó 20 phút chờ test treo ở bản so sánh.
- Main đổi giữa chừng nên phải gộp và kiểm lại.
- Lỗi của lead: giao soát plan mà không nêu dạng câu trả lời rồi báo nhầm là xong (mất khoảng 25 phút); để hạn
  35 phút cho lần chạy thứ hai dù lần đầu đã hỏng vì đúng hạn đó.
- Hook "Agent behavior linter" của máy owner chạy cả trong phiên head và chèn cảnh báo sau mỗi lượt. Đây là nhiễu;
  chưa đo ảnh hưởng.

## Tài liệu các vai

Đã sửa trên nhánh `fix/role-doctrine-contradictions` (chưa land):

- Supervisor: persona nói khởi động lead, skill nói không bao giờ. Nay: keeper khởi động lead cho plan mới,
  supervisor chỉ khởi động lại lead đã mất.
- Lead, shaper: persona cấm ghi backlog trong khi skill bảo tự mở row. Nay persona cho phép qua cửa work-item.
- `coding/deliver`: bỏ câu "merge consent và verify sau merge" ở bước land, vì land không tự kiểm gì.

Chưa sửa:

- `review-item` được gọi khi chưa có diff (`p-lhy2h66e5n`): lỗi code, dành làm plan thử B.
- Đã đọc `fgos-coding-discovering`, `fgos-coding-implement`, `fgos-leading`: chưa thấy chỗ mâu thuẫn đủ chắc để sửa.
  Đã đọc phần cuối của `fgos-shaping`, chưa đọc lại `fgos-coding-validating`.

## Chờ

Phiên store land và release `integrate/261228-store-and-watcher` (đã chứa `56da2de5b5`). Plan thử A và B chỉ chạy sau đó.
