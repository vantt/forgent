---
id: ds-rkabrs4nef
title: "An agent that finished or waits is noticed without a person looking"
status: settled
domain: coding
source:
  - p-izxxegvpuq
  - p-6uykgsw5m3
  - p-l3g343fgc6
created: 2027-01-02
---

discussion: settled

# An agent that finished or waits is noticed without a person looking

## Hand-off

**Outcome.** Agent trưởng đã xong thì tự khai, được kiểm, đóng và dọn mà không cần ai nhìn màn hình. Agent trưởng dừng khi còn việc thì được keeper gõ thẳng ở lần chạy đầu tiên sau 5 phút. Agent trưởng chờ một lượt chạy do người khác chạy tiếp thì được đánh thức kèm kết quả. Giám sát chỉ được gọi khi những cách đó không tới được agent.

**Constraints.** Code nói sự thật, chuyển tin và chặn điều không được sai; thời hạn nằm trong cấu hình; việc làm tiếp nằm trong skill. Agent trưởng chỉ tự đóng được chính nó. Agent đang làm việc không bao giờ bị đóng hay gõ. Không tự đóng agent mà màn hình không đọc được. Viết lại kế hoạch `261229-1246-waiting-head-hears-a-continued-run`, ghi cả ba dòng việc ở `source`, không mở kế hoạch thứ hai.

**Non-goals.** Code tự trả lời hay đóng câu hỏi của chủ. Lỗi ô nhập (`p-zudfbjlg6h`, `p-66dwu3t67z`). Cho agent tự chạy `fgos run --resume` (`p-uakc3mczcz`). Người hỏi ở máy khác (`p-e5vp5rab62`). Giảm số lần gọi giám sát nói chung (`p-47pu2chrur`).

**Acceptance criteria.**

1. [core] Bốn tiêu chí của kế hoạch 1246 giữ nguyên.
2. [core] Agent trưởng của kế hoạch `done` gọi `session finish` thì phiên được đóng và dọn mà không đọc màn hình. Kế hoạch chưa `done`, phần chưa `done` hoặc chưa rút, việc chạy nền, câu hỏi treo, hoặc worktree của kế hoạch còn thay đổi chưa lên main thì bị từ chối và nêu tên từng thứ. Không đóng được agent khác.
3. [core] Sau khi lệnh được nhận, cửa sổ còn mở khoảng 1 phút rồi mới đóng. Skill của agent trưởng nói khi nào gọi lệnh, và in thông báo có biểu tượng chỉ sau khi lệnh được nhận.
4. [core] Agent trưởng còn việc, đã nghỉ quá thời hạn: lần keeper chạy kế tiếp gửi đúng một thư và không báo giám sát. Thư không tới, hoặc quá thời hạn lần nữa mà agent không có lượt nào, thì có đúng một sự kiện cho kỳ nghỉ đó, tính cả `session-idle` và `idle-nudge`. Một lượt ngắn giữa hai lần keeper chạy được tính là có lượt. Agent chờ chủ, tạm dừng hoặc còn việc chạy nền thì không có thư và không có sự kiện. Thời hạn đọc từ cấu hình, mặc định 300 giây.
5. [core] Việc chạy nền kết thúc sau khi agent đã dừng lượt mà thư bị rơi: hồ sơ ghi thư không tới, và keeper vẫn gõ agent.
6. [core] Lưới an toàn: agent trưởng của kế hoạch `done` còn để lại file `.log` và đang nghỉ thì được bước đóng hiện có dừng.
7. [core] Chữ gốc của herdr trên một agent đang nghỉ mà bị đọc là "không biết" được đo và ghi lại.
8. [debt-ok] Nếu chữ đó là `done` thì được coi là đang nghỉ, và từng nơi ở V8 được kiểm.

**Hẹp hơn dòng việc.** `p-izxxegvpuq`: các chỗ đã duyệt ở `q-llh5vvzct2` (chỉ agent đã khai mới được báo; chỉ báo khi lượt chạy dừng; agent đóng câu hỏi, không phải code). `p-6uykgsw5m3`: agent đã xong mà màn hình thật sự không đọc được, lại không tự khai, vẫn nằm lại.

