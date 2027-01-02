# Đối chiếu 20 tiêu chí nghiệm thu với bằng chứng (2027-01-01, fg-server2)

## Kết luận

- **Plan chưa `done` được.** 0/16 tiêu chí `[core]` chứng minh bằng merge (1–8, 10–16) đạt trên `main`. Tiêu chí 19 đạt
  phần thời gian, còn thiếu phép đo "không thêm test đỏ". 9, 18, 20 chưa đạt. 17 `[debt-ok]` chưa đạt.
- **Code phase 1–6 không ở trên `main`.** Nó nằm ở nhánh plan (`c72aeb613a`, đã có trên origin, 54 commit trước
  `main`). Phase 7, 8 chỉ có trên máy này (`.../p07` `d820ccd209`, `.../p08` `7b194d9929`, không có trên origin).
  `git merge-base --is-ancestor 5a168015c5 main` trả 1; `main` không có `domains/coding/rust/src/test/adapter*`.
- Thứ duy nhất của plan đã land là phương án A (chạy test Rust song song): `381b7a0dd9`, `0426a768fe`. Các land
  30–31/12 khác (`ea91c10f78`, `checks.recordPaths`, `rel-*`) là việc khác.
- Cột `done` của phase 1, 3–6 trong `plan.md` trên `main` nghĩa là "đã vào nhánh plan", chưa phải "đã giao"
  (D-ADR0086 đòi thay đổi ở trên `main`). Bản `plan.md` của nhánh plan có thêm mục "Delivered 2026-12-31: option A"
  và trạng thái phase khác; `main` không có mục đó và không có thư mục `reports/`.

## Đã chạy gì

| Nơi | Lệnh | Kết quả |
|---|---|---|
| `main` `5ad6fb5a8a` | `cargo test -p fgos-coding` | xanh: 106 + 191 test |
| `main` | `cargo test -p fgos-session-host --test all -- release::` | xanh: 45 test |
| `p08` `7b194d9929` | `cargo test -p fgos-coding` | xanh: 136 + 288 test |

Số test theo tiền tố của plan (`fn <tiền tố>` trên `main` / nhánh plan / `p08`): `select_inputs_` 0/2/7,
`rust_adapter_` 0/4/4, `both_answers_` 0/0/1, `outcomes_` 0/3/16, `core_is_language_neutral` 0/1/1,
`records_inputs_` 0/7/9, `runtime_reads_` 0/6/6; `result_store_` chỉ `p08` 31, `two_branches_` chỉ `p08` 1.
`evidence_names_`, `would_skip_`, `moments_by_name_`, `release_mix_`, `compare_at_base_`, `sample_projects_`,
`parallel_setting_`, `compile_cache_per_check_`: không ở đâu. (`limits_` khớp 4 hàm của crate khác, không liên quan.)
Mọi test `p08` có tên trên đều xanh. Bản sửa cuối của `p08` chưa được review lại.

## Từng tiêu chí

