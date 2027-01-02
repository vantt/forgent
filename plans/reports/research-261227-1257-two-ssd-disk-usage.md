# Tận dụng hai ổ SSD trên máy dev

Đo ngày 2026-12-27, khoảng 13:00–13:05 (+07), lúc agent vẫn đang chạy (có một `cargo test --workspace`), nên số xê dịch vài GB. 1 GB ở đây là 10⁹ byte. Tôi chỉ đọc, không thay đổi gì trên máy ngoài việc ghi báo cáo này và một script đo trong scratchpad.

## Trạng thái 2026-12-28 11:45

Phần dưới mục này giữ nguyên số đo và đề xuất của ngày 2026-12-27. Câu "các lệnh dưới đây chưa được chạy" ở mục 5
không còn đúng cho bước A và B.

Đĩa lúc cập nhật: `/data` trống 144 GB (lúc viết báo cáo khoảng 30 GB), `/` trống 95 GB (lúc viết 144 GB).

| Việc | Trạng thái |
|---|---|
| A. Dọn `.cargo-*` | Đã xoá `.cargo-sp-run`, `.cargo-sp-wake`, `.cargo-unsure`. Còn `.cargo-target-shaper-workfree` 3,3 GB |
| B. `tune2fs -m 1` trên `/data` | Xong: phần dự phòng đo được 5,0 GB, tức 1% |
| C. Bind-mount `targets/` sang `/` | Chưa làm, và nay **khuyên bỏ**: `targets/` 100 GB, `/` chỉ còn 95 GB |
| Lỗi đo nhầm ổ (p-4rx4bdlmka) | Đã land và release 2026-12-28: ngưỡng đĩa xét từng filesystem, thư mục build khai trong convention. Chưa thử trên hai ổ thật; row chưa đóng vì checkpoint đang kẹt |
| Ngăn rác `.cargo-*` tái diễn | Chưa làm |
| Đo thử tắt incremental (H) | Chưa làm |
| Dọn `/var/tmp` | `/var/tmp/r` còn 7 MB, `sff-clone` không còn; không rõ ai đã dọn |

Còn lớn trên `/`: release cargo-target 57 GB, `~/.cache/fgos-mkt-slice1` 27 GB, `~/.cache/claude-win-p9-target` 4,8 GB,
`~/fgos-build/disk-floor-per-filesystem` 40 GB (build tạm của phiên supervisor, `cargo clean` từ chối vì thiếu
`CACHEDIR.TAG`).

## Kết luận

`/data` thiếu chỗ thật. Nguyên nhân gồm ba phần:

1. Nhu cầu đều đặn do build Rust song song. Thư mục build cargo trên `/data` là 336 GB trên 436 GB đã dùng.
2. Rác không ai dọn. Bốn thư mục `.cargo-*` chiếm 75,8 GB, và cơ chế reap của fgOS không nhìn tới chúng.
3. Van an toàn đo nhầm ổ. Cả `cleanup.diskFreeFloorGb` và `supervisor.diskFreeFloorGb` đều đo filesystem của checkout chính, tức `/` (còn 144 GB), chứ không đo `/data` (còn 29,6 GB). Vì vậy việc trim khi sắp hết chỗ không chạy, và cổng chặn mở seat không chặn.

Khuyến nghị: dọn rác trước, sau đó bind-mount `forgent-worktrees/targets` sang ổ `/`, và mở một backlog row để sửa việc đo nhầm ổ. Không gộp hai ổ.

## 1. Hiện trạng

| Filesystem | Tổng | Đã dùng | Còn trống | Inode đã dùng |
|---|---|---|---|---|
| `/` (nvme0n1p2, ext4) | 490,0 GB | 321,3 GB | 143,7 GB | 5,13 triệu / 30,46 triệu (17%) |
| `/data` (nvme1n1p1, ext4) | 491,1 GB | 436,4 GB | 29,6 GB (lúc bắt đầu đo: 23,0 GB) | 4,66 triệu / 30,53 triệu (16%) |
| `/boot/efi` | 1,1 GB | 0,007 GB | 1,1 GB | không áp dụng |

Inode hiện không phải vấn đề. HDD 1 TB chưa mount và không cần cho phương án này.

