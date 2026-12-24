---
id: ds-tavwapf4xk
title: "Cầu nối giữa các máy và bus cục bộ trên nó"
status: open
source:
  - p-zkqi6v7h45
created: 2026-12-24
---

discussion: open

## 1. Trạng thái hiện tại

Mở ngày 2026-12-24 theo lệnh của owner, tách khỏi cụm gateway (`ds-dewrrfsb7k` vòng 28). Chưa có vòng nào. Bước đầu tiên: phép thử chọn thư viện cho cầu và bus (phải thêm luồng dài).

## 2. Mục tiêu & đề bài

Một đường nối giữa các máy không biết nội dung nó chở, và bus cục bộ đặt trên nó, để máy này biết thay đổi của máy kia trong vài giây thay vì vài phút. Không phụ thuộc `fgosd`. `ds-64l3h22msc` và `p-i33nf2avje` chỉ còn REST, MCP và dashboard.

Đầu vào: `ds-dewrrfsb7k` §3 "Nối máy thành cluster" (D7, D8 đã chốt; Q7 owner tạm đồng ý; Q8 = A); `p-feeimsknln`.

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Trạng thái |
|---|---|
| Chọn thư viện cho cầu và bus | chưa rõ |
| Sổ giành việc nhanh | thuộc `p-visehu5hoy` |

## 4. Quyết định đã chốt

| D-ID | Quyết định |
|---|---|

## 5. Q&A log

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục tác vụ / chuỗi triển khai {#tasks}
