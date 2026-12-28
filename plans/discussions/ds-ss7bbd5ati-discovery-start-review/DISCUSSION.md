---
id: ds-ss7bbd5ati
title: "Review how discovery gets started in the coding pack, from a committed item to its owner question"
status: settled
source:
  - p-o6ytmw2dfb
created: 2026-12-26
---

discussion: open

## Hand-off

**Outcome.** Discover chỉ do máy làm, đi theo tốc độ lập kế hoạch, và mang tên rõ ràng. Việc lỗi thời được máy tự đóng qua một workflow riêng, có bằng chứng và lượt kiểm thứ hai, thay vì hỏi owner từng việc.

**Constraints.** D1 đến D8 (§4). Dùng lại cơ chế sẵn có, không thêm component mới. Đổi luật nào thì chuyển mọi nơi gọi và xoá đường cũ cùng đợt (L10). Tên của thứ đã có giữ nguyên.

**Non-goals.** Các lỗi đã có hàng riêng (§7, `#task-known-defects`); trần 2 chỗ của planner và lead; tự xử lý 178 thảo luận đang chờ; tự đóng việc đã xong mà không có kế hoạch nào nhận; luật tên cho item, plan và nhánh (`p-p2fgejsyoe`).

**Acceptance criteria.**

1. [core] Khi có từ 5 thảo luận đủ rõ đang chờ kế hoạch và đứng trước một hàng, discover của hàng đó bị giữ với mã lý do riêng, không trừ lượt và không sinh câu hỏi; có 4 thì được bật; hàng đứng đầu thứ tự luôn được bật. Số 5 đọc từ cấu hình.
2. [core] Discover trả được kết luận lỗi thời kèm bằng chứng; workflow `close-obsolete` cho một worker khác kiểm lại; chỉ khi cả hai đồng ý thì host đóng hàng, ghi lý do và bằng chứng.
3. [core] Có test cho từng loại được đóng và từng loại cấm đóng ở §6 phần B; không đồng ý hoặc không chắc thì việc chuyển sang shaper như hôm nay.
4. [core] Quy định đóng việc lỗi thời nằm ở đúng một tài liệu; nơi khác chỉ trỏ tới.
5. [core] Danh sách hàng máy đã đóng, kèm lý do, có trong báo cáo của thư ký.
6. [core] Thư mục thảo luận mới do discover tạo, tab của planner và của shaper nhận việc sau nó đều mang `<id item>-<tên ngắn>`; chữ `discover` chỉ còn ở vai của chính nó.
7. [core] Cùng một hàng chạy qua cli và qua herdr cho cùng tên, cùng quyền, cùng cách kết thúc; lượt chạy trong herdr tự đóng pane cả khi xong lẫn khi lỗi; không có herdr thì lùi về cli.
8. [core] Discover không hỏi người, không chờ người và không dừng ở hộp hỏi quyền trên cả hai adapter.
9. [core][live-proof: supervisor] Trên bản đã phát hành, keeper bật một lượt discover thật trong pane herdr đúng tên, lượt đó chạy hết và pane tự đóng.

**Open points, để planner giải.** Tên ngắn sinh từ đâu khi pane mở trước lúc worker chạy (§3 dòng 13). Làm chung hay làm sau `p-p2fgejsyoe`; nhãn tab "mã trước, tên ngắn sau" thay dòng "Nhãn tab herdr" trong §6 của `ds-zbaxjxckhe`. Số ký tự hiển thị của nhãn.

**Source ids.** p-o6ytmw2dfb; D1 đến D8. Hai câu `q-3d6ojcvlhz` và `q-nlrewdszs7` đã được owner trả lời trong chat (D1, D2) và được nêu lại trong câu duyệt cuối.

# Soát quy trình bật discover (coding pack)

"Discover" là lượt máy tự đọc một hàng backlog, tra mã, rồi kết luận hàng đó đã đủ rõ để lập kế hoạch hay cần người quyết.

## 1. Trạng thái hiện tại

Vòng 8 (2026-12-26): owner xác nhận quy định đóng việc lỗi thời (D8). Thiết kế đầy đủ ở §6 và §7, không còn điểm nào cần owner chọn. Bước tiếp: owner duyệt.

Shaper tự chọn, owner xem ở câu duyệt: nhãn tab của mọi vai theo thứ tự mã trước, tên ngắn sau (§3 dòng 12); pane lỗi cũng tự đóng; việc đã xong mà không có kế hoạch nào nhận thì vẫn hỏi.

