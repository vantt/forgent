# Bản đồ: sự kiện giám sát → ai xử lý hôm nay → đích

Đo ngày 2026-12-26 trên fg-server2, chỉ đọc. Đích của owner: keeper (code) làm mọi việc tất định, watcher ghi sự kiện, supervisor LLM chỉ được gọi khi không có công cụ hoặc công cụ hỏng.
Mọi sự kiện mang cùng 6 trường `id, kind, subject, ts, reason, next_command` (`packages/supervision/rust/src/queue.rs`). Riêng `question-answered` thêm `successor` (`supervisor.rs:247`).
Keeper chọn hành động theo `watcher.actions` / `defaultAction`; mặc định là `wake-supervisor` (`keep.rs:411`).

## 1. Sự kiện → hôm nay → đích → còn thiếu

Cột "đúng/sai" là phán quyết wake của chính supervisor trong 3 ngày (đúng = supervisor phải làm gì đó). "Đ" là file trong `core/watcher/definitions/`.

| Sự kiện (nơi phát) | Đúng/sai | Hôm nay | Đích | Còn thiếu |
|---|---|---|---|---|
| session-no-result (Đ) | 9/105 | gọi LLM | keeper đóng nếu đã có lần chạy sau đạt hoặc plan đã xong | dữ kiện "run này đã được thay thế" trong sự kiện |
| coordination-help (`queue.rs:31`; từ chối của shaper `head_request.rs:1733`; finding review `keep.rs:760`) | 107/108 | gọi LLM | từ chối có mã đã biết → công cụ; còn lại LLM | trường `code` có cấu trúc, hiện chỉ là chuỗi 300 ký tự |
| lane-freed (Đ) | 0/64 | code đóng khi wake không có việc phán đoán (`wake.rs` `decide`); supervisor đang sống vẫn phải tự đóng | keeper luôn đóng | đóng ở keeper, không chờ wake |
| discussion-settled (Đ) | 4/55 | gọi LLM; doctrine chỉ bảo "handled" (planner do keeper mở) | keeper đóng | một nhánh trong `moot.rs` |
| needs-judgement (`keeper.rs:343`, `wake.rs:678`, `supervision.rs:3053`) | 64/50 | gọi LLM | giữ LLM; lọc lỗi tend thoáng qua | thử lại trước khi phát |
| coach-due (Đ) | 6/47 | gọi LLM; code đóng khi coach đang sống (`moot.rs`) | keeper tự `session start coach` | hành động `start-coach` |
| question-answered / -defaulted (`core/questions/definitions/`) | 9/40, 1/7 | gọi LLM làm 4 bước stop/start | keeper làm 4 bước | hành động `resume-asker`; `successor` và trạng thái busy/idle đã có |
| plan-drafted (Đ) | 0/31 | gọi LLM; doctrine không giao việc gì | đóng (`none` rồi handled) | đặt action không đủ, phải đóng sự kiện |
| lead-ended (Đ) | 1/27 | gọi LLM đọc phase, ghi chú | keeper đóng nếu plan xong hoặc phase đã đủ; khác thì restart | quy tắc restart lead |
| main-notes-outrun-code (Đ) | 0/17 | gọi LLM; không có hướng dẫn | digest hằng ngày | thêm vào `CLEANUP_REPORT_KINDS` hoặc notify |
| plan-ready-waiting, plan-became-ready (Đ) | 4/12, 0/9 | became-ready đóng trong code; ready-waiting gọi LLM | admission trong code (đã có), chỉ gọi khi bị giữ cần phán đoán | ready-waiting vào cùng tập đóng |
| plan-done (Đ) | 9/9 | gọi LLM: dòng board, row follow-up, dừng lead bận | keeper làm facts; dòng board là chữ | template dòng board từ closing report |
| supervisor-stuck / -wake-failed (Đ) | 4/6 | stuck: code dừng head rỗi; action chuẩn `notify` | giữ | `notifyTo` mặc định null (`core/config-standard/watcher.yaml`) |
| plan-no-progress (`core/attention/definitions/`) | 1/6 | gọi LLM stop+start lead | keeper stop+start khi lead idle đã chứng minh | dùng `lead_pane_activity` sẵn có |
| lead-turn-ended (`supervision.rs:2681`), session-idle (Đ) | 1/3, – | gọi LLM gõ một câu cố định; idle lần nữa thì stop+start | keeper gõ câu đó, đếm lần, rồi stop+start | theo mẫu `nudge_idle_heads` (`supervision.rs:2846`) |
| head-gone (`core/attention/`), session-gone (Đ) | 0/3, 0/3 | gọi LLM restart | keeper restart lead của plan running | quy tắc restart |
| park-lifted (`park.rs:72`) | – | code mail lead sống (`rule_park_lifted`); không có lead thì LLM | keeper set phase `ready` khi lifter là câu hỏi đã trả lời hoặc plan done | đọc "trả lời nói vẫn park" là phán đoán |
| owner-notice, pull-jump (`pull_notice.rs:14,16`) | – | pull-jump đóng trong code; notice gọi LLM hỏi owner | keeper `questions ask` theo mẫu | mẫu 5 phần cho 4 loại notice |
| due (`scheduler.rs:310`) | 2/0 | hạn câu hỏi và `not-before` có owner: code; còn lại LLM | giữ | – |
| claim-holder-stale (`watcher.rs:249`) | (7 ngày: 0/45) | code take over; vẫn nằm trong queue nếu lỗi | giữ | – |
| pinned-host-silent, holder-presence-unknown, head-socket-dead, user-manager-gone (`watcher.rs:260,274,716,731`) | – | gọi LLM | notify owner | chưa có công cụ sửa |
| worktree-delivered, branch-merged (`watcher.rs` ~747) | 0/4, 0/6 | code dọn (`keep.rs` `clean_up`) | giữ | **`supervisor queue` vẫn liệt kê, `done` bắt xử lý** |
| worktree-abandoned, branch-unmerged, branch-remote, timer-leftover | 0/3 (7 ngày: 0/97) | digest, không wake | ẩn khỏi queue của supervisor | lọc theo `is_cleanup_kind` trong `supervisor.rs` `queue`/`done` |
| review-due (Đ), review-unbindable, claim-taken-over (`keep.rs`) | – | code mở review; hai loại sau gọi LLM | hai loại sau: notify | cấu hình action |
| standing-order-exhausted (`standing_order_source.rs:57`) | – | gọi LLM, doctrine bảo không làm gì | đóng | – |

