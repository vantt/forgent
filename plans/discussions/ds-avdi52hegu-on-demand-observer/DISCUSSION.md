---
id: ds-avdi52hegu
title: "Observer theo yêu cầu: nhìn mọi agent đang chạy, ghi nhận sự việc, không đụng việc của người khác"
status: settled
domain: coding
source:
  - p-xtoff5w3za
created: 2026-12-29
planner: head:planner-ds-avdi52hegu
host: fg-server2-jdp2bv
---

discussion: open

## Hand-off

**Kết quả.** Owner gọi observer khi có thứ cần quan sát. Nó ghi lại vấn đề đúng lúc thấy, đưa ra một báo cáo gọn dễ dùng,
không đụng vào việc đang canh, không ngủ quên trong hạn, và dừng khi xong. Chạy được trên nhiều loại CLI. Làm bằng persona,
skill, một dòng cấu hình và cơ chế sẵn có; chỉ một hàng quyền phải biên dịch.

**Ràng buộc.** Chỉ chạy khi được gọi (D1). Trong sandbox, quyền đọc theo D6. Chỉ ghi nhận (D7). Thuộc core (D15). Không
thêm cơ chế hay lệnh mới (D17). Không phụ thuộc công cụ riêng của một CLI (D18). Không lời riêng của owner trong file git theo dõi.

**Không làm.** Không sửa, không gỡ tắc, không gõ vào phiên khác, không đề nghị cách sửa. Không chạy thường trực. Không
xem dự án khác. Không sửa code keeper, scheduler, hộp thư hay `--attention`.

**Tiêu chí nghiệm thu**

1. [core] Không ai mở observer thì không có phiên observer nào chạy và không tốn lượt model nào.
2. [core] Observer kết thúc lượt mà không hẹn gì vẫn được bộ hẹn giờ của fgOS gọi lại, lặp chừng nào phiên còn sống.
3. [core] Phiên thay thế, hoặc phiên mở lại sau khi phiên cũ chết, được gọi như cũ và viết tiếp sổ cũ, không mất mục đã ghi.
4. [core] Vấn đề được ghi vào sổ trên đĩa trước khi observer tìm hiểu tiếp.
5. [core] Quyền từ chối observer gõ vào phiên khác, đổi trạng thái backlog, nhận việc và ghi ngoài chỗ của nó; cho nó xem
   màn hình phiên khác và transcript của dự án.
6. [core] Báo cáo theo khuôn mục 6: vấn đề trùng được gộp, điều đã kiểm tách khỏi điều đoán, có bằng chứng.
7. [core] Skill buộc thứ tự lúc kết thúc: land báo cáo, rồi mới xin đóng phiên.
8. [core] Skill và persona nằm ở core, không nhắc tên domain nào, và không bước bắt buộc nào cần công cụ riêng của một CLI.
9. [core][live-proof: supervisor] Trên bản đã kích hoạt, một lần canh thật đi hết từ lúc mở tới báo cáo, trong đó phiên bị
   tắt một lần và một chuyện nghiêm trọng hiện được trên màn hình owner; và một CLI khác Claude Code được gọi dậy ít nhất hai
   nhịp liền.
10. [debt-ok] Báo cáo ghi số token và số lượt thức của lần canh.

**Còn mở, không chặn.** Chưa thử: việc hẹn giờ gửi thư cho observer, và observer chạy bằng CLI khác Claude Code. Domain: coding là loại việc; sản phẩm nằm ở core. Nguồn: `p-xtoff5w3za`.

# Observer theo yêu cầu

## 1. Trạng thái hiện tại

Vòng 11 (2026-12-29): owner yêu cầu soát lại, chỗ nào không cần code thì dùng cơ chế sẵn có và hướng dẫn. Kết quả: bản ghi
việc canh, luật mới của keeper và phần mở rộng `--attention` đều bỏ được. Thứ phải code còn một hàng quyền.
Vòng 12: owner muốn không phụ thuộc Claude; đồng hồ chuyển từ phiên Claude Code sang bộ hẹn giờ và hộp thư của fgOS (D18).

- **Đã chốt:** các quyết định còn hiệu lực ở mục 4 (D4, D12, D13, D16 đã bị thay).
- **Đang chờ:** owner duyệt tiêu chí nghiệm thu mới ở phần Hand-off.
- **Domain:** `coding` ở đầu file là loại việc (sửa code fgOS). Sản phẩm là năng lực của core (D15).

## 2. Mục tiêu & đề bài

Một vai chuyên ngồi quan sát các tiến trình khi owner gọi: đọc được mọi thứ, không ghi vào chỗ của người khác, viết báo cáo,
ghi và cập nhật backlog và friction. Nó cần công cụ nhìn vào mọi loại agent đang chạy và không được ngủ quên trong lúc đang
được giao. Hạn chế viết code, không cấm.

