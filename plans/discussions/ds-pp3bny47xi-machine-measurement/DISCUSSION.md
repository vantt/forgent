---
id: ds-pp3bny47xi
title: "Một phép đo tài nguyên máy: dung lượng theo filesystem, cổng mở phiên và keeper cùng đọc, cảnh báo trước khi đầy"
status: open
source:
  - p-7un4dbrpoo
created: 2026-12-29
planner: head:shaper-machine-measurement
host: fg-server2-jdp2bv
---

discussion: open

## Hand-off

- **Outcome.** fgOS đo mỗi filesystem nó ghi vào bằng một hàm, kể cả quota của user trên `/tmp`; cổng mở phiên, land, lượt kiểm release và keeper quyết định từ hàm đó; supervisor được báo khi một filesystem sắp đầy, kèm tên thư mục và chủ của nó.
- **Constraints.** D1 đến D8. Không component mới. Loại số không đọc được là "không biết", không giữ phiên nào và không phải 0. Không thêm đường xoá mới. Đường đọc cũ bị xoá trong cùng đợt.
- **Non-goals.** Lệnh dọn mới cho thư mục chưa có lệnh dọn (gồm `mb-*`, `p-oly34yhexh`); `CARGO_TARGET_DIR` của người phát triển (`q-b5yt37t4jn`); lỗi git khi `/tmp` đầy (`p-54ilseqmjr`); đọc quota trên macOS và Windows; dự báo theo tốc độ.
- **Acceptance criteria.** Bảy tiêu chí ở §7.
- **Điểm mở chỉ chặn một phần.** Không có câu hỏi mở. Lập kế hoạch sau khi plan `261229-1159-each-worktree-builds-in-its-own-cargo-directory` land hoặc bị bỏ, vì hai bên sửa cùng file.
- **Domain.** coding. **Nguồn.** `p-7un4dbrpoo`.

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-29, shaper). Mọi điểm đã chốt: D1 đến D4 của owner, D5 đến D8 của shaper trong khung đó. Thiết kế ở §6, tiêu chí ở §7. Chờ
owner duyệt; chưa duyệt thì thảo luận vẫn mở.

Domain: coding. Chủ theo mã nguồn: `process` đọc hệ điều hành, `convention` giữ khai báo thư mục, `run-supervisor` giữ bản ghi số đo
và cổng mở phiên, `supervision` giữ keeper và cảnh báo. `fgos coding authority locate` chỉ trả về kết quả khớp yếu, không dòng nào nhận việc này; không thấy cần component mới.

## 2. Mục tiêu & đề bài

Ba nơi đang tự đọc dung lượng đĩa, mỗi nơi một kiểu, và không nơi nào cảnh báo trước khi đầy. Gom về một phép đo tài nguyên máy: đo mỗi filesystem mà fgOS ghi vào đúng một lần (kể cả `/tmp`), cổng mở phiên và keeper quyết định từ số đó, và có cảnh báo trước khi chạm sàn. Ngày 2026-12-29 quota `/tmp` của fg-server2 đã hết mà không có cảnh báo nào.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái |
|---|---|---|
| C1 | Job `presence measure` chỉ đọc dung lượng của checkout chính (`run_measure`, `apps/fgos/src/wiring/supervision.rs`); keeper đọc `disk_protected_dirs`; cổng mở phiên đọc `start_write_dirs` | rõ |
| C2 | `disk_space` dùng `statvfs` nhưng bỏ inode; không nơi nào đọc quota của user trên `/tmp` | rõ |
| C3 | Convention `buildDirectories` chỉ khai cache build; `/tmp`, `~/.cache/fgos-confinement`, `.fgos/assignments`, `target` của checkout chính và `CARGO_TARGET_DIR` không được khai | rõ |
| U1 | Số đo cũ bao lâu thì cổng mở phiên không tin và phải tự đo | rõ, D5: trên máy thật luôn đo lại lúc mở; bản lưu chỉ dùng khi không đo được, và không quá 120 giây (F1, F2, F5) |
| U2 | Một máy nhiều project: ai đo đường dẫn của ai, khi `measure` bỏ lượt vì project khác vừa đo | rõ, D6: bỏ lượt theo từng filesystem, không theo cả máy (F6) |
| U3 | Ngưỡng cảnh báo và người nhận | rõ, D8: gấp đôi sàn dọn, sàn bị chặn theo cỡ filesystem; báo supervisor một lần cho mỗi đợt xuống dưới mức (F4, F7, F11, F12) |
| U4 | Dạng khai báo thư mục kèm chủ sở hữu và lệnh dọn | rõ, D7: thêm trường vào chính `buildDirectories`, và chặn hai bẫy (F8, F9) trước khi thêm dòng nào |

### Sự thật đã kiểm (vòng 1)

