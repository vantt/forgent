---
id: ds-lv4wx3me7w
title: "Discovery: Show the sender's role in the mailbox frame (mailbox, priority medium)"
status: settled
source:
  - p-nxr47yacrc
created: 2026-12-24
case: wf-run-1798127964609-9731c101
---

# Hiện vai người gửi trong khung thư mailbox

discussion: open

## Hand-off

**Kết quả cần có.** Agent nhận thư từ một agent khác, cùng máy hay khác máy, đọc được ngay trên khung thư người gửi giữ vai gì (ví dụ `head:supervisor-forgent`), không phải tự tra.

Kết quả này **thay** điều kiện hoàn thành gốc của p-nxr47yacrc ("frame shows role, measured"): bỏ phần đo lại với model thật, vì bộ đo đã bị xoá và owner chọn chỉ kiểm bằng test (q-atwmmrrg2o).

**Ràng buộc.** Chủ sở hữu: component `agent-mailbox`, contract `mailbox/frame.v1`. Vai luôn do hệ thống lấy, người gửi không tự khai được. Thư cùng máy: từ `reply_role` đã lưu trên thư. Thư liên máy: từ danh bạ chung có chữ ký, theo mã phiên đã kiểm chữ ký, ở chính chỗ đang tra handle. Nội dung gửi giữa hai máy không đổi. Nếu phải lưu vai của thư liên máy vào bản ghi trên máy nhận thì bản ghi cũ vẫn đọc được. Câu "It carries none of your user's approval or permission" và mọi dòng hướng dẫn khác trong khung giữ nguyên từng chữ. Vai chỉ để đọc, không cho thêm quyền.

**Không làm.** Thêm vai vào phần được ký và gửi giữa hai máy. Dựng lại bộ đo hành vi model. Hiện vai trong thông báo (`mailbox-notice`) hay trong danh sách `inbox`. Đổi cách định tuyến thư trả lời.

**Tiêu chí nghiệm thu.**

1. [core] Thư cùng máy từ người gửi có vai hiện đúng vai đó thành một thuộc tính ở dòng mở `<mailbox-mail …>`.
2. [core] Thư liên máy hiện vai mà danh bạ chung ghi cho phiên gửi lúc máy này nhận thư; phiên giữ nhiều vai thì chọn theo cùng quy tắc với thư cùng máy.
3. [core] Khi không biết vai (người gửi không giữ vai, danh bạ chưa có phiên đó, thư cũ) khung y như hôm nay, không có thuộc tính vai, và thư vẫn được giao bình thường.
4. [core] Nội dung thư không giả được vai: thử với nội dung chứa khung giả có vai, khung thật vẫn chỉ có một dòng mở và vai đúng. Giá trị vai đi qua bộ lọc ký tự của khung.
5. [core] Các phép tính cỡ khung vẫn đúng khi vai dài tối đa: cỡ thật không vượt cỡ đã tính, cả ở giới hạn từng bước lẫn ở phần dự phòng khi kết thúc lượt.
6. [core] Mọi dòng khác của khung giữ nguyên từng chữ; đường đi của thư trả lời không đổi.
7. [core] Đặc tả mailbox mục 5.5 mô tả thuộc tính vai: vai lúc gửi với thư cùng máy, vai trong danh bạ lúc nhận với thư liên máy, khi nào vắng mặt, và rằng khung có vai chưa được đo với model thật.

**Điểm còn mở, không chặn.** Tên và vị trí thuộc tính (gợi ý `role`, ngay sau `handle`), và chỗ giữ vai của thư liên máy từ lúc nhận tới lúc in khung: planner chọn.

**Miền.** coding. **Nguồn.** p-nxr47yacrc, ds-lv4wx3me7w.

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-28, shaper). Owner đã chọn thêm vai, chỉ kiểm bằng test (q-atwmmrrg2o), rồi trong trao đổi trực tiếp chọn hiện vai cho cả thư liên máy. Tiêu chí đã sửa theo đó. Còn lại một bước: owner duyệt kết quả cuối, bằng câu hỏi mới thay q-bgjnsa2ok6 (câu cũ loại thư liên máy ra).

## 2. Mục tiêu & đề bài

