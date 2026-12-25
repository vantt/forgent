# Phép thử thư viện cho cầu: iroh và quinn (p-ond3qatb7k)

2026-12-24. Đo giữa fg-server2 (client, 24 nhân) và fg-server (server, 24 nhân).

## Khuyến nghị: dùng quinn

Hai thư viện ngang nhau về độ trễ, băng thông và thời gian nối lại. Khác nhau ở độ nặng: iroh kéo 259 thư viện,
file chạy 15,5 MB, RAM riêng khoảng 10 MB; quinn là 77 thư viện, 3,7 MB, khoảng 3 MB. Điều kiện chuyển sang quinn
ghi trong thảo luận ("iroh nặng hơn rõ rệt khi đo") đã đạt. Phần iroh làm sẵn hơn quinn (tìm máy, trung chuyển,
xuyên NAT) đều bị tắt vì Tailscale lo đường mạng.

Cái giá của quinn: tự viết phần kiểm khoá. Trong bản thử là 87 dòng (`rpk.rs`), dùng raw public key (RFC 7250) có
sẵn của rustls. Đoạn này đụng ranh giới tin cậy và **chưa ai review**. Chọn iroh vẫn hợp lý nếu sau này cần nối máy
không qua Tailscale, hoặc không muốn tự giữ đoạn code đó.

Dù chọn bên nào, ứng dụng phải **bỏ kết nối ngay khi một lần hỏi quá hạn**. Không làm vậy thì khi máy kia khởi động
lại, mất khoảng 24 giây mới gửi được tiếp.

## Phiên bản và điều kiện đo

- iroh 1.7.0 (`Builder::empty()`, noq 1.7.0), quinn 0.11.12 (quinn-proto 0.11.19), rustls 0.23.49, ring 0.17.14.
- Mạng: Tailscale qua DERP Singapore, không có đường trực tiếp, ping 76 đến 80 ms. **Mọi số mạng dưới đây là trên
  đường này.**
- Keep-alive 5 giây, idle timeout 30 giây cho cả hai; cửa sổ luồng để mặc định. Portmapper của iroh tắt khi đo.
- Cả hai máy có việc khác chạy cùng (load khoảng 7 đến 18), gồm cả build và test trên fg-server2.

## 1. Hỏi và đáp 1 KB (ms)

| | Đường rảnh (n=300): trung vị / p99 | Đang chở 1 GB: trung vị / p99 (n) | 1 GB (1 lượt) |
|---|---|---|---|
| TCP (baseline) | 78,9 / 109,1 | 551 / 884 (329) | 351,8 s, 22,7 Mbit/s |
| iroh | 78,4 / 102,7 | 396 / 509 (199) | 358,6 s, 22,3 Mbit/s |
| quinn | 79,9 / 155,3 | 397 / 466 (199) | 358,3 s, 22,3 Mbit/s |

Đặt ưu tiên cao cho luồng hỏi không thay đổi gì (iroh 397 / 581, quinn 396 / 476). Độ trễ khi đang chở nặng do hàng
đợi trên đường relay, không do thư viện. TCP dùng kết nối riêng cho luồng 1 GB.

## 2. Ngắt mạng rồi nối lại

Cách đo: một bộ chuyển tiếp UDP trên fg-server vứt mọi gói trong lúc chặn. Server chỉ nghe loopback sau nó. Thời
gian tính từ lúc mở chặn tới lúc một lần hỏi thành công (ms, trung vị / lớn nhất, 5 lượt mỗi ô).

| Chặn | iroh, giữ kết nối | iroh, bỏ khi quá hạn | quinn, bỏ khi quá hạn |
|---|---|---|---|
| 5 s | 1222 / 1566 | 668 / 760 | 664 / 754 |
| 20 s | 1742 / 3726 | 1660 / 1752 | 1648 / 1696 |
| 45 s | 1520 / 1548 | 2308 / 2330 | 1772 / 2208 |

- quinn giữ kết nối được đo ở cách dựng khác (bộ chặn đặt phía client): 5 s là 1881 / 3213, **20 s là 10357 /
  69080**, 45 s là 1413 / 1627. Không so trực tiếp với bảng trên, nhưng cho thấy giữ kết nối cũ có lúc phải chờ hơn
  một phút.
