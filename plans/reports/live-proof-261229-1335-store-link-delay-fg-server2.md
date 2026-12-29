# p-wkfhqrhxk5: số đo fg-server2

Đọc lúc 2026-12-29 13:35 +0700 bằng `fgos events status --json`, release đang chạy kích hoạt 2026-12-29 01:26.
linkDelay: count 100, p50 1249 ms, p95 2992 ms (ngưỡng p95 <= 5000). Chưa đọc fg-server.

## fg-server

Owner chạy `fgos events status --json` trên fg-server và dán kết quả trong chat (nhận lúc 2026-12-29 ~15:19 +0700):
linkDelay: count 100, p50 1001 ms, p95 3590 ms (ngưỡng p95 <= 5000).

Kết luận: cả hai máy đạt ngưỡng. Còn việc ghi hai số này vào row p-wkfhqrhxk5 ở lần land kế tiếp.

## Sau khi nâng cấp lên 0ae9924f8b

Đọc lúc 2026-12-29 18:08 +0700 trên fg-server2: message bus thấy fg-server-sqs7es đang `up`, có kênh `store-sync` (bản mới). linkDelay: count 100, p50 680 ms, p95 1742 ms.
