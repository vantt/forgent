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

# Observer theo yêu cầu

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-29, shaper). Đã khảo sát những gì đang có. Kết luận: không cần dựng hệ thống mới. Phần lớn dữ liệu đã có
cửa đọc; thiếu ba thứ: quyền xem màn hình phiên khác, một lần nhìn gom đủ mọi nguồn, và chế độ chờ. Thiết kế tạm ở mục 6.

- Owner đã trả lời Q1 (`q-sateqsc5jb`): A, đọc màn hình mọi phiên và transcript của dự án, trong sandbox. Không còn câu hỏi mở.
- Vòng 3: owner nhấn mạnh không chạy thường trực vì tốn, và kinh nghiệm là nó hay ngủ quên. Đổi thiết kế: keeper giữ giờ và đánh thức, không trông vào agent tự nhớ (mục 3, điểm 6, 7, 8, 11).
- Vòng 4: owner chốt observer chỉ ghi nhận, không tham gia (D7), và ghi ngay, không mất báo cáo là quan trọng nhất (D8).
  Báo owner thì báo trên màn hình trước (D9).
- Vòng 5: owner hỏi lại làm sao giữ observer sống. Trả lời: không giữ phiên sống, giữ việc canh sống ngoài phiên (điểm 6);
  bản dùng tạm khi chưa xây ở điểm 19.
- Bước kế: owner soát các điểm chọn tạm 2 tới 11, rồi shaper điền mục 7 và tiêu chí nghiệm thu để xin duyệt.
- Các điểm khác ở mục 3 shaper đã chọn tạm, có lý do; chưa điểm nào thành quyết định.
- Domain: coding.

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
| 15 | Không mất báo cáo | tạm chốt cách làm | Sổ ghi nằm trên đĩa, ngoài phiên, chỉ thêm không sửa, ở thư mục nháp riêng ngoài git (`.fgos/observe/private/<persona>/`, chỗ coach đang dùng). Báo cáo cuối dựng từ sổ và land lên main; phiên chết thì phiên kế dựng tiếp. Việc canh chỉ được xoá sau khi báo cáo đã lên main. Hở: sổ chỉ nằm trên một máy cho tới lúc land |
| 16 | Dòng backlog có làm lệch việc đang canh không | tạm chốt | Mở dòng giữa chừng có thể khiến phiên khác nhảy vào sửa. Vậy trong lúc canh chỉ ghi sổ và friction; dòng backlog mở lúc viết báo cáo cuối, chỉ nêu vấn đề và bằng chứng |
| 17 | Thế nào là nghiêm trọng | tạm chốt | Mất hoặc sắp mất dữ liệu; main hỏng; lộ bí mật; nhiều phiên cùng đứng; hoặc việc đang đứng chỉ vì chờ owner. Còn lại nằm trong báo cáo |
| 18 | Báo trên màn hình bằng gì | tạm chốt | Hai chỗ: thông báo nổi của herdr (`herdr notification show`, có tiêu đề, nội dung, âm thanh; keeper gọi được cả khi observer đã chết) và dòng đầu mỗi lượt của phiên observer, giữ tới khi owner nói đã biết. Mục luôn có trong sổ, nên lỡ thông báo không mất. Mặc định của herdr là tắt thông báo nổi (`ui.toast.delivery = "off"`), nên phải kiểm cấu hình máy trước khi tin |
| 19 | Dùng tạm khi chưa xây | gợi ý, chưa thử | Phiên mở tay chạy `/loop` có ghi khoảng giờ cố định (ví dụ `/loop 15m`): đồng hồ của Claude Code gọi lại đều, không cần agent nhớ. `/loop` không ghi giờ thì agent tự hẹn lượt sau, quên là ngủ. Phiên chết thì đồng hồ này mất theo |

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Observer chỉ chạy khi được yêu cầu, không tự chạy mặc định. |
| D2 | Đọc được mọi thứ; không ghi vào chỗ của người khác; được viết báo cáo, ghi và cập nhật backlog và friction. |
| D3 | Trong lúc đang được giao thì không được ngủ quên: có lệnh chờ đánh thức khi có chuyện đáng xem hoặc hết nhịp quét. |
| D4 | Observer không gỡ tắc; nó ghi nhận và báo supervisor hoặc owner. |
| D5 | Hạn chế viết code, không cấm; dự kiến chỉ một lệnh chụp toàn cảnh kèm chế độ chờ. |
| D6 | Làm rõ D2: observer chạy trong sandbox, chỉ đọc màn hình mọi phiên và transcript của dự án này; số liệu máy do lệnh chụp phía host đưa vào. Không mở file đăng nhập, dự án khác, hay quyền gõ vào phiên khác. Owner trả lời A cho `q-sateqsc5jb`. |
| D7 | Thay D4. Observer chỉ ghi nhận, không tham gia giải quyết, vì tham gia làm lệch thứ đang quan sát. Chỉ chuyện nghiêm trọng hoặc đặc biệt mới báo, và báo cho owner, không báo supervisor. (Owner, chat 2026-12-29; phần không gỡ tắc đã giữ từ D4.) |
| D8 | Ghi vấn đề cùng chi tiết phát sinh ngay lúc phát hiện, và không được đánh mất báo cáo, là yêu cầu quan trọng nhất của vai này. (Owner, chat 2026-12-29.) |
| D9 | Chuyện nghiêm trọng báo owner trên màn hình trước. (Owner, chat 2026-12-29: "Báo anh thì báo trên màn hình trước".) |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm vai này không; chốt chỉ hoạt động khi được yêu cầu.
- 2026-12-29 (vòng 1): shaper khảo sát coach, watcher, bảng quyền, các lệnh đọc và thử chúng từ trong sandbox. Mở Q1 về
  quyền đọc. Các điểm 2 tới 11 chọn tạm.