## 2. Keeper đã tự làm được

- Theo sự kiện (`keep.rs:run`): take over claim cũ; xoá worktree/branch đã giao; mail follow-up `not-before`; mở và chốt review độc lập; notify; dừng supervisor kẹt; wake; admission cho head đang chờ ghế; digest.
- Admission và start theo lịch: start lead cho plan running, planner theo standing order và discussion settled, discovery (`keeper.rs:decide`, `KeeperPlayers`).
- Tending mỗi lần chạy (`supervision.rs:6503`): cho head rỗi ngủ; xoay head sang release mới; làm mới login; nudge mail chưa đọc; phát lead-turn-ended; đánh thức sau park; đóng ticket có runner chết; áp default câu hỏi quá hạn.
- Đĩa (`supervision.rs:3092`): catch-up main, đóng case, build git addon, giải phóng land chain, dọn check checkout, journal, reap build target, trim cache khi dưới sàn đĩa.
- Đóng sự kiện vô nghĩa (`moot.rs`): câu hỏi đã ack, coach-due khi coach sống.

## 3. Doctrine supervisor (`core/skills/fgos-supervisor/**`) bắt làm tay

| Việc | Loại |
|---|---|
| `backlog checkpoint` cuối wake; huỷ câu hỏi của plan đã done | tất định ngay |
| 4 bước question-answered; start/stop coach; start planner cho plan draft | tất định ngay |
| Restart lead `leadLive:false`; stop+start lead idle; gõ câu kiểm tra | tất định ngay (activity đã đo được) |
| Kiểm tra mọi plan running mỗi wake | tất định ngay (trùng lead-turn-ended) |
| `release run`, đọc kết quả | tất định khi có **job release + trí nhớ "tip này đã đỏ"** |
| Ghi verdict wake-judged | tất định khi có **kết quả xử lý do công cụ ghi** |
| Set phase parked về ready | tất định khi lifter không phải câu trả lời "vẫn park" |
| Nhận/bỏ cạnh backlog `--proposed`; sweep nghĩa | cần phán đoán |
| Widen footprint; help về thiết kế; admission hoà/va chạm; hỏi owner; row lỗi lặp; dòng board | cần phán đoán |

## 4. Khối lượng thật