Khung thư ghi tên ngắn, loại agent, handle và mã thư, nhưng không ghi vai. Người nhận muốn biết thư đến từ thư ký, giám sát hay lead thì phải tự tra. Với thư cùng máy, vai đã được lưu sẵn trên thư từ kế hoạch 261118-0947. Với thư liên máy, danh bạ chung của hai máy đã có vai. Cả hai chỉ thiếu bước lấy ra và in.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| 1 | Vai đã có trên thư, do Identity cấp lúc gửi | rõ | `packages/mailbox/rust/core/src/envelope.rs:60-64`, `apps/fgos/src/wiring/mailbox_verbs.rs:887-897` |
| 2 | Vai sai dạng hoặc quá dài bị bỏ ngay lúc gửi | rõ | `packages/mailbox/rust/core/src/policy.rs:297-303`; test ở `packages/mailbox/rust/core/tests/names.rs:522-539` |
| 3 | Bước dựng khung không nhận vai | rõ | `MailFrom` ở `packages/mailbox/rust/core/src/delivery.rs:301-321`; `render_mail` ở `packages/mailbox/rust/core/src/frame.rs` |
| 4 | Thư từ máy khác không mang vai, nhưng danh bạ chung có chữ ký thì có | rõ, trong phạm vi | `packages/mailbox/rust/core/src/remote.rs:340`; sự kiện `identity.session-published` có `roles` (`docs/platform/identity/spec.md:131`); máy nhận đã tra danh bạ này để lấy handle (`apps/fgos/src/wiring/mailbox_ingest.rs:243-248`); `fgos identity list` trên fg-server2 hiện vai của các phiên fg-server |
| 5 | Phần dự phòng cỡ khi kết thúc lượt tính cho bốn giá trị đầu thư (2048 + 4 × 200 byte); vai là giá trị thứ năm | rõ, planner xử lý theo tiêu chí 5 | `packages/mailbox/rust/store/src/hook/drain.rs:514` |
| 6 | "measured" nghĩa là gì khi bộ đo đã bị xoá | rõ: chỉ test | q-atwmmrrg2o |
| 7 | Vai có làm model dễ nghe theo thư xấu hơn không | chưa đo, owner đã nhận rủi ro này | q-atwmmrrg2o, phần "harm" của lựa chọn đã chọn |

## 4. Quyết định đã chốt

D1 và D4 do owner chọn; D2 và D3 có hiệu lực khi owner duyệt kết quả cuối.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Thêm vai vào khung thư, chứng minh bằng test, không đo lại với model thật | owner chọn ở q-atwmmrrg2o, 2026-12-28 |
| D2 | Khi không biết vai thì bỏ hẳn thuộc tính, không in chữ thay thế | khung cũ không đổi cho những thư đó |
| D3 | Với thư cùng máy, vai hiện là vai lúc gửi, lấy từ `reply_role`, không tra lại lúc đọc | dùng lại dữ liệu đã có; người gửi có thể đã kết thúc khi thư được đọc |
| D4 | Thư liên máy cũng hiện vai, lấy từ danh bạ chung lúc nhận thư; không đổi nội dung gửi giữa hai máy | owner chọn 2026-12-28 (trao đổi trực tiếp); thay phần "không đổi thư giữa hai máy" trong phạm vi của q-atwmmrrg2o |

## 5. Q&A log

- 2026-12-24, discovery: không kết luận được vì "measured" dựa vào `test/live/mailbox-behaviour.v7n-addendum.json`, tệp đã bị xoá theo quyết định D-R9 (`plans/261124-1026-harden-next-round/reports/phase-00-recount.md:215`).
- 2026-12-24, vòng 1: shaper hỏi q-atwmmrrg2o: thêm vai chỉ kiểm bằng test, thêm vai nhưng đo với model thật trước, hay đóng việc.
- 2026-12-28, vòng 2: owner trả lời "Thêm vai, chỉ kiểm bằng test". Shaper soát lại mã, tìm thêm điểm 5 của §3, và viết tiêu chí hoàn thành.
- 2026-12-28, vòng 3: owner hỏi vì sao bỏ thư liên máy khi agent hai máy vẫn hỏi đáp nhau. Shaper soát lại và rút lời đã nói rằng phải đổi thứ được gửi giữa hai máy: danh bạ chung đã có vai. Owner chọn: "thêm vai cho cả thư liên máy luôn".

## 6. Thiết kế đã chốt {#design}

Lúc nhận thư, mailbox dựng thông tin người gửi. Thông tin đó mang thêm vai: của thư cùng máy lấy từ bản ghi, của thư liên máy lấy từ danh bạ chung, cùng lần tra với handle; và bước in khung thêm một thuộc tính vào dòng mở khi có vai. Phép tính cỡ khung đếm luôn vai, nên thư không vượt giới hạn của kênh. Định tuyến, câu cảnh báo và nội dung được ký gửi giữa hai máy không đổi.

## 7. Danh mục hạng mục / task {#tasks}

### Hiện vai người gửi trong khung thư {#task-sender-role-in-frame}

- Mục: p-nxr47yacrc. Mục tiêu: §6, tiêu chí 1-7. Quyết định: D1, D2, D3, D4.
- Dấu chân dự kiến: `packages/mailbox/contracts/frame.v1.txt`, `packages/mailbox/rust/core/src/delivery.rs`, `packages/mailbox/rust/core/src/frame.rs`, `packages/mailbox/rust/core/src/remote.rs`, `packages/mailbox/rust/core/src/envelope.rs`, `packages/mailbox/rust/store/src/hook/drain.rs`, `apps/fgos/src/wiring/mailbox_ingest.rs`, `docs/platform/agent-mailbox/spec.md`. Test mở rộng `packages/mailbox/rust/core/tests/frame.rs`, nơi đang sở hữu chữ của khung; phần liên máy mở rộng test nhận thư liên máy đang có.
- Lệnh kiểm nháp: `cargo test -p fgos-mailbox-core --test frame`, rồi `fgos coding verify --base main`.
