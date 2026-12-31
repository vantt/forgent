# Làm verify nhanh hơn: số đo ngày 2026-12-31
Máy 24 nhân, đo từng việc một, `origin/main` df44bc6a11, nextest 0.9.154, không dùng sccache. "Đo" = tôi đo hoặc đã đo
trong báo cáo cũ; "ước" = cộng số đo lại, chưa chạy nguyên cả lượt.

## Kết luận
- Thời gian nằm ở **chạy test**, không phải build. Rust đang chạy từng file test một: 1.655 giây, trung bình chỉ dùng 5,4/24 nhân.
- Chạy song song bằng nextest (24 test một lúc): **492 giây, nhanh 3,4 lần**, chỉ thêm 1–2 test đỏ do hạn giờ cứng.
- Theo dõi Rust bằng `strace` nên **tắt mặc định**, và không dùng danh sách file để chọn test Rust.

## 1. Thời gian đi đâu
| Việc (đo) | Wall | Ghi chú |
|---|---|---|
| Build test Rust từ thư mục trống | 115 s | khoảng 6% của một lượt Rust đầy đủ |
| Chạy test Rust (`cargo test`, đã build) | 1.655 s | 7.746 xanh, 2 đỏ, 31 bỏ qua; doctest thêm ~5 s |
| Build release cho test Node, từ trống | 142 s | build lại khi đã có sẵn: 0,3 s |
| Toàn bộ Node (176 file, vốn đã chạy 23 file một lúc) | 210 s | 251 s tính cả dàn dựng trước khi chạy |
| Lượt đầy đủ của bản đang chạy (báo cáo cũ) | 1.919 s | Node 207 + cargo 1.606 + chạy lại target đỏ 106 |

Sửa rồi build lại (đo, test / release): một file test của `fgos` 1 / 0,6 s; crate lá `observe` 21 / 52 s; crate lõi `process` 54 / 87 s.

**Chỉ dùng gần như một nhân** (≤1,5 nhân bận, lấy mẫu mỗi giây): `cargo test` đầy đủ 40% thời gian (66% ở ≤4 nhân);
nextest 24: 1%; Node đầy đủ: 15%; lượt docs: 45%; build: không đáng kể.

**Chậm nhất, Rust** (file test, `cargo test`): `store_link` 184 s, `supervision_verbs` 131 s, `fgosd pulse` 120 s,
`daemon_install` 113 s, `fgos all` 92 s, `store-open sync` 49 s. Gói `fgos` cộng lại 688 s (báo cáo tracing); chạy
song song riêng gói này vẫn mất 362 s test.

**Test lẻ chậm nhất** (nextest 24, đo lúc máy đầy tải): `store_link::three_machines…` 247 s, `store_link::a_second_project…`
205 s, `supervision_verbs::max_discoveries…` 193 s, `pulse::each_project…` 120 s, rồi 5 test `supervision_verbs` 82–108 s.
19 test trên 60 s chiếm 1.914/10.572 giây-test; 239 test trên 10 s chiếm 7.002. Nhiều test gọi lại chính binary `fgos`
bản debug, mỗi tiến trình ngốn trọn một nhân.

**Lượt docs và một file Node thực chất là một test.** Docs chọn 11 file, một file Node chọn 21. Cả hai đều có
`fgctl-store-conversion.test.mjs` (58,6 s; file kế tiếp 14,6 s), được chọn chỉ vì "không có trong bản đồ phụ thuộc"
(9 file như vậy chạy ở mọi lượt). File này còn đòi build release. Đo với release đã build sẵn: docs 60 s, Node 63 s.
Con số docs 210 s cũ khớp với 142 s build release từ trống + 60 s (suy ra, tôi không chạy lại lượt đó).

## 2. Chạy song song (con số quan trọng nhất)
| Cách chạy toàn bộ Rust | Thời gian test | Wall | Nhân bận TB | Test đỏ | Trong đó chỉ đỏ khi song song |
|---|---|---|---|---|---|
| `cargo test` (hiện nay) | 1.655 s | 1.655 s | 5,4 | 2 | – |
| nextest 12 | 570 s | 609 s | 12,6 | 4 | 2 |
| nextest 24, lần 1 | 459 s | 492 s | 20,3 | 3 | 1 |
| nextest 24, lần 2 | 458 s | 494 s | 20,4 | 4 | 2 |
| nextest 48 | 476 s | 515 s | 21,4 | 8 | 6 |

Chọn **24**. 48 không nhanh hơn mà đỏ nhiều hơn. nextest không chạy doctest (thêm ~5 s).

Đỏ cả khi chạy tuần tự: `head_relay::the_keeper_records…` (`intent-owner-only`) và `render_roundtrip::every_backlog_file…`.

| Chỉ đỏ khi song song | Gặp ở | Nguyên nhân | Cần sửa |
|---|---|---|---|
| `message_bus_notice::a_land_and_an_answered_question…` | mọi lượt nextest bản debug thường | đòi xong trong hạn ms, mất 2.351 ms | nới hạn hoặc chạy riêng |
| `message_bus_notice::ten_notices…` | 12, chọn lá, chọn `fgos` | chờ có hạn: "tick giữ khoá" | chờ lâu hơn |
| `message_bus::an_older_release…` | 48, 24 lần 2 | chờ có hạn: "release được hỏi" | chờ lâu hơn |
| `holder-lock borrow_io` (2 test) | 48 | tiến trình chưa kịp chết | chờ theo trạng thái |
| `run-supervisor fake_herdr` (2 test) | 48, opt-level 1 | chờ 2 dòng gõ vào pane; vốn chập chờn trên main | chờ lâu hơn |
| `store-sqlite eight_writers` | opt-level 1 | hạn 1 giây | chạy riêng |