**Open points.** Không có điểm nào chặn. Sự cố 26/12 chưa rõ nguyên nhân (V2).

**Domains.** coding. **Sources.** `p-izxxegvpuq`, `p-6uykgsw5m3`, `p-l3g343fgc6`.

## 1. Trạng thái hiện tại

Domain: coding. Bảy vòng ngày 2027-01-02. Nguyên nhân nêu ở vòng 1 đã bị bác và sửa (V1, V2). Chủ đã chốt hướng D1-D5. Hai lượt đọc độc lập đã được xử lý. Trạng thái đích được hỏi duyệt ở câu hỏi của chính thảo luận này.

## 2. Mục tiêu & đề bài

Một agent trưởng (agent phụ trách một kế hoạch) đã làm xong, hoặc đã dừng để chờ, phải được fgOS nhận ra và xử lý mà không cần người ngồi nhìn màn hình: xong thì được đóng để trả chỗ, việc nó chờ đã có kết quả thì nó được đánh thức, không đánh thức được thì agent giám sát được báo. Ba sự cố cho thấy hôm nay chưa vậy: bốn agent trưởng đã xong vẫn mở, cũ nhất từ 26/12, đến khi được dừng bằng tay sáng 28/12; một agent trưởng nằm im từ 10:38 đến 12:03 ngày 26/12 dù hai việc nó chờ đã xong lúc 10:43 và 10:47; một agent trưởng tiếp tục xin chủ chạy hai lệnh mà chủ đã chạy xong từ 09:06 ngày 29/12.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Căn cứ |
|---|---|---|---|
| V1 | Sự cố 28/12 (bốn agent đã xong không được đóng) | Nguyên nhân rất có thể: file `.log` của việc chạy nền đã xong làm agent bị đọc là "không biết". Đã sửa trên main | `e6b69e1a52`, 27/12 13:33. Cả bốn agent có file `.log`. Máy không có bản phát hành nào từ 26/12 22:03 đến 28/12 08:53, sự cố được thấy lúc 07:32 (suy từ ngày của thư mục bản phát hành) |
| V2 | Sự cố 26/12 (`p-l3g343fgc6`) | Chưa rõ nguyên nhân; ba ứng viên đều đã sửa ngày 27/12 | Lỗi `.log` ở V1; việc kiểm tra chạy nền xong không gửi thư (`626d2197a1`); chưa có luật gửi thư cho agent trưởng đang nghỉ (`82b0c70d7e`). Hồ sơ nằm ở fg-server, chưa đọc được |
| V3 | Trạng thái `done` của herdr bị đọc là "không biết" | Có thật trong code, chưa có bằng chứng đang gây hại | `supervision.rs:2336`; đo cũ ở `visibility-and-interactive-contact-herdr-spawn.md:531`. Agent không ai nhìn vẫn có lúc được đọc là đang nghỉ (`idle-since.json`, tới 30/12). Phải đo chữ gốc trên một agent thật trước khi sửa |
| V4 | Thư báo việc chạy nền xong bị rơi mà không ai biết | Rõ | Hai chỗ gửi chỉ xem lệnh có lỗi không: `head_relay.rs` (cuối ticket runner) và `wake_ticket_owner` (`packages/run-supervisor/rust/src/head_request.rs:5852`) |
| V5 | Sau một thư rơi, luật dự phòng có thể không chạy lại | Rõ nhưng hẹp | Chỉ khi cả lượt hoặc việc chạy nền nằm gọn giữa hai lần keeper chạy; thấy việc đang chạy thì kỳ nghỉ đã được mở lại (`raise_ended_leads`) |
| V6 | Chờ một lượt chạy do người khác chạy tiếp thì chưa khai được | Rõ | Kế hoạch 1246, mục Cause |
| V7 | Gõ đánh thức thất bại vì ô nhập | Rõ, việc riêng | `p-zudfbjlg6h`, `p-66dwu3t67z` |
| V8 | Đọc `done` là đang nghỉ ảnh hưởng những ai | Cần kiểm nếu làm V3 | Luật gõ agent trưởng, đóng agent đã xong, thay giám sát, cho ngủ, chuyển bản phát hành, nhắc thư. Chỉ việc chạy nền qua fgOS được tính là đang làm; shell nền hay agent con của chính agent thì không. Agent trưởng và giám sát không có điều kiện giữ lại |
| V9 | Lời dặn trong thư nhắc | Đề xuất: chuyển sang skill, thư chỉ còn sự thật; chủ chưa nói riêng về điểm này | `process-outside-code`; `wake_idle_lead` |
| V10 | Agent trưởng chưa có cách tự khẳng định "phiên của tôi xong" | Đã chốt hướng: D3 | `docs/platform/session-host/spec.md:222`, `packages/run-supervisor/rust/src/head_relay.rs:1420` |
| V11 | Ai gõ cửa agent trưởng dừng giữa chừng, và khi nào | Đã chốt: D4 | Nay keeper vừa gửi thư (sau 15 phút, mượn `watcher.idleIntervalSec`) vừa báo `lead-turn-ended` cho giám sát ngay lần đầu thấy (`raise_ended_leads`) |
| V12 | Giám sát bị gọi dậy quá nhiều nói chung | Ngoài thảo luận này | `p-47pu2chrur`: 236 lần trong 24 giờ trên fg-server, trong 103 lần được chấm có 84 lần thừa; mục tiêu `p-emxdvcabfq`: dưới 10% |