- Lượt đầu của iroh bị bỏ: iroh tự mở đường thẳng tới server, đi vòng qua bộ chặn (1195 lần hỏi thành công trong
  lúc chặn). Đó là khả năng đổi đường của iroh, quinn không có.
- Khởi động lại server (5 lượt): giữ kết nối, iroh 24,1 s và quinn 24,6 s; bỏ khi quá hạn, iroh 0,6 s và quinn
  0,9 s (tính từ lúc lệnh khởi động trả về, trung vị).
- Khác với rút dây thật: giao diện mạng không xuống, không có lỗi định tuyến, địa chỉ không đổi, Tailscale không
  phải nối lại.

## 3. Khoá OpenSSH và máy lạ

- Cả hai dùng được khoá **ed25519** định dạng OpenSSH (khoá thử, không mật khẩu). Chưa thử khoá có mật khẩu,
  ssh-agent, RSA hay ECDSA; không đọc khoá thật.
- Khoá lạ bị từ chối ở cả hai. Sai khoá server đã ghim thì client từ chối khi bắt tay.
- quinn từ chối khách lạ ngay khi bắt tay. Bản thử iroh nhận bắt tay rồi mới đóng kết nối sau khi xem
  `remote_id`; muốn chặn sớm hơn thì dùng hook của iroh, chưa thử.

## 4. Gói đi ra ngoài hai máy

Đo bằng `strace` trên các lời gọi `connect` và `send*`, không bắt gói ở giao diện mạng (cần root).

- **iroh mặc định có gửi multicast UPnP tới `239.255.255.250:1900`.** `Builder::empty()` không tắt portmapper.
  Đặt `portmapper_config(PortmapperConfig::Disabled)` thì không còn.
- iroh còn `connect` UDP tới `10.254.254.254:1` để dò địa chỉ cục bộ (không gửi dữ liệu), và đọc netlink.
- Không thấy DNS hay dịch vụ n0. quinn chỉ gửi tới máy kia.

## 5. Độ nặng

| | iroh | quinn |
|---|---|---|
| Số thư viện kéo theo (Linux) | 259 | 77 |
| File chạy (release, strip) | 15,5 MB | 3,7 MB |
| RAM riêng, chưa có máy nối | 9,6 MB | 2,6 MB |
| RAM riêng, một máy nối, rảnh | 11,0 MB | 3,2 MB |
| CPU trong 60 s rảnh, một máy nối | 20 ms | dưới 10 ms |

- Cảnh báo bảo mật (OSV): chỉ `RUSTSEC-2026-0620` ở `curve25519-dalek` 4.1.3, do `ssh-key` 0.6 mà bản thử dùng để
  đọc khoá, không do iroh hay quinn. Sản phẩm thật cần chọn lại cách đọc khoá.
- **Windows, macOS: chưa đo.** `cargo check` dừng ở build script của `ring` cho cả hai thư viện vì máy này không có C
  compiler cho đích đó.

## 6. Ba máy

Chưa đo: brief yêu cầu không dùng máy thứ ba.

## 7. Đường của hàng không được mất (qua git)

Chỉ đo được từng đoạn, **chưa đo trọn đường**.

| Đoạn | n | Trung vị | p99 (= lớn nhất) |
|---|---|---|---|
| commit rồi push thẳng qua ssh sang repo tạm trên fg-server | 30 | 914 ms | 1802 ms |
| fetch trong máy nhận (repo tạm sang repo tạm) | 30 | 11 ms | 111 ms |
| `ls-remote origin` từ fg-server2 | 20 | 712 ms | 1540 ms |
| `ls-remote origin` từ fg-server | 20 | 723 ms | 1714 ms |

Chưa đo: push và fetch qua `origin` thật (không được đổi repo), thời gian Event Store gom và đóng gói sự kiện (thảo
luận ghi có thể tới 30 giây), và lúc giục máy kia. Đường qua `origin` cần ít nhất một lần push và một lần fetch, nên
nhiều khả năng trên 1,4 giây chưa kể gom sự kiện.

## Câu chưa giải quyết

- Ai review đoạn kiểm khoá nếu chọn quinn.
- Khoá máy thật có mật khẩu hoặc nằm trong ssh-agent thì `message-bus` đọc bằng cách nào (chưa thử ở cả hai).