Trong 6 lượt đầy đủ không thấy đỏ nào do trùng cổng hay trùng file. Cần thêm: một nhóm nextest "chạy riêng"; 9–11 test
bị nextest đánh dấu "leaky" (để lại tiến trình con), chưa xem.

**Node** đã song song sẵn (23). **Node và Rust cùng lúc** (một lượt): cả hai xong sau 648 s, so với ~750 s nối tiếp;
Rust chậm từ 459 lên 636 s, Node từ 210 lên 345 s. Không thêm test đỏ, nhưng chỉ lời ~100 s.
## 3. Cài đặt build (thử bằng biến môi trường, không commit)
- Linker: Rust 1.99 trên Linux x86_64 đã dùng `rust-lld`; `mold` chưa cài. Build chỉ ~6% lượt đầy đủ, không đáng làm.
- `opt-level=1` cho bản dev, nextest 24: test **327 s thay vì 459 s (−29%)**. Đổi lại build từ trống 232 s thay vì 115 s,
  sửa crate lõi build 107 s thay vì 54 s (crate lá 25 s thay vì 21 s). Lời ở lượt đầy đủ đã có cache, gần hoà khi build
  từ trống. Chưa thử chỉ tối ưu thư viện ngoài.
## 4. Theo dõi Rust có nên tắt mặc định
Nên tắt (số cũ, không chạy lại):

- Giá: cộng theo file test 1.757 → 2.753 s (+57%), lượt thật 1.606 → 2.589–2.680 s, ~19 GB log mỗi lượt.
- Lợi: 112/233 binary vẫn không có danh sách và chiếm 1.611/1.757 s. Phần có thể bỏ qua tối đa 146 s (8%).
- **Tắt mà giữ luật chọn của phase 8 thì còn tệ hơn:** không có `strace`, 217–227/233 binary bị quét mã nguồn đánh dấu
  "chạy ở mọi thay đổi", kể cả sửa tài liệu. Nên phải giữ luật chọn theo crate của bản đang chạy.

## 5. Phương án
| Giây | Hiện nay | **A** | **B** (= A + cắt phần thừa) |
|---|---|---|---|
| Chỉ sửa tài liệu | 210 (đo) | 60 đo khi release đã build; ~200 worktree mới | ~15 (ước) |
| Một file Node | 63 (đo) | 63 (đo) | ~20–30 (ước, kém chắc) |
| Một file test trong `apps/fgos` | ~830 (ước) | ~470 (ước: Rust đo 408) | ~400 (ước) |
| Crate lá | ~810 (ước) | ~600 (ước: Rust đo 368) | ~500 (ước) |
| Crate lõi | 1.650 | ~750 (ước: Rust đo 495) | ~650 (ước) |
| `Cargo.lock` | 1.750 | ~950 (ước) | ~850–950 (ước) |
| Đầy đủ | 1.919 (đo) | ~710 đã cache, ~880 build trống (ước) | ~600 (ước) |

| | Làm gì | Cỡ việc | Rủi ro |
|---|---|---|---|
| **A (khuyến nghị, mặc định)** | Bật nextest 24 trên luật chọn đang chạy; sửa ~8 test hạn giờ; sửa chỗ tìm file JUnit | Nhỏ: vài chục dòng code, cấu hình, ~8 test | Thấp–vừa: test chập chờn; máy thiếu nextest tự quay về `cargo test` |
| B | A, rồi: đưa 9 file Node vào bản đồ phụ thuộc; rút ngắn ~20 test >60 s; cân nhắc `opt-level=1` | Vừa | Vừa: khai sai bản đồ thì bỏ sót test |
| C | Sửa tiếp danh sách file (p07/p08) | Lớn | Cao: ước tính cũ tốt nhất vẫn 1.370 s cho sửa tài liệu |

Làm A trước, đo lại, rồi mới làm từng mục của B.

Việc A phải để ý (đọc từ code, chưa chạy thử đường này):

- Cấu hình đã có sẵn `verify.tests.rust.run` và `results: junit`, kèm chạy lại đúng test đỏ.
- nextest ghi JUnit vào `<gốc workspace>/target/nextest`, còn `junit_path` tìm dưới `CARGO_TARGET_DIR`. Khi biến này
  được đặt, verify sẽ báo "không có báo cáo". Phải sửa trước khi bật.
- Đổi cấu hình trên main ảnh hưởng mọi máy dùng chung origin.

| Phase | A | B |
|---|---|---|
| 7 (kết quả, dấu vân, kho) | bỏ; bản đang chạy đã đọc JUnit | bỏ |
| 8 (chọn theo danh sách) | bỏ | bỏ; chỉ sửa bản đồ Node |
| 9 (chỗ chạy toàn máy, sccache) | hoãn; lượt nặng đã xếp hàng chung | hoãn |
| 10 (một lệnh verify) | hoãn, không liên quan tốc độ | hoãn |
| 11 (test chịu được chạy song song) | **giữ, là phần chính** | giữ, thêm rút ngắn test |
| 12 (tài liệu) | chỉ phần nextest | chỉ phần nextest |

Phase 4–7 có các sửa lỗi "xanh giả" (theo báo cáo cũ). Tôi chưa xét cái nào tách ra land riêng được.
## Giới hạn của số đo
- Mỗi cấu hình đo một lần (24 đo hai lần). Phần Node trong các dòng lá, lõi, lock là ước 150–210 s.
- Lượt chọn lá/lõi/`fgos` dùng danh sách crate của kế hoạch chọn đã lưu từ lần đo trước.
- Các lượt Node đã ghi đè `.fgos/runtime/test-run-memory.json` của checkout chính (bộ nhớ đỉnh, chỉ dùng để tính số song song).
- Log thô: `/home/vantt/.cache/fgos-owner-probe-logs/`.