## 2. Mục tiêu & đề bài

Owner, 2026-12-26: "anh cần kiểm tra lại quy trình bật discover (coding pack)". Kết quả cần có, theo hàng `p-o6ytmw2dfb`: một bản mô tả đúng với mã và với các lượt chạy đã ghi về việc gì bật discover (điều kiện, giới hạn, chi phí, kết quả), và quyết định của owner về phần nào giữ, phần nào đổi. Bối cảnh: lúc 09:45 ngày 26/12 có 15 câu hỏi đang chờ owner, 11 câu đến từ discover, 7 trong 11 câu chỉ xin đóng việc mà không xây gì.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng và hướng |
|---|---|---|---|
| 1 | Discover chạy nhanh hơn lập kế hoạch rất nhiều | Rõ, D1 (`q-3d6ojcvlhz`) | Giới hạn `supervisor.maxDiscoveries` = 2 chỉ đếm lượt đang chạy (owner chọn 2026-12-22, O2 của kế hoạch `261222-1720-keeper-opens-the-discover-case`). Planner thì dùng chung mức trần 2 với các lead đang chạy (`PLAN_CAP`, `packages/supervision/rust/src/standing_order_source.rs:25`; `apps/fgos/src/wiring/supervision.rs:4915`). Sổ của keeper: 177 bước lập kế hoạch đang bị giữ (98 `at-cap`, 79 `resource-held`). Owner đã yêu cầu "just in time" ngày 2026-11-26 (`ds-ipvis4jkpc`, §3 dòng 3); D16 ở đó không đặt mức trần cho hàng chờ và ghi chỉ xem lại khi có bằng chứng |
| 2 | Nhiều hàng đã lỗi thời, discover biết nhưng vẫn phải hỏi owner | Rõ, D2 (`q-nlrewdszs7`) | 70 thảo luận không đủ rõ (51 mở, 19 tạm dừng). Ít nhất 23 cái tự đề nghị đóng hoặc bỏ hàng (đếm bằng mẫu chữ, số thật có thể cao hơn). 16 hàng đã được đóng `wontfix` |
| 3 | Kết luận tốt bị vứt vì một dòng phụ không khớp | Rõ, là lỗi, đã có hàng | Worker phải ghi độ lớn hai lần (size/rigor và dòng `value-facts`); lệch nhau thì cả lượt bị bỏ (`apps/fgos/src/wiring/item_discovery.rs:516`). Nhật ký keeper có 81 lần. Hai hàng trùng nhau: `p-gz2qpukixw`, `p-vyyysk5zw4`. Không cần owner quyết; đề nghị làm trước |
| 4 | Hai máy cùng discover một hàng | Rõ, đã có hàng | 44 hàng có từ hai thảo luận discover trở lên. `p-cqzv55d2w6` |
| 5 | Hết lượt vì lỗi của máy | Rõ, đã có hàng | 22 hàng đang dừng ở `round-cap`. `p-snxmbqhdd3` (đĩa đầy), `p-7l46do3egp` (lượt cuối còn đang ghi), `p-la6ia2vyvh` (không đọc được tài liệu ngoài) |
| 6 | Mỗi thảo luận là một commit trên main | Rõ, đã có hàng | 294 trong 1.384 commit từ 23/12. `p-r4hph2ip6z` |
| 7 | Ai được cam kết một hàng (đặt `ceiling`) | Còn hở, đã có hàng | Mẫu 13 hàng: cả 13 mang `ceiling: execute`. Mọi head đều đặt được (`p-dn7fygs5ae`), dù owner đã chọn thư ký đặt (`ds-paus4buons` D8). Chưa biết ai đã đặt cho các hàng này: kho sự kiện không đọc được từ phiên này |
| 8 | Workflow riêng cho việc đóng hàng lỗi thời | Rõ, D8 | Owner nêu ở vòng 2. Hôm nay luật đóng nằm rải ở `core/instructions/work-item-door.md:23`, `core/skills/fgos-secretary/references/row-facts-and-order.md:14` và `docs/platform/work-state/spec.md:115`; không workflow nào đóng hàng. `coding/cleanup` chỉ dọn worktree và nhánh của kế hoạch đã xong; `packages/supervision/rust/src/moot.rs` chỉ đóng sự kiện |
| 9 | Hàng đã đóng thì mở lại thế nào | Rõ, sửa điều đã nói sai | Q2 viết "mở lại được bằng một lệnh". Sai: `wontfix` là trạng thái cuối, muốn làm lại phải tạo hàng mới có liên kết tới hàng cũ (`docs/platform/work-state/spec.md:115`). Nội dung cũ vẫn còn. Đã báo owner |
| 10 | Hàng mà việc đã làm xong trên main | Rõ, D8 | `wontfix` không được dùng thay cho "đã giao", và hàng chỉ thành `done` qua một kế hoạch `done` có nêu nó. Nên máy chỉ tự đóng khi tìm được kế hoạch đó; việc làm xong mà không có kế hoạch vẫn phải hỏi. Liên quan `p-z3rbxxoria`, câu `q-ggly4lorto` đang mở |
| 11 | Discover có phải là quy trình shaper không | Rõ: không | Cả 269 lượt discover đã ghi trên máy này là worker một lần với capability `coding:discover`, chạy ẩn bằng `claude-cli-bwrap`, không lượt nào có pane. Shaper là phiên riêng, chỉ bật khi discover kết luận cần người. Nhầm vì hai lẽ: discover không hiện ra đâu cả, và thư mục nó tạo mang tên `ds-<id>-discover-<id hàng>` (`apps/fgos/src/wiring/item_discovery.rs:839`), nên tab của shaper hiện thành `shaper: ds-q6kga54hr6-discover-p` (`ds-zbaxjxckhe` §3) |
| 12 | Thứ tự trong nhãn tab | Nghiêng: mã trước, tên ngắn sau, cho mọi vai | Owner nêu `discover: <mã>-<tên ngắn>`. Thiết kế đã chốt ở `ds-zbaxjxckhe` §6 lại ghi `<vai>: <tên ngắn> · <id item>`; thiết kế đó chưa có kế hoạch nào. Dùng hai thứ tự là hai luật, nên đề xuất đổi dòng đó theo D3. Nhãn hiện bị cắt ở 24 ký tự (`packages/terminal-control/rust/src/port.rs`), trong khi tên đầy đủ dài tới 32, nên phải nới để không mất tên ngắn |
| 13 | Ai đặt tên ngắn cho hàng chưa có | Để planner giải | Pane mở trước khi worker discover chạy, nên tên phải có từ trước. Đề xuất: host sinh từ tiêu đề theo luật của Convention, đặt một lần rồi không đổi |
| 14 | Discover có từng tương tác với người không | Rõ: không | Đọc cả 269 nhật ký phiên discover trên máy này: 0 lần hỏi người, và mỗi phiên chỉ nhận đúng một lời giao việc ban đầu |
| 15 | Discover có cần pane không | Rõ: không bắt buộc (D5) | Chạy ẩn như hôm nay là đủ, nên bỏ ý xây pane chỉ-để-xem của vòng 4. Nếu chạy trong herdr (`claude-herdr-bwrap`, dạng hội thoại, người gõ vào được) thì D4 vẫn buộc: worker không hỏi và không chờ người |
| 16 | Pane của worker hôm nay có tự đóng không | Rõ: chỉ khi kết thúc bình thường | Worker đã kết thúc và đã lưu kết quả thì pane đóng. Lượt chết giữa chừng hoặc không rõ kết quả thì pane được giữ cho tới khi có người đóng (`terminal.retainFailedPaneMs`, `docs/platform/terminal-control/spec.md:139`). Với discover, nhật ký đã nằm trong thư mục lượt chạy nên không cần giữ pane |
| 17 | Cho discover lên herdr có phải chỉ đổi config không | Rõ một phần: mở pane thì theo mã là chỉ config; tên và tự đóng thì cần mã | Không nêu tên chế độ chạy thì pane chỉ được chọn khi lệnh gọi nằm trong herdr (`packages/execution/rust/src/machine_reads.rs:9`), nên keeper luôn ra chế độ ẩn. Nêu đích danh `invocation: claude-herdr-bwrap` ở `runner.capabilities."coding:discover".prefer` thì được giữ nguyên (`resolve_posture_invocation`, `packages/execution/rust/src/executor_model.rs`), giống cách shaper đang được cấu hình. Chưa chạy thử. Ba điều config không giải được: nhãn `discover: <tên>`, đóng pane khi lỗi, bỏ chữ `discover` khỏi tên thư mục. Hai rủi ro phải thử: chế độ này không khai danh sách lệnh được phép nên có thể dừng hỏi quyền; nêu đích danh thì không tự lùi về bản ẩn của claude khi thiếu herdr. 1.500 lượt worker gần nhất trên máy này không lượt nào dùng pane |
| 18 | Chỗ nào khác biệt của adapter đang lọt lên trên | Rõ | (a) Bản ẩn khai danh sách lệnh được phép, bản pane thì không (`core/config-standard/runner.yaml`, `claude-cli-bwrap` và `claude-herdr-bwrap`), nên cùng một việc có thể chạy khác nhau. (b) Trong mã chỉ thấy nơi mở head truyền tên hiển thị (`apps/fgos/src/wiring/head_session/start.rs:592`); chưa thấy nơi nào truyền cho worker của workflow. (c) Lượt lỗi chạy ẩn thì tự dọn, chạy pane thì nằm lại (`terminal.retainFailedPaneMs`). (d) Nêu đích danh adapter thì mất đường lùi khi nó không dùng được |