| # | Mức | Kết luận | Bằng chứng trên `main` | Còn thiếu, cỡ |
|---|---|---|---|---|
| 1 | core | chưa đạt | Không có `select_inputs_`. Chọn Rust chỉ theo đường dẫn và đồ thị crate (`test/cargo.rs` `rust_reach`); dòng `p-cgys5qk6a2` còn `proposed` | Lớn: code đã viết ở `p08` (7 test xanh), chưa land |
| 2 | core | chưa đạt | `test/cargo.rs:16-21`: `Cargo.lock` luôn kéo cả workspace | `rust_adapter_` ở nhánh plan. Không tách nhỏ được an toàn: xem "Vì sao không sửa gì" |
| 3 | core | chưa đạt | Không có `both_answers_`; metrics không ghi lý do cho từng test của cả hai câu hỏi | Lớn: phase 8 (`p08`) |
| 4 | core | chưa đạt | Có một phần: `test/junit.rs` đọc ran/failed/passed; `a_junit_run_cut_short_stays_red_and_is_not_rerun`, `a_junit_rerun_clears_a_red_only_for_names_it_ran_and_passed` xanh. Không có 5 loại kết quả, không phát hiện test thiếu hay tên trùng, Node không đọc JUnit | Lớn: phase 5, 7 |
| 5 | core | chưa đạt | Không có `evidence_names_` ở bất kỳ nhánh nào | Vừa, nhưng cần phase 7 và 10 |
| 6 | core | chưa đạt | Không có `test/store.rs` | Code ở `p08`, `result_store_` 31 test xanh. Chưa land |
| 7 | core | chưa đạt | Như trên | `two_branches_` xanh ở `p08`. Chưa land |
| 8 | core | chưa đạt | `coding test report --json` không có trường would-skip | `p08` ghi `wouldSkip` nhưng không có test `would_skip_` |
| 9 | core, live (supervisor) | chưa đạt | `fgos coding test report --json` chỉ trả `runs, fullShare, fullReasons, wallMedian, wallP90, selectedShareMedian, deferredTotal`; không có 4 số của tiêu chí. 8 dòng metrics có `wouldSkip` là do code `p08` chạy thử 30/12, `units: 0` | Thiếu code, không phải thiếu phép đo |
| 10 | core | chưa đạt | Có `verify.moments.land` và moment do project đặt tên (`checks.rs`); không có 4 moment D15, `test/depmap.rs` và `failing_tests` (`release.rs:1048`) vẫn còn; không có `release_mix_` | Lớn: phase 10 chưa viết |
| 11 | core | chưa đạt | Một phần: `a_red_check_is_introduced_inherited_environment_or_incomplete_…` (release) và `a_red_with_a_part_that_names_no_test_is_never_the_trunks_red` (coding) xanh. Không có `compare_at_base_`; chưa dùng kết quả đã lưu, chưa giới hạn theo ngôn ngữ đỏ | Lớn: phase 10 |
| 12 | core | chưa đạt | Không có `sample_projects_`, `limits_`, trần test toàn máy | Lớn: phase 9, 12 chưa viết |
| 13 | core | chưa đạt | Không có `core_is_language_neutral` | Lớn: phase 2 và 10 |
| 14 | core | chưa đạt | Chỉ `scripts/nightly-full-suite.mjs:75` chạy `--record`; lượt thường không ghi, `refresh` còn đó | Lớn: phase 7, 8 |
| 15 | core | chưa đạt | Một phần: `--test-threads=24` trong `verify.tests.rust.run`; test có hạn giờ đã xử lý (`.config/nextest.toml`, `67c747fa6c`). Không có khoá `parallel` cho mọi adapter, Node tự tính; không có `parallel_setting_`, không có `reports/parallel-census.md` | Vừa đến lớn: phase 9 và 11 |
| 16 | core | chưa đạt | Chỉ có công tắc cả máy `verify.compileCache` (`the_compile_cache_needs_sccache_0_21_…`), không theo từng check | Vừa: phase 9 |
| 17 | debt-ok | chưa đạt | Không có theo dõi lúc chạy | Code `trace.rs` ở nhánh plan. Đo cho thấy đắt (+57%) và 112/233 binary vẫn không có danh sách; hợp lý để ghi nợ |
| 18 | core, live (supervisor) | chưa đạt | `.fgos/config.yaml`: `unitVerify: fgos coding test run`, `release.checks` là lệnh rời | Phụ thuộc phase 10 |
| 19 | core, live (supervisor) | cần đo | Đã bật: `config.yaml` `verify.tests.rust.run` = nextest 24, `results: junit`. Đo 31/12 cùng cây: 1.655 s `cargo test`, 492/494 s nextest 24 (−70%, vượt ngưỡng 30%); bộ Rust đầy đủ 2.583 s so 837 s. Nguồn: nhánh plan, `reports/speed-investigation/result.md` và mục "Delivered" của `plan.md` | Xem dưới |
| 20 | core, live (supervisor) | chưa đạt | `sccache` chưa cài (`which sccache` rỗng); 836 dòng metrics đều `cargoCompileCache: null` | Cần người có shell cài, rồi đo |

### Tiêu chí 19: phần "không thêm test đỏ"

Báo cáo đo 31/12 thấy 1–2 test đỏ chỉ khi chạy song song, đã sửa sau đó. Từ 31/12 13:00, metrics vẫn ghi đỏ lặp lại
(`max_discoveries…` 7 lần, `doc_check::a_projects…` 5, `head_relay::…` 5, `three_machines…` 4, `eight_processes…` 2), phần
có chạy lại thì xanh (flaky), phần không. Không kết luận được từ bản ghi: các lượt trước nextest ghi tên target chứ
không ghi tên test, và các lượt đến từ nhiều nhánh đang sửa dở. Cần một phép đo trên cùng một cây, máy yên.

## Phép đo chờ máy yên (chưa chạy)

Tiêu chí 19, khoảng 2–3 giờ (một lượt `cargo test` 28–43 phút, một lượt nextest 8–14 phút, ba cặp):

```bash
fgos worktree create /home/vantt/projects/forgent-worktrees/measure-19 --branch measure-19/run --base main
cd /home/vantt/projects/forgent-worktrees/measure-19
export CARGO_TARGET_DIR=/home/vantt/.cache/measure-19-target
cargo test --workspace --no-run
for i in 1 2 3; do
  /usr/bin/time -v cargo test --workspace --no-fail-fast > "$CARGO_TARGET_DIR/cargo-test-$i.log" 2>&1
  /usr/bin/time -v cargo nextest run --workspace --no-fail-fast --test-threads=24 > "$CARGO_TARGET_DIR/nextest-$i.log" 2>&1
done
```

Đạt khi: thời gian test giảm ≥30% và không test nào đỏ dưới nextest mà xanh ở cả ba lượt `cargo test`. Phép đo này
cũng đủ cho "Done when" của `p-4kherrsc7g` (ba lượt mỗi bên, thời gian, CPU, bộ nhớ đỉnh, test đỏ).