`/data` còn giữ khoảng 25,0 GB dành riêng cho root (mức mặc định 5% của ext4).

### `/data` (`du -x`, chỉ tính một lần, không cộng đôi qua bind mount)

| Thư mục | GB |
|---|---|
| `fgos-worktrees` (= `~/projects/forgent-worktrees`) | 416,0 |
| `seat-cache` (= `.fgos/runtime/seat`) | 19,2 |
| `claude-worktrees` | 0,7 |

### `/` (các khoản lớn)

| Thư mục | GB |
|---|---|
| `forgent/.fgos/runtime/release/cargo-target` | 61,2 |
| `forgent/.fgos/assignments` (một run chiếm 16,7; `runRetentionDays` mặc định 14) | 38,2 |
| `forgent/target` (checkout chính) | 37,6 |
| `~/.cache` (trong đó `fgos-mkt-slice1` 28,4 và `claude-win-p9-target` 5,1) | 44,0 |
| `/var/tmp` (`/var/tmp/r` 23,1 và `sff-clone` 5,9) | 31,4 |
| `~/.codex-*` (ba thư mục) | 25,6 |
| `forgent/.git` | 8,7 |
| `/swap.img` | 8,6 |
| `/usr` | 7,1 |

Hook của repo chặn truy cập `forgent/target`, nên tôi chỉ biết tổng dung lượng của nó (lấy từ `du` ở thư mục cha). Tôi không biết bên trong và không biết lần dùng cuối.

## 2. `/data` chứa gì

| Nhóm | GB | Ghi trong 24 giờ qua (GB) | Ghi chú |
|---|---|---|---|
| `target/` nằm trong từng worktree (20 thư mục) | 126,1 | 68,1 | build lại được |
| `forgent-worktrees/targets/*` (11 thư mục) | 115,2 | 74,0 | 4 thư mục theo lane 80 GB, phần còn lại của các head khoảng 35 GB |
| `forgent-worktrees/.cargo-*` | 75,7 | 0 | rác, xem bảng dưới |
| `seat/cargo-target` | 19,2 | 12,0 | đang có process `claude` trỏ vào |
| `.fgos/runtime` trong 85 worktree (chủ yếu `git-addon`, mỗi cái 0,6–1,9 GB) | 54,5 | chưa đo | build lại được; reap của fgOS có xét tới |
| Source và phần còn lại | khoảng 45 (suy ra bằng phép trừ) | chưa đo | |

| Thư mục rác | GB | Không ghi từ |
|---|---|---|
| `.cargo-sp-run` | 43,8 | 42 giờ |
| `.cargo-sp-wake` | 20,4 | 45 giờ |
| `.cargo-unsure` | 8,1 | 16 ngày |
| `.cargo-target-shaper-workfree` | 3,5 | 40 ngày |

Không process nào có cwd hoặc `CARGO_TARGET_DIR` trỏ vào bốn thư mục này lúc đo. Tôi không xác định được session nào đã tạo ra chúng. Hàm `list` trong `packages/distribution/rust/src/targets.rs` chỉ xét `targets/*`, các thư mục có đuôi `-target`, và build bên trong worktree đã đăng ký. Tên `.cargo-*` không khớp loại nào, nên chúng sẽ nằm đó mãi.

**Tốc độ tăng.** Tôi chỉ có mtime, không có chuỗi số theo ngày, nên không tính được tăng ròng. Trên cả hai ổ (không kể `forgent/target`) có 439 GB output cargo. Trong đó 218 GB được ghi trong 24 giờ, 385 GB trong 3 ngày và 425 GB trong 7 ngày. Như vậy gần như toàn bộ là output mới, và chờ TTL 5 ngày không giải phóng được bao nhiêu.

**Thành phần.** `incremental/` chiếm 179 GB (41%), `deps/` chiếm 211 GB, `build/` 9 GB.

**Worktree.** Có 131 worktree đăng ký ngoài checkout chính: 52 đã merge và sạch, 28 đã merge nhưng bẩn, 35 chưa merge và sạch, 16 chưa merge và bẩn. Nhóm 52 chiếm 113,7 GB (trùng một phần với các dòng ở bảng trên). "Đã merge" ở đây chỉ nghĩa là HEAD nằm trong `main`, nên một worktree mới tạo, chưa có commit, cũng rơi vào đó. Đừng xoá hàng loạt theo con số này. Keeper đang ghi nhiều worktree với mã `worktree-delivery-unreachable` trong `.fgos/runtime/keeper/cleanup-kept.json`.