**Chưa kiểm:** các lượt chạy trên fg-server (chi phí và lượt lỗi chỉ đo từ sổ của máy này); trong 178 thảo luận đang chờ có bao nhiêu cái đã cũ so với mã.

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| D1 | Chỉ bật discover cho một hàng khi có dưới **5** thảo luận đủ rõ đang chờ lập kế hoạch và đứng trước hàng đó trong thứ tự ưu tiên. Số 5 là mặc định, chỉnh được trong cấu hình. Giới hạn 2 lượt cùng lúc vẫn giữ. Thay phần "không đặt mức trần cho hàng chờ" của D16 trong `ds-ipvis4jkpc`, và bổ sung O2 của kế hoạch `261222-1720` | 2026-12-26 | Owner: "A, đổi sang 5" (`q-3d6ojcvlhz`) |
| D2 | Máy tự đóng hàng đã lỗi thời rồi báo owner, chỉ khi có bằng chứng trong mã **và** một lượt kiểm thứ hai đồng ý. Hàng còn phải chọn hướng thì vẫn hỏi | 2026-12-26 | Owner: "A, chỉ đóng khi có bằng chứng trong mã và một lượt kiểm thứ hai đồng ý" (`q-nlrewdszs7`) |
| D3 | Discover chạy trong một pane nhìn thấy được, tên `discover: <id item>-<tên ngắn>`; phần `<id item>-<tên ngắn>` theo đúng luật tên chung của item, discussion và plan (`ds-zbaxjxckhe` §6), không có luật riêng | 2026-12-26 | Owner nói thẳng ở vòng 3, là chỉ đạo |
| D4 | Discover là quy trình chỉ do máy làm: không hỏi người, không nhận lời nhắn giữa chừng, kể cả khi có pane. Cần người thì discover kết thúc và một shaper nhận việc. Tên của discover, và tên planner hay shaper nhận việc sau nó, không được mang chữ `discover` trừ ở phần vai | 2026-12-26 | Owner ở vòng 4; khớp D6 của `ds-jy5wi6oh3s` và ý định gốc của kế hoạch `261222-1720` |
| D5 | Thay phần "chạy trong một pane nhìn thấy được" của D3. Discover chạy ẩn (non-interactive) thì không cần pane. Nếu chạy trong pane herdr thì pane phải mang tên `discover: <id item>-<tên ngắn>` và tự đóng khi lượt chạy xong. Luật tên của D3 giữ nguyên | 2026-12-26 | Owner nói thẳng ở vòng 5 |
| D6 | Thay phần "không cần pane" của D5. Discover mặc định chạy trong pane herdr để owner xem được; không có herdr thì chạy ẩn. Tên pane, tự đóng khi xong (D5) và không tương tác với người (D4) giữ nguyên | 2026-12-26 | Owner nói thẳng ở vòng 6 |
| D7 | cli hay herdr chỉ là adapter. Tên việc, luật không tương tác, quyền, cách kết thúc và kết quả của discover được định ở lớp trên và giống nhau trên mọi adapter. Đổi adapter chỉ là đổi config, không đổi hành vi. Đúng nguyên tắc 3 của `core/instructions/design-principles.md` | 2026-12-26 | Owner nói thẳng ở vòng 7 |
| D8 | Việc đóng hàng lỗi thời có workflow riêng (`coding/close-obsolete`): quy trình ở file workflow, quy định ở một task-spec, logic ở host. Danh sách được đóng và cấm đóng theo §6 phần B | 2026-12-26 | Owner nêu ở vòng 2, xác nhận "ĐÚNG" ở vòng 8 sau khi biết `wontfix` không mở lại được |