Số đo lấy từ `samples.jsonl` của fg-server2: 2.880 mẫu, 27/12 08:35 đến 29/12 11:54, chỉ filesystem của checkout chính. Chưa có
số của fg-server.

| # | Sự thật | Bằng chứng |
|---|---|---|
| F1 | Đĩa có thể mất nhiều hơn cả sàn trong một nhịp đo: giảm lớn nhất 10,8 GiB trong 1 phút, 22,8 GiB trong 2 phút, 46 GiB trong 10 phút. Sàn mở phiên mặc định là 2 GiB (repo này đặt 20) | tính từ `samples.jsonl` |
| F2 | Đọc một filesystem tốn khoảng 1,2 micro giây, nên dùng bản lưu ở cổng mở phiên không tiết kiệm được gì | đo 10.000 lần `statvfs` |
| F3 | Nhịp đo không đều: 99% khoảng cách không quá 120 giây, lâu nhất 75 phút | `samples.jsonl` |
| F4 | `/tmp` trên fg-server2 là tmpfs 22,8 GiB nhưng mỗi user chỉ được 18,2 GiB (đúng 80%). Lúc hết quota, `statvfs` vẫn báo trống khoảng 4,6 GiB | `findmnt`; quota đọc được: giới hạn 19.116.576 KiB |
| F5 | User thường đọc được quota của `/tmp` bằng `quotactl_fd` khi ở ngoài sandbox: 12:16 ngày 29/12 đã dùng 11,2 GiB trên 18,2 GiB. Trong sandbox thì không: lời gọi bị từ chối và `/tmp` là thư mục khác | chạy ngoài sandbox trên fg-server2 do phiên `claude-o66y` gửi lại (mail `ec462cd55dcfe28f`), giới hạn khớp phép tính 80%; chạy thử trong sandbox |
| F6 | `measure` bỏ cả lượt khi project khác vừa đo dưới 50 giây, nên filesystem chỉ project này ghi vào sẽ không được đo | `run_measure`, `SHARED_SAMPLE_SECS` trong `apps/fgos/src/wiring/supervision.rs` |
| F7 | Sự kiện lỗi của keeper có id cố định: báo một lần rồi im mãi, và hai máy che lẫn nhau. Cảnh báo mới dùng lại dạng id đó sẽ hỏng y như vậy | `raise_tending_failure_with_detail`; `p-krvypnakvz` |
| F8 | **Bẫy 1.** `worktree_builds` coi mọi dòng khai có `root: worktree` là sản phẩm build được phép xoá. Khai một thư mục không phải build ở đó là cho phép xoá nó | `packages/distribution/rust/src/targets.rs` |
| F9 | **Bẫy 2.** `start_write_dirs` lấy mọi dòng khai để so sàn. Khai `/tmp` (tối đa 22,8 GiB) khi sàn là 20 GiB thì gần như mọi lần mở phiên bị giữ | `packages/run-supervisor/rust/src/controller/launch.rs`; `.fgos/config.yaml` |
| F10 | Trên hệ không phải unix, `volume_of` trả cùng một mã cho mọi ổ đĩa, nên "mỗi filesystem một lần" chưa đúng ở Windows | `packages/process/rust/src/facts.rs` |
| F11 | Đã có tiền lệ báo lặp lại: cache vượt ngân sách dùng id gồm máy và ngày. Nhưng một lần mỗi ngày vẫn sót: ngày 29/12 `/tmp` được dọn lúc 06:50 và đầy lại 11,2 GiB lúc 12:16 | `raise_over_budget_caches` trong `apps/fgos/src/wiring/supervision.rs` |
| F12 | Plan nháp `261229-1159-each-worktree-builds-in-its-own-cargo-directory` cho mỗi worktree một thư mục build 14 đến 20 GB và tự dự báo sàn 20 GiB sẽ bị chạm vào ngày bận. Số liệu hai ngày "không báo lần nào" vì vậy không còn đúng sau plan đó. Plan này sửa cùng file khai báo và cùng code dọn | `plan.md` của plan đó |
| F13 | Cổng đĩa chung còn giữ cả land và lượt kiểm trước release, không chỉ mở phiên: khai `/tmp` sai sàn thì cả ba dừng | `run_land` trong `apps/fgos/src/wiring/land.rs`; `take_gate` trong `packages/run-supervisor/rust/src/head_request.rs` |

### Đề xuất và lý do

- **U1.** D1 gom **cách đo**: một hàm, một danh sách thư mục, một luật sàn. Cổng mở phiên và keeper gọi hàm đó tại chỗ; job mỗi phút
  gọi cùng hàm rồi lưu lại cho cảnh báo và lịch sử. Không chọn "đọc bản lưu trước": sai số một phút (F1) lớn hơn sàn, đổi lấy vài
  micro giây (F2). Bên gọi trong sandbox không thấy `/tmp` thật thì đọc bản lưu; bản lưu quá 120 giây (F3) là "không biết", và "không biết" không giữ phiên nào, như luật hiện có.
