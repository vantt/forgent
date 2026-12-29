---
id: ds-avdi52hegu
title: "Observer theo yêu cầu: nhìn mọi agent đang chạy, ghi nhận sự việc, không đụng việc của người khác"
status: open
domain: coding
source:
  - p-xtoff5w3za
created: 2026-12-29
---

discussion: open

## Hand-off

**Kết quả.** Owner gọi observer khi có thứ cần quan sát. Nó ghi lại vấn đề đúng lúc phát sinh, đưa ra một báo cáo gọn dễ
dùng, không đụng vào việc đang canh, không ngủ quên trong hạn, và tự biến mất khi xong.

**Ràng buộc.** Chỉ chạy khi được gọi (D1). Trong sandbox, quyền đọc theo D6. Chỉ ghi nhận (D7). Keeper giữ giờ (D13).
Dùng lại cửa có sẵn (D12). Thuộc core, chạy cho mọi domain (D15). Không lời riêng của owner trong file git theo dõi.

**Không làm.** Không sửa, không gỡ tắc, không gõ vào phiên khác, không đề nghị cách sửa. Không chạy thường trực. Không
xem dự án khác. Không báo ra điện thoại ở đợt này. Không sửa các vấn đề đêm 28 và 29/12.

**Tiêu chí nghiệm thu**

1. [core] Không có việc canh thì không có phiên observer nào, và keeper không gọi model cho nó.
2. [core] Observer kết thúc lượt mà không hẹn gì vẫn được gọi dậy khi có chuyện mới, và chậm nhất sau nhịp tự soát.
3. [core] Phiên observer bị tắt giữa hạn thì được mở lại, đọc tiếp sổ cũ, không mất mục nào.
4. [core] Gọi hai lần không dậy thì màn hình owner có báo động, dù observer đã chết.
5. [core] Chuyện mới được cất kèm giờ, trạng thái và phần cuối màn hình trước khi model thức.
6. [core] Quyền từ chối observer gõ vào phiên khác, đổi trạng thái backlog, nhận việc và ghi ngoài chỗ của nó.
7. [core] Báo cáo theo khuôn mục 6: vấn đề trùng được gộp, điều đã kiểm tách khỏi điều đoán, có bằng chứng.
8. [core] Việc canh chỉ bị xoá sau khi báo cáo đã lên main.
9. [core] Một lần nhìn có đủ lượt chạy, phiên, ticket, câu hỏi mở, thư chưa đọc và số liệu máy, đọc được từ sandbox.
10. [core][live-proof: supervisor] Trên bản đã kích hoạt, một lần canh thật đi hết từ giao việc tới báo cáo, trong đó phiên
    bị tắt một lần.
11. [debt-ok] Báo cáo ghi số token và số lượt thức của lần canh.

**Còn mở, không chặn.** Màn hình worker có đọc được bằng `session read` không (điểm 13); máy owner đã bật thông báo nổi của
herdr chưa (điểm 18). Domain: coding là loại việc; sản phẩm nằm ở core (D15). Nguồn: `p-xtoff5w3za`.

# Observer theo yêu cầu

## 1. Trạng thái hiện tại

Sau 6 vòng ngày 2026-12-29, thảo luận đã đủ để duyệt. Không cần dựng hệ thống mới: phần lớn là nối và mở rộng cửa sẵn có.

- **Đã chốt:** D1 tới D16 (mục 4). Quyền đọc do owner chọn ở `q-sateqsc5jb`.
- **Đang chờ:** owner duyệt kết quả và tiêu chí nghiệm thu ở phần Hand-off.
- **Còn mở, không chặn:** điểm 13 và 18 ở mục 3.
- **Domain:** `coding` ở đầu file là loại việc (sửa code fgOS). Sản phẩm là năng lực của core (D15).

## 2. Mục tiêu & đề bài

Một vai chuyên ngồi quan sát các tiến trình khi owner gọi: đọc được mọi thứ, không ghi vào chỗ của người khác, viết báo cáo,
ghi và cập nhật backlog và friction. Nó cần công cụ nhìn vào mọi loại agent đang chạy và không được ngủ quên trong lúc đang
được giao. Hạn chế viết code, không cấm.

