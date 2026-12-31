---
id: ds-qrbrstb7ej
title: "Backlog view off main: any head closes its own work, and nothing waits for a rendered file"
status: settled
domain: coding
source:
  - p-e5hfbk7yuj
created: 2026-12-31
planner: head:planner-ds-qrbrstb7ej
host: fg-server-sqs7es
---

discussion: open

# Đưa bản in backlog ra khỏi main

## Hand-off

Chỉ có hiệu lực sau khi owner chọn `Approve`.

- **Kết quả:** một agent bất kỳ, trên máy bất kỳ, từ trong sandbox của nó, tự đóng việc của mình bằng ghi kho; không việc nào chờ một tệp in. Main vẫn có bản in để ai không dùng fgOS đọc được.
- **Ràng buộc:** D1 đến D5. Quy trình ở văn bản hướng dẫn, code chỉ cho công cụ và giữ điều không được sai. Đổi một đường thì chuyển mọi nơi gọi và xoá đường cũ trong cùng đợt (L10).
- **Không làm ở đây:** tự gộp thay đổi giữa hai máy (`p-4cstmijshx`); thiết kế lại supervision (`p-zhrxtog5j2`); quyền tự mở đường nhanh; gộp hai lần duyệt; worktree riêng cho planner; hàng đợi ở cửa lệnh.
- **Tiêu chí:** cuối §7. **Việc theo bước:** §7, thứ tự 0, 1, 2, 3; bước 0 đứng riêng được.
- **Planner phải chứng minh sớm:** in ở worktree riêng của keeper rồi đưa lên bằng land thường (chưa thử); danh sách đủ các skill và script còn đọc `plans/backlog.md`.
- **Khó quay lại nhất:** chuyển chữ của khoảng 2.080 việc vào kho. Tệp cũ còn trong lịch sử git; so khớp chữ trong kho với tệp trước khi đổi cách in (tiêu chí 15). Việc chưa lên main ở từng máy không có bản trong lịch sử, nên gom trước.
- **Câu hỏi còn mở chặn thiết kế:** không có. **Mảng:** coding. **Nguồn:** `p-e5hfbk7yuj`.

## 1. Trạng thái hiện tại

Vòng 14 (2026-12-31). Owner hỏi kỹ phần chữ mô tả vào kho và đồng ý cách làm (D5). D1 đến D4 giữ nguyên. Chờ owner duyệt bản có D5.
Hai hướng ngoài phạm vi, owner chưa trả lời, không chặn: agent tự mở đường nhanh cho việc nhỏ; gộp hai lần duyệt.

## 2. Mục tiêu & đề bài