## 4. Quyết định đã chốt

| ID | Quyết định | Căn cứ |
|---|---|---|
| D1 | Giữ nguyên thiết kế của kế hoạch 1246: agent tự khai đang chờ lượt chạy nào bằng `--lifts`; code chỉ nhận ra lượt đó đã dừng và đánh thức kèm kết quả; đóng câu hỏi hay chạy tiếp là do agent quyết theo skill | Chủ chọn hướng A trong chat và duyệt ở `q-llh5vvzct2`, 2026-12-29 |
| D2 | Ba dòng việc làm trong một kế hoạch: sửa lại kế hoạch 1246, ghi cả ba dòng ở `source` | Lệnh của chủ 2027-01-02, ghi trong lý do `draft` của kế hoạch 1246 |
| D3 | Agent trưởng tự khai xong bằng `session finish`; code kiểm hồ sơ rồi đóng và dọn. Khi lệnh được nhận, agent in một thông báo nổi bật có biểu tượng làm dòng cuối; việc in nằm trong skill. Đọc màn hình chỉ còn là lưới an toàn | Chủ gợi ý ở vòng 3, đồng ý ở vòng 4, 2027-01-02. Quyền mới: nêu rõ trong câu hỏi duyệt |
| D4 | Agent trưởng đang nghỉ, còn việc, không có việc chạy nền, không chờ chủ: keeper gõ thẳng nó sau 5 phút, chỉnh được bằng khoá cấu hình riêng. Giám sát chỉ được báo khi thư không tới, hoặc thêm 5 phút nữa mà agent vẫn nằm im | Chủ nêu hướng ở vòng 4, chốt 5 phút ở vòng 5, 2027-01-02. Mốc 5 phút thứ hai là đề xuất, nêu trong câu duyệt |
| D5 | `session finish` của agent trưởng còn từ chối khi kế hoạch có phần nào chưa `done` hoặc chưa rút; phần đang tạm dừng cũng là chưa xong | Chủ đồng ý ở vòng 7, 2027-01-02. Lệnh ghi kế hoạch `done` chỉ thấy kiểm kế hoạch đã trên main và các dòng việc đóng được, không thấy kiểm các phần (tra nhanh, `apps/fgos/src/wiring/backlog_host.rs`) |

## 5. Q&A log