Bằng chứng từ đêm 28 và 29/12 (quan sát bằng tay): hai lần ngừng canh nhiều giờ, sót một seat timeout, báo sai là không có câu
hỏi cho owner, phải ghép trạng thái từ màn hình phiên, hồ sơ lượt chạy, log ticket, câu hỏi, git và tải máy. Danh sách vấn đề đã
thấy ở cuối plans/reports/analysis-261225-0824-lead-workflow-design-review.md.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Hiện nghĩ gì, dựa vào đâu |
|---|---|---|---|
| 1 | Quyền đọc: màn hình phiên khác, transcript | rõ, owner chọn A (`q-sateqsc5jb`); thành D6 | Bảng quyền (`packages/session-host/contracts/head-permissions.v1.json`) chỉ cho supervisor và thư ký `session read`; transcript chỉ mở cho coach (owner chọn A ở `q-njdhpfyb64`). Cả hai là ranh giới tin cậy nên không tự quyết |
| 2 | Lời riêng của owner trong báo cáo | tạm chốt | Theo luật có sẵn của coach (CA-D4, `ds-abplbwphmm`): file git theo dõi chỉ ghi mã, chữ ký lỗi, đường dẫn và số dòng; nguyên văn nằm ở thư mục nháp riêng không vào git; chi tiết friction riêng tư dùng `--private-detail` |
| 3 | Số liệu máy (đĩa `/tmp`, tải) | tạm chốt | Trong sandbox `/tmp` là bản riêng (đo: 44 % của ổ gốc, không phải `/tmp` của máy) và chỉ thấy 7 mục tiến trình. Tải máy thì đọc được. Vậy lệnh chụp phải chạy phía host và trả số về, không nới sandbox |
| 4 | Persona mới hay chế độ của coach | tạm chốt: persona mới | Coach chạy một lượt rồi dừng, watcher tự gọi, tối đa 3 vấn đề. Observer chỉ chạy khi được gọi, ngồi lâu, ghi mọi việc. Gộp thì một vai có hai luật dừng ngược nhau. Phase thêm coach là 15 file, 540 dòng (`f271452d2b`), nhiều file là bản sinh |
| 5 | Lệnh chụp toàn cảnh đặt ở đâu | tạm chốt: mở rộng cái có sẵn | `fgos dispatch inspect --attention --since <T>` đã gom các lượt chạy cần người xem trên mọi worktree. Thử thật từ 20:00 ngày 28/12: có cả lượt timeout mà người quan sát tay đã sót. Thiếu: phiên, ticket, câu hỏi mở, thư chưa đọc, số liệu máy. Mất 10,5 giây một lần |
| 6 | Không ngủ quên | tạm chốt lại (vòng 3) | Bỏ cách cũ (agent tự bật lệnh chờ nền, hook nhắc một lần): vẫn trông vào trí nhớ của agent, đúng chỗ owner thấy hỏng. Cách mới: việc canh là một bản ghi (canh gì, tới khi nào) và keeper giữ giờ. Keeper là việc định kỳ 60 giây một lần, không dùng model, đang chạy thật trên máy này; nó đã biết gõ lời gọi vào phiên rảnh có thư chưa đọc (`nudge_idle_heads`). Mở rộng đúng luật đó: có chuyện mới hoặc tới nhịp thì gọi observer; phiên đã chết thì mở lại; gọi hai lần không dậy thì báo owner (D7). Hở còn lại: máy hoặc keeper dừng thì không ai gọi; tài khoản hết hạn mức thì gọi cũng không dậy, phải báo owner |
| 7 | Bị thay phiên giữa chừng | tạm chốt | Bản ghi việc canh nằm ngoài phiên, nên phiên kế nhận tiếp mà không cần ai nhớ; nó đọc bản ghi và file ghi chép |
| 8 | Nhịp quét và chi phí | tạm chốt lại (vòng 3) | Máy xem mỗi phút, không tốn token. Model chỉ thức khi có chuyện mới, cộng một lượt tự soát mỗi 60 phút cho thứ máy không biết nhận ra (trước đề xuất 15 phút). Chi phí token mỗi lượt thức chưa đo |
| 9 | Model | tạm chốt: mức `standard`, như coach | Phán đoán chính là đối chiếu bằng chứng. Nâng mức nếu báo cáo sai nhiều. Cấu hình ở `runner.personas`, không viết cứng |
| 10 | "Cập nhật backlog" tới đâu | tạm chốt | Mở dòng mới, nối liên kết, sửa lời văn của dòng. Không đổi trạng thái, không nhận việc, không import: đó là việc của người đang làm |
| 11 | Khi nào dừng | tạm chốt lại (vòng 3) | Bản ghi luôn có hạn; không nêu thì 4 giờ. Dừng sớm khi thứ được canh đã xong, hoặc 2 giờ liền không có gì mới. Dừng là viết báo cáo, land, đóng phiên và xoá việc canh, nên không để lại gì chạy. Không có việc canh thì không có phiên nào |
| 12 | `session list` và `supervisor plans` bị từ chối `reply-too-large` từ trong sandbox | rõ, việc của dòng khác | Gặp lại hôm nay (82.202 và 75.745 byte, trần 60.000). Đã có `p-ygiuqi3y2e` và `p-3zmm5jihmg`. Lệnh chụp phải tự giữ câu trả lời dưới trần |
| 13 | Màn hình của worker (không phải phiên head) | chưa kiểm | `session read` nhận vai, handle hoặc slot key; chưa thử với worker. Đường khác đã đọc được: `stdout.log`, `result.json`, `supervisor.log` trong `.fgos/assignments` |
| 14 | Ghi ngay lúc phát hiện | tạm chốt cách làm | Hai lớp. Lớp máy: lúc keeper thấy chuyện mới, nó cất luôn sự kiện, giờ, trạng thái liên quan và phần cuối màn hình, trước khi model kịp thức. Lớp observer: thêm mục vào sổ ghi ngay khi thấy, trước khi tìm hiểu tiếp; mỗi mục có giờ, đối tượng, điều thấy tận mắt, bằng chứng, điều chỉ đoán |
| 15 | Không mất báo cáo | rõ (D8, D10) | Sổ ghi nằm trên đĩa, ngoài phiên, chỉ thêm không sửa, ở thư mục nháp riêng ngoài git (`.fgos/observe/private/<persona>/`, chỗ coach đang dùng). Báo cáo dựng từ sổ, land một lần lúc kết thúc; phiên chết thì phiên kế dựng tiếp. Việc canh chỉ được xoá sau khi báo cáo đã lên main. Hở: sổ chỉ nằm trên một máy cho tới lúc land |
| 16 | Dòng backlog có làm lệch việc đang canh không | tạm chốt | Mở dòng giữa chừng có thể khiến phiên khác nhảy vào sửa. Vậy trong lúc canh chỉ ghi sổ và friction; dòng backlog mở lúc viết báo cáo cuối, chỉ nêu vấn đề và bằng chứng |
| 17 | Thế nào là nghiêm trọng | tạm chốt | Mất hoặc sắp mất dữ liệu; main hỏng; lộ bí mật; nhiều phiên cùng đứng; hoặc việc đang đứng chỉ vì chờ owner. Còn lại nằm trong báo cáo |
| 18 | Báo trên màn hình bằng gì | tạm chốt | Hai chỗ: thông báo nổi của herdr (`herdr notification show`, có tiêu đề, nội dung, âm thanh; keeper gọi được cả khi observer đã chết) và dòng đầu mỗi lượt của phiên observer, giữ tới khi owner nói đã biết. Mục luôn có trong sổ, nên lỡ thông báo không mất. Mặc định của herdr là tắt thông báo nổi (`ui.toast.delivery = "off"`), nên phải kiểm cấu hình máy trước khi tin |
| 19 | Dùng tạm khi chưa xây | gợi ý, chưa thử | Phiên mở tay chạy `/loop` có ghi khoảng giờ cố định (ví dụ `/loop 15m`): đồng hồ của Claude Code gọi lại đều, không cần agent nhớ. `/loop` không ghi giờ thì agent tự hẹn lượt sau, quên là ngủ. Phiên chết thì đồng hồ này mất theo |
| 20 | Báo cáo trông thế nào | rõ, D10; mẫu ở mục 6 | Hai file: sổ thô để không mất, báo cáo để dùng. Vấn đề rõ tới đâu thì chuyển vào báo cáo tới đó, ngay trong lúc canh; điều chưa rõ nằm riêng một mục |
| 21 | Keeper biết bằng gì, gọi bằng gì | rõ hướng, planner chốt chi tiết | Nhịp: `fgosd` phát mỗi 60 giây, việc `detect` ghi sự kiện, việc `keep` xử lý. Biết: sự kiện `detect` đã có (phiên mất, phiên im lâu, lượt chạy không có kết quả, plan đứng), cộng so sánh mới phải thêm (ticket đỏ hoặc quá lâu, câu hỏi mới, thư nằm lâu, đĩa và tải). Gọi: phiên rảnh thì gõ một dòng vào; đang bận thì để yên, sự kiện nằm chờ; chết thì mở lại. Sửa lời ở điểm 6: luật gọi có sẵn (`nudge_idle_heads`) chỉ gọi phiên có thư chưa đọc, và cấu hình hiện tại chờ 30 phút (2 x 900 giây), nên observer cần ngưỡng riêng. `--attention` mất 10,5 giây một lần: không chạy trọn mỗi phút, chỉ đọc phần thay đổi. `session-gone` và `head-gone` liệt kê persona bằng tên, phải thêm observer |
| 22 | Chuyện máy không nhận ra | rõ giới hạn | Worker vẫn bận nhưng loay hoay sai hướng thì không sinh sự kiện (như 22 phút build và test ở phase 04 đêm 28/12). Chỉ lượt tự soát định kỳ thấy được, nên có thể trễ tới 60 phút; owner rút ngắn nhịp này được khi giao việc canh |
| 23 | Ai ghi và gỡ phiếu canh (bản ghi việc canh) | rõ, D16 | Phiếu là công tắc: có phiếu còn hạn thì keeper gọi, không có thì không làm gì. Mở observer là host tạo sẵn phiếu với hạn mặc định, để không có khoảng hở khi observer quên ghi. Observer điền canh gì, tới khi nào, và tự gỡ khi xong. Hai chốt của máy: chỉ gỡ được khi báo cáo đã lên main (tiêu chí 8); không tự gia hạn quá hạn owner đã cho. Observer chết hoặc không gỡ thì keeper đóng khi hết hạn |

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Observer chỉ chạy khi được yêu cầu, không tự chạy mặc định. |
| D2 | Đọc được mọi thứ; không ghi vào chỗ của người khác; được viết báo cáo, ghi và cập nhật backlog và friction. |
| D3 | Trong lúc đang được giao thì không được ngủ quên: có lệnh chờ đánh thức khi có chuyện đáng xem hoặc hết nhịp quét. |
| D4 | Observer không gỡ tắc; nó ghi nhận và báo supervisor hoặc owner. (Đã thay bằng D7.) |
| D5 | Hạn chế viết code, không cấm; dự kiến chỉ một lệnh chụp toàn cảnh kèm chế độ chờ. |
| D6 | Làm rõ D2: observer chạy trong sandbox, chỉ đọc màn hình mọi phiên và transcript của dự án này; số liệu máy do lệnh chụp phía host đưa vào. Không mở file đăng nhập, dự án khác, hay quyền gõ vào phiên khác. Owner trả lời A cho `q-sateqsc5jb`. |
| D7 | Thay D4. Observer chỉ ghi nhận, không tham gia giải quyết, vì tham gia làm lệch thứ đang quan sát. Chỉ chuyện nghiêm trọng hoặc đặc biệt mới báo, và báo cho owner, không báo supervisor. (Owner, chat 2026-12-29; phần không gỡ tắc đã giữ từ D4.) |
| D8 | Ghi vấn đề cùng chi tiết phát sinh ngay lúc phát hiện, và không được đánh mất báo cáo, là yêu cầu quan trọng nhất của vai này. (Owner, chat 2026-12-29.) |
| D9 | Chuyện nghiêm trọng báo owner trên màn hình trước. (Owner, chat 2026-12-29: "Báo anh thì báo trên màn hình trước".) |
| D10 | Khi vấn đề và chi tiết đã rõ thì phải viết vào báo cáo chỉnh chu, có thứ tự, dễ dùng. Sổ thô không thay được báo cáo. (Owner, chat 2026-12-29.) |
| D11 | Persona mới, không gộp vào coach; model mức `standard`, đổi bằng cấu hình (điểm 4, 9; giữ nguyên từ vòng 1). |
| D12 | Mở rộng cái nhìn `dispatch inspect --attention` sẵn có thay vì dựng cái nhìn thứ hai; số liệu máy do phía host đưa vào (điểm 3, 5; giữ từ vòng 1). |
| D13 | Việc canh là một bản ghi ngoài phiên; keeper giữ giờ, gọi dậy và mở lại phiên (điểm 6, 7; giữ từ vòng 3). |
| D14 | Backlog: mở dòng, nối liên kết, sửa lời văn; không đổi trạng thái, không nhận việc. Dòng mở lúc viết báo cáo cuối (điểm 10 từ vòng 1, điểm 16 từ vòng 4). |
| D15 | Observer thuộc core, không thuộc coding pack: persona ở `core/agents`, skill ở `core/skills`, chạy cho mọi domain. Kiến thức riêng của một nghề (ví dụ verify đỏ có phải do main đã đỏ sẵn) do pack của domain đó đóng góp dạng định nghĩa truy vấn, core không gọi tên domain nào. (Owner nêu, shaper đồng ý, chat 2026-12-29; cùng cách coach đang làm.) |
| D16 | Observer tự ghi và tự gỡ phiếu canh của nó; không cần lệnh riêng cho owner hay thư ký. Việc mở phiên observer tạo sẵn phiếu, và máy giữ hai chốt ở điểm 23. (Owner đề xuất, shaper đồng ý và thêm chốt, chat 2026-12-29.) |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm vai này không; chốt chỉ hoạt động khi được yêu cầu.
- 2026-12-29 (vòng 1): shaper khảo sát coach, watcher, bảng quyền, các lệnh đọc và thử chúng từ trong sandbox. Mở Q1 về
  quyền đọc. Các điểm 2 tới 11 chọn tạm.