## 3. Vì sao thiếu

Đây vừa là rác tồn đọng vừa là nhu cầu đều đặn.

- Sau khi bỏ 75,8 GB rác, `/data` trống khoảng 105 GB. Riêng file trên `/data` có mtime trong 24 giờ qua đã khoảng 154 GB. Con số này không phải tăng ròng, nhưng cho thấy 105 GB không đủ rộng.
- Project đang đặt `supervisor.maxLeads: 1` và `fastLaneLeads: 0` (tạm hãm), trong khi mặc định là 4 lead. Khi mở lại, nhu cầu nhiều khả năng tăng.
- Việc đo nhầm ổ:
  - `below_disk_floor(main)` trong `apps/fgos/src/wiring/supervision.rs` gọi `disk_space(main)`. Bước trim chung chỉ chạy khi hàm này trả true.
  - `trim_land_target` trong `apps/fgos/src/wiring/worktree.rs` cũng dùng tổng và phần trống của `main` để tính budget.
  - `worker_start_hold` trong `packages/run-supervisor/rust/src/controller/launch.rs` đo `project_root`.
- Hệ quả: budget của seat (20 GiB) và head (15 GiB mỗi head) không được ép khi `/` còn trên 20 GiB. Bước reap các lane đã đóng và head nhàn rỗi vẫn chạy mỗi tick.
- `cleanup.ttlDays` của project là 5 (mặc định 7).

## 4. Các phương án

| Phương án | Chỗ thêm được | Tốc độ build và IO | Rủi ro | Đảo ngược | Làm khi agent đang chạy? |
|---|---|---|---|---|---|
| A. Dọn bốn thư mục `.cargo-*` | `/data` +75,8 GB | không đổi | thấp; lần build sau của chủ cũ phải build lại | không cần, chỉ là cache | được, sau khi kiểm không process nào dùng |
| B. `tune2fs -m 1` trên `/data` | `/data` +khoảng 20 GB | không đổi | thấp; còn ít phần dự phòng cho root trên ổ dữ liệu | `tune2fs -m 5` | được |
| C. Bind-mount `targets/` sang `/` | `/data` +tới 115 GB | hai ổ cùng loại, IO được chia ra; mỗi lane build lại một lần | trung bình thấp, xem dưới | umount và bỏ dòng fstab | không |
| D. Đưa `seat-cache` về `/` | `/data` +19 GB | tương tự C | phải gỡ một bind có sẵn | thêm lại dòng fstab | không |
| E. Đặt `CARGO_TARGET_DIR` hoặc `build.target-dir` sang `/` | tuỳ phạm vi | tương tự C | cao hơn C: fgOS tự đặt biến này cho head, verify, land và release; config không phủ hết | bỏ biến | một phần |
| F. Một target dir dùng chung | lớn về dung lượng | cargo khoá thư mục build, các agent phải xếp hàng | cao | dễ | không khuyến nghị |
| G. sccache | gần như không giảm dung lượng | có thể nhanh hơn khi cache trúng | thấp | tắt key | được |
| H. Tắt incremental cho build của agent | tới khoảng 41% output cargo | sửa nhỏ rồi build lại sẽ chậm hơn, chưa đo | trung bình | bỏ biến | được, áp cho build mới |
| I. Hạ `ttlDays` từ 5 xuống 2 | chưa chắc; output cũ hơn 3 ngày chỉ khoảng 54 GB | build lại thường hơn | thấp | đặt lại | được |
| J. Gộp hai ổ (LVM, btrfs, mergerfs) | gộp phần trống | RAID0 nhanh hơn; mergerfs qua FUSE chậm hơn | cao | rất tốn công | không |

**Ghi chú cho C.**