Khi một agent làm xong việc, nó phải tự đóng được việc đó, trên bất kỳ máy nào, trong vài giây, từ trong sandbox của nó. Hôm nay việc đóng đi qua `fgos backlog checkpoint`: lệnh này in lại
các tệp backlog từ kho dữ liệu rồi ghi chúng lên main, nên nó giữ lượt ghi main, một việc lỗi chặn mọi việc khác, và máy kia không in được việc mới tạo ở máy này. Kho dữ liệu đã là sự thật;
tệp chỉ là bản in. Thiết kế phải làm cho bản in đúng là bản in: hỏng hay chậm thì chỉ người đọc thấy bản cũ, không việc nào phải chờ. Quy trình (khi nào đóng, ai quyết) ở văn bản hướng dẫn;
code chỉ cho công cụ nhanh và giữ các điều không được sai.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Đề xuất hoặc bằng chứng |
|---|---|---|---|
| 1 | Chữ mô tả của một việc (vì sao, xong khi nào, ghi chú) nằm ở đâu | đề xuất, gộp vào Q2 | Đề xuất: nằm hẳn trong kho; tệp của việc thành bản in, như bảng backlog. Đổi D24 của ds-3in4yb5thk (chữ ở markdown), chỉ với việc trong backlog |
| 2 | Plan và discussion | đề xuất | Chữ vẫn ở main. Chỉ các dòng in từ kho rời main: `status`, `lead`/`planner`, `host`, cột trạng thái của bảng phase. `source`, `keepOpen`, `footprint` do người viết plan ghi, ở lại |
| 3 | Đóng một plan và các việc nó đóng | đề xuất | Một lần ghi kho duy nhất, cùng thành công hoặc cùng bị từ chối, tại `fgos backlog set plan:<dir> --status done`. Hôm nay việc chỉ đóng ở checkpoint sau đó |
| 4 | Ai chụp | đề xuất | Keeper của bất kỳ máy nào, theo nhịp trong cấu hình; không có gì đổi thì không chụp. Agent không phải gọi |
| 5 | Hai máy cùng chụp | đề xuất | Bản chụp mang theo vị trí kho đã đọc (số thứ tự của từng máy ghi). Chỉ chụp đè khi vị trí của mình bao trùm bản đang có trên main; nếu không thì bỏ, nhịp sau chụp lại. Nhờ vậy bản cũ không đè bản mới |
| 6 | Một việc có dữ liệu lỗi | đề xuất | Vẫn in, kèm dấu cảnh báo ngay trên việc đó. Không việc nào làm hỏng cả lô |
| 7 | Công cụ không có fgOS sửa tay một tệp | **chưa rõ** | Trên main không còn dòng trạng thái để sửa. Đề xuất: so với bản chụp trước trên main, thấy sửa tay thì báo tên tệp, không tự nhập; `fgos backlog import` là cửa nhập |
| 8 | Chỗ quyết định còn đọc tệp | rõ | `citing_of` (đóng việc, ghim máy, kiểm ý định), `backlog_row_path` và `has_done_when` (nhận việc), `plan_texts` (tên head tìm ra plan), `head_session/start.rs:558`. Bước 1 phải chuyển hết phần trạng thái sang kho |
| 9 | Agent và công cụ không dùng fgOS đọc backlog bằng cách nào sau bước 3 | rõ, D1 | Bản chụp trên main, gồm bảng backlog, tệp từng việc và dòng trạng thái. AgentKit trong repo đọc và ghi `status:` của `plan.md`. Nếu chỉ có nhánh riêng: trên main sẽ không còn trạng thái, bảng backlog, và nội dung việc nếu Q1 chọn chuyển vào kho. Vẫn đọc được bằng git ở nhánh riêng, nhưng phải biết nhánh đó. Có thể đổi hướng bước 3 |
| 10 | Footprint widen đang nhờ checkpoint để vào `plan.md` | đề xuất | Ghi widen thành sự kiện của plan trong kho. Phạm vi có hiệu lực vẫn là `plan.md` cộng widen (`fgos supervisor footprint` đã trả lời đúng như vậy). Hôm nay widen chỉ nằm trên một máy (`.fgos/runtime/pending-widens/`) |
| 11 | Bản in sửa dòng trạng thái trong tệp mà một nhánh đang sửa | đề xuất, có bằng chứng | Trên fg-server từ 2026-12-17, cả 6 lần `land-base-overlap` là nhánh discussion, và lần nào cũng có một checkpoint đã sửa `status`/`planner`/`host` của đúng `DISCUSSION.md` đó trước lúc land (khớp giờ và commit, ví dụ `19d6464e5c`, `86cb7b60c6`, `48afa1b5be`; bản ghi từ chối không nêu tệp). Vì vậy bản chụp không sửa tệp đang có người viết: trạng thái của plan và discussion đang chạy nằm ở một tệp in riêng; `plan.md` và `DISCUSSION.md` chỉ nhận dòng trạng thái cuối, một lần, khi đã kết thúc (446 trên 473 plan hiện đã kết thúc) |
| 12 | Khoảnh khắc đồng bộ: thông tin nào cần lên main, cho ai, vào lúc nào, do tầng nào xuất | đề xuất, chờ owner | Trước đó shaper chọn nhịp theo giá giữ khoá, không theo nhu cầu dùng. Ca mẫu: `ds-manamp7ukt` ngày 2026-12-29, 17:34 land vòng 23, 17:35 checkpoint thêm `planner`, `host` (`19d6464e5c`), 17:41 vòng 25 bị từ chối: main có người giữ mà thiếu nội dung, nhánh có nội dung mà thiếu người giữ. Đề xuất: thông tin về chữ (nội dung, trạng thái cuối) lên cùng land của tác giả; thông tin về tình hình (người giữ, máy, đang chạy, phase) chỉ ở kho và bảng backlog |
| 13 | Vì sao một discussion chưa chốt lại lên main nhiều lần | rõ nguyên nhân, cách sửa là đề xuất | `fgos-shaping` (`references/exits.md`) bắt land trước rồi mới hỏi owner duyệt; owner sửa ý thì land lại, hỏi lại. `ds-manamp7ukt` lên main 5 lần ngày 2026-12-29 (17:06, 17:34, 18:13, 19:24, 22:55): 4 lần để chờ duyệt, 1 lần khi owner đã duyệt rồi bảo khoan chốt. Log vòng 26 của nó cũng ghi land bị từ chối vì checkpoint thêm hai dòng. Đề xuất: hỏi duyệt trên đúng commit của nhánh (câu hỏi đã ghi `branch` và `commit`), chỉ land một lần sau `Approve` hoặc khi tạm dừng |
| 14 | `fgos backlog set` quá hạn chế (owner, vòng 10) | đề xuất | Không đổi được chữ (vì sao, xong khi nào, ghi chú), tiêu đề, `area`, `domain`. Sự kiện `work-item.facts-set` đã có trường `title`, `area`, `domain`, chỉ thiếu cờ ở lệnh; chữ thì chưa có trường nào. Vì vậy 97 lần trong 7 ngày agent sửa tệp qua `session write`: cả 97 có sửa chữ, 2 lần sửa `area`, 1 lần `title`. Đề xuất: thêm cờ cho các trường đó và một cờ nối thêm ghi chú, để hai máy cùng thêm không đè nhau |
| 15 | Phần còn lại của checkpoint | đề xuất, chờ owner | Rút còn đúng phần in: tệp từng việc, bảng backlog, chuyển lưu trữ, đưa lên main; keeper gọi theo giờ. Tên đề xuất `fgos backlog print`, xoá tên cũ |