- 2026-12-29 (vòng 2): owner trả lời A cho Q1 (`q-sateqsc5jb`) trong chat.
- 2026-12-29 (vòng 3): owner hỏi làm sao để nó sống; không muốn tiến trình mặc định luôn chạy vì tốn, chỉ chạy khi có gì mới cần quan sát, ổn rồi thì thôi; kinh nghiệm thấy nó chuyên ngủ quên. Shaper kiểm `fgos scheduler jobs`: việc `keep` bật, 60 giây một lần.
- 2026-12-29 (vòng 4): owner: không tham gia giải quyết, chỉ ghi nhận; ghi được vấn đề và chi tiết phát sinh ngay lúc phát hiện và không đánh mất báo cáo là quan trọng; nghiêm trọng và đặc biệt thì báo owner; tham gia sẽ làm lệch vấn đề.
- 2026-12-29 (vòng 5): owner: báo thì báo trên màn hình trước. Owner hỏi lại: làm sao để giữ observer sống.
- 2026-12-29 (vòng 6): owner: không để mất chi tiết, nhưng khi vấn đề đã rõ thì phải ghi vào báo cáo chỉnh chu; ghi tùm lum là khó dùng.
- 2026-12-29 (vòng 7): owner hỏi khi nào keeper biết mà gọi, bằng cơ chế nào. Shaper đọc code và trả lời ở điểm 21, 22; tiêu chí nghiệm thu không đổi.
- 2026-12-29 (vòng 8): owner: đây là kỹ năng của core, không phải của coding pack, shaper có thể debate. Shaper đồng ý, thêm một ranh giới: phần riêng của nghề do pack đóng góp (D15).
- 2026-12-29 (vòng 9): owner chưa hiểu chỗ keeper/fgosd: làm sao keeper biết lúc nào owner muốn dùng observer. Trả lời ở điểm 23.
- 2026-12-29 (vòng 10): owner đề xuất observer tự ghi và gỡ phiếu của nó cho gọn. Shaper đồng ý, thêm phiếu tạo sẵn lúc mở phiên và hai chốt (D16).