- Số inode của thiết bị: C không đụng `.git`, nên lỗi event store do đổi `st_dev:inode` không liên quan. fstab trỏ theo đường dẫn, còn `/data` mount theo UUID.
- fgOS yêu cầu `targets` là thư mục thật. Nếu là symlink, head sẽ không có thư mục build (`resolver.rs`, `head_cargo_target_resource`). Bind mount đạt yêu cầu này, symlink thì không.
- Rename và hardlink không đi qua được ranh giới mount. Cargo chỉ hardlink bên trong chính target dir. Tôi chưa soát toàn bộ fgOS xem có chỗ nào rename từ `targets/` ra ngoài hay không.
- Nếu mount thất bại (`nofail`), build sẽ ghi vào thư mục `targets` nằm trên `/data` như hiện nay, không mất dữ liệu.
- Mọi mount đang ở chế độ `shared`, nên mount con cũng hiện ra ở đường dẫn `/data/project-data/forgent/fgos-worktrees/targets`. Đừng nghĩ đó là "bản cũ nằm bên dưới" mà xoá, vì sẽ xoá đúng dữ liệu mới. Do đó phải làm trống thư mục trước khi mount.
- C không chuyển được 126 GB `target/` nằm trong từng worktree.

**Ghi chú cho G.** Máy chưa có sccache. Bản trong apt là 0.13.0, thấp hơn mức 0.21.0 mà `verify.compileCache` yêu cầu. Key này chỉ áp cho cargo do `fgos coding test run`, release check và land gate gọi. sccache cũng không cache được crate build ở chế độ incremental.

**Ghi chú cho J.** LVM hoặc btrfs cần format lại, và muốn gộp cả `/` thì gần như phải cài lại máy. RAID0 hỏng một ổ là mất hết. mergerfs không cho hardlink hay rename xuyên nhánh, không hợp với cargo.

**Debug symbols** đã ở mức `line-tables-only` trong `Cargo.toml`, nên còn ít dư địa.

## 5. Khuyến nghị và lệnh

Làm theo thứ tự A, B, C. Các lệnh dưới đây **chưa được chạy**.

### Bước A: dọn rác (làm ngay được)

Trước hết hỏi nhanh xem có ai còn cần `.cargo-sp-run` và `.cargo-sp-wake` không. Dùng `cargo clean`, không dùng `rm -rf`.

```sh
cd /home/vantt/projects/forgent
pgrep -af 'cargo-sp-run|cargo-sp-wake|cargo-unsure|cargo-target-shaper'   # phải không ra gì
cargo clean --target-dir /home/vantt/projects/forgent-worktrees/.cargo-sp-run
cargo clean --target-dir /home/vantt/projects/forgent-worktrees/.cargo-sp-wake
cargo clean --target-dir /home/vantt/projects/forgent-worktrees/.cargo-unsure
cargo clean --target-dir /home/vantt/projects/forgent-worktrees/.cargo-target-shaper-workfree
df -h /data
```

`pgrep` chỉ thấy dòng lệnh, không thấy biến môi trường. Nếu có session mới bắt đầu sau lúc đo, hãy hỏi trước.

Kiểm: `Avail` của `/data` tăng khoảng 75 GB. Không cần rollback.

### Bước B: lấy lại phần dự phòng cho root

```sh
sudo tune2fs -m 1 /dev/disk/by-uuid/ad053cf2-4eb3-4256-ae08-39be49a32379
df -h /data
```

Kiểm: thêm khoảng 20 GB. Rollback: chạy lại với `-m 5`.

### Bước C: chuyển `targets/` sang ổ `/`

**C1. Chọn lúc yên.** Không còn head session, worker hay land nào đang chạy. Lệnh sau phải không ra gì:

```sh
pgrep -ax 'cargo|rustc'
```

**C2. Tạo chỗ trên `/`.** `/` còn 144 GB, chứa thêm 115 GB thì sát quá, vì land target có budget 60 GiB (hiện chưa có) và floor là 20 GiB. Dọn khoảng 71 GB cache trước:

```sh
cd /home/vantt/projects/forgent
cargo clean
cargo clean --target-dir /home/vantt/.cache/fgos-mkt-slice1
cargo clean --target-dir /home/vantt/.cache/claude-win-p9-target
df -h /
```

`cargo clean` trần xoá build của checkout chính (37,6 GB). Plain `fgos` chạy từ release đã activate, nên theo AGENTS.md không phụ thuộc thư mục này. Tôi vẫn khuyên kiểm trước xem có process nào chạy binary từ đó không. Kỳ vọng `/` còn khoảng 215 GB.

