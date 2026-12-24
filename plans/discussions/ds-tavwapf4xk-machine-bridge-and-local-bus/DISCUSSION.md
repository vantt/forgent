---
id: ds-tavwapf4xk
title: "Cầu nối giữa các máy và bus cục bộ trên nó"
status: settled
source:
  - p-zkqi6v7h45
created: 2026-12-24
---

discussion: open

## Hand-off

**Kết quả cần có.** Hai máy của owner biết việc của nhau trong vài giây thay vì vài phút: thư tới ngay, tin báo tới watcher ngay, biết máy kia còn sống. Mất mạng hay `message-bus` hỏng thì không mất gì,
chỉ chậm về nhịp git.

**Ràng buộc.** D1-D10 ở §4; nguyên tắc kế thừa D7, D8 của `ds-dewrrfsb7k`. Không bao giờ qua cầu: khoá, mật khẩu, tài khoản LLM; trả lời hay duyệt thay owner; đổi quyền, cấu hình; đưa code lên main;
kích hoạt bản mới. Bật chạy thật phải chờ `fgosd`; thiết kế và code thì không chờ.

**Không làm trong đợt này.** Nấc 2, 3, 4 (nhìn thấy, điều khiển, chở nặng); cửa nhận lệnh; ghép máy khác tài khoản Tailscale; tăng tốc watcher và keeper (`p-n6navlplnv`); sổ giành việc nhanh
(`p-visehu5hoy`).

**Tiêu chí nghiệm thu.** Mười hai tiêu chí ở cuối §6.

**Còn mở, không chặn đợt này.** Component sở hữu cửa nhận lệnh và danh sách lệnh (trước nấc 3); lệnh gửi tới máy đang tắt (tạm: báo ngay, không xếp hàng); giới thiệu máy thứ n khác tài khoản
Tailscale.

**Nguồn.** `p-zkqi6v7h45`; phép thử `p-ond3qatb7k`, báo cáo `plans/reports/session-261224-1929-machine-bridge-library-trial-iroh-vs-quinn.md`.

## 1. Trạng thái hiện tại

Vòng 29 (2026-12-24). Thiết kế xong, **chờ owner `Approve`**. Phép thử iroh và `quinn` đã có số đo; chọn `quinn` (D8). D1 đến D7 owner đã đồng ý từng điểm. D8, D9, D10 do shaper
rút ra từ số đo và các đề xuất ở §3, có hiệu lực khi owner duyệt.

## 2. Mục tiêu & đề bài

Một đường nối giữa các máy không biết nội dung nó chở, và bus cục bộ đặt trên nó, để máy này biết thay đổi của máy kia trong vài giây thay vì vài phút. Không phụ thuộc `fgosd`. `ds-64l3h22msc` và `p-i33nf2avje` chỉ còn REST, MCP và dashboard.

Đầu vào: `ds-dewrrfsb7k` §3 "Nối máy thành cluster" (D7, D8 đã chốt; Q7 owner tạm đồng ý; Q8 = A); `p-feeimsknln`.

## 3. Vấn đề rõ / chưa rõ

### Sự thật đã kiểm (vòng 1)