## 6. Thiết kế đã chốt {#design}

Bản sau vòng 6, chờ owner duyệt. Các con số (60 phút, 4 giờ, 2 giờ) là giá trị ban đầu, để trong cấu hình.

Owner (hoặc thư ký thay owner) mở observer và nói canh gì, tới khi nào. Mở phiên là có sẵn một phiếu canh nằm ngoài
phiên; observer điền phiếu, và tự gỡ khi báo cáo đã lên main (D16). Keeper
(việc định kỳ mỗi phút, không dùng model) so toàn cảnh với lần trước; có chuyện mới hoặc tới lượt soát thì gọi observer
dậy, phiên chết thì mở lại. Observer thức, xem tận nơi (màn hình phiên, hồ sơ lượt chạy, log), phân biệt điều đã kiểm với
điều đoán, ghi sổ và friction, rồi kết thúc lượt. Nó không phải nhớ gì để được gọi lần sau. Chuyện nghiêm trọng thì báo
owner; không tham gia giải quyết. Hết hạn, xong việc hoặc yên lâu thì nó báo cáo và biến mất.

Nó không gõ vào phiên khác, không nhắn cho agent đang được canh và không đề nghị ai sửa trong lúc canh (D7). Mỗi vấn đề
vào sổ ghi trên đĩa ngay lúc thấy (D8).