## 5. Q&A log

- 2026-12-26, vòng 1. Owner (qua thư ký): "anh cần kiểm tra lại quy trình bật discover (coding pack)". Shaper đọc mã, spec, 231 case và 294 thư mục thảo luận; ghi §3, §6; gửi Q1 (`q-3d6ojcvlhz`) và Q2 (`q-nlrewdszs7`).
- 2026-12-26, vòng 2. Owner: "q-3d6ojcvlhz: A, đổi sang 5; q-nlrewdszs7: A,  chỉ đóng khi có bằng chứng trong mã và một lượt kiểm thứ hai đồng ý, anh nghĩ nên làm một workflow riêng cho chu trình tự động đóng việc lỗi thời. chúng ta cần một chổ rõ ràng để đặt logic, quy trình và quy định đóng việc." Shaper: ghi D1, D2; tra luật đóng hàng hiện có; sửa điều nói sai về mở lại hàng (dòng 9); đề xuất workflow `coding/close-obsolete`.
- 2026-12-26, vòng 3. Owner: "anh cần tên pane của discover sẽ là `discover: cde-shortname`, code và shortname này là tuân thủ đúng convention mà đang dùng cho work-item, discussion và plan luôn. tên pane hiện giờ hình như lẫn lộn với shaper. thâm chí anh nghĩ ngờ quy trình disover đang là quy trình shaper?" Shaper: kiểm 269 lượt chạy và mã đặt nhãn; trả lời không phải; ghi D3 và dòng 11 đến 13. Cũng trong vòng này, thư ký báo chưa ghi hai câu trả lời, chờ owner xác nhận.
- 2026-12-26, vòng 4. Owner hỏi `planner: ds-xxxx-discover-p-yyyy` là vai gì; shaper trả lời: planner, chạy sau khi discover xong, mang tên thư mục do discover tạo. Owner: "ok, vậy rất tốt. vì cần make sure discover là quy trình không tương tác với người và chỉ máy làm. như vậy cách đặt tên trong quy trình discover không đúng và cách đặt tên của planner cho discover không đúng luôn." Shaper: đọc 269 nhật ký phiên; ghi D4, dòng 14 và 15; sửa §6 phần C.
- 2026-12-26, vòng 5. Owner: "Tên như vậy mới đúng, tên hiện tại quá mâu thuẫn. Nếu discover chạy bằng non-interactive cli thì không quan tâm cli, nếu chạy bằng herdr pane thì phải có tên rõ ràng và phải tự đóng khi xong." Shaper: ghi D5, sửa dòng 15, thêm dòng 16, sửa §6 phần C.
- 2026-12-26, vòng 6. Owner: "ê, thật ra nếu chạy herdr để xem cũng ok giờ nên để herdr để xem". Shaper: ghi D6; kiểm vì sao keeper không mở pane (dòng 17); sửa §6 phần C.
- 2026-12-26, vòng 6, tiếp. Owner: "chỉ cần đỏi config thôi đúng không?" Shaper: đọc mã chọn chế độ chạy; sửa dòng 17: mở pane chỉ cần config, tên và tự đóng cần mã.
- 2026-12-26, vòng 7. Owner: "nếu đúng thiest kế thì cli hay herdr chỉ là adapter". Shaper: đồng ý; tra các chỗ lọt khác biệt (dòng 18); ghi D7; sửa §6 phần C.
- 2026-12-26, vòng 8. Owner: "ĐÚng:  danh sách việc lỗi thời". Shaper: ghi D8, viết khối Hand-off, đưa lên main và gửi câu duyệt cuối.