### Đã kiểm trong vòng 1

| Điều | Kết quả |
|---|---|
| Phát hiện 5 của row (chỉ supervisor và secretary được chạy) | Đã sửa ngày 2026-12-28, `f57137c2a6`: shaper, planner, lead cũng được. Spec work-state §1a còn ghi cũ |
| Vì sao máy kia không in được việc mới | Sự kiện `work-item.created` không có trường nào cho chữ mô tả; chữ chỉ ở tệp chờ trên máy tạo |
| Kho tới máy kia mất bao lâu | p50 0,64 giây, p95 1,46 giây (`fgos store status`, 100 lần đo) |
| Cỡ chữ của một việc | trung vị 1,3 KB, p95 2,9 KB, lớn nhất 9,8 KB trên 2.082 tệp. Kho tự cắt gói lớn (store spec §10) |
| Commit lên main trong 7 ngày | 2.545, trong đó checkpoint 215 và sửa chữ của việc trong backlog 98 |
| Liên kết markdown trỏ tới tệp của việc | 289 (288 trong `plans/`, 1 ở chỗ khác) |
| Dựng cây của bản chụp ngoài main checkout | Khoảng 0,5 giây cho 2.083 tệp, thử trong kho git tạm; chưa gồm đọc kho việc và định dạng |
| Phụ thuộc vào git | Lúc khảo sát, kho ở fg-server không đẩy được lên git khoảng 15 giờ (`p-d7sfq3qsvm`, đã báo supervisor) mà đường nối hai máy vẫn chạy. Supervisor gỡ xong khoảng 09:00 cùng ngày. Bản in đăng qua git sẽ cũ đi trong lúc như vậy, nên không việc gì được chờ nó |
| Chủ của phần này | `work-item` giữ kho việc và bản in, `git` giữ cổng đẩy nhánh (`fgos coding authority locate`). Không cần component mới |

### Checkpoint hôm nay làm gì (vòng 8, đọc `apps/fgos/src/wiring/backlog_checkpoint.rs`) {#checkpoint-jobs}

| # | Việc | Về đâu trong đề xuất |
|---|---|---|
| 1 | Kéo main về bằng origin | bước land có sẵn |
| 2 | Ghi footprint widen vào `plan.md` | sự kiện của plan trong kho |
| 3 | Xét plan vừa `done` và đóng các việc của nó | lệnh đóng plan, một lần ghi kho |
| 4 | Nhập chỗ sửa tay vào kho, kể cả tệp chưa commit ở main checkout | chỉ qua `fgos backlog import` |
| 5 | Hai bên cùng sửa một trường thì hỏi owner | hết lý do, vì không còn tự nhập |
| 6 | In trạng thái, người giữ vào việc, plan, discussion | việc: bản in theo giờ; plan, discussion: trạng thái cuối theo land của tác giả |
| 7 | Đưa tệp của việc mới lên main | chữ vào kho, tệp là bản in |
| 8 | In bảng `plans/backlog.md` | giữ, theo giờ |
| 9 | Chuyển việc đã đóng sang thư mục lưu trữ | giữ (owner, vòng 9), làm trong bản in theo giờ. Spec và D32 của ds-3in4yb5thk nói có sửa liên kết, nhưng code chỉ chuyển tệp (`archive_moves`, `render/index.rs:170`), nên không chạm tệp của người khác; 287 trên 288 liên kết markdown từ `plans/` nằm trong plan đã `done` |
| 10 | Commit và đẩy lên main | giữ, chỉ cho tệp in |
| 11 | Ghi kết quả vào kho, xoá tệp chờ, cập nhật sổ in theo máy | bỏ gần hết |