**Sổ và báo cáo (D8, D10).** Sổ thô chỉ thêm, theo giờ, để không mất gì. Báo cáo là bản để dùng: khi một vấn đề đã rõ,
observer viết nó vào báo cáo ngay trong lúc canh; nhiều lần gặp cùng một vấn đề gộp thành một mục. Báo cáo gồm:

1. Kết luận trong ba dòng: canh gì, từ giờ nào tới giờ nào, điều đáng biết nhất.
2. Bảng vấn đề, nặng trước: tên bằng lời thường, ảnh hưởng, số lần gặp, đã rõ nguyên nhân chưa, dòng backlog.
3. Mỗi vấn đề một mục cùng khuôn: chuyện gì xảy ra; phát sinh lúc nào, trong hoàn cảnh nào; ảnh hưởng (phút mất, việc
   đứng); bằng chứng (đường dẫn, mã); nguyên nhân, ghi rõ đã kiểm hay chỉ đoán.
4. Điều chưa rõ, để riêng.
5. Khoảng thời gian không canh được, nếu có.

Báo cáo không đề nghị cách sửa và không chép lời riêng của owner.

```mermaid
flowchart LR
  O[Owner hoặc thư ký] -->|canh gì, tới khi nào| V[(Bản ghi việc canh)]
  V --> K[Keeper, mỗi phút, không dùng model]
  K -->|không có gì mới| K
  K -->|chuyện mới: cất bằng chứng trước, rồi gọi| B[Observer thức một lượt]
  B --> D[Xem tận nơi, ghi sổ và friction ngay]
  D -->|chỉ chuyện nghiêm trọng| S[Owner]
  D -->|hết lượt| K
  K -->|hết hạn, xong, hoặc yên 2 giờ| R[Dựng báo cáo từ sổ, land, mở dòng backlog, rồi mới xoá việc canh]
  K -->|gọi hai lần không dậy| S
```

