---
id: ds-2codhmcri4
title: "Vai của watcher, keeper, supervisor: điều phối và gỡ tắc, không làm thay; quyền của agent"
status: open
source:
  - p-lhy2h66e5n
  - p-vnxp2iq4k3
  - p-qduhhgkhuq
created: 2026-12-26
---

discussion: open

# Vai của watcher, keeper, supervisor và quyền của agent

Mở ngày 2026-12-26, từ lúc theo dõi plan 261226-1756-store-fast-front. Thiết kế cũ có thể sai; được phép sửa.

## Owner đã chốt (2026-12-26)

1. Watcher, keeper, supervisor là một bộ, chỉ để điều phối việc và gỡ tắc (lead ngủ quên, agent bị nhốt do sơ ý thiết kế).
2. Bộ này không bao giờ làm thay việc đã giao cho người khác. Lead quên hay đứng yên thì nhắc, đánh thức.
3. Keeper gỡ bằng lệnh tất định, không phán đoán; bí hết cách mới cần supervisor. Thiết kế đúng thì không cần supervisor.
4. Agent bị nhốt vẫn có đủ quyền cho việc của nó. Phải nhờ head khác (supervisor, Miu) là lãng phí, quan liêu, tốn token.
5. Lead ngủ quên: phải biết khi nào nó ngủ và đánh thức đúng phiên đó, không xoay phiên. Xoay phiên đang bị lạm dụng với
   shaper và planner; chỉ dùng khi thật hợp lý để tiết kiệm token.

## Hướng owner đã đồng ý

- Lead ngủ quên = đang rảnh, không lệnh nào còn chạy, plan còn phase chưa xong, không chờ câu hỏi hay worker nào, và owner
  chưa bảo ngưng. Hai điều kiện đầu máy đã kiểm; hai điều sau phải thêm.
- Keeper tự gõ câu nhắc vào phiên đang sống. Nhắc vài lần không được mới đưa lên supervisor. Phiên mới chỉ khi phiên cũ chết.
- Chỉ xoay phiên khi gần đầy token, hoặc phiên chết hay hỏng. Release không xoay ngay; phiên nhận bản mới ở lần mở tự nhiên
  kế tiếp. Áp dụng cho lead, planner, shaper.

## Bằng chứng

- 58 trên 66 lần xoay phiên là do release (plans/reports/analysis-261225-0824-lead-workflow-design-review.md, mục 2026-12-26 15:20).
- Keeper tự giao check-plan và review-item trong case của lead: khoảng 11 lượt soát thừa, hai case hết ngân sách
  (plans/reports/observer-261226-2057-store-fast-front-lead-watch.md).
- Phase 2 của plan Store đứng chờ supervisor cập nhật trạng thái plan trên main.
- Release xoay phiên rồi bật lại lead owner đã bảo ngưng (p-qduhhgkhuq).

## Bảng 1: tắc kiểu gì, ai gỡ, bằng lệnh nào (đề xuất, chưa chốt)

Bậc gỡ: (1) agent tự làm bằng quyền của nó, (2) keeper bằng lệnh tất định, (3) supervisor khi cần phán đoán, (4) owner khi
là quyết định hướng.

| Tắc | Keeper nhận biết | Gỡ bằng | Hết cách thì | Hôm nay |
|---|---|---|---|---|
| Lead rảnh, plan còn phase | pane idle, không ticket, không chờ câu hỏi/worker, không có lệnh ngưng | `session type` câu nhắc, tối đa 2 lần | supervisor | gọi supervisor (`lead-turn-ended`) |
| Chờ worker, câu hỏi hay hạn đã xong | sự kiện settle, answered, due | mail đánh thức đúng người hỏi | supervisor | một phần: câu trả lời còn đi qua supervisor |
| Phiên chết | tiến trình không còn (đã chứng minh) | `session start` lại, kèm handoff | supervisor | lead của plan running được bật lại; còn lại qua supervisor |
| Phiên gần đầy token | đo context vượt ngưỡng | `session rotate` | - | đã làm |
| Release mới | activation đổi | không xoay; nhận bản mới ở lần mở kế tiếp | release tự khai cần xoay | xoay mọi head rảnh |
| Ticket treo, runner chết | pid không còn | đóng ticket, báo người chờ | supervisor | đã làm (đóng ticket) |
| `session-no-result` đã có lần sau đạt, `lane-freed`, `plan-drafted` | đọc kết quả đã ghi | đóng sự kiện | - | gọi supervisor |
| Release đỏ, rollback | mã kết quả release | không chạy lại cùng commit; phát sự kiện kèm tên test | supervisor | keeper chạy release (mới); xử lý đỏ qua supervisor |
| Cần quyết hướng | agent tự nêu | `questions ask` | owner | đã làm |

Luật chung: mỗi gỡ tắc chạy tối đa một số lần khi không có gì đổi, rồi lên bậc trên. Không bậc nào làm việc đã giao.

## Bảng 2: quyền để agent tự làm việc của mình

Đọc từ `packages/session-host/contracts/head-permissions.v1.json` ngày 2026-12-26. Mới xét các chỗ có bằng chứng tắc.

| Persona | Việc của nó mà đang phải nhờ | Bằng chứng | Đề xuất |
|---|---|---|---|
| lead | đưa trạng thái plan của mình lên main (`backlog checkpoint` là `ask`) | phase 2 plan Store chờ; `supervisor widen` bị `plan-not-widenable` | không cấp thêm: cho `widen` đọc trạng thái từ bản ghi, không từ `plan.md` trên main |
| lead | báo cho phiên khác ngoài Miu, supervisor | `recipient-not-allowed` khi báo phiên của owner | giữ; việc này không chặn công việc |
| lead, planner, shaper | ghi câu trả lời hoặc consent owner vừa nói trong phiên đó | land chờ consent khoảng 6 đợt (12-24..26) | mọi phiên hỏi đúng cửa thì cú bấm được tính (`p-j4flc6ls6b`) |
| head không bị nhốt (phiên mở tay) | `release run` | owner cho quyền trong chat nhưng phải nhờ Miu | đã có đường `supervisor raise --kind release-requested` |
| supervisor | làm hộ việc tất định (restart, đóng sự kiện, checkpoint) | 1216/1565 lần wake không cần làm gì | chuyển xuống keeper theo bảng 1, không nới quyền cho LLM |

Chưa xét: quyền trong sandbox của worker, và planner, shaper ngoài dòng trên. Cần đo thêm từ friction trước khi đổi.

## Còn mở

- Phiên chạy bản cũ sau release có chạy đúng không (chưa kiểm). Release nào đổi cách ghi dữ liệu phải tự khai là cần xoay.
- Lệnh ngưng của owner lưu ở đâu. Đề xuất: trên bản ghi phiên của role (cạnh `retiredReason`), mọi đường bật lại đều đọc;
  chưa kiểm đủ các đường bật lại.
- Nguồn "theo trạng thái" của keeper: đề xuất chỉ dùng để giữ đủ người; việc làm một lần phải có sự kiện hoặc lời gọi.
- Số lần nhắc tối đa và khoảng chờ trước khi lên bậc trên (đề xuất 2 lần, theo `watcher.sessionIdleLimit`).

## Thứ tự làm đề xuất

1. Keeper không làm bước của case (đã land, `3a9febe659`).
2. Lệnh ngưng được nhớ (`p-qduhhgkhuq`).
3. Release không xoay phiên.
4. Keeper tự nhắc lead, đóng sự kiện thừa.
5. `widen` đọc bản ghi; cú bấm ở mọi phiên được tính.
