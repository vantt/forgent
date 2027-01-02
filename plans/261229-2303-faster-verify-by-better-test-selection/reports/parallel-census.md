# Test chạy song song: đo ngày 2027-01-01 (fg-server2, 24 nhân)

Bộ đo: `census/run.mjs` (biên dịch một lần, chạy bằng nextest, bỏ biến `HERDR*`, `CLAUDE*`, `FGOS*`, `TMUX*` của
agent). Mỗi lượt là một dòng trong `census/results.jsonl`. Một lượt là cả bộ Rust (7.888 test, 233 binary, 31 bỏ qua);
lượt dài nhất 23 phút nên không cần chia phần. Doctest không chạy dưới nextest. Máy luôn có việc khác chạy cùng.

## Kết quả

| Lượt | Số test một lúc | Giây | Tải 1 phút (đầu → cuối) | Test đỏ |
|---|---|---|---|---|
| trước sửa, lượt 1 | 8 | 1398 | 40.6 → 21.7 | 0 |
| trước sửa, lượt 2 | 8 | 1251 | 21.7 → 28.6 | 0 |
| trước sửa, lượt 3 | 8 | 1035 | 28.6 → 52.1 | 0 |
| trước sửa, lượt 1 | 16 | 640 | 43.5 → 40.4 | 1 |
| trước sửa (số đang cấu hình), lượt 1 | 24 | 467 | 10 → 30.5 | 1 |
| trước sửa, lượt 1 | 48 | 571 | 23.7 → 44.7 | 0 |
| sau sửa, lượt 1 | 8 | 670 | 29.9 → 8.4 | 0 |
| sau sửa, lượt 2 | 8 | 771 | 8.4 → 22.9 | 0 |
| sau sửa, lượt 3 | 8 | 648 | 22.9 → 19.1 | 0 |

## Test không xanh ở mọi lần

| Test | Gặp ở | Nguyên nhân | Xử lý |
|---|---|---|---|
| `fgos-run-supervisor supervise_terminal_fake_herdr::a_fifo_named_like_a_result_does_not_stop_the_orphaned_gate_from_enforcing_the_hard_ceiling` | lượt 24; và bản ghi verify sáng 01-01 (đỏ rồi xanh khi chạy lại) | Hạn cứng trong dữ liệu dựng: trần 5,5 s tính cả lúc gõ đề bài vào pane. Máy bận thì trần nổ trước, không còn gì được gõ | Đã sửa (`0e0ebb2d44`): trần 20 s. Điều test khẳng định và mọi hạn chờ giữ nguyên. Sau sửa: 13 test `fake_herdr` chạy 5 vòng ở 48, xanh hết |
| `fgos-store-sqlite eight_writers::eight_processes_write_without_losing_an_event_or_waiting_a_second` | lượt 16: một lần ghi mất 1.270 ms (p99 252 ms) | Hạn 1 s chính là điều sản phẩm cam kết. Test đã chạy một mình trong lượt (nhóm một của nextest), nhưng không loại được việc khác trên máy. Suy đoán: một lần ghi đĩa bị nghẽn, các lần sau xếp hàng chờ (chờ hàng dài nhất 1.246 ms) | Không nới hạn, không sửa. Ở 8 xanh cả 6 lượt |

## Bản ghi verify thấy đỏ nhưng không tái hiện được

Từ `.fgos/runtime/test-affected-runs.jsonl` (31-12 08:00 đến 01-01 06:31, nhiều nhánh đang sửa dở, không lưu thông báo
lỗi). 6 lượt ở 16, cộng các lượt cả bộ ở trên, đều xanh; không có thông báo lỗi nên không sửa đoán:

- `max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest`
- `three_machines_hold_the_same_events_in_one_order_through_the_middle_one`
- `doc_check::a_projects_command_that_crashes_…` (nghi: khẳng định `< 4 s` quanh lệnh có trần 1 s)
- `under_a_hold_the_keeper_still_lets_a_claim_held_only_at_origin_go_on`
- `head_relay::the_keeper_records_…`, `fast_lane_under_a_hold_…`
- `test_run::a_nested_heavy_run_under_a_held_or_disabled_queue_takes_no_lock` (nghi: chờ con 10 s)
- `wal_backed::a_thousand_finished_refs_chains_…`
- `wake_with_no_live_supervisor_…`, `a_land_and_an_answered_question_…`, `a_wake_stops_an_idle_…`,
  `a_keeper_run_defaults_a_due_question_once`, `git_recover_reaps_…`

Vòng lặp chọn theo tên khớp 13 test; chúng xanh cả 6 vòng, nhưng 6 vòng đó chạy khi máy đã bớt bận (tải 24 → 7).

## Hạn giờ cứng trong test

53 file test có khẳng định `elapsed() <`. Các hạn từ 2 s trở xuống nằm ở: `activation_lock_multiprocess`,
`install_lock_multiprocess`, `handle_file` (50 ms); `store_lock_multiprocess` (200 ms); `directory` (identity),
`repository_config`, `publication`, `head_request`, `supervised` (khoảng 1 s); `internal_lock_routes`, `clef_wire`,
`message-bus program` (2 s); và vài file chỉ chạy trên Windows (không đo ở đây). Không cái nào đỏ trong lượt đo nào,
kể cả ở 48, nên giữ nguyên. Hai test đo tốc độ trả lời đã chạy một mình từ trước (`.config/nextest.toml`:
`message_bus_notice::a_land_and_…`, `eight_writers`). Không thêm nhóm mới.

## Test để lại tiến trình (nextest ghi LEAK, không phải đỏ)

9–11 test mỗi lượt, đều ở `fgos-mailbox` (`ancestry`, `head_finder`, `nudge`, `verbs`) và `fgos-identity`
(`directory`, `session`). Chưa xem.

## Giới hạn

- Chỉ đo Linux, chỉ bộ Rust. Bộ Node vốn đã chạy song song (23) và không thuộc lượt đo này.
- Tải do việc khác thay đổi giữa các lượt, nên số giây giữa các lượt không so sánh trực tiếp được.