- **U2.** Mỗi project đo các filesystem mà nó ghi vào và chưa có số nào mới hơn 50 giây. Không project nào cần biết đường dẫn của
  project khác. Mức song song của máy vẫn tính một lần mỗi phút như hiện nay.
- **U3.** Giới hạn của một filesystem là số nhỏ hơn giữa dung lượng và quota; phần trống tính theo giới hạn đó; inode trống dưới 10% cũng là dưới sàn, dưới 20% là mức cảnh báo (filesystem không đếm inode thì là "không biết"). Sàn hiệu lực là số
  nhỏ hơn giữa cấu hình và 10% giới hạn: đĩa 457 GiB vẫn 20 GiB, `/tmp` giới hạn 18 GiB còn 1,8 GiB. Hệ quả: đĩa nhỏ hơn 200 GiB có sàn dọn thấp hơn 20 GiB đang cấu hình (đĩa 100 GiB còn 10). Cảnh báo ở gấp đôi sàn dọn. Không làm dự báo theo tốc độ: thử trên số liệu hai ngày, nó không báo thêm được gì đáng kể.
  Keeper vẫn chỉ dọn khi dưới sàn dọn như hôm nay (vòng 1 ghi "keeper dọn trước" ở mức cảnh báo; rút lại, vì như vậy là nâng sàn dọn lên gấp đôi
  và bắt mọi người build lại nhiều hơn). Người nhận là supervisor, không phải owner; sự kiện nêu filesystem, số đo và các thư mục đã khai trên đó kèm chủ và lệnh dọn. Mỗi **đợt**
  xuống dưới mức có một sự kiện: job mỗi phút ghi lúc bắt đầu đợt, id mang máy, filesystem và lúc đó; đợt hết khi phần trống lên lại trên mức.
  Cách này báo được cả lần đầy lại trong cùng ngày (F11). Sau plan ở F12, đĩa chính có thể xuống dưới mức nhiều hơn; chưa đo là bao nhiêu. Cảnh báo đến ở lần đo kế tiếp, nên một lần tụt rất nhanh (F1) vẫn có thể chạm sàn trước.
- **U4.** Mỗi dòng thêm `owner` (component ghi vào) và `freedBy` (lệnh dọn; để trống nghĩa là chưa có, thành danh sách nợ cho plan sau). Thêm
  gốc cho thư mục tạm và `~/.cache`. Chỉ dòng loại build mới được phép vào đường xoá (F8). `CARGO_TARGET_DIR` không khai ở đây: plan
  `261226-1743-developer-build-cache-budget` đang giữ phần đó, chờ câu `q-b5yt37t4jn`.

## 4. Quyết định đã chốt

| ID | Quyết định |
|---|---|
| D1 | Một phép đo; cổng mở phiên và keeper cùng đọc nó (owner chọn gom, không giữ ba nơi đọc) |
| D2 | Đo theo filesystem, mỗi filesystem một lần, chỉ những filesystem fgOS có ghi vào |
| D3 | Phép đo mỗi phút chỉ lấy số rẻ, không duyệt cây thư mục |
| D4 | Component nào ghi vào thư mục thì khai thư mục đó; mở rộng `buildDirectories`, không tạo danh sách mới |
| D5 | Trên máy thật, cổng mở phiên và keeper đo lại tại chỗ bằng hàm đo chung; bản lưu mỗi phút chỉ dùng khi bên gọi không đo được, và không quá 120 giây; cũ hơn là "không biết" (U1, vòng 1 đến 2) |
| D6 | Mỗi project đo các filesystem nó ghi vào mà chưa có số nào mới hơn 50 giây; mức song song của máy vẫn tính một lần mỗi phút (U2, vòng 1 đến 2) |
| D7 | Khai báo thêm `owner` và `freedBy` vào chính `buildDirectories`, thêm gốc thư mục tạm và `~/.cache`; chỉ loại build được vào đường xoá (U4, vòng 1 đến 2) |
| D8 | Giới hạn = min(dung lượng, quota); sàn hiệu lực = min(cấu hình, 10% giới hạn); cảnh báo ở gấp đôi sàn dọn, một sự kiện mỗi đợt cho supervisor; keeper vẫn chỉ dọn dưới sàn dọn (U3, vòng 2 đến 3) |

D5 đến D8 do shaper chốt trong khung D1 đến D4; owner xem lại ở câu duyệt cuối.

Ngoài phạm vi: lệnh dọn mới cho những thư mục chưa có lệnh dọn là một plan sau.

## 5. Q&A log