- 2027-01-02, lệnh của chủ qua thư ký (thư `ec804b8e1a22be`, khớp lý do ghi trên kế hoạch 1246): gom `p-izxxegvpuq`, `p-6uykgsw5m3`, `p-l3g343fgc6` thành một chủ đề; dùng lại phần 1246 đã chốt và nói rõ phần nào dùng lại, phần nào thiếu; nguyên nhân của `p-l3g343fgc6` chưa được chứng minh; chủ duyệt lại trạng thái đích.
- 2027-01-02, vòng 1, tự tìm hiểu: V1-V8.
- 2027-01-02, chủ yêu cầu nhắc lại nguyên tắc phân việc giữa harness và doctrine trước khi bắt đầu. Đã phát biểu lại, soi vào thiết kế và hỏi về V9; chưa có câu trả lời.
- 2027-01-02, vòng 2, người đọc độc lập: bác nguyên nhân vòng 1 (nhận, đã kiểm lại bằng commit và file trên máy); thiếu danh sách nơi bị ảnh hưởng (nhận, V8); "không cần gửi lại" sai khi kỳ nghỉ không được mở lại (nhận, V5); chỗ gửi thư thứ hai bị bỏ sót (nhận, V4); kết quả thư phải dùng cùng các giá trị với kế hoạch 1246 (nhận, §6). Không có phép thử nào được chạy.
- 2027-01-02, chủ: làm sao chắc chắn agent đã xong, có bao nhiêu tầng phát hiện, có nên để agent tự khẳng định; khi đã chắc chắn rõ ràng thì để code đóng vì kèm dọn dẹp hệ thống; chưa hiểu phần nhắc agent đang nghỉ. Tra được: V10. Đề xuất `session finish` cho agent trưởng, luật đọc màn hình lùi về làm lưới an toàn.
- 2027-01-02, chủ: đồng ý agent trưởng tự khai xong, in thông báo nổi bật kèm biểu tượng (D3); việc nhắc nếu là tất định thì keeper gõ thẳng agent, không qua giám sát (V11); băn khoăn giám sát ngày càng làm nhiều việc (V12).
- 2027-01-02, chủ: keeper gõ sau 5 phút (D4; tôi đã khuyên 2 phút).
- 2027-01-02, vòng 6, người đọc độc lập thứ hai: cửa sổ đóng sau 1 giây nên thông báo không kịp hiện (nhận, đã kiểm `STOP_GRACE`); `session-idle` và `idle-nudge` vẫn báo giám sát (nhận); kiểm worktree của agent trưởng sẽ không kiểm gì (nhận, đã kiểm); một câu hỏi treo làm im agent còn việc (nhận); 5 phút không đúng với nhịp keeper (nhận, ghi ở Giới hạn); D4 đảo lệnh 2026-12-13 (nhận); agent mở bằng tay và kế hoạch có mọi phần đã xong bị sót (nhận); chỗ hẹp hơn dòng việc (nhận). Các sửa đổi này chưa được đọc lại. Không có phép thử nào được chạy.
- 2027-01-02, vòng 7, chủ hỏi còn bao nhiêu cơ chế phát hiện xong và ai đọc màn hình. Trả lời: tự khai là nguồn khẳng định, hồ sơ để kiểm, màn hình chỉ còn là lưới an toàn khi agent quên khai (đề xuất giữ, nêu trong câu duyệt). Chủ đồng ý cho `session finish` kiểm các phần của kế hoạch (D5). Câu duyệt `q-wcahjkmaji` được thay bằng câu mới.
- 2027-01-02, q-7ltfy3qs6o, Approve

## 6. Thiết kế đã chốt {#design}

Bản đề xuất, chưa được duyệt. Code nói sự thật và chuyển tin; cấu hình giữ thời hạn; skill hướng dẫn việc làm tiếp.