| # | Sự thật | Nguồn |
|---|---|---|
| F1 | Chưa component nào sở hữu việc nối máy; cần khai component mới. `event-bus` và `connector` đã được duyệt tên ở `ds-64l3h22msc` D12 nhưng chưa khai | `fgos coding authority locate`; `packages/component-authority/model/components.yaml` |
| F2 | Người nghe của bus hôm nay là các việc định kỳ của scheduler (`detect`, `keep`, `mailbox-sync`): lệnh chạy rồi thoát, không phải tiến trình chờ tin. Scheduler chưa có cách "chạy ngay" | `docs/platform/scheduler/spec.md` §4 |
| F3 | Trên fg-server2 `detect` và `keep` chạy mỗi 60 giây; `mailbox-sync` đang tắt, đặt 300 giây | `fgos scheduler jobs`, 2026-12-24 |
| F4 | Khoá máy là ed25519 dạng OpenSSH, máy khác đã được ghim và xác nhận. Hiện chỉ `ssh-keygen` đọc khoá, không có thư viện mật mã | `docs/platform/identity/spec.md` §5a; `fgos identity pins` |
| F5 | iroh 1.7.0: `Builder::empty()` không dùng dịch vụ tìm máy và tắt máy trung gian; tự đưa địa chỉ và khoá riêng 32 byte; biết khoá công khai của máy bên kia; nhiều luồng hai chiều hoặc một chiều, mất gói ở luồng này không làm trễ luồng khác | [Builder](https://docs.rs/iroh/latest/iroh/endpoint/struct.Builder.html), [Connection](https://docs.rs/iroh/latest/iroh/endpoint/struct.Connection.html), [SecretKey](https://docs.rs/iroh/latest/iroh/struct.SecretKey.html) |
| F6 | Zenoh từ 1.9 có thể cho mỗi mức ưu tiên một luồng QUIC riêng, nên hai việc cùng mức vẫn chung luồng. Chưa rõ nó chở luồng dài ra sao | [Zenoh QUIC](https://zenoh.io/docs/manual/quic/) |
| F7 | `quinn` (QUIC thuần) đã có trong cây phụ thuộc của gateway; dùng thẳng thì phải tự viết phần kiểm khoá | `apps/fgos-gateway/Cargo.lock` |

### Ứng viên thư viện cho cầu (vòng 2, so trên tài liệu, chưa đo)

Cầu cần: gửi một chiều, hỏi có trả lời, luồng dài không nghẽn tin ngắn, tin máy bằng khoá ed25519, chạy trên ba hệ, không thêm máy chủ.

| Ứng viên | Hợp | Không hợp | Kết luận |
|---|---|---|---|
| iroh 1.7.0 | có sẵn mọi thứ trên; gọi máy bằng khoá công khai | kéo theo cả phần máy trung gian và tìm máy mà ta tắt (`iroh-relay`, `iroh-dns`, `reqwest`); `ed25519-dalek` cho phép bản rc ([crate](https://docs.rs/crate/iroh/latest)) | vào vòng đo, đang nghiêng |
| `quinn` 0.11 | cùng kiểu luồng, ít thành phần hơn, gateway đã kéo theo | tự viết phần kiểm khoá (đụng bảo mật) và nối lại, chọn đường | vào vòng đo |
| Zenoh | mạnh về phát tin theo chủ đề | mỗi mức ưu tiên một luồng (F6); tin máy bằng chứng chỉ | loại, owner đồng ý vòng 5; xét lại nếu cần tin đi vòng qua máy thứ ba hoặc bus là trạm phát tin |
| libp2p | có danh tính bằng khoá, có QUIC | bộ khung cho mạng lớn; 2026 có lỗi mức cao ở `libp2p-quic` ([CVE-2026-61544](https://osv.dev/vulnerability/CVE-2026-61544)) | đề xuất loại |
| NATS | chín | phải nuôi thêm một máy chủ viết bằng Go | đề xuất loại |
| gRPC, HTTP/2 | quen thuộc | chung một đường TCP: mất một gói thì mọi luồng cùng chờ ([nguồn](https://http3-explained.haxx.se/en/why-quic/why-tcphol)) | đề xuất loại |

Điều kiện đổi từ iroh sang `quinn`: iroh vẫn gọi ra ngoài khi đã tắt, hoặc nặng hơn rõ rệt khi đo. **Cả hai đều xảy ra khi đo (vòng 29), nên chọn `quinn`.**

### Kết quả phép thử (vòng 29)

Đo giữa fg-server2 và fg-server, qua Tailscale. Hai máy không có đường thẳng, Tailscale đưa qua trạm Singapore, ping 76 đến 80 ms. Shaper đọc báo cáo, không tự chạy lại.

| | iroh 1.7.0 | `quinn` 0.11.12 |
|---|---|---|
| Hỏi và đáp 1 KB lúc rảnh, trung vị / p99 | 78 / 103 ms | 80 / 155 ms |
| Như trên khi đang chở 1 GB | 396 / 509 ms | 397 / 466 ms |
| Gửi lại được sau khi máy kia khởi động lại, nếu bỏ kết nối khi quá hạn | 0,6 s | 0,9 s |
| Như trên, nếu giữ kết nối cũ | 24,1 s | 24,6 s |
| Thư viện kéo theo / file chạy / RAM riêng khi có một máy nối | 259 / 15,5 MB / 11,0 MB | 77 / 3,7 MB / 3,2 MB |
| Gửi ra ngoài hai máy | có, dò router (UPnP), tắt được bằng một cấu hình riêng | không |
| Máy lạ | nhận bắt tay rồi mới đóng | từ chối ngay khi bắt tay |

- **Tốc độ ngang nhau**; mạng quyết định, không phải thư viện. Đặt ưu tiên cho tin ngắn không giúp gì khi đang chở nặng, vì hàng đợi nằm ở trạm trung gian. Nấc 4 phải tự giới hạn tốc độ.
- **Phải bỏ kết nối ngay khi một lần hỏi quá hạn.** Giữ kết nối cũ có lượt phải chờ 69 giây.
- **Cái giá của `quinn`:** tự giữ đoạn kiểm khoá (87 dòng trong bản thử), chưa ai soát.
- **iroh hơn ở chỗ** tự đổi đường khi đường cũ hỏng. Cần xét lại nếu phải nối máy không qua Tailscale.
- **Chưa đo:** ba máy cùng lúc; Windows, macOS; trọn đường qua git; rút dây mạng thật; khoá có mật khẩu.

### Nhiều hơn hai máy (vòng 3, đề xuất)

| Mặt | n máy thì sao | Tình trạng |
|---|---|---|
| Nối | mỗi máy nối thẳng tới mọi máy đã ghép; mỗi máy giữ n-1 đường, cả cụm n(n-1)/2 (3 máy: 3; 6 máy: 15) | đề xuất |
| Báo tin | người gửi gửi thẳng n-1 bản; không máy nào chuyển tiếp, nên không vòng lặp, không trùng do chuyển tiếp | đề xuất |
| Hai máy không thấy nhau dù cùng thấy máy thứ ba | không đi vòng; hai máy đó dùng git theo nhịp định kỳ | đề xuất |
| Hỏi, ra lệnh | luôn tới đúng một máy có tên | theo D8 cũ |
| Việc chỉ làm một lần | claim trên origin, đúng với mọi n | `ds-64l3h22msc` D13, D21 |
| Một tin đánh thức mọi máy cùng lúc | n-1 máy cùng tải từ origin; cần rải lệch ngẫu nhiên | hở, chưa bàn |
| Ghép máy thứ n khi không cùng tài khoản Tailscale | D23 xác nhận theo từng cặp, nên phải so mã n-1 lần. Hướng: máy đã ghép ký giới thiệu máy mới, so mã một lần. Đụng ranh giới tin cậy, cần owner | hở |

Khi nào phải đổi sang kiểu lan truyền (gossip): cụm lên hàng chục máy, hoặc thường có cặp máy không thấy nhau. Con số là phán đoán, chưa đo.

### Cái gì đi qua cầu (vòng 7, đề xuất)

**Xét lại ở vòng 12:** phần này đi từ bộ phận (bus) chứ không từ nhu cầu. Bản đang dùng là "Người gửi, hàng, dịch vụ".

Owner: tách hay gộp do thứ đi qua cầu quyết định.

| Thứ đi qua | Loại (D8 cũ) | Ai dùng | Có qua bus không |
|---|---|---|---|
| "main đã đổi", thư mới, việc đổi trạng thái, máy còn sống | báo tin | bus | có |
| Xem máy kia đang chạy gì | hỏi | lệnh `fgos`, gateway, dashboard | không |
| Lấy file, commit; xem log trực tiếp | hỏi, luồng dài | lệnh `fgos`, dashboard | không |
| Mở, dừng, đánh thức phiên; giao việc | ra lệnh | supervisor, secretary | không |

Chỉ dòng đầu là của bus. Nếu cầu chỉ chở dòng đó thì gộp là hợp lý. Có ba dòng sau thì cầu phục vụ nhiều bên, chịu tải nặng và nhận lệnh từ máy khác, nên phải là tiến trình riêng; bus là một khách như
các khách khác. Máy chưa ghép với ai thì chỉ chạy bus.

### Định hướng: việc gì chạy trên cầu (vòng 8, đề xuất)

Đích: nhiều máy của owner dùng như một máy. Bốn nấc, mỗi nấc dùng được ngay, không chờ nấc sau.

| Nấc | Làm được gì | Nhu cầu đã có trong backlog | Cầu cần thêm |
|---|---|---|---|
| 1. Biết ngay | main đổi, thư tới và đã đọc, câu hỏi đã trả lời, máy còn sống, còn mấy chỗ | `p-4cstmijshx`, `p-tkjj3x7y7f` | gửi một chiều |
| 2. Nhìn thấy | một màn hình cho mọi máy: đang chạy gì, kẹt đâu; xem log và màn hình một phiên trực tiếp | - | hỏi có trả lời; câu trả lời kéo dài, huỷ được |
| 3. Điều khiển | mở, dừng, đánh thức phiên; giao việc cho máy đang rảnh | `p-6l2wynngvu` | danh sách lệnh cho phép, mã chống làm hai lần, ghi lại |
| 4. Chở nặng | lấy commit, kết quả test, file build thẳng từ máy kia | - | luồng dài, nhường tin ngắn, nối tiếp khi đứt |

Xa hơn, chưa định hướng: sổ giành việc nhanh (`p-visehu5hoy`); chuyển một phiên đang chạy sang máy khác.

Không bao giờ qua cầu: khoá, mật khẩu, tài khoản LLM; trả lời hay duyệt thay owner; đổi quyền, cấu hình; đưa code lên main; kích hoạt bản mới. Cầu cũng không giữ sự thật: ai nhận việc, việc
xong chưa vẫn ở git.

Hệ quả cho thiết kế ngay từ đầu, vì sửa sau thì đắt: (1) nhiều chương trình cùng dùng cầu qua một cổng trong máy; (2) câu trả lời có thể kéo dài và huỷ được; (3) tin ngắn luôn được đi trước luồng
nặng; (4) hỏi được máy kia hiểu những kênh nào, vì các máy chạy bản fgOS khác nhau; (5) mỗi kênh có quyền riêng, mặc định đóng.

### Ai đứng ở hai đầu cầu (vòng 9, đề xuất)

**Xét lại ở vòng 12:** phần này đi từ bộ phận (bus) chứ không từ nhu cầu. Bản đang dùng là "Người gửi, hàng, dịch vụ".

Người và agent không đứng ở đầu cầu; họ đi qua một chương trình. Chỉ có ba loại chương trình chạm vào cầu:

| Loại | Gửi hay nhận | Sống bao lâu | Là gì |
|---|---|---|---|
| Bus | cả hai, chỉ báo tin | thường trực, mỗi máy một | gom tin của máy này gửi đi; nhận tin máy khác rồi gọi việc cần chạy |
| Bên hỏi | gửi câu hỏi, lệnh; nhận trả lời | theo từng lần gọi; gateway thì thường trực | một lệnh `fgos` có nêu tên máy, hoặc gateway gọi thay dashboard |
| Bên làm | nhận câu hỏi, lệnh; gửi trả lời | được mở khi có yêu cầu, xong thì thoát | so danh sách lệnh cho phép, chạy lệnh `fgos` của đúng project, trả kết quả |

- **Hỏi và ra lệnh dùng chung một bên làm.** Cả hai đều là chạy một lệnh `fgos`; khác nhau ở chỗ lệnh đó chỉ đọc hay có đổi, điều fgOS đã khai cho từng lệnh (`effect: read`).
- **Cầu không biết bên làm là gì.** Mỗi kênh khai một trong hai cách nhận: một chương trình đang nối sẵn (bus), hoặc một chương trình được mở khi có yêu cầu (bên làm). Nhờ vậy không thêm tiến trình thường trực.
- **Việc lâu** (mở phiên, giao việc): trả ngay một mã phiếu, hỏi lại bằng mã đó; cùng cách với cửa của phiên head (`request result`).
- **Dùng lại, không viết mới:** gateway đã có chỗ chạy lệnh thay người gọi, có trần số lệnh cùng lúc (`apps/fgos-gateway/src/gateway.rs:359`); cửa của phiên head có bảng quyền và phiếu
  (`docs/platform/session-host/spec.md` §8.9). Planner chọn phần nào thành phần chung.

Ai nhờ (người, supervisor, secretary, lead, dashboard) không phải một loại đầu cầu. Cầu chỉ bảo đảm được "máy nào". "Ai trên máy đó" là lời khai của máy gửi, bên nhận ghi lại. Quyền của agent vẫn
bị chặn ở máy của nó bởi bảng quyền đang có; máy nhận chặn theo danh sách lệnh cho phép.

Hở: máy cần một danh sách "project nào ở thư mục nào" để bus và bên làm tìm đúng chỗ. Chỗ chứa đang được thiết kế cùng `fgosd`, mà việc này không chờ `fgosd`.

### Ai nắm định danh, ai nắm chỉ đường (vòng 10, đề xuất)

**Xét lại ở vòng 12:** phần này đi từ bộ phận (bus) chứ không từ nhu cầu. Bản đang dùng là "Người gửi, hàng, dịch vụ".

| Câu hỏi | Nơi trả lời |
|---|---|
| Máy này là ai, có đáng tin không; phiên này là ai | Identity (đã có) |
| Tới máy kia bằng đường nào, giao vào kênh nào | cầu |
| Tin này nghĩa là gì, có cần làm gì không | watcher nêu, keeper quyết (sửa ở vòng 19) |
| Lệnh này có được phép không, chạy ở thư mục project nào | bên làm |
| Việc này nên giao cho máy nào | supervision (`p-6l2wynngvu`) |

Bus không nắm định danh và không chỉ đường (sửa ở vòng 11). Nó chỉ thấy tin và báo lại: tin trong máy thì báo cho scheduler của project; tin máy khác cần biết thì gửi thêm qua cầu. Lý do sửa: scheduler
đã giữ bảng việc, khoá và sổ chạy (`docs/platform/scheduler/spec.md` §2). Để bus tự gọi việc thì có hai nơi cùng mở một việc. Cần thêm vào scheduler: một dòng việc khai được "chạy khi có tin X", và
cửa nhận tin; hôm nay chưa có (F2). Tin cần sang máy khác thì gửi cho mọi máy đã ghép; máy không có project đó thì bỏ qua, nên bus không cần biết máy nào có
project nào.

### Người gửi, hàng, dịch vụ (vòng 12, đề xuất, bản đang dùng)

Owner đặt ba câu: ai cần gửi nhận hàng gì; tự gửi hay nhờ dịch vụ; có bao nhiêu loại dịch vụ qua cầu, cho nhu cầu nào.

**1. Ai, hàng gì**

| Người có nhu cầu | Hàng | Tới ai | Cần gì |
|---|---|---|---|
| Cửa đưa code lên main | "main đã đổi" | mọi máy | nhanh, mất cũng được |
| Identity, supervision | "tôi còn sống", "còn mấy chỗ", "tôi định nhận việc X" | mọi máy | nhanh, mất cũng được |
| Agent gửi thư; owner trả lời câu hỏi; việc đổi trạng thái | thư, câu trả lời, sự kiện | một người hoặc mọi máy | không được mất, máy tắt thì tới sau |
| Owner, dashboard, supervisor | "máy kia đang chạy gì", xem log | một máy | trả lời ngay |
| Supervisor, secretary, owner | mở, dừng, đánh thức phiên; giao việc | một máy | làm đúng một lần, biết kết quả |
| Lead, bộ chạy test và build | commit, kết quả test, file build | một máy | lớn, đứt thì nối tiếp |

**2. Tự gửi hay nhờ:** luôn nhờ dịch vụ. Tự gửi thì mỗi người phải tự lo địa chỉ, quyền, gửi lại, chống trùng.

**3. Các dịch vụ,** chia theo lời hứa với người gửi, không theo loại hàng

| Dịch vụ | Lời hứa | Đi đường nào | Nấc |
|---|---|---|---|
| Phát tin | tới mọi máy đang bật, rất nhanh, có thể mất | cầu | 1 |
| Gửi bảo đảm | không mất, máy tắt thì tới sau | git và Event Store (đã có), được phát tin giục cho nhanh | đã có |
| Gọi | một máy, có trả lời; không tới được thì báo ngay; không làm hai lần | cầu | 2, 3 |
| Chở nặng | hàng lớn, đứt thì nối tiếp, nhường đường cho các dịch vụ khác | cầu | 4 |

"Bus" trong thiết kế cũ là dịch vụ phát tin. Người nhận làm gì với tin là việc của người nhận.

Hở: sự kiện phải được đóng gói rồi đẩy lên git thì máy khác mới lấy được; lượt chạy (runner) có thể gom tới 30 giây (`docs/platform/event-store/spec.md:622`). Chưa đo độ trễ trọn đường. Muốn "gửi bảo đảm" nhanh thì phải đẩy lên git trước rồi mới phát tin giục, hoặc cho chính sự kiện đi qua cầu (D2, D3 của `ds-64l3h22msc`).

### Một component hay nhiều (vòng 13, đề xuất)

| Component | Giữ gì | Tình trạng |
|---|---|---|
| Cầu | nối máy, chở byte, không biết dịch vụ nào đang đi | `connector` đã duyệt tên ở `ds-64l3h22msc` D12 |
| Vận chuyển | ba chức năng: phát tin, gọi, chở nặng; chung địa chỉ, mã chống trùng, hạn giờ, thứ tự ưu tiên | thay phạm vi của `event-bus` đã duyệt; đổi phạm vi cần owner đồng ý; tên đề xuất `message-bus` (vòng 14) |
| Event Store (và mailbox trên nó) | gửi bảo đảm | đã có, giữ riêng: nó giữ sự thật, còn vận chuyển được phép mất |

**Sửa ở vòng 16 (đề xuất đang dùng): một component `message-bus`, hai crate.** Crate cầu chỉ nối máy và chở byte, không được phụ thuộc crate dịch vụ, nên D7 của `ds-dewrrfsb7k` vẫn giữ và được trình
biên dịch canh. Lý do gộp: mọi người gửi đều qua dịch vụ, nên cầu chỉ có một khách; tách component thì thêm một hợp đồng công khai không ai khác dùng. Một tiến trình: lý do tách ở vòng 7 là
"cầu phục vụ nhiều bên, bus chỉ là một khách", nay bên phục vụ nhiều khách chính là `message-bus`. Máy chưa ghép thì không mở mạng. Tách lại khi: có người cần cầu mà không cần dịch vụ, hoặc đo thấy
code mạng hay làm chết tiến trình. Thay `connector` ở `ds-64l3h22msc` D12 và hai tiến trình ở D10, nên cần owner đồng ý.

Vận chuyển không mở gói: kiểm lệnh được phép và chạy lệnh là việc của người nhận. Component không phải tiến trình; số tiến trình xét lại sau khi chốt phần này.

### Phía người nhận (vòng 18, đề xuất)

| Dịch vụ | Ai mở gói | Làm gì |
|---|---|---|
| Phát tin | watcher của từng project (sửa ở vòng 19, trước ghi scheduler) | đọc tin như đọc môi trường, nêu sự kiện; keeper xử lý |
| Gọi, để xem | cửa nhận lệnh | chạy một lệnh `fgos` chỉ đọc, trả kết quả |
| Gọi, để làm | cửa nhận lệnh | so danh sách cho phép, chạy một lần, trả kết quả hoặc mã phiếu |

Quyền: tin theo máy, D5.

### Watcher, scheduler, keeper và tin tới (vòng 19, đề xuất)

Vai trò đã chốt ở `ds-5o4n4rmclt` D1: scheduler chỉ biết lúc nào; watcher chỉ phát hiện và nêu sự kiện có mã cố định; keeper quyết và làm qua các cửa có sẵn.

| | Đọc | Ghi ra |
|---|---|---|
| Scheduler | đồng hồ, bảng việc, các mốc hẹn trong bản ghi | mở việc tới giờ; sự kiện "tới hạn" |
| Watcher | môi trường: main, kế hoạch, phiên, và nay thêm tin từ máy khác | sự kiện "đã xảy ra X" |
| Keeper | sự kiện của cả hai, bản ghi lịch | hành động qua cửa có sẵn; mốc hẹn mới |

- **Ngang hàng về dữ liệu:** hai nguồn sự kiện, một từ thời gian, một từ môi trường, đổ về cùng hàng đợi mà keeper đọc.
- **Về chạy thì scheduler gọi watcher:** watcher và keeper hôm nay đều là việc trong bảng của scheduler (`detect`, `keep`), mỗi 60 giây.
- **Tin tới:** `message-bus` để tin vào chỗ watcher đọc được rồi gọi ngay `fgos watcher tick`, không qua scheduler; đúng `ds-64l3h22msc` D15. Nhịp 60 giây vẫn là lưới đỡ.
- **Watcher tạo lịch:** không trực tiếp. Hẹn lại là một quyết định, nên watcher nêu, keeper ghi mốc hẹn, scheduler tới giờ thì nhắc.
- **Phải giải:** watcher xong mà keeper còn chờ nhịp thì vẫn trễ tới 60 giây; keeper phải được gọi ngay sau watcher. Tin tới lúc watcher đang chạy thì chạy thêm đúng một lượt (D24 cũ).

Rút đề xuất vòng 11 (scheduler nhận tin, việc khai "chạy khi có tin X").

### Giao trực tiếp cho người nhận (vòng 20, đề xuất, bản đang dùng cho phía nhận)

Owner: keeper là nơi tạo lịch, vì đó là hành động (đồng ý). Nhưng thư đi qua `message-bus` khi tới có thể phải đánh thức agent, nên cần một đối tượng được gọi trực tiếp và làm ngay.

Phép thử: **hàng tới có cần ai suy nghĩ không?** Có địa chỉ và việc phải làm đã rõ thì giao thẳng. Chỉ là tin, chưa biết có cần làm gì thì đi watcher rồi keeper.

| Kênh | Người nhận được gọi | Tự làm gì |
|---|---|---|
| Thư | mailbox | ghi vào hộp, đánh thức agent nếu người gửi cho phép (`wake`), trả "đã nhận" |
| Lệnh, câu hỏi | cửa nhận lệnh (phần mới) | kiểm danh sách cho phép, chạy lệnh `fgos`, trả kết quả |
| Tin báo | watcher | nêu sự kiện, keeper quyết |
| Tình trạng máy (còn sống, còn mấy chỗ) | sổ máy của Identity (vòng 21) | cập nhật số mới nhất, không báo ai; chỉ để biết sớm, giành lại việc vẫn dựa vào bản trên origin |

Luật chọn người nhận (vòng 21): là component sở hữu loại hàng đó, không bao giờ là một agent hay một người. Agent và owner là người dùng cuối, đứng sau người nhận. Câu trả lời của một lần gọi quay về
đúng bên đang chờ, không cần người nhận.

- **Bước giao** là việc cuối của `message-bus`: nhìn tên kênh, gọi đúng người nhận đã khai. Không mở gói, không quyết định. Thêm kênh là thêm một dòng khai.
- **Không dùng keeper cho việc này:** keeper cân nhắc nhiều sự kiện, mỗi lúc một lượt, và có lượt đã chạy hơn 8 phút (`p-isgymk7mgn`); thư sẽ kẹt sau nó.
- **Mailbox đã có sẵn phần lớn:** kênh đánh thức, cờ `wake`, chỉ máy đã xác nhận mới được đánh thức (`docs/platform/agent-mailbox/spec.md`; `apps/fgos/src/wiring/mailbox_ingest.rs`).
- **Thư qua cầu mà vẫn không mất:** ghi Event Store ở máy gửi trước, rồi gửi một bản qua `message-bus`; bên nhận ghi xong mới trả "đã nhận". Không tới được thì git mang bản gốc tới sau; trùng thì
  nhận ra bằng mã thư. Đây là hướng B của câu mở ở vòng 12, áp cho thư; "đã nhận" đáp ứng `p-tkjj3x7y7f`.

Hở: component nào sở hữu cửa nhận lệnh; hai bản của một thư tới gần như cùng lúc.

### Ai giữ `message-bus` sống (chốt A, D6)

Sự thật (kế hoạch `261224-1547-fgosd-machine-daemon`, đang nháp): `fgosd` giữ một danh sách project của máy, đúng thứ watcher và cửa nhận lệnh cần. Kế hoạch đó không làm phần giữ tiến trình con; phần
này được để lại cho người dùng thật đầu tiên. Cũng ở đó: nhịp hôm nay trên máy đo có trung vị 114 giây, lâu nhất 394 giây (`p-5hwg6mwj5z`), nên "chậm về nhịp 60 giây" thực tế có thể là vài phút.

- A (shaper khuyên): `fgosd` giữ; `message-bus` là phần con đầu tiên. Thiết kế, phép thử và code làm song song, chỉ bước bật chạy thật mới chờ `fgosd`.
- B: tự có một mục cài đặt trong hệ điều hành, sau chuyển sang `fgosd`. Không chờ, nhưng phần đó bỏ đi sau, và cần tự có danh sách project.

### Watcher và keeper quá chậm cho việc "biết ngay" (vòng 24)

Đo trên fg-server2 lúc 16:35-16:38 ngày 2026-12-24, một mẫu, tải máy khoảng 20 trên 24 nhân: một lượt `detect` ghi dòng cuối sau 135 giây; lượt `keep` mở cùng lúc chưa ghi gì sau hơn 150 giây. Gọi
ngay cả lượt watcher khi có tin thì vẫn mất vài phút.

Đề xuất: watcher có thêm lối vào "xử lý đúng một tin", chỉ xét phần liên quan tới tin đó; lượt đầy đủ vẫn chạy theo nhịp làm lưới đỡ. Keeper nhanh tới đâu thuộc `p-5hwg6mwj5z`.

Mốc "biết ngay" (chốt, D7): nhanh tới lúc máy kia làm xong bước đầu, gồm cả keeper. Phần tăng tốc watcher, keeper và xem lại Event Store là việc riêng `p-n6navlplnv`, để không kéo
vào kế hoạch nối máy; mốc trọn đường của `message-bus` phụ thuộc việc đó.

Đo thêm: một câu `fgos metrics query` mất 5,2 giây và mở 38.721 file trong `.fgos/observe/records` (mỗi tiến trình từng chạy để lại một file, không được gom). Nhật ký watcher có 251 dòng chờ khoá đủ 10
giây. Chưa biết 135 giây chia ra sao giữa các phần, và Event Store chậm hay chỉ kẹt khoá.

### Đề xuất cho phần còn hở (vòng 26-29, gửi owner duyệt cùng thiết kế)

Đã gom vào D8, D9, D10 ở §4.

**Khoá của cầu (D9).** Đặc tả Identity: khoá máy chỉ được dùng qua `ssh-keygen`, không component nào khác đọc; Identity có sẵn cửa `sign` và `verify`. Vì vậy `message-bus` tự sinh khoá riêng rồi nhờ
Identity ký xác nhận "khoá này của máy tôi". Nhờ đó không phải đọc khoá thật, không vướng khoá có mật khẩu hay `ssh-agent`, và bỏ được `ssh-key` 0.6, nơi duy nhất có cảnh báo bảo mật trong phép thử.
Cách này chưa thử; phần ký và kiểm chữ ký thì hộp thư đang dùng thật.

Việc liên quan đã mở: `p-ieeze5slnl` (khoá backlog) đi trước `p-n6navlplnv` (watcher, keeper), rồi `p-7ixrgeamjh` (sổ và git). Không việc nào chặn `message-bus`.

### Câu cần chốt

| Vấn đề | Trạng thái |
|---|---|
| Thư viện cho cầu | `quinn`, D8 |
| Thư viện cho bus | đề xuất: không cần. Theo F2, bus chỉ gồm: thấy file sự kiện đổi (`notify`), gộp trong một khoảng ngắn, chạy ngay việc của người nghe |
| Bus và cầu: một hay hai tiến trình | một, D2 |
| Ai giữ `message-bus` sống | `fgosd`, D6 |
| Khoá máy dùng thẳng cho cầu hay sinh khoá riêng được khoá máy ký | sinh khoá riêng, D9 |
| Lệnh gửi tới máy đang tắt | tạm: báo ngay là không tới được, không xếp hàng chờ |
| Danh sách kênh đầu tiên | thư, tin báo, tình trạng máy, D10 |
| Lệnh giữa các máy (Q7 cũ) có nằm trong đợt đầu không | không, D10 |
| Windows | có trong đợt đầu; chưa đo, nên phần chạy thật được phép ghi nợ (§6) |
| Sổ giành việc nhanh | thuộc `p-visehu5hoy` |

## 4. Quyết định đã chốt

Quyết định thừa kế nằm ở `ds-dewrrfsb7k` §4 (D7, D8) và `ds-64l3h22msc` §4.

| D-ID | Quyết định | Vòng | Nguồn |
|---|---|---|---|
| D1 | Các máy đã ghép nói thẳng với nhau, mỗi cặp một đường. fgOS không có máy chủ ở giữa, không máy trưởng, không máy nào chuyển tiếp hay giữ hộ tin. Máy đang tắt lấy phần đã lỡ từ git; git vẫn là nơi giữ sự thật. Đường mạng bên dưới là mạng nội bộ hoặc Tailscale, kể cả khi Tailscale tự đi qua máy trung gian của họ | 3→5 | owner đồng ý, vòng 5 |
| D2 | Một component `message-bus`, ba dịch vụ: phát tin (tới mọi máy đang bật, có thể lỡ), gọi (một máy, có trả lời), chở nặng (hàng lớn, nối tiếp khi đứt). Người gửi luôn nhờ dịch vụ, không tự ra cầu. Bên trong là hai crate: cầu chỉ nối máy và chở byte, không phụ thuộc crate dịch vụ. Một tiến trình; máy chưa ghép thì không mở mạng. Hàng không được mất ở riêng, thuộc Event Store và hộp thư. Thay D10 (hai tiến trình) và phần `event-bus`, `connector` của D12 ở `ds-64l3h22msc` | 12→17 | owner đồng ý, vòng 17 |
| D3 | Đích là nấc 3: điều khiển được máy khác (mở, dừng, đánh thức phiên; giao việc). Làm nấc 1 trước; nấc 4 (chở nặng) lâu hơn | 8→17 | owner, vòng 9 |
| D4 | Mỗi loại hàng có một người nhận, `message-bus` gọi thẳng và người đó tự hành động. Người nhận là component sở hữu loại hàng, không phải agent hay người: thư tới hộp thư, tin báo tới watcher, tình trạng máy tới sổ máy của Identity, lệnh và câu hỏi tới cửa nhận lệnh (phần mới, từ nấc 2). Tin báo thì watcher nêu, keeper quyết; tạo lịch là hành động nên do keeper làm. Thay phần "bus đánh thức watcher, hàng đợi, mailbox, questions" ở D6, D15 của `ds-64l3h22msc` | 19→22 | owner đồng ý vòng 20 (tạo lịch), vòng 22 |
| D5 | Cửa nhận lệnh tin theo máy: lệnh từ một máy đã ghép, có trong danh sách cho phép, thì chạy ngay; ghi lại máy nào và ai nhờ (lời khai của máy gửi). Không có bảng quyền theo người nhờ ở máy nhận; bảng quyền của agent ở máy gửi vẫn áp dụng. Danh sách lệnh owner duyệt riêng trước nấc 3. Nối tiếp Q8 = A của `ds-dewrrfsb7k` | 9→23 | owner chọn A, vòng 23 |
| D6 | `fgosd` giữ `message-bus` sống; `message-bus` là phần con đầu tiên của nó và dùng danh sách project của nó. Thiết kế, phép thử và code làm song song, chỉ bước bật chạy thật chờ `fgosd`. Kế hoạch này làm luôn phần giữ tiến trình con (N2 của `ds-dewrrfsb7k`), vì kế hoạch `fgosd` để lại cho người dùng đầu tiên. Nới lời owner "không phải chờ `fgosd`" thành "không chờ để làm, chỉ chờ để bật" | 23→24 | owner chọn A, vòng 24 |
| D7 | "Biết ngay" là nhanh trọn đường: tới lúc máy kia làm xong bước đầu, gồm cả keeper. Chia hai việc: `message-bus` đưa tin tới người nhận trong vài giây; `p-n6navlplnv` làm watcher và keeper xong trong vài giây. Lời hứa trọn đường chỉ đạt khi cả hai xong; thư nhanh ngay vì không qua keeper | 24→26 | owner chọn B, vòng 26 |
| D8 | Cầu dùng `quinn`. Ngang iroh về tốc độ, nhẹ hơn 3 đến 4 lần, không gửi gì ra ngoài. Bỏ kết nối ngay khi một lần hỏi quá hạn. Đổi lại: fgOS tự giữ đoạn kiểm khoá, phải có người soát độc lập trước khi đưa lên main. Xét lại iroh nếu cần nối máy không qua Tailscale | 2→29 | số đo `p-ond3qatb7k`; hiệu lực khi owner duyệt |
| D9 | `message-bus` có khoá riêng cho cầu, được khoá máy ký qua cửa của Identity; không bao giờ đọc khoá máy. Chỉ nối với máy có khoá đã được owner xác nhận (`confirmed`); bỏ xác nhận thì ngắt | 1→29 | đặc tả Identity §5a; hiệu lực khi owner duyệt |
| D10 | Đợt đầu chỉ làm nấc 1, ba kênh: thư, tin báo, tình trạng máy. Thư gửi một bản qua cầu, máy nhận trả "đã nhận", git giữ bản gốc. Chỉ ghép máy cùng tài khoản Tailscale. Linux, macOS, Windows. Mỗi máy chờ lệch ngẫu nhiên trước khi tải từ git | 26→29 | đề xuất của shaper; hiệu lực khi owner duyệt |

## 5. Q&A log

- 2026-12-24 (vòng 1) — Shaper khảo sát F1-F7, nối `p-ond3qatb7k` vào thảo luận này, viết lại đề bài phép thử, hỏi Q1 (q-zv43fgi27q).

- 2026-12-24 (vòng 2) — Owner: "em advise chổ này đi. thư viện sao chỉ có 1 ứng cử viên?" Shaper: vòng 1 chỉ nêu tên iroh, chưa trình bày các ứng viên khác; thêm bảng sáu ứng viên,
  đề xuất chỉ đo iroh và `quinn`. Chờ owner nói có bỏ Zenoh khỏi phép thử không.

- 2026-12-24 (vòng 3) — Owner: "n>2 máy thì đã cover case này chưa". Shaper: cách nối và claim thì có, nhưng chưa viết ra; hở ở ghép máy thứ n, đánh thức cùng lúc, và phép thử chỉ
  có hai máy. Thêm mục "Nhiều hơn hai máy" và câu 6 của phép thử.

- 2026-12-24 (vòng 4) — Owner: "lý do gì bỏ Zenoh". Shaper: vì không khớp, không phải vì kém: tin máy bằng chứng chỉ thay vì khoá máy, luồng chia theo mức ưu tiên, và phần mạnh nhất
  (phát tin theo chủ đề) cầu không dùng tới. Điểm mạnh phải ghi nhận: một thư viện lo được cả bus lẫn cầu. Chưa đo gì. Giữ Zenoh nếu owner muốn tin đi vòng qua máy thứ ba hoặc muốn bus là trạm phát tin.

- 2026-12-24 (vòng 5) — Owner: "vậy các máy nói chuyện trực tiếp?", rồi "đồng ý". Chốt D1; bỏ Zenoh khỏi phép thử.

- 2026-12-24 (vòng 6) — Owner: "phần mạng sập sao lại ảnh hưởng bus. và việc tách bus thành tiến trình riêng thì chịu ảnh hưởng gì bởi mạng?" Shaper: chữ "mạng sập" gây hiểu nhầm. Đứt mạng
  không ảnh hưởng bus ở cả hai cách. Chỉ khi code mạng làm chết, treo hoặc ngốn hết bộ nhớ của tiến trình thì chung tiến trình mới kéo bus theo. Tách ra thì bus chỉ mất việc gửi và nhận với
  máy khác. Cả hai cách cần: bus không bao giờ chờ cầu; hàng đợi sang cầu có trần, đầy thì bỏ tin.

- 2026-12-24 (vòng 7) — Owner: "thật ra tách hay gộp là quyết định bởi việc cái gì sẽ đi qua cầu." Shaper: đúng; đề xuất gộp đã ngầm coi cầu chỉ chở tin của bus, trái với D8 cũ. Rút đề xuất và
  câu Q1; giữ hai tiến trình.

- 2026-12-24 (vòng 8) — Owner: "suy nghĩ xa hơn chút về việc gì sẽ chạy trên cầu để có định hướng." Shaper: đối chiếu backlog, đề xuất bốn nấc và năm hệ quả thiết kế (§3); hỏi đích xa nhất là nấc
  nào.

- 2026-12-24 (vòng 9) — Owner: "đúng nấc 3 là thứ cần đạt tới, nấc 4 sẽ lâu hơn", và cần nghĩ kỹ về bên gửi, bên nhận ở hai đầu cầu, có bao nhiêu loại. Shaper: ba loại (bus, bên hỏi, bên làm);
  hỏi máy nhận tin theo máy hay phân biệt từng người nhờ. Đích nấc 3 sẽ thành quyết định khi giữ qua vòng sau.

- 2026-12-24 (vòng 10) — Owner hỏi bus nên hiểu là gì, rồi "bus là nắm định danh và routing/". Shaper: bus là bộ báo tin trong máy; định danh thuộc Identity, chỉ đường chia theo bảng ở §3.

- 2026-12-24 (vòng 11) — Owner: "như vậy người gõ kẻng là dùng concept không đúng." Shaper: đúng; bus như mô tả là người trực ban tra bảng gọi việc, và việc đó trùng với scheduler. Đề xuất bus chỉ
  thấy tin và báo; scheduler quyết chạy việc nào.

- 2026-12-24 (vòng 12) — Owner: phần cầu đúng, phần phát sinh sau đó chưa đúng; nghĩ lại từ ba câu: ai cần gửi nhận hàng gì, tự gửi hay nhờ dịch vụ, bao nhiêu loại dịch vụ cho nhu cầu nào.
  Shaper: làm lại từ nhu cầu, ra bốn dịch vụ, ba đi qua cầu.

- 2026-12-24 (vòng 13) — Owner: "như vậy có thể coi là 1 company với 4 dịch vụ , hay 1 component với 4 chức năng?" Shaper: một component ba chức năng (phát tin, gọi, chở nặng); gửi bảo đảm ở
  riêng vì nó giữ sự thật; cầu là lớp dưới.

- 2026-12-24 (vòng 14) — Owner: "nên gọi là message-bus hay event-bus?" Shaper: `message-bus`, vì event chỉ là một trong các loại nó chở (D8 cũ); spec phải ghi rõ nó khác thư của mailbox và không giữ hàng.

- 2026-12-24 (vòng 15) — Owner: "(1) như vậy nên làm 1 plan nhỏ đổi messgae của agent thành mail". Shaper: mở `p-hgjdvjh2ug`, nhờ supervisor khởi động kế hoạch. Không chặn thảo luận này. Bộ tên
  `connector`, `message-bus` vẫn chờ owner nói rõ.

- 2026-12-24 (vòng 16) — Owner: "connector và message-bus nên là 1 hay 2 components?" Shaper: một component, hai crate, một tiến trình; nêu rõ đây là đổi so với vòng 7 và lý do.

- 2026-12-24 (vòng 17) — Owner: "đồng ý, vì các công ty vận chuyển thường phải tự thiết lập hạ tầng vận chuyển của riêng mình, hơn nhau là chổ hạ tầng". Chốt D2, D3; viết lại §6. Shaper rút ra:
  chất lượng của cầu là phần đáng đầu tư và phải có số đo; tự có hạ tầng nghĩa là nắm phần cầu, không phải tự viết giao thức mạng.

- 2026-12-24 (vòng 19) — Owner: phát tin nên do watcher nhận, vì tin tới cũng là môi trường và keeper có cơ hội xử lý; hỏi rõ vai trò watcher, scheduler, keeper và ai là đầu nguồn. Shaper: đúng;
  đọc lại đặc tả, rút đề xuất scheduler nhận tin.

- 2026-12-24 (vòng 20) — Owner: đồng ý keeper tạo lịch; nhưng thư qua `message-bus` phải đánh thức agent, nên cần một đối tượng giống keeper, được gọi trực tiếp và làm ngay. Shaper: đúng; đề xuất
  mỗi kênh có một người nhận được gọi thẳng, watcher chỉ là một trong số đó.

- 2026-12-24 (vòng 21) — Owner: "người nhận thường sẽ là những ai?" Shaper: bốn người nhận ở nấc 1 đến 3: hộp thư, watcher, sổ máy, cửa nhận lệnh; luật chọn là component sở hữu loại hàng.

- 2026-12-24 (vòng 22) — Owner: "ok". Chốt D4; viết lại §6.

- 2026-12-24 (vòng 23) — Owner: "A" (tin theo máy). Chốt D5.

- 2026-12-24 (vòng 24) — Owner: "A" (`fgosd` giữ). Chốt D6. Shaper đo thấy watcher và keeper mất vài phút một lượt; hỏi mốc "biết ngay".

- 2026-12-24 (vòng 25) — Owner: việc tất định mà hơn 2 phút là tệ, cân nhắc B; hỏi có tạo việc khác để tăng tốc watcher, keeper, và xem lại Event Store không. Shaper: đo, mở `p-n6navlplnv`.

- 2026-12-24 (vòng 26) — Owner: "B". Chốt D7.

- 2026-12-24 (vòng 27) — Owner: ghi sổ không thể mỗi lần đều chạy qua git; thêm việc cho `lock-busy` và cho nó đi trước; hỏi xếp thứ tự bằng gì. Shaper: mở `p-7ixrgeamjh`, `p-ieeze5slnl`, đặt cạnh phụ thuộc.
- 2026-12-24 (vòng 28) — Owner: "iroh là đã test rồi hay sao?" Shaper: chưa. Owner chọn A: thử trước, duyệt sau.
- 2026-12-24 (vòng 29) — Owner đưa báo cáo phép thử. Shaper: chọn `quinn` theo điều kiện đã ghi ở vòng 2; thêm D8, D9, D10; viết tiêu chí nghiệm thu; gửi câu duyệt.

## 6. Thiết kế đã chốt {#design}

Mỗi máy chạy một tiến trình `message-bus` (D2). Người có hàng cần gửi chọn một dịch vụ và đưa hàng; dịch vụ lo địa chỉ, hạn giờ, chống trùng, thứ tự ưu tiên. Bên dưới, cầu nối thẳng tới từng máy
đã ghép và chỉ chở byte (D1; `ds-dewrrfsb7k` D7). Không máy trưởng, không chuyển tiếp, không giữ hộ. `message-bus` không mở gói: nó gọi thẳng người nhận của loại hàng đó, và người nhận tự hành động (D4).

Hàng không được mất đi qua Event Store và hộp thư, trên git. Git giữ sự thật; `message-bus` hỏng thì mọi thứ chỉ chậm về nhịp định kỳ.

Đích là điều khiển được máy khác, đi từng nấc: biết ngay, nhìn thấy, điều khiển, rồi chở nặng (D3). Đợt đầu chỉ làm nấc 1 (D10).

Cầu dùng `quinn` (D8). Mỗi `message-bus` có khoá riêng, được khoá máy ký qua Identity; máy chưa được owner xác nhận bị từ chối ngay khi bắt tay (D9). Một lần hỏi quá hạn thì bỏ kết nối và nối lại.
`fgosd` bật và dựng lại `message-bus` (D6).

```mermaid
flowchart LR
  U[người gửi: lệnh fgos, gateway, các component] --> S
  subgraph A[máy A: một tiến trình message-bus]
    S[dịch vụ: phát tin, gọi, chở nặng] --> L[cầu: nối máy, chở byte]
  end
  L <-->|thẳng, mạng nội bộ hoặc Tailscale| L2
  subgraph B[máy B: một tiến trình message-bus]
    L2[cầu] --> S2[dịch vụ]
  end
  S2 --> MB[hộp thư: đánh thức agent]
  S2 --> W[watcher: nêu sự kiện] --> K[keeper: quyết, làm, hẹn lại]
  S2 --> ID[sổ máy của Identity]
  S2 --> C[cửa nhận lệnh: kiểm, chạy lệnh fgos]
  U -. hàng không được mất .-> G[(Event Store, hộp thư, git)] -.-> MB
```

### Tiêu chí nghiệm thu

"Trong máy" là chứng minh được bằng test, nhiều tiến trình trên một máy. Mốc giây là mục tiêu shaper đặt, rộng hơn số đo của phép thử.

1. `[core]` Thư từ máy này nằm trong hộp thư máy kia và "đã nhận" quay về, p99 dưới 2 giây trên 100 thư, trong máy.
2. `[core]` Tin báo tới thì watcher được gọi trong 2 giây. Nhiều tin tới lúc watcher đang chạy thì chỉ chạy thêm một lượt.
3. `[core]` Tình trạng máy kia vào sổ máy của Identity; `message-bus` không giữ bản riêng.
4. `[core]` Tắt `message-bus` hoặc cắt cầu giữa chừng: không mất thư nào, thư tới qua git, không thư nào hiện hai lần.
5. `[core]` Máy kia khởi động lại, hoặc đường bị chặn 45 giây rồi thông: gửi lại được trong 5 giây.
6. `[core]` Khoá lạ, khoá chưa xác nhận, khoá đã bị bỏ xác nhận, chữ ký sai: đều bị từ chối, mỗi trường hợp có test. `message-bus` không đọc khoá máy. Một người soát độc lập đã đọc đoạn kiểm khoá.
7. `[core]` Máy chưa ghép với ai không mở cổng mạng. Máy đã ghép chỉ gửi tới các máy đã ghép.
8. `[core]` Ba tiến trình nối thẳng nhau: một tin tới cả hai bên kia; một bên tắt không làm chậm bên còn lại.
9. `[core]` `fgosd` dựng lại `message-bus` khi nó chết. Crate cầu không phụ thuộc crate dịch vụ.
10. `[core]` Biên dịch và chạy test của hai crate trên Linux, macOS, Windows trong CI.
11. `[core][live-proof: supervisor]` Giữa fg-server và fg-server2 trên bản đã kích hoạt, có `fgosd`: tiêu chí 1 đạt với p99 dưới 5 giây.
12. `[debt-ok]` Chạy thật trên một máy Windows và một máy macOS; chạy thật với ba máy; RAM riêng khi rảnh dưới 15 MB.

Tin báo nhanh trọn đường, tính cả keeper, chỉ đạt khi `p-n6navlplnv` xong (D7); không thuộc tiêu chí ở đây.

## 7. Danh mục tác vụ / chuỗi triển khai {#tasks}

### `message-bus`, nấc 1 {#task-message-bus-level-1}

Việc: `p-zkqi6v7h45`.

- **Mục tiêu:** kết quả ở `## Hand-off`; thiết kế và tiêu chí ở §6; quyết định D1-D10.
- **Gồm:** crate cầu; crate dịch vụ với dịch vụ phát tin và gọi (gọi cần cho "đã nhận" của thư); khoá của cầu và phần ghép máy; giao tới hộp thư, watcher, sổ máy; phần giữ tiến trình con trong `fgosd`.
- **Khai component:** `fgos coding authority declare` cho `message-bus`, `--approved-by discussion:ds-tavwapf4xk#D2`, sau khi thảo luận `settled`.
- **Anh em:** kế hoạch `fgosd` (`261224-1547-fgosd-machine-daemon`) chặn riêng bước bật chạy thật; `p-n6navlplnv` cho tin báo nhanh trọn đường.
- **Planner cần xác minh sớm:** cách ký khoá cầu bằng Identity (chưa thử); lối vào "xử lý đúng một tin" của watcher thuộc việc này hay `p-n6navlplnv`. CI đã có runner Windows và macOS (`.github/workflows/holder-lock-cross-platform.yml`).
- **Lệnh kiểm nháp:** `fgos release check --worktree <path>`; test của hai crate mới.

### Phép thử thư viện cho cầu {#task-spike-bridge-library}

**Đã xong (2026-12-24), kết quả ở §3 và D8. Câu 6 chưa đo; câu 5 thiếu Windows, macOS; câu 7 chỉ đo từng đoạn.**


Việc: `p-ond3qatb7k`. Thay đề bài cũ ở `ds-64l3h22msc` §7, viết trước khi có D7, D8.

- **Mục tiêu:** quyết định dùng iroh hay không, bằng số đo giữa fg-server và fg-server2.
- **So sánh:** iroh (`Builder::empty()`) và `quinn`. Zenoh đã bỏ, owner đồng ý ngày 2026-12-24.
- **Phải trả lời:**
  1. Hỏi và đáp 1 KB mất bao lâu (trung vị, p99) khi đường rảnh, và khi một luồng 1 GB đang chạy cùng lúc.
  2. Rút mạng một máy rồi nối lại: bao lâu thì gửi được tiếp.
  3. Dùng được khoá OpenSSH của máy không, và máy lạ có bị từ chối không. Chỉ dùng khoá thử, không đọc khoá thật.
  4. Có gói nào đi ra ngoài hai máy không (iroh phải không gọi dịch vụ của n0).
  5. Bộ nhớ riêng và CPU khi rảnh, kích thước file chạy, số thư viện kéo theo, cảnh báo bảo mật đang mở; biên dịch được cho Windows và macOS không.
  6. Ba máy nối thẳng nhau: một tin tới cả hai máy kia trong bao lâu; một máy tắt có làm chậm tin tới máy còn lại không. Máy thứ ba: một máy Windows cùng tailnet nếu đang bật.
  7. Độ trễ trọn đường của hàng không được mất: từ lúc ghi sự kiện ở máy này tới lúc máy kia lấy được qua git, khi được giục ngay.
- **Không gồm:** code sản phẩm; đổi Identity, Event Store hay gateway.
- **Kết quả:** một báo cáo trong `plans/reports/`, ghi phiên bản đã thử, mỗi kết luận có số đo.