Bằng chứng từ đêm 28 và 29/12 (quan sát bằng tay): hai lần ngừng canh nhiều giờ, sót một seat timeout, báo sai là không có câu
hỏi cho owner, phải ghép trạng thái từ màn hình phiên, hồ sơ lượt chạy, log ticket, câu hỏi, git và tải máy. Danh sách vấn đề đã
thấy ở cuối plans/reports/analysis-261225-0824-lead-workflow-design-review.md.

## 3. Vấn đề rõ / chưa rõ

**Chỗ nào cần code, chỗ nào không**

| # | Nhu cầu | Dùng gì sẵn có | Code? |
|---|---|---|---|
| 1 | Đồng hồ gọi dậy, mọi CLI | Bộ hẹn giờ của fgOS cho dự án khai thêm việc bằng cấu hình (`scheduler.jobs`; `nightly-full-suite` đang dùng). Thêm một dòng: mỗi 15 phút chạy `fgos mailbox send --wake` tới `head:observer-watch`. Hộp thư gõ một dòng vào phiên rảnh, có sẵn cho Claude Code, Codex, agy, pi, omp (`adapters.v1.json`, `typedNudges`) | không, một dòng cấu hình |
| 2 | Lỡ một lần gọi | Keeper đã tự gõ lại cho phiên rảnh có thư chưa đọc (cấu hình hiện tại: sau 30 phút) | không |
| 3 | Bật và tắt | Phiên observer sống là bật: thư tới và nó thức. Không có phiên thì thư không gọi ai, không tốn model. Đầu sổ ghi canh gì, tới khi nào | không |
| 4 | Bị thay phiên giữa chừng | Thư gửi theo vai chứ không theo phiên, nên phiên kế tự nhận | không |
| 5 | Báo owner trên màn hình | Dòng đầu mỗi lượt của phiên observer, giữ tới khi owner nói đã biết. CLI nào có công cụ thông báo thì dùng thêm, không bắt buộc | không |
| 6 | Phiên chết | Watcher đã ghi `session-gone` cho mọi phiên mất, supervisor được gọi. Thêm một câu vào skill supervisor: sổ còn mở thì mở lại observer | không; thêm tên observer vào hai file định nghĩa `session-gone`, `head-gone` (JSON) cho ca phiên tự kết thúc |
| 7 | Nhìn toàn cảnh | Danh sách lệnh đọc trong skill: `dispatch inspect --attention`, `questions`, file ticket, file phiên, `/proc/loadavg` | không |
| 8 | Sổ, báo cáo, friction, backlog | Cửa sẵn có, khuôn viết trong skill | không |
| 9 | Vai và quy trình | `core/agents/observer.yaml`, `core/skills/fgos-observer` | không, là file khai báo |
| 10 | Xem màn hình phiên khác, đọc transcript, cấm đổi trạng thái | Một hàng `observer` trong `head-permissions.v1.json`, theo mẫu coach, thêm nhận thư (`mailbox: true`) và cấm gửi thư | **có**: file JSON nhưng biên dịch vào chương trình, nên cần test và một bản phát hành |

**Cái giá của việc không code**

| # | Mất gì | Chấp nhận vì |
|---|---|---|
| 11 | Phiên chết thì supervisor (có model) mở lại, không phải máy tự mở; supervisor hỏng thì không ai mở | Phiên chết hiếm hơn ngủ quên; sổ vẫn còn trên đĩa |
| 12 | Bằng chứng không được máy cất trước khi model thức; trễ tối đa một nhịp | CLI nào có công cụ theo dõi file (Claude Code có `Monitor`) thì dùng thêm để thức sớm, không bắt buộc |
| 13 | Thứ tự land báo cáo rồi mới đóng phiên chỉ là luật trong skill | Lỡ sai thì sổ vẫn còn |
| 14 | Mỗi nhịp tốn một lượt model dù không có gì mới | Lượt trống kết thúc ngay. Chi phí chưa đo |
| 15 | Không thấy đĩa `/tmp` của máy, vì sandbox có `/tmp` riêng | Ghi là điểm mù trong báo cáo |

Chỉ thêm code cho 11 tới 15 khi vài lần canh thật cho thấy chúng gây hại.

**Điểm khác**