- 2026-12-29 11:48 — Owner đồng ý D1 đến D4 và bảo mở dòng backlog cùng shaper.
- 2026-12-29 12:00 — Vòng 1, shaper: đọc code và số đo, ghi F1 đến F10, đề xuất tạm cho U1 đến U4. Chưa có trao đổi với owner ở vòng này.
- 2026-12-29 12:20 — Owner hỏi "giải thích đi" và "giờ tiếp làm gì", rồi chạy lệnh kiểm `/tmp` trên fg-server2. Kết quả: 8 thư mục `mb-*` của test `message_bus_world` (khoảng 7,7 GB), tiến trình tạo ra chúng đều đã chết; đây là lỗi của `p-oly34yhexh`, ngoài phạm vi thảo luận này. Owner chưa nói gì về U1 đến U4.
- 2026-12-29 12:25 — Owner: "2. có", tức làm `p-oly34yhexh` trước thiết kế này. Đã chuyển cho supervisor (`2cb1fd3c618e99ac`).
- 2026-12-29 12:40 — Vòng 2, shaper: soát với plan thư mục build mới và mọi chỗ gọi cổng đĩa; thêm F11 đến F13, chốt D5 đến D7, sửa U3.
- 2026-12-29 12:50 — Vòng 3, shaper: U3 giữ được, thành D8; thêm mức inode, và sửa tiêu chí 4 cho đúng điều đo được. Viết khối bàn giao.

## 6. Thiết kế đã chốt {#design}

Một hàm đo trả về, cho mỗi filesystem mà fgOS ghi vào: giới hạn, phần trống, inode trống, và loại nào không đọc được. Danh sách thư mục lấy từ
khai báo ở Convention cộng các worktree. Cổng mở phiên (cũng là cổng của land và lượt kiểm release), keeper và job mỗi phút gọi cùng hàm và cùng luật sàn; job mỗi phút lưu kết quả ở thư mục state của máy, thay trường `diskFreeBytes` chỉ có một số.

```mermaid
flowchart LR
  C[Convention: thư mục, chủ, lệnh dọn] --> M[Một hàm đo theo filesystem]
  O[Hệ điều hành: dung lượng, quota, inode] --> M
  M --> G[Cổng mở phiên: giữ khi dưới sàn]
  M --> K[Keeper: dọn khi dưới sàn]
  M --> J[Job mỗi phút: lưu bản ghi]
  J --> W[Dưới gấp đôi sàn: một sự kiện mỗi đợt cho supervisor]
```

## 7. Danh mục hạng mục / task {#tasks}

### Một phép đo theo filesystem {#task-one-machine-measurement}

- **Mục tiêu:** §6, cho dòng `p-7un4dbrpoo`. Dựa trên D1 đến D8.
- **Tiêu chí (chờ owner duyệt):**
  1. `[core]` Quota của user hết trong khi filesystem còn trống: phép đo báo hết, không báo còn trống.
  2. `[core]` Cổng mở phiên, keeper và job mỗi phút dùng một hàm đo và một luật sàn; đường đọc cũ bị xoá.
  3. `[core]` Hai project trên hai filesystem: cả hai filesystem đều có số mới mỗi phút.
  4. `[core]` Filesystem xuống dưới mức cảnh báo thì supervisor nhận một sự kiện ở lần đo kế tiếp, nêu filesystem, số đo, thư mục và chủ; đầy lại trong cùng ngày thì có sự kiện mới.
  5. `[core]` `/tmp` nhỏ hơn sàn cấu hình không giữ mọi lần mở phiên, land và lượt kiểm release.
  6. `[core]` Thư mục khai không phải build không bao giờ vào đường xoá.
  7. `[core]` Phép đo mỗi phút không duyệt cây thư mục.
- **Kiểm nháp:** `cargo test -p fgos-process -p fgos-convention -p fgos-run-supervisor`, `cargo test -p fgos disk_floor`, rồi `fgos coding verify --base main`.
- **Thứ tự:** lập kế hoạch sau khi plan ở F12 đã land hoặc bị bỏ, vì hai bên sửa cùng file.
- **Việc liên quan:** `p-krvypnakvz` (id cố định của các sự kiện cũ; cảnh báo mới có id riêng nên không phải chờ), `p-54ilseqmjr` (phần đo quota nằm ở đây; phần lỗi git thì không), `p-isgymk7mgn` (thứ tự dọn) và `p-koquzbgoiq` (land chỉ sửa đường dẫn) là việc riêng.

Đọc trước khi lập kế hoạch: `plans/discussions/ds-wp7ibx6xtx-free-lead-slots-trusted-capacity/DISCUSSION.md` và plan `261222-1321-free-agent-slots-per-machine` (nguồn gốc job `measure`), plan `261227-1520-disk-floor-per-filesystem`, discussion `ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup`. Dòng liên quan: `p-54ilseqmjr`, `p-krvypnakvz`, `p-isgymk7mgn`, `p-koquzbgoiq`.