## 6. Thiết kế đã chốt {#design}

### A. Giới hạn mới của discover (D1)

Trước khi bật discover cho hàng X, keeper đếm các thảo luận `settled` chưa có kế hoạch nào nêu tên và đứng trước X trong thứ tự kéo việc. Đủ 5 thì giữ X lại với một mã lý do riêng, không gửi câu hỏi nào và không trừ lượt của X. Hàng gấp đứng đầu thứ tự nên vẫn được discover ngay. Giới hạn dùng chung cho `coding/discover` và `coding/investigate`, như `supervisor.maxDiscoveries` hôm nay. Vì đang có 178 thảo luận chờ, phần lớn discover sẽ dừng ngay khi bản này chạy.

### B. Workflow đóng việc lỗi thời (D2, D8)

Tên: `coding/close-obsolete`. Mỗi thứ có đúng một chỗ:

| Thứ | Chỗ đặt |
|---|---|
| Quy trình: các bước, ai làm, khi nào dừng | `domains/coding/workflows/close-obsolete.yaml` |
| Quy định: thế nào là lỗi thời, bằng chứng nào được chấp nhận, khi nào cấm tự đóng | một task-spec của workflow đó; các chỗ khác chỉ trỏ tới |
| Logic: kiểm đủ điều kiện rồi mới ghi trạng thái | host Rust, qua cửa backlog sẵn có; worker chỉ đọc, không tự đóng |

