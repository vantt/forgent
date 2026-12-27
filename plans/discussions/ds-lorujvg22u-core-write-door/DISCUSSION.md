---
id: ds-lorujvg22u
title: "Cửa ghi tài liệu của lõi (documentation H2, bước 2): ý thiết kế của owner"
status: open
source:
  - p-ixrbglli5o
created: 2026-12-27
---

# Cửa ghi tài liệu của lõi — Discussion

discussion: open

## 1. Trạng thái hiện tại

Miền: coding. Vòng 2 (27/12): owner nhắc đọc kỹ kế hoạch dang dở; shaper đã đọc hết các pha và báo cáo của
`plans/261127-1003-h2-step2-core-write-door`. Chưa chốt gì. Còn mở: Q1 (ý thiết kế của owner, `q-kfc7wye4u6`) và O2 (cửa phục vụ
ai trước), câu vừa hỏi owner trong chat. Nhận định đề xuất của shaper: làm cho cửa chạy được trong worktree trước, rồi mới đo.

## 2. Mục tiêu & đề bài

Ngày 27/12 owner đồng ý mở thảo luận về cửa ghi tài liệu trước khi kế hoạch nháp
`plans/261127-1003-h2-step2-core-write-door` được duyệt: kế hoạch đã được làm mới mà chưa qua thảo luận, nên các ý
thiết kế của owner chưa được ghi lại. Sau khi thảo luận chốt, planner cập nhật kế hoạch hiện có (giữ D1-D11 của kế
hoạch trừ khi thảo luận lật lại), không viết lại. Kế hoạch giữ `draft`; câu `q-c5xmzcyh3a` chưa được trả lời.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| F1 | Cửa hiện nay là một quy trình viết sẵn (tìm, đọc, ghi thêm hoặc xin mở tài liệu mới) và một dòng nhắc mọi agent. Không có gì chặn người bỏ qua cửa | rõ | `core/skills/_shared/write-door.md`; `core/instructions/documentation-door.md`; D4 của kế hoạch |
| F2 | Trong phiên shaper này, `fgos doc locate` trả `state: broken`, 0 ứng viên, vì không ghi được chỉ mục (`Read-only file system`). Chỉ phần quét chữ còn chạy. Mỗi worktree có chỉ mục riêng; chỉ mục của main checkout sẵn sàng (43.043 đoạn) nhưng worktree không dùng tới | rõ cho phiên này; ngày 28/11 lead đã ghi không sandbox nào của worker chạy được locate (F6); chưa thử lại với worker và lead hôm nay | chạy thật 27/12; `docs/platform/semantic-search/spec.md`, dòng "Per-worktree index" |
| F3 | Kho số đo có 11 lượt locate từ 24/11. Lượt hỏng ở F2 không được ghi ở worktree lẫn main, nên 11 là số tối thiểu | rõ | `fgos metrics query --kind fgos.doc.locate` ở cả hai nơi |
| F4 | Từ 01/12 có 686 commit (không kể merge) chạm `docs/`, trong đó 660 chạm `docs/platform/`. Người ghi rút kinh nghiệm chỉ viết vào `docs/knowledge`, `docs/how-to`, `docs/explanation`. Số này gồm cả file được sinh ra | rõ về số; chưa biết bao nhiêu commit nên qua cửa | `git log --since=2026-12-01 --no-merges -- docs` |
| F5 | Kế hoạch nháp (pha 8 và 6) sửa đường rút kinh nghiệm rồi đo trên 5 plan; nếu worker không gọi được locate thì dừng và báo | rõ | pha 6, bước 2 |
| F6 | Lỗi F2 đã lộ từ 28/11: lead ghi "no unit sandbox can run `fgos doc locate`", dời bước chạy thử sang pha 5; phép đo G2 phải nhờ supervisor chạy ngoài sandbox. Kế hoạch bản 27/12 chỉ ghi "chưa kiểm" và để lượt chạy thử ở pha 6 trả lời; không pha nào sửa nó. Chưa thấy dòng backlog riêng | rõ | `reports/lead-261128-0112-h2-step2-wave1-notes.md`; `reports/lead-261128-1008-h2-step2-topics-per-retrospective-item.md` mục 4; phần Reality check |
| F7 | Nguồn sinh bản sao cũ (mỗi việc một tài liệu) đã bị quy tắc của skill chặn: trước đó 0,53 chủ đề mới mỗi việc (tháng 9), nay vẫn 479 chủ đề. Con số này không chứng minh cửa có ích, vì đường rút kinh nghiệm chưa chạy lần nào | rõ | báo cáo đo mục 1; `plan.md`, "State on 2026-12-27" |
| F8 | Trong 660 commit chạm `docs/platform/`, 452 là feat, fix hoặc refactor: spec chủ yếu được sửa kèm mã, trong worktree | rõ về số | `git log --since=2026-12-01 --no-merges -- docs/platform` |
| F9 | Khi chỉ mục sẵn sàng, ghi chú tiếng Anh tìm trên spec tiếng Việt đúng trong 10 kết quả đầu ở 11/17 ca, trong 3 kết quả đầu ở 8/17 ca | rõ, mẫu nhỏ | báo cáo đo mục 4 |
| O1 | Ý thiết kế của owner cho cửa ghi | chờ owner, Q1 (`q-kfc7wye4u6`) | |
| O2 | Cửa nhắm người ghi nào trước: người rút kinh nghiệm, hay mọi agent sửa spec trong lúc làm việc | chưa rõ, sau O1 | F4 |
| O3 | Phiên trong worktree lấy chỉ mục ở đâu để tìm được | chưa rõ | F2 |

## 4. Quyết định đã chốt

## 5. Q&A log

- 2026-12-27 08:28Z, vòng 1. Shaper soát hiện trạng (F1-F5) và hỏi owner Q1: những ý thiết kế nào của owner cho cửa ghi tài
  liệu chưa có trong kế hoạch. Chưa có trả lời.

- 2026-12-27, vòng 2. Owner: "chúng ta đang có 1 plan dang dở của thảo luận này, em đọc lại để nắm thêm chi tiết". Shaper đọc
  hết kế hoạch, thêm F6-F9, và hỏi O2: cửa phục vụ trước hết người rút kinh nghiệm hay mọi agent sửa tài liệu khi làm việc.

## 6. Thiết kế đã chốt {#design}

## 7. Danh mục hạng mục / task {#tasks}