- 2026-12-29 (vòng 2): owner trả lời A cho Q1 (`q-sateqsc5jb`) trong chat.
- 2026-12-29 (vòng 3): owner hỏi làm sao để nó sống; không muốn tiến trình mặc định luôn chạy vì tốn, chỉ chạy khi có gì mới cần quan sát, ổn rồi thì thôi; kinh nghiệm thấy nó chuyên ngủ quên. Shaper kiểm `fgos scheduler jobs`: việc `keep` bật, 60 giây một lần.
- 2026-12-29 (vòng 4): owner: không tham gia giải quyết, chỉ ghi nhận; ghi được vấn đề và chi tiết phát sinh ngay lúc phát hiện và không đánh mất báo cáo là quan trọng; nghiêm trọng và đặc biệt thì báo owner; tham gia sẽ làm lệch vấn đề.
- 2026-12-29 (vòng 5): owner: báo thì báo trên màn hình trước. Owner hỏi lại: làm sao để giữ observer sống.

## 6. Thiết kế đã chốt {#design}

Bản tạm sau vòng 4. Quyền đọc đã chốt (D6); các phần còn lại dựa trên điểm chọn tạm ở mục 3.

Owner (hoặc thư ký thay owner) giao một việc canh: canh gì, tới khi nào. Việc đó là một bản ghi nằm ngoài phiên. Keeper
(việc định kỳ mỗi phút, không dùng model) so toàn cảnh với lần trước; có chuyện mới hoặc tới lượt soát thì gọi observer
dậy, phiên chết thì mở lại. Observer thức, xem tận nơi (màn hình phiên, hồ sơ lượt chạy, log), phân biệt điều đã kiểm với
điều đoán, ghi sổ và friction, rồi kết thúc lượt. Nó không phải nhớ gì để được gọi lần sau. Chuyện nghiêm trọng thì báo
owner; không tham gia giải quyết. Hết hạn, xong việc hoặc yên lâu thì nó báo cáo và biến mất.

Nó không gõ vào phiên khác, không nhắn cho agent đang được canh và không đề nghị ai sửa trong lúc canh (D7). Mỗi vấn đề
vào sổ ghi trên đĩa ngay lúc thấy (D8), báo cáo cuối dựng từ sổ.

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

Chưa có; điền khi owner soát xong các điểm chọn tạm ở mục 3.