| # | Điểm | Trạng thái | Nội dung |
|---|---|---|---|
| 16 | Lời riêng của owner | rõ | File git theo dõi chỉ ghi mã, đường dẫn, số dòng (CA-D4, `ds-abplbwphmm`); nguyên văn ở thư mục nháp ngoài git |
| 17 | Khi nào dừng | tạm chốt | Hết hạn (không nêu thì 4 giờ), thứ được canh đã xong, 2 giờ không có gì mới, hoặc owner bảo thôi |
| 18 | Thế nào là nghiêm trọng | tạm chốt | Mất hoặc sắp mất dữ liệu; main hỏng; lộ bí mật; nhiều phiên cùng đứng; việc đứng chỉ vì chờ owner |
| 19 | Backlog có làm lệch việc đang canh không | rõ, D14 | Dòng backlog chỉ mở lúc viết báo cáo cuối |
| 20 | Worker bận nhưng loay hoay sai hướng | rõ giới hạn | Không có thay đổi để máy báo; lượt soát theo nhịp mới thấy |
| 21 | `session list` bị từ chối `reply-too-large` | việc của dòng khác | `p-ygiuqi3y2e`, `p-3zmm5jihmg`. Đọc thẳng file phiên trong `.fgos/runtime/session-rotation` |
| 22 | Giới hạn của hộp thư | rõ | Một người gửi chỉ gọi được một phiên 50 lần, tức khoảng 12 giờ ở nhịp 15 phút; quá đó còn lưới đỡ ở điểm 2. Nhịp phải trên 10 phút, vì hộp thư giới hạn 5 lần gọi trong một đợt trao đổi và chỉ tính đợt mới sau 10 phút im |
| 23 | Đóng phiên | tạm chốt | `session finish` chỉ dành cho shaper và planner. Observer xong thì nhờ supervisor đóng qua `fgos supervisor raise`; chỉ xin đóng phiên, không báo vấn đề (D7) |
| 24 | Thư gửi khi không có observer | cần kiểm lúc làm | Vai đã từng có người giữ thì thư được giữ cho người kế, nên lần mở sau có thể thấy vài thư cũ. Vai chưa từng có thì lệnh bị từ chối và lượt hẹn ghi là lỗi: phải chắc doctor không báo động vì việc này |
| 25 | Transcript của CLI khác | rõ giới hạn | Quyền đọc hiện chỉ phủ transcript Claude Code; phiên CLI khác thì xem màn hình và hồ sơ lượt chạy |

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
| D12 | Mở rộng cái nhìn `dispatch inspect --attention` sẵn có thay vì dựng cái nhìn thứ hai; số liệu máy do phía host đưa vào (điểm 3, 5; giữ từ vòng 1). (Đã thay bằng D17.) |
| D13 | Việc canh là một bản ghi ngoài phiên; keeper giữ giờ, gọi dậy và mở lại phiên (điểm 6, 7; giữ từ vòng 3). (Đã thay bằng D17.) |
| D14 | Backlog: mở dòng, nối liên kết, sửa lời văn; không đổi trạng thái, không nhận việc. Dòng mở lúc viết báo cáo cuối (điểm 10 từ vòng 1, điểm 16 từ vòng 4). |
| D15 | Observer thuộc core, không thuộc coding pack: persona ở `core/agents`, skill ở `core/skills`, chạy cho mọi domain. Kiến thức riêng của một nghề (ví dụ verify đỏ có phải do main đã đỏ sẵn) do pack của domain đó đóng góp dạng định nghĩa truy vấn, core không gọi tên domain nào. (Owner nêu, shaper đồng ý, chat 2026-12-29; cùng cách coach đang làm.) |
| D16 | Observer tự ghi và tự gỡ phiếu canh của nó; không cần lệnh riêng cho owner hay thư ký. Việc mở phiên observer tạo sẵn phiếu, và máy giữ hai chốt ở điểm 23. (Owner đề xuất, shaper đồng ý và thêm chốt, chat 2026-12-29.) (Đã thay bằng D17; phần observer tự bật, tự tắt vẫn giữ.) |
| D17 | Dùng cơ chế sẵn có và hướng dẫn; chỉ code chỗ bắt buộc. Đồng hồ là đồng hồ của phiên, bật tắt do observer, phiên chết thì supervisor mở lại. Chỉ hàng quyền phải biên dịch. Thay D12, D13, D16 và phần số liệu máy của D6: tải máy đọc thẳng được, đĩa `/tmp` của máy là điểm mù. (Owner yêu cầu soát, chat 2026-12-29; duyệt cùng tiêu chí nghiệm thu mới.) (Phần đồng hồ của phiên đã thay bằng D18.) |
| D18 | Không phụ thuộc Claude, ít code, dùng harness sẵn có: bộ hẹn giờ của fgOS gửi thư đánh thức theo vai; công cụ riêng của từng CLI chỉ là phần thêm. Observer cần quyền nhận thư, không có quyền gửi. (Owner, chat 2026-12-29; duyệt cùng tiêu chí nghiệm thu.) |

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
- 2026-12-29 (vòng 11): owner: dò lại thiết kế, chỗ nào không cần code thì đừng nhét vào code, dùng cơ chế sẵn có, khai được doctrine thì tận dụng, chỗ nào phải code thì nói rõ. Kết quả ở mục 3. Số điểm của mục 3 được đánh lại từ vòng này; số nhắc ở các vòng trước và ở D11 tới D16 là số cũ.
- 2026-12-29 (vòng 12): owner: nên làm để không phụ thuộc Claude, nhưng ít code và dùng harness có sẵn. Shaper chuyển đồng hồ sang bộ hẹn giờ và hộp thư của fgOS.