- Không đếm được số sự kiện **phát ra** theo loại trong 7 ngày: không có verb đọc lịch sử, và hook chặn truy cập `.git` (nơi chứa event store).
- Số supervisor **đã phán** 7 ngày (chỉ máy này): 1565; đúng 330 (21%), sai 1216 (78%), chưa phán 19.
- Lệnh wake 7 ngày: khoảng 3750, trong đó nothing-admissible 1869, already-live 1378, started 257 (+27 starting). 3 ngày: started 97.
- Queue lúc đo: 14 session-no-result, 7 coordination-help.
- Transcript head supervisor hôm nay (06:32–07:27): 18 lần `supervisor queue`, 16 `request result`, 13 `session read`, 3 `release run`.

## 5. Release

**Vì sao chưa do keeper chạy.** `release run` chỉ phục vụ qua socket của head, ticket thuộc run supervisor của head (`head_request.rs:4859`, `head_role_name`). Vì thế `supervisor done` bị từ chối khi release đang chạy (`supervision.rs:8223`): đóng wake sẽ làm run `runner-gone`. Hôm nay supervisor mở hơn 50 phút vì vậy (một lần 36 phút kết thúc rolled-back lúc 07:15, rồi chạy lại).
Logic release đã tất định (`session-host/rust/src/release.rs:664`: nothing-new, land-in-progress, checks, apply, probe, rollback).

**Để supervisor đóng được và chỉ được gọi khi hỏng:**
1. Thêm job `release` vào scheduler (tiến trình riêng, có khoá riêng sẵn). Không nhét vào `keeper run` vì sẽ giữ khoá keeper 30–60 phút.
2. released / nothing-new: im lặng. land-in-progress, release-in-progress, lock-unreadable: thử lại nhịp sau.
3. checks-failed, rolled-back, rollback-failed, recipe-invalid: phát sự kiện mang ticket id và mã (dùng lại `raise_tending_failure`, `supervision.rs:3047`).
4. Nhớ tip đã hỏng trong `release/state.json` để không chạy lại cùng commit. Hiện chỉ có commit đã release và bước đang chạy.
5. Xoá mục Release trong doctrine và `refuse_done_while_release_runs`.

**Land đồng thời làm rollback (p-p5bxw6kxfy).** `apply` là `fgctl upgrade`, chạy readiness check `active-release-matches-checkout`. Check này so payload đang active với **working tree của main checkout** (`distribution/rust/src/release_rows.rs:522`), không phải commit đã stage. Main tiến trong lúc chạy (lead land, keeper catch-up) thì check đỏ, rollback cũng đỏ theo. `land_check` chỉ chặn land đang giữ slot, không chặn main đã đổi.
Log hôm nay xác nhận: kích hoạt 07:11 báo changed=24, missing=4. Sửa: khi release, so với commit đã stage. Chưa kiểm tra `activation.json` có giữ commit đó không.

**Số ticket release từ 12-19 (96):** 15 released, 67 checks-failed (21,6 giờ; phần lớn 12-19..21), 3 rolled-back (3,4 giờ), 4 lock-unreadable ("host timed out"), 4 land-in-progress, 3 loại khác. Chưa kiểm tra nguyên nhân hai lần rolled-back ngày 12-25.

## 6. Phiên supervisor lead của owner đã cứu gì

**Xác minh transcript.** `fgos identity resolve lead:SUPERVISOR` trỏ tới phiên `951798b3`, pid 26261; sổ session cho pid đó hiện là `5373bf49`. Tiến trình này khởi động khoảng 12-22 17:00, nên tôi tính cả chuỗi `571c7c75` (12-22..24) → `951798b3` (12-24) → `056cf296` (12-24, khớp theo thời gian, yếu hơn) → `5373bf49` (12-24..26).
`828971f4` **không** phải phiên này (pid 3735006, không giữ role); không tính. Nó cũng là phiên owner chạy, có 5 lần build+kích hoạt release bằng tay.

Số đợt do tôi đếm tay từ mô tả lệnh, là xấp xỉ. Phần lớn `5373bf49` là làm tính năng theo lệnh owner, không tính là cứu.