Năm phần phải làm: sổ ghi và báo cáo; persona và skill; hàng quyền cùng sandbox; mở rộng cái nhìn `--attention` cho đủ nguồn; bản ghi việc
canh cùng luật gọi dậy của keeper.

## 7. Danh mục hạng mục / task {#tasks}

Một plan, bốn mảnh. Planner quyết thứ tự và footprint. Vùng `packages/supervision`, `head-permissions.v1.json` và
`apps/fgos/src/wiring` đang nằm trong footprint của plan đang chạy `261226-1826-allocator-ledger-and-board`: phải xếp sau
hoặc thoả thuận.

### Việc canh và luật gọi dậy {#task-watch-and-wake}
Bản ghi việc canh; keeper cất bằng chứng, gọi dậy, mở lại phiên, báo động màn hình, kết thúc. D3, D8, D9, D13.
Kiểm nháp: `cargo test -p fgos-supervision`.

### Cái nhìn toàn cảnh {#task-one-view}
Thêm phiên, ticket, câu hỏi mở, thư chưa đọc và số liệu máy vào `--attention`; câu trả lời dưới trần 60.000 byte. D12.
Kiểm nháp: `fgos dispatch inspect --attention --since <giờ>` từ trong sandbox của observer.

### Persona, quyền và sandbox {#task-persona-and-grant}
Persona ở `core/agents`, hàng quyền, dùng lại grant `project-transcripts`, spec và doctor. D2, D6, D7, D11, D14.
Kiểm nháp: `cargo test -p fgos-session-host --test permissions`.

### Skill, sổ và báo cáo {#task-skill-and-report}
Đặt ở `core/skills`, không nhắc tên domain. Quy trình một lượt thức, khuôn sổ và báo cáo, thế nào là nghiêm trọng.
D7, D8, D10, D15.
Kiểm nháp: một lần canh thật, đọc báo cáo.