**C3. Làm trống `targets/`.** Liệt kê trước, rồi clean từng thư mục con:

```sh
ls /home/vantt/projects/forgent-worktrees/targets
for d in /home/vantt/projects/forgent-worktrees/targets/*; do cargo clean --target-dir "$d"; done
ls -A /home/vantt/projects/forgent-worktrees/targets
```

Lệnh cuối nên không ra gì. `cargo clean` từ chối thư mục không có `CACHEDIR.TAG`. Nếu còn sót, xem nội dung rồi mới quyết, đừng mount đè lên dữ liệu chưa xem.

**C4. Mount.**

```sh
sudo cp -a /etc/fstab /etc/fstab.bak-two-ssd
mkdir -p /home/vantt/fgos-build/forgent-targets /home/vantt/projects/forgent-worktrees/targets
printf '%s\n' '/home/vantt/fgos-build/forgent-targets /home/vantt/projects/forgent-worktrees/targets none bind,nofail,x-systemd.requires-mounts-for=/home/vantt/projects/forgent-worktrees 0 0' | sudo tee -a /etc/fstab
sudo findmnt --verify
sudo systemctl daemon-reload
sudo mount /home/vantt/projects/forgent-worktrees/targets
```

**C5. Kiểm.**

```sh
findmnt /home/vantt/projects/forgent-worktrees/targets
df -h /home/vantt/projects/forgent-worktrees/targets /home/vantt/projects/forgent-worktrees
```

Dòng đầu của `df` phải là `/dev/nvme0n1p2`, dòng sau là `/dev/nvme1n1p1`. Sau đó mở lại một head, chạy một build, và xác nhận file xuất hiện trong `/home/vantt/fgos-build/forgent-targets`. Sau lần reboot kế tiếp, chạy lại `findmnt`. Thêm một dòng vào `/data/README.txt` ghi rằng `targets` nằm trên `/`.

**Rollback** (khi không còn build nào):

```sh
sudo umount /home/vantt/projects/forgent-worktrees/targets
sudo cp -a /etc/fstab.bak-two-ssd /etc/fstab
sudo systemctl daemon-reload
```

Nếu fstab đã được sửa thêm sau bước C4, chỉ xoá dòng đã thêm thay vì chép đè bản sao lưu. Nội dung còn lại trong `/home/vantt/fgos-build/forgent-targets` là cache.

### Kết quả dự kiến

| | Trước | Ngay sau A, B, C |
|---|---|---|
| `/data` trống | khoảng 30 GB | khoảng 240 GB |
| `/` trống | 144 GB | khoảng 215 GB, giảm dần khi head build lại vào `targets/` |

Nếu `targets/` đầy lại như cũ (115 GB), `/` còn khoảng 100 GB. Land target và release target có thể ăn thêm tới khoảng 67 GB, nên vẫn trên floor 20 GiB nhưng không rộng.

### Việc nên làm tiếp

1. **Backlog row cho lỗi đo nhầm ổ.** Floor phải đo filesystem của từng thư mục build và của thư mục worktrees, không chỉ của checkout chính. Chia layout bằng C không sửa được lỗi này. Cho đến khi sửa, `/data` đầy vẫn không kích hoạt trim, nên thỉnh thoảng phải xem `df -h /data`.
2. **Ngăn rác `.cargo-*` tái diễn.** Cho reap nhận diện các thư mục này, hoặc cấm agent tự đặt `CARGO_TARGET_DIR` cạnh worktree.
3. **Đo thử H.** Chạy một lane với `CARGO_INCREMENTAL=0`, so dung lượng và thời gian build lại, rồi mới quyết.
4. **Cân nhắc dọn `/var/tmp` (31 GB).** Phần lớn không phải cargo target và có thể đang được dùng (`sff-clone` vừa được ghi), nên tôi không đưa lệnh.

## Câu hỏi còn mở

1. `.cargo-sp-run` và `.cargo-sp-wake` do ai tạo, còn cần không?
2. `forgent/target` và hai cache trong `~/.cache` có ai còn dùng không?
3. Có chấp nhận hạ phần dự phòng của `/data` xuống 1% không?