| Nguyên nhân (≈số đợt, ngày) | Ví dụ | Cần gì |
|---|---|---|
| Đẩy release (≈9; 12-23..26) | nhờ supervisor/Miu rồi canh; build+kích hoạt tay 12-24 | **công cụ keeper**: job release |
| Release/verify đỏ (≈4; 12-24..26) | đọc log, vá, land, chạy lại | sự kiện `release-failed` kèm tên test và gốc đỏ; phần vá là phán đoán |
| Land chờ consent / hook không ghi (≈6; 12-24..26) | ghi câu trả lời "on their word" | quyết định là của owner; **sửa công cụ** ghi consent |
| Lead/planner kẹt, mất sau reboot (≈5; 12-22..24) | khôi phục journal sau đổi số thiết bị, doctor, restart 2 lead, tự start planner, gõ bị từ chối vì CLI chưa test | **công cụ keeper** restart; sự kiện "identity/journal hỏng sau reboot"; fix doctor tự chạy |
| Checkpoint kẹt vì row ở máy kia (≈3; 12-24..25) | tìm và land file row còn thiếu | **thiếu trường**: nội dung row pending đi cùng sự kiện qua máy |
| Đĩa, inode /tmp, worktree cũ (≈6; 12-23, 12-25..26) | xoá thư mục test, cache, worktree | **công cụ keeper**: dọn temp test (đã có row); ngân sách cache |
| Đóng vai supervisor khi head không sống (12-24 04:31–04:55) | drain queue, ghi verdict, resume lead | không cần quyền mới; là các việc tất định ở §3 |
| Mail liên máy không được đáp (≈3; 12-24..25) | nhắc shaper, secretary máy kia | công cụ `mailbox` đã sửa một phần 12-25; còn lại là phán đoán |

**Quyền cho supervisor được wake.** Các đợt cần máy không giam: build/kích hoạt release, verify trên host, sửa journal, xoá temp. Đề xuất đưa vào keeper thay vì nới quyền cho LLM. Lệnh thấy trong chuỗi (đếm lệnh Bash có chứa, không kiểm kết quả): `land` 54, `mailbox send` 25, `worktree remove` 16, `rm -rf` 11, `release run` 7, `session type` 7.

## 7. Tiền lệ

- Spec supervision §1: watcher chỉ phát hiện, keeper không LLM chỉ gọi cửa đã có, supervisor là LLM. Keeper đến sau (skeleton, tích hợp 11-27), nên nhiều việc còn trong skill supervisor.
- Đã có tiền lệ chuyển việc khỏi skill sang keeper: 12-08 standing order thành scheduling source (supervisor chết thì planner không mở); 11-30 planner của discussion; 12-25 "sự kiện không hỏi ai thì không wake ai".
- `release run` từ cửa head vào 11-25 (`1bcb5a4283`) để head bị giam chạy được recipe; 12-06 (`f0a0bc4195`) thêm chặn `done`. Lúc đó scheduler chưa có (lý do này là suy luận của tôi, không thấy ghi).
- Spec §8, owner duyệt 11-21: phiên tay `lead:SUPERVISOR` nghỉ khi head supervisor chạy trọn một plan không cần gõ tay. Chưa kiểm tra bằng chứng này đã đạt chưa.

## 8. Thứ tự đề xuất

1. **Đóng trong code các sự kiện không cần ai** (rẻ nhất, nhiều nhất): lane-freed, discussion-settled, plan-drafted, coach-due khi vừa chạy, main-notes, và ẩn sự kiện của keeper khỏi `queue`/`done`. Bằng chứng: 214 phán quyết sai, 10 đúng trong 3 ngày cho 5 loại đó (64+55+31+47+17 sai).
2. **session-no-result tự đóng khi đã thay thế**: 105 sai / 9 đúng trong 3 ngày, loại nhiễu lớn nhất.
3. **Job release + sự kiện khi hỏng + sửa p-p5bxw6kxfy**: tiết kiệm lớn nhất về thời gian đồng hồ (một lần released kéo dài trung bình khoảng 40 phút và supervisor phải giữ wake; đây cũng là nhóm cứu nhiều nhất của owner). Nếu owner ưu tiên thời gian của mình thì làm mục này trước.
4. **Keeper resume người hỏi** (40+7 sai nhưng 10 đúng, tất cả tất định).
5. **Keeper chăm lead**: gõ câu kiểm, stop+start, restart (gộp lead-turn-ended, plan-no-progress, head-gone, lead-ended).
6. **Thêm `code` có cấu trúc vào coordination-help**, rồi gắn công cụ cho từng mã lặp lại (107 đúng / 108 sai, cần phân loại trước; tôi chưa đọc hết nội dung).

Lưu ý: xếp hạng 1, 2, 4 dựa trên phán quyết do chính supervisor tự ghi, chưa kiểm chứng độc lập.