204 checkpoint trong 7 ngày: bảng backlog 193 tệp, việc mới 278, việc cập nhật 104, chuyển lưu trữ 163, `plan.md` 241, `DISCUSSION.md` 93.

Keeper đưa tệp lên main được không: có đường sẵn. Nó khởi chạy `workflow start coding/discover --item`, tiến trình đó gọi `run_land` (`item_discovery.rs:895`); 261 commit `docs(discovery)` lên main trong 7 ngày. Chưa thử: đưa lên qua worktree riêng thay vì ghi vào main checkout.

### Chưa kiểm

- Cách ghi lên main một cây đã dựng sẵn mà không ghi vào main checkout trước: các mảnh có trong `packages/git/rust/src/land.rs`, chưa có một thao tác gộp chúng.
- Mọi skill và script còn đọc `plans/backlog.md` (tìm thấy trong skill secretary, supervisor, planning và lời mở đầu của mọi head).

## 4. Quyết định đã chốt

| ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| D1 | Main giữ một bản chụp của kho việc, chỉ để đọc, ghi rõ giờ in, vài lần mỗi ngày: bảng backlog, từng việc kèm chữ mô tả, trạng thái plan và discussion. Không làm nhánh riêng. Chữ mô tả của việc có bản gốc trong kho. Thay phần "đưa hẳn ra khỏi main" của `q-co5uyda6us`; đổi D24 và D27 của ds-3in4yb5thk ở chữ của việc và phần tự nhập ngược | 2026-12-31 | Owner trả lời "A" trong chat cho Q2 (`q-bvmh6ccfrn`) |
| D2 | Mọi thay đổi về một việc ghi thẳng vào kho qua `fgos backlog add`, `set`, `link`; `set` mở rộng để sửa chữ mô tả, nối ghi chú, tiêu đề, khu vực, mảng | 2026-12-31 | Owner: "đúng backlog set đang quá hạn chế", rồi "đồng ý" (§5 vòng 10, 11) |
| D3 | Checkpoint rút còn phần in: tệp từng việc, bảng backlog, chuyển việc đã đóng sang lưu trữ, đưa lên main; keeper gọi theo giờ; tên đề xuất `fgos backlog print`, xoá tên cũ. Không quyết định, không nhập dữ liệu, không sửa tệp có người viết | 2026-12-31 | Owner: "đồng ý" (§5 vòng 11); giữ D32 của ds-3in4yb5thk (vòng 9) |
| D4 | Tác giả đưa nội dung và trạng thái cuối lên main cùng một lần, sau khi owner duyệt trên bản của nhánh. Trạng thái đang chạy, người giữ, máy, phase không in vào tệp có người viết | 2026-12-31 | Owner: "đồng ý" (§5 vòng 11) |
| D5 | Chữ mô tả vào kho theo cách này: sửa một câu, nối ghi chú, viết lại một mục đều là một lệnh, chữ đi qua đầu vào của lệnh, không cần tệp nháp; chuyển xong phải khớp đủ chữ mới được in đè; mục riêng ngoài ba mục chuẩn được giữ; việc quá dài thì chỉ nhắc. Tệp vẫn ở `plans/backlog/` và `plans/backlog-archive/`, là bản in, agent chỉ ghi kho | 2026-12-31 | Owner: "thôi đồng ý với cách tiếp cận đề nghị của em" (§5 vòng 14) |

## 5. Q&A log