Tiêu chí 20, khoảng 15–20 phút, sau khi một người cài `sccache` ≥ 0.21 (`cargo install sccache --locked`); mỗi lượt một
thư mục build mới, cần vài chục GiB trống:

```bash
cd /home/vantt/projects/forgent-worktrees/measure-19
/usr/bin/time -v env CARGO_TARGET_DIR=/home/vantt/.cache/m20-plain cargo build --workspace --all-targets
/usr/bin/time -v env RUSTC_WRAPPER=sccache CARGO_TARGET_DIR=/home/vantt/.cache/m20-cold cargo build --workspace --all-targets
/usr/bin/time -v env RUSTC_WRAPPER=sccache CARGO_TARGET_DIR=/home/vantt/.cache/m20-warm cargo build --workspace --all-targets
```

## Vì sao không sửa gì

Không khoảng trống `[core]` nào đóng được trong khoảng một giờ. Ứng viên gần nhất là tiêu chí 2 (`lock.rs` trên nhánh
plan, khoảng 110 dòng cộng chỗ gọi). Nó **thu hẹp** tập test được chạy, và trên nhánh plan đi kèm "crate có nhúng hoặc
đọc file đổi thì tính là đổi" (`built_from`, tiêu chí 1). Port riêng phần thu hẹp lên `main` thì một crate đọc
`Cargo.lock` lúc build có thể bị bỏ sót. Đây là thay đổi rủi ro cao, cần review và red team, không phải sửa vặt.

## Cỡ phần còn lại

| Phần | Trạng thái | Cỡ (diff so với merge-base, không tính `plans/`) |
|---|---|---|
| Phase 1–6 | viết xong, ở nhánh plan | 59 file, +9.585/−1.834; xung đột với `main` ở `junit.rs`, `run.rs`, `test_run.rs`, `run-tests.mjs`, `git-one-door-declarations.v1.json` |
| Phase 7 | viết xong, `p07` | tổng đến đây 64 file, +13.660/−1.848 |
| Phase 8 | viết xong, `p08`, chưa review lại; đã đo là chậm hơn bản đang chạy | tổng 75 file, +16.779/−3.737; cùng 5 file xung đột |
| Phase 9, 10, 12 | chưa viết | plan không ước lượng riêng |
| Phase 11 | một phần đã land theo phương án A | còn: census, ba vòng xanh ở 8, `parallel-census.md` |

## Phase nào đủ bằng chứng

- **Không phase code nào (1, 2, 4–10, 12) đủ bằng chứng `done` trên `main`.**
- Phase 3 (đo tracing): phép đo đã làm, kết quả ở nhánh plan `reports/tracing/`; đủ là `done` khi thư mục đó lên `main`.
- Phase 11: giữ `parked`. Phần sửa test đã land (`67c747fa6c`), phần chứng minh theo phase chưa có.

## Câu hỏi cho owner (chưa gửi vào kho câu hỏi)

**Chuyện gì đang xảy ra:** plan còn mở, 16 tiêu chí `[core]` merge-provable đều chưa đạt trên `main`.

**Nguyên nhân:** 31/12 bạn chọn A (chạy song song), dừng phase 7–8, hoãn 9–10, nhưng tiêu chí nghiệm thu chưa được thu
hẹp. Thu hẹp `[core]` cần bạn đồng ý.

**Lựa chọn:**

- **A (khuyến nghị):** thu hẹp plan về đúng phương án A: giữ tiêu chí 19 (và phần "test có hạn giờ đã xử lý" của 15);
  chuyển phần còn lại thành dòng backlog, ghi rõ code sẵn có ở các nhánh; chạy phép đo 19; đưa `reports/` từ nhánh plan
  lên `main`; close. Giá: một phép đo 2–3 giờ cộng việc giấy tờ; các lỗi "xanh giả" mà phase 4–7 sửa vẫn còn trên
  `main` cho tới khi dòng backlog được làm; `p-cgys5qk6a2` (bỏ sót test) là dòng nên làm trước.
- B: làm tiếp đủ 20 tiêu chí. Giá: gộp và giải xung đột khoảng 17.000 dòng, viết phase 9, 10, 12; phase 8 như hiện tại
  làm verify chậm hơn.
- C: để nguyên `parked`. Giá: nhánh `p07`/`p08` chỉ có trên một máy, càng để càng lệch `main`.

**Mặc định khi chưa trả lời:** C, không đổi gì. **Phạm vi:** chỉ plan này; không land, release hay đổi cấu hình.

Nếu chọn A, follow-up của tiêu chí live (19, và 20 nếu giữ) ghi thành một dòng riêng có `--not-before` 24 giờ sau khi
release mang plan được kích hoạt và `--waiting-on owner:supervisor`. Chưa mở dòng nào vì plan chưa close.
