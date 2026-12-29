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
| 6 | Không ngủ quên | tạm chốt cách làm, còn hở một chỗ | Chờ bằng lệnh chạy nền như `fgos ticket wait`: có chuyện mới hoặc hết nhịp thì lệnh thoát và phiên được đánh thức. Chỗ hở: phiên quên bật lại lệnh chờ. Đề xuất: khi việc canh còn hạn mà không có lệnh chờ nào chạy, hook lúc kết thúc lượt từ chối cho dừng một lần (hook này đã biết làm vậy với cuộc nói chuyện chưa ghi, session-host spec 8.11) |
| 7 | Bị thay phiên giữa chừng | tạm chốt | Phiên đang chờ trông như rảnh nên keeper có thể thay phiên khi có release mới. Bản bàn giao đã chép việc nền đang chạy; phiên kế phải bật lại lệnh chờ và đọc tiếp file ghi chép |
| 8 | Nhịp quét | tạm chốt: 15 phút, đổi được khi gọi | Chuyện mới thì thức ngay, nhịp chỉ là lưới đỡ. Đảo lại nếu báo cáo cho thấy sót việc |
| 9 | Model | tạm chốt: mức `standard`, như coach | Phán đoán chính là đối chiếu bằng chứng. Nâng mức nếu báo cáo sai nhiều. Cấu hình ở `runner.personas`, không viết cứng |
| 10 | "Cập nhật backlog" tới đâu | tạm chốt | Mở dòng mới, nối liên kết, sửa lời văn của dòng. Không đổi trạng thái, không nhận việc, không import: đó là việc của người đang làm |
| 11 | Khi nào dừng | tạm chốt | Người gọi nêu đối tượng canh và hạn (giờ hoặc "tới khi plan X xong"). Hết hạn thì viết báo cáo, land, dừng |
| 12 | `session list` và `supervisor plans` bị từ chối `reply-too-large` từ trong sandbox | rõ, việc của dòng khác | Gặp lại hôm nay (82.202 và 75.745 byte, trần 60.000). Đã có `p-ygiuqi3y2e` và `p-3zmm5jihmg`. Lệnh chụp phải tự giữ câu trả lời dưới trần |
| 13 | Màn hình của worker (không phải phiên head) | chưa kiểm | `session read` nhận vai, handle hoặc slot key; chưa thử với worker. Đường khác đã đọc được: `stdout.log`, `result.json`, `supervisor.log` trong `.fgos/assignments` |

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Observer chỉ chạy khi được yêu cầu, không tự chạy mặc định. |
| D2 | Đọc được mọi thứ; không ghi vào chỗ của người khác; được viết báo cáo, ghi và cập nhật backlog và friction. |
| D3 | Trong lúc đang được giao thì không được ngủ quên: có lệnh chờ đánh thức khi có chuyện đáng xem hoặc hết nhịp quét. |
| D4 | Observer không gỡ tắc; nó ghi nhận và báo supervisor hoặc owner. |
| D5 | Hạn chế viết code, không cấm; dự kiến chỉ một lệnh chụp toàn cảnh kèm chế độ chờ. |
| D6 | Làm rõ D2: observer chạy trong sandbox, chỉ đọc màn hình mọi phiên và transcript của dự án này; số liệu máy do lệnh chụp phía host đưa vào. Không mở file đăng nhập, dự án khác, hay quyền gõ vào phiên khác. Owner trả lời A cho `q-sateqsc5jb`. |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm vai này không; chốt chỉ hoạt động khi được yêu cầu.
- 2026-12-29 (vòng 1): shaper khảo sát coach, watcher, bảng quyền, các lệnh đọc và thử chúng từ trong sandbox. Mở Q1 về
  quyền đọc. Các điểm 2 tới 11 chọn tạm.
- 2026-12-29 (vòng 2): owner trả lời A cho Q1 (`q-sateqsc5jb`) trong chat.

## 6. Thiết kế đã chốt {#design}

Bản tạm sau vòng 2. Quyền đọc đã chốt (D6); các phần còn lại dựa trên điểm chọn tạm ở mục 3.

Owner (hoặc thư ký thay owner) mở observer, nêu canh cái gì và tới khi nào. Observer chụp toàn cảnh, ghi điều đáng chú ý,
rồi bật lệnh chờ ở nền. Lệnh chờ chạy phía host, thoát khi có chuyện mới hoặc hết nhịp quét. Observer thức, đi xem tận nơi
(màn hình phiên, hồ sơ lượt chạy, log), phân biệt điều đã kiểm với điều đoán, rồi ghi: friction cho trở ngại, dòng backlog
cho việc cần sửa, báo cáo cho phần còn lại. Việc đang tắc thì báo supervisor hoặc owner, không tự gỡ.

```mermaid
flowchart LR
  O[Owner hoặc thư ký] -->|canh gì, tới khi nào| B[Observer]
  B --> C[Chụp toàn cảnh]
  C --> D[Xem tận nơi, ghi friction / backlog / báo cáo]
  D -->|việc đang tắc| S[Supervisor hoặc owner]
  D --> W[Lệnh chờ chạy nền]
  W -->|chuyện mới hoặc hết nhịp| C
  D -->|hết hạn| R[Báo cáo cuối, dừng]
```

Ba phần phải làm: persona và skill; hàng quyền cùng sandbox; mở rộng cái nhìn `--attention` kèm chế độ chờ.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; điền khi owner soát xong các điểm chọn tạm ở mục 3.