- 2026-12-31, vòng 1. Mở từ row `p-e5hfbk7yuj`. Shaper khảo sát, viết đề xuất đầu, hỏi Q1.
- 2026-12-31, vòng 2. Owner: "cần nhờ advisor lại chổ này ở Bước 3, vì giờ anh chợt nhớ là các agent khác nếu không dùng hệ của chúng ta sẽ không đọc được đúng không". Shaper: đúng, trừ khi biết đọc nhánh riêng; đã nhờ advisor xem lại bước 3.
- 2026-12-31, vòng 3. Advisor: nhánh riêng cộng bản chụp trên main. Shaper kiểm lại, đo khoá (ghi tệp thuần p50 5,9 giây), bỏ nhánh riêng khỏi khuyến nghị, hỏi Q2 thay Q1.
- 2026-12-31, vòng 4. Owner: "A". Cửa `questions answer` từ chối agent ghi hộ (`answer-not-owner`), nên câu hỏi được rút với lý do đã trả lời trong chat; quyết định là D1.
- 2026-12-31, vòng 5. Owner hỏi tiến độ. Shaper đo thời gian dựng bản chụp và tìm ra nguyên nhân 6 lần trùng tệp; đổi thiết kế ở §3 dòng 11, §6 điểm 5, thêm tiêu chí 9.
- 2026-12-31, vòng 6. Owner: "cần thảo luận thêm với advisor [...] một góc nhìn là tầng xuất và thời điểm lên main có vẻ không đúng. bỏ checkpoint là bỏ hết trước giờ (anh không từ chối) nhưng cần suy xét kỹ lại, những tổng quát lại đặc biệt là như cầu sử dụng và thởi điểm sử dụng thông tin để có khoảnh khắc đồng bộ phù hợp." Shaper mở lại dòng 12 và nhờ advisor.
- 2026-12-31, vòng 6. Owner: "về thông tin của shaper, chưa thảo luận xong sao lại liên tục đưa lên main?" Shaper tra ra quy trình hỏi duyệt đòi land trước; ghi dòng 13.
- 2026-12-31, vòng 7. Advisor thứ hai trả lời; shaper đếm lại và đổi thứ tự (land trước, ghi `settled` sau), bỏ ý in người giữ lúc land.
- 2026-12-31, vòng 8. Owner: "Kiểm đi đã và lệnh backlog checkpoint hiện làm bao nhiêu việc?" Shaper kiểm quyền land của keeper và liệt kê 11 việc của checkpoint.
- 2026-12-31, vòng 9. Owner: "anh vẫn muốn chuyển nha, cho gọn vì nó quá nhiều." Giữ D32 của ds-3in4yb5thk. Shaper sửa lời sai ở vòng 8: checkpoint không sửa liên kết. Owner hỏi có bỏ lệnh checkpoint không, cụ thể làm gì.
- 2026-12-31, vòng 10. Owner hỏi verb nào đang in và đưa lên main, `session write` làm gì; rồi: "đúng backlog set đang quá hạn chế". Ghi dòng 14, 15.
- 2026-12-31, vòng 11. Owner: "đồng ý. tuy nhiên anh cần holistic review xem đã ổn chưa, mục đích bớt quan liêu, flow mượt mà, gì mà agent làm việc mà cứ phải đi vái lạy van xin và vào vèo đủ cửa, chặn qua chặn lại mắt mệt." Ghi D2 đến D4, viết lại §6.
- 2026-12-31, vòng 12. Người soát độc lập trả lời; shaper kiểm lại và nhận 10 điểm, bác 1.
- 2026-12-31, vòng 13. Phiên mới tiếp tục. Shaper viết phần bàn giao, thêm tiêu chí 10 đến 13 theo 10 điểm đã nhận, chuẩn bị hỏi duyệt.
- 2026-12-31, vòng 14. Hỏi duyệt lần đầu (`q-ql7sqt2l4n`). Owner hỏi về rủi ro chuyển chữ, vị trí tệp, còn tệp không, có phải ghi nháp không, việc dài, markdown, rồi: "như vậy dữ liệu ghi 2 nơi". Shaper: hai nơi lưu, một nơi được ghi; bỏ tệp thì người không dùng fgOS không đọc được. Owner: "thôi đồng ý với cách tiếp cận đề nghị của em." Ghi D5, thêm tiêu chí 15 đến 18, hỏi duyệt lại.

## 6. Thiết kế đã chốt {#design}

Theo D1 đến D5, đã sửa theo soát tổng thể.

**Nguyên tắc.** Mỗi thông tin có một bản gốc; mỗi tệp có một bên ghi tại một lúc; lúc đồng bộ do nhu cầu dùng quyết định.