## 6. Thiết kế đã chốt {#design}

Bản sau vòng 12, chờ owner duyệt.

Owner mở observer (hoặc bảo thư ký mở) và nói canh gì, tới khi nào. Observer viết điều đó vào đầu sổ. Bộ hẹn giờ của fgOS
cứ 15 phút gửi một thư đánh thức cho vai observer; hộp thư gõ một dòng vào phiên, CLI nào cũng nhận được. Observer không
phải nhớ hẹn lượt sau. Mỗi lượt: chụp toàn cảnh bằng các lệnh đọc sẵn có, so với lần trước, không có gì mới thì kết thúc
ngay. Có chuyện thì ghi sổ trước, rồi mới xem màn hình, log, transcript để hiểu; ghi friction; vấn đề đã rõ thì viết vào
báo cáo. Chuyện nghiêm trọng thì báo lên màn hình owner. Nó không gõ vào phiên khác, không nhắn agent đang được canh,
không nhờ ai sửa (D7).

Kết thúc: hoàn chỉnh báo cáo, land, mở dòng backlog, rồi nhờ supervisor đóng phiên.

```mermaid
flowchart LR
  O[Owner mở observer: canh gì, tới khi nào] --> A[Ghi đầu sổ]
  A --> Z((Phiên nằm im))
  T[Bộ hẹn giờ fgOS, 15 phút] -->|thư đánh thức theo vai| Z
  Z --> B[Chụp toàn cảnh]
  B -->|không có gì mới| Z
  B -->|có chuyện| C[Ghi sổ ngay, rồi tìm hiểu, viết vào báo cáo]
  C -->|chỉ chuyện nghiêm trọng| S[Màn hình owner]
  C --> Z
  B -->|hết hạn, xong, yên lâu, owner bảo thôi| R[Land báo cáo, mở dòng backlog, xin đóng phiên]
  Z -.->|phiên chết| W[Watcher ghi session-gone, supervisor mở lại, đọc tiếp sổ]
  W -.-> Z
```

**Sổ và báo cáo (D8, D10).** Sổ thô chỉ thêm, theo giờ, để không mất gì. Báo cáo là bản để dùng: khi một vấn đề đã rõ,
observer viết nó vào báo cáo ngay trong lúc canh; nhiều lần gặp cùng một vấn đề gộp thành một mục. Báo cáo gồm:

1. Kết luận trong ba dòng: canh gì, từ giờ nào tới giờ nào, điều đáng biết nhất.
2. Bảng vấn đề, nặng trước: tên bằng lời thường, ảnh hưởng, số lần gặp, đã rõ nguyên nhân chưa, dòng backlog.
3. Mỗi vấn đề một mục cùng khuôn: chuyện gì xảy ra; phát sinh lúc nào, trong hoàn cảnh nào; ảnh hưởng (phút mất, việc
   đứng); bằng chứng (đường dẫn, mã); nguyên nhân, ghi rõ đã kiểm hay chỉ đoán.
4. Điều chưa rõ, để riêng.
5. Khoảng thời gian không canh được, nếu có.

Báo cáo không đề nghị cách sửa và không chép lời riêng của owner.

## 7. Danh mục hạng mục / task {#tasks}

Một plan nhỏ, hai mảnh. `head-permissions.v1.json` và `core/watcher/**` nằm trong footprint của plan đang chạy
`261226-1826-allocator-ledger-and-board`: mảnh quyền phải xếp sau hoặc thoả thuận.

### Persona, skill và khuôn báo cáo {#task-persona-and-skill}
Không code. `core/agents/observer.yaml`, `core/skills/fgos-observer`, một dòng việc hẹn giờ, một câu trong skill supervisor, hai file định nghĩa
watcher, `npm run build:skills`. D1, D3, D7, D8, D9, D10, D11, D14, D15, D17, D18.
Kiểm nháp: `fgos agents list`, rồi một lần canh thật.

### Hàng quyền {#task-permission-row}
Phần phải biên dịch duy nhất: hàng `observer` cùng test. Không thêm dòng Rust nào ngoài test: quyền đọc transcript và chỗ ghi
sổ nháp `.fgos/observe/private/observer/` suy ra từ hàng này (`permissions.rs`). Kèm câu trong spec sandbox rằng grant `project-transcripts` có thêm observer.
D2, D6, D7.
Kiểm nháp: `cargo test -p fgos-session-host --test permissions`.