1. **Khai chờ một lượt chạy.** Nguyên thiết kế 1246 (D1).
2. **Thư báo việc xong nói thật.** Cả hai chỗ gửi ghi thư đã tới agent hay chỉ nằm chờ, theo cùng các giá trị kế hoạch 1246 dùng.
3. **Việc chạy nền xong mở một kỳ nghỉ mới**, để lần gõ ở mục 6 chạy lại được sau một thư rơi. Không thêm vòng gửi lại.
4. **Đo trước khi đụng tới `done`.** Đọc chữ gốc của herdr trên một agent thật đang nghỉ mà bị đọc là "không biết". Nếu là `done` thì coi nó là đang nghỉ và kiểm từng nơi ở V8; nếu không thì bỏ mục này.
5. **Agent trưởng tự khai xong (D3).** Ghi kế hoạch `done`, gọi `session finish`. Code từ chối và nêu tên nếu kế hoạch chưa `done`, còn phần nào chưa xong hoặc chưa rút (D5), còn việc chạy nền, còn câu hỏi treo, hoặc worktree của kế hoạch (nhánh kế hoạch và các phần) còn thay đổi chưa lên main. Agent trưởng chạy ở thư mục chính nên phải xét các worktree đó, không phải thư mục của phiên; main được đọc bằng `known_trunk`. Được nhận thì cửa sổ ở lại khoảng 1 phút (nay 1 giây) để agent in thông báo và người kịp thấy, rồi code đóng phiên và dọn.
6. **Keeper gõ thẳng (D4).** "Còn việc" gồm cả kế hoạch có mọi phần đã xong mà chưa ghi `done`. "Chờ chủ" nghĩa là không còn phần nào làm tiếp được; một câu hỏi treo không làm im agent còn phần khác để làm. Lần keeper chạy đầu tiên sau 5 phút nghỉ thì gửi thư cho chính agent. Chỉ báo giám sát khi thư không tới, hoặc thêm 5 phút nữa mà agent không có lượt nào. Với agent trưởng thuộc luật này, `session-idle` và `idle-nudge` không báo thêm. Thư chỉ nói sự thật; lời dặn làm gì tiếp nằm trong skill (V9).
7. **Hai dòng việc cũ cần bằng chứng, không cần cơ chế mới.** `p-6uykgsw5m3`: một test ở bước đóng cho agent đã xong còn để lại file `.log`. `p-l3g343fgc6`: một test cho việc chạy nền kết thúc sau khi agent đã dừng lượt.

**Dùng lại từ 1246:** toàn bộ. **Còn thiếu ở 1246:** mục 2, 3, 5, 6 và 7; mục 4 nếu phép đo xác nhận.

**Thay quyết định cũ.** D4 thay lệnh của chủ ngày 2026-12-13 (`docs/platform/supervision/spec.md:556`: báo giám sát ngay khi agent trưởng dừng). Kế hoạch sửa cùng lúc spec, `core/watcher/README.md`, trang của giám sát và test đang giữ luật cũ.

**Giới hạn.** Keeper chạy mỗi phút nhưng một lượt có thể kéo dài vài phút (người đọc đo: giữa khoảng 2 phút, dài nhất gần 6 phút), nên lần gõ thực tế rơi vào khoảng 5 đến 10 phút. Agent trưởng mở bằng tay không dùng được `session finish`, vẫn nhờ bước đóng cũ. Agent mà màn hình không đọc được thì không bị gõ và không bị tự đóng.

**Vẫn im lặng, có chủ đích:** mọi phần còn lại của kế hoạch đang tạm dừng (mục 1 lo phần chờ lượt chạy), agent dừng có chủ đích. 

## 7. Danh mục hạng mục / task {#tasks}

### Stopped heads are noticed {#task-stopped-heads-are-noticed}

- Mục tiêu: §6, trong kế hoạch 1246 được viết lại.
- Quyết định: D1, D2, D3, D4, D5.
- Nguồn: `p-izxxegvpuq` (mục 1), `p-6uykgsw5m3` (mục 4, 5 và 7), `p-l3g343fgc6` (mục 2, 3, 6 và 7).
- Liên quan, không làm ở đây: `p-zudfbjlg6h`, `p-66dwu3t67z`, `p-uakc3mczcz`, `p-e5vp5rab62`.
- Lệnh kiểm nháp: `cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, rồi `fgos coding verify --base main`.