| Khoảnh khắc | Ai | Làm gì |
|---|---|---|
| Ngay khi ghi | agent, bất kỳ máy nào | `add`, `set`, `link` ghi kho, gồm chữ mô tả. Đóng plan đóng luôn các việc của nó, cùng thành công hoặc cùng bị từ chối. Widen là sự kiện của plan. Không giữ khoá main |
| Khi tác giả xong | shaper, planner, lead | Hỏi duyệt trên commit của nhánh; sau `Approve` land một lần, chữ kèm trạng thái cuối; land xong mới ghi trạng thái cuối vào kho. Tạm dừng cũng land một lần |
| Theo giờ, khi kho có thay đổi | keeper | `print`: in tệp từng việc, bảng backlog (gồm trạng thái đang chạy của plan và discussion), chuyển lưu trữ, đưa lên main. Việc lỗi in kèm cảnh báo. Mỗi bản in ghi giờ và vị trí kho; máy có kho cũ hơn bỏ lượt |
| Khi cần đọc | mọi lệnh fgOS, dashboard | đọc kho, không đọc tệp in |

**Để agent không phải đi xin** (từ [soát tổng thể](review-agent-flow.md)):

- Kiểm plan đọc người giữ từ kho, không đòi dòng `lead` trong tệp.
- Discussion được ghi vào kho (trạng thái, việc gốc, người giữ) ngay khi tạo, không chờ lên main.
- Câu duyệt gắn với commit đã duyệt; ghi cả commit đã land. Trộn main vào không làm mất hiệu lực duyệt; đổi kết quả hoặc tiêu chí thì hỏi lại.
- Đóng plan bị từ chối thì nêu tên việc, và lead tự gỡ trong một lệnh. `source`, `keepOpen` đọc ở bản mới nhất trên origin.
- Ghi kho hết giờ thì thử lại một lần với cùng `--key`, rồi đi tiếp. Nối ghi chú không cần `--base`. Sửa chữ giữ lại bản trước trong sự kiện, không thêm cửa xin phép.
- Báo cáo kết thúc của lead lên main cùng lần giao cuối.
- Bản in ngừng chạy thì dòng sẵn có của `fgos doctor` cho thấy; không giao agent nào canh.
- Planner chưa có nhánh riêng nên vẫn land bản nháp một lần trước khi hỏi duyệt.

**Chữ mô tả của việc** (D5). Kho là bản gốc và là nơi duy nhất agent ghi; tệp là bản in, mất thì in lại.

- Ba kiểu sửa, mỗi kiểu một lệnh: thay một câu (câu cũ không còn đúng thì từ chối và cho xem câu hiện tại), nối ghi chú, viết lại một mục. Chữ đi qua đầu vào của lệnh, không qua tham số: 909 trên 2.089 tệp có `` ` `` hoặc `$`, shell sẽ làm hỏng. Tên cờ do planner chọn.
- Kho giữ markdown y nguyên. `# ` đầu dòng ngoài khối code dùng để chia mục, nên trong nội dung nó được hạ thành `## ` và báo lại.
- Cả 2.089 tệp đều có đủ `# Why`, `# Done when`, `# Notes`; 43 tệp có thêm mục riêng (như `# Closing note`), khi chuyển thì vào cuối ghi chú dưới dạng `## `.
- Chuyển một lần: gom việc chưa lên main ở từng máy, chép vào kho, in thử, so với tệp cũ. Chỉ chấp nhận khác biệt do hạ cấp tiêu đề; còn lệch chỗ nào thì không in đè.
- Việc dài nhất 9,8 KB, 17 việc trên 5 KB. Quá khoảng 10 KB thì lệnh nhắc chuyển phân tích dài ra tệp thảo luận hoặc báo cáo rồi dẫn link, nhưng vẫn ghi. `backlog show` đọc riêng được từng mục.

Sửa tay vào bản in được báo tên tệp, chỉ vào kho qua `fgos backlog import`. Chưa thử: in ở worktree riêng của keeper rồi đưa lên bằng land thường.

```mermaid
flowchart LR
  A[Agent, máy bất kỳ] -->|add, set, link| S[(Kho trên máy)]
  S <-->|khoảng 1 giây| T[(Kho máy kia)]
  A -->|một lần, sau khi duyệt| M1[main: plan, discussion, code]
  S -->|keeper, theo giờ| M2[main: bảng backlog, tệp từng việc]
  M1 --> R[Người đọc không dùng fgOS]
  M2 --> R
```

## 7. Danh mục hạng mục / task {#tasks}