**Các bước.** (1) Discover có thêm kết luận thứ ba, `obsolete`, kèm bằng chứng; kết luận này dẫn sang workflow mới. (2) Một worker khác, không phải worker đã kết luận, được giao tìm cách bác bỏ. (3) Đồng ý thì host đóng hàng, ghi lý do và bằng chứng. Không đồng ý hoặc không chắc thì chuyển sang shaper như hôm nay. (4) Hàng đã đóng vào danh sách trong báo cáo của Miu.

**Được tự đóng khi:**
- thứ hàng nhắc tới đã bị xoá, nêu được commit xoá, và lỗi đó không còn ở phần thay thế: đóng `wontfix`;
- hàng trùng với một hàng còn mở: gộp vào hàng đó;
- việc đã làm xong và có kế hoạch `done` nhận nó: đóng `done` qua kế hoạch đó.

**Không bao giờ tự đóng khi:** hàng còn một lựa chọn về hướng; hàng ghi lệnh hoặc lời của owner; hàng đang có người giữ hoặc có kế hoạch nháp, sẵn sàng hay đang chạy; việc đã làm xong nhưng không có kế hoạch nào nhận.

**Mở lại.** `wontfix` là trạng thái cuối: muốn làm lại thì tạo hàng mới, liên kết tới hàng cũ.

```mermaid
flowchart LR
  D[Discover] -- đủ rõ --> P[Chờ planner, tối đa 5 đứng trước]
  D -- cần người --> S[Shaper hỏi owner]
  D -- lỗi thời, có bằng chứng --> V[close-obsolete: worker thứ hai tìm cách bác bỏ]
  V -- đồng ý --> C[Host đóng hàng] --> R[Danh sách trong báo cáo của Miu]
  V -- không chắc --> S
```

### C. Tên và adapter của discover (D3 đến D7)

Discover khai một lần, ở lớp trên adapter: vai và tên việc (`discover`, `<id item>-<tên ngắn>`), quyền chỉ đọc, không tương tác, tự dọn khi kết thúc. Adapter chỉ thi hành: herdr vẽ tên thành nhãn pane, cli ghi tên đó vào bản ghi lượt chạy. Config chọn adapter ưu tiên là herdr; không dùng được thì lùi về cli. Không có nhánh mã nào riêng cho "discover trên herdr".

- Discover mặc định chạy trong pane herdr, kể cả khi keeper bật nó; không có herdr thì chạy ẩn như hôm nay (D6). Dùng chế độ pane sẵn có, không xây chế độ mới.
- Pane mang nhãn `discover: p-p2fgejsyoe-related-names` và tự đóng khi lượt chạy kết thúc, kể cả khi lỗi; nhật ký vẫn còn trong thư mục lượt chạy. Lượt chạy không hỏi, không chờ người và không dừng ở hộp hỏi quyền nào (D4). Vẫn chỉ đọc, vẫn trong sandbox.
- Cùng luật đó cho `investigate: <tên>` (hàng loại bug) và `close-obsolete: <tên>` (lượt kiểm thứ hai của phần B).
- Thư mục thảo luận do discover tạo bỏ chữ `discover`, dùng tên chung `<id item>-<tên ngắn>`. Nhờ vậy tab của planner là `planner: <cùng tên>` và của shaper là `shaper: <cùng tên>`: cùng việc thì cùng tên, vai thì khác nhau.
- Nhãn tab của mọi vai dùng cùng thứ tự này; đổi dòng "Nhãn tab herdr" trong §6 của `ds-zbaxjxckhe`.
- Tên đã có không đổi.