### Bước 0: ngừng in tình hình đang chạy vào tệp có người viết {#task-stop-second-writer}

Mục tiêu: checkpoint thôi ghi `lead`, `planner`, `host`, trạng thái đang chạy, bảng phase vào `plan.md` và `DISCUSSION.md`. Cùng thay đổi đó, kiểm plan (`domains/coding/rust/src/plan/rules.rs`) đọc người giữ từ kho, nếu không mọi plan đang chạy sẽ bị báo lỗi. Quyết định: D4. Đứng riêng được.

### Bước 1: quyết định đọc từ kho {#task-decide-from-record}

Mục tiêu: dòng 3, 8, 10 của §3. Sau bước này không việc nào phải chờ checkpoint.

### Bước 2: chữ mô tả vào kho {#task-text-in-record}

Mục tiêu: D2, dòng 1 và 14 của §3; chuyển chữ của khoảng 2.080 việc vào kho một lần. Cùng thay đổi đó, `plans/backlog/*` rời quyền ghi của sandbox để không có hai bên ghi chữ. Cách chuyển và cách sửa: §6, "Chữ mô tả của việc". Cần bước 1 trước. Quyết định: D1, D2, D5.

### Bước 3: bản chụp thay checkpoint {#task-snapshot}

Mục tiêu: `print` thay checkpoint, quy trình duyệt land một lần, xoá checkpoint và mọi nơi gọi nó. Cần bước 2 trước. Quyết định: D1, D3, D4.

### Tiêu chí nghiệm thu (nháp, owner chưa duyệt)

1. `[core]` Từ sandbox của một head, đóng plan đóng luôn các việc của nó trong một lần ghi; một việc không đóng được thì không gì đổi và lời từ chối nêu tên việc.
2. `[core]` Việc tạo ở máy này hiện đủ chữ mô tả ở máy kia mà không cần tệp nào trên main.
3. `[core]` Không quyết định nào đọc trạng thái từ tệp in: sửa sai trạng thái trong mọi tệp in thì kết quả các lệnh không đổi.
4. `[core]` Dừng bản chụp ở bất kỳ bước nào: `git status` của main checkout không đổi, land kế tiếp vẫn chạy.
5. `[core]` Một việc có dữ liệu lỗi không ngăn bản chụp in các việc khác.
6. `[core]` Máy có kho cũ hơn không ghi đè bản chụp mới hơn.
7. `[core]` Bản clone không có fgOS đọc được bảng backlog, chữ của từng việc, trạng thái plan và giờ in.
8. `[core]` Không còn mã, quyền hay hướng dẫn nào gọi `fgos backlog checkpoint`.
9. `[core]` Bản chụp không làm land của một nhánh đang sửa `plan.md` hoặc `DISCUSSION.md` bị từ chối `land-base-overlap`.
10. `[core]` Plan đang chạy mà `plan.md` không có dòng `lead` vẫn qua kiểm plan.
11. `[core]` Hai máy cùng nối ghi chú vào một việc thì cả hai ghi chú còn; sửa chữ thì đọc lại được bản trước.
12. `[core]` Discussion vừa tạo, chưa lên main, máy kia đọc được trạng thái, việc gốc và người giữ.
13. `[core]` Hỏi duyệt discussion được khi nhánh chưa lên main; sau `Approve` chỉ land một lần, và trộn main vào nhánh không làm mất hiệu lực duyệt.
14. `[core][live-proof: supervisor]` Trong 7 ngày sau khi kích hoạt: tối đa 6 bản chụp mỗi ngày mỗi máy, khoá main p50 không quá 6 giây mỗi bản.
15. `[core]` Không tệp nào bị in đè khi chưa khớp đủ chữ của mọi việc với tệp cũ, kể cả việc chưa lên main ở máy khác; khác biệt duy nhất được chấp nhận là tiêu đề `# ` hạ thành `## `.
16. `[core]` Thay một câu, nối ghi chú, viết lại một mục: mỗi thao tác một lệnh, không tệp nháp; chữ có `` ` ``, `$`, bảng và khối code đọc ra y nguyên.
17. `[core]` Thay một câu mà câu cũ đã bị máy khác sửa thì lệnh từ chối, không đổi gì và cho xem câu hiện tại.
18. `[debt-ok]` Việc vượt khoảng 10 KB thì lệnh nhắc nhưng vẫn ghi; đọc riêng được từng mục.