### D. Quy trình hôm nay (đã đối chiếu với mã)


1. **Cái gì bật.** Bộ chạy nền (keeper) tự bật, không cần người. Điều kiện: hàng còn mở, `ceiling` từ `plan` trở lên, chưa có kế hoạch nháp, sẵn sàng hay đang chạy, và chưa có thảo luận nào (`preparation`, `packages/supervision/rust/src/pull_order.rs`). Hàng loại bug đi `coding/investigate` thay cho `coding/discover`.
2. **Thứ tự.** Theo thứ tự kéo việc chung của backlog.
3. **Giới hạn.** Tối đa 2 lượt cùng lúc; mỗi hàng tối đa 3 lượt bật, sau đó báo `round-cap` cho supervisor. Không có giới hạn theo ngày, theo token hay theo số thảo luận đang chờ.
4. **Chạy gì.** Lệnh `fgos workflow start <workflow> --item <hàng>`; một worker chỉ đọc, tự tra mã rồi trả kết luận. Host ghi thảo luận lên main.
5. **Kết quả.** Đủ rõ: thảo luận `settled`, chờ planner. Không đủ: thảo luận `open`, một shaper được bật và shaper hỏi owner. Lỗi: case để mở, lần sau chạy tiếp. Discover không bao giờ tự đóng một hàng.

```mermaid
flowchart TD
  A[Hàng backlog có ceiling từ plan trở lên] --> K{Keeper: đang chạy dưới 2 lượt?}
  K -- chưa tới lượt --> A
  K -- có --> D[Discover: worker chỉ đọc]
  D -- đủ rõ: 223 --> S[settled]
  D -- không đủ: 70 --> O[open: shaper hỏi owner]
  D -- lỗi --> K
  S --> P{Lead và planner đang chạy dưới 2?}
  P -- không: 177 đang chờ --> S
  P -- có --> PL[Planner]
```

**Chi phí đo được trên máy này (23 đến 25/12).** 231 case, 270 lượt chạy worker, 185 case đóng được; khoảng 85 lượt không cho ra kết quả. Trung bình 119.000 token không cache mỗi lượt, tổng khoảng 32 triệu (269 lượt có số đo), nên phần không ra kết quả ước khoảng 10 triệu. Trung vị một case 1 phút 39 giây.

## 7. Danh mục hạng mục / task {#tasks}

### Giới hạn discover theo hàng chờ {#task-waiting-limit}

Mục tiêu: §6 phần A. D1. Độc lập với hạng mục dưới. Kiểm nháp: `cargo test -p fgos max_discoveries` cùng test mới: 5 thảo luận đứng trước thì giữ, 4 thì bật, hàng gấp đứng đầu vẫn bật.

### Workflow đóng việc lỗi thời {#task-close-obsolete}

Mục tiêu: §6 phần B. D2. Kiểm nháp: test cho từng loại được đóng, từng loại cấm đóng, và trường hợp worker thứ hai không đồng ý.

### Pane và tên của discover {#task-discover-pane}

Mục tiêu: §6 phần C. D3 đến D7. Dùng luật tên chung của `p-p2fgejsyoe` (thiết kế đã chốt, chưa có kế hoạch); planner quyết làm chung hay làm sau hàng đó. Kiểm nháp: test nhãn `discover: <id>-<tên ngắn>` không bị cắt mất tên ngắn; keeper bật discover thì có pane; pane tự đóng cả khi xong lẫn khi lỗi; không có herdr thì chạy ẩn; một lượt thật chạy hết trong pane mà không dừng hỏi quyền; cùng một hàng chạy trên hai adapter cho cùng tên, cùng quyền, cùng cách kết thúc; thư mục thảo luận mới không còn chữ `discover`; chỉ vai discover có chữ `discover` trong nhãn.

### Lỗi đã có hàng riêng, không thuộc thiết kế này {#task-known-defects}

`p-gz2qpukixw` và `p-vyyysk5zw4` (trùng nhau), `p-cqzv55d2w6`, `p-snxmbqhdd3`, `p-7l46do3egp`, `p-la6ia2vyvh`, `p-r4hph2ip6z`, `p-dn7fygs5ae`.
