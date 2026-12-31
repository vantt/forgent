---
id: ds-7hwyqa42ms
title: "Config changes land themselves: a changed project config file never waits in the main checkout"
status: open
domain: coding
source:
  - p-hhswbrlecm
created: 2026-12-31
---

discussion: open

# Thay đổi config tự lên main, không nằm lại ở checkout chính

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-31). Đã tìm ra nguyên nhân và có một đề xuất; chưa chốt gì. Câu hỏi đang mở: `q-23c2d4yb6n` (Q1, dòng 1 của §3).
Mảng: coding. Thảo luận trước được dùng lại: `ds-qrbrstb7ej-backlog-view-off-main` (cùng bệnh, với backlog).

## 2. Mục tiêu & đề bài

Một thay đổi config, do bất kỳ ai làm trên bất kỳ máy nào, không được để checkout chính ở trạng thái làm việc land của head khác hoặc việc kéo origin về bị từ chối; và chính thay đổi đó không bị mất. Hôm nay các lệnh `fgos config` ghi thẳng vào `.fgos/config.yaml` ở checkout chính rồi dừng. Tệp này có trong git, nên từ lúc đó tới khi có người land nó, mọi land hoặc lần kéo về có chạm cùng tệp đều bị từ chối. Tệp `.fgos/distribution.json` (bản phát hành mà dự án muốn dùng) bị cùng bệnh khi một máy nâng cấp fgOS.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Đề xuất hoặc bằng chứng |
|---|---|---|---|
| 1 | Thay đổi trong config dự án là của cả dự án hay của một máy | **chờ owner**, Q1 `q-23c2d4yb6n` | Đề xuất: của cả dự án, lên main ngay. Giá trị riêng của máy đã có chỗ là `~/.fgos/config.yaml` (`docs/platform/config/spec.md` §3) |
| 2 | Ai đưa lên main | đề xuất | Chính lệnh ghi config: kéo về, sửa đúng khoá trên bản mới nhất, land một tệp, xong mới báo thành công. Không land được thì trả tệp về như cũ và báo từ chối. Không để lại bước "nhớ land" cho ai |
| 3 | Dùng lại gì | rõ | `publish_edit` (`apps/fgos/src/wiring/session_write_publish.rs:119`) đã làm đúng chuỗi này cho một tệp, kể cả hoàn tác; hiện chỉ còn một test gọi. Planner đối chiếu với phase 9 của plan `261231-1228-backlog-view-off-main`, phase đó cũng chạy test của tệp này |
| 4 | Các lệnh ghi khác cùng tệp | đề xuất | `set`, `unset`, `patch`, `refresh-docs`, `migrate`, `doctor --fix` đi cùng một đường, không chừa lệnh nào |
| 5 | Head trong sandbox | đề xuất | Supervisor và secretary có `config patch` nhưng không có đường land riêng cho tệp config (`p-lg2tc6b7rz`, kẹt khoảng 8 giờ ngày 2026-12-29). Khi lệnh tự land thì không cần cấp thêm quyền land `.fgos/`; danh sách khoá được bảo vệ giữ nguyên |
| 6 | `.fgos/distribution.json` | đề xuất, chưa chắc | Nâng cấp từ bản phát hành tải về ghi đè tệp này (`packages/distribution/rust/src/init.rs:1937`); từ bản build trong máy thì không. Đề xuất: nâng cấp một máy chỉ ghi vào bản kích hoạt riêng của máy; đổi bản mà cả dự án muốn dùng là một việc riêng, có chủ ý và được land. Cần xem ảnh hưởng tới dự án khác đang dựa vào cách cũ |
| 7 | Không tới được origin, hoặc khoá land bận | **chưa rõ** | Từ chối và trả tệp về là an toàn nhất, nhưng khi mất mạng thì không tắt gấp được một thiết lập |
| 8 | Dự án không có remote, tệp config chưa vào git, hoặc checkout chính không đứng ở nhánh đích | **chưa rõ** | Đề xuất: ghi như hôm nay và nói rõ "chưa lên main" trong câu trả lời |
| 9 | Người sửa tay tệp ở checkout chính | **chưa rõ** | Máy không đoán được đã sửa xong chưa. Đề xuất: không tự land; keeper báo tên tệp và lệnh land |
| 10 | Các bản sao lưu `.fgos/config.yaml.fgos-backup-*` | ngoài phạm vi | Có 8 tệp chưa vào git ở checkout chính. Không chặn land (tệp chưa theo dõi dưới `.fgos/` được bỏ qua) |

**Bằng chứng (đo 2026-12-31, máy fg-server).**

- Lệnh ghi config kết thúc ở việc thay tệp; `packages/config/rust/src/provider.rs` không land gì.
- Việc land chỉ bị từ chối bởi đường dẫn bẩn mà nó sẽ ghi (`packages/git/rust/src/land.rs`, `judge_main_checkout`). Nên một `config.yaml` bẩn chỉ chặn khi nhánh hoặc origin cũng đổi tệp đó, nhưng chuyện này hay xảy ra: từ 2026-12-01 có 85 commit (không tính merge) đổi `.fgos/config.yaml`.
- `config.yaml` sáng nay đã được land bằng tay lúc 15:27 (`eb4772f7ea`) và hiện sạch. `distribution.json` vẫn bẩn từ 2026-12-24: git ghi `v0.2.0-rc.15`, tệp ở máy ghi `v0.2.0-rc.53`. Hiện nó không chặn gì, vì main chưa đổi tệp này từ 2026-12-08; lần đổi tiếp theo trên main sẽ làm máy này không kéo về được.

**Hướng đã xét và không đề xuất.** Chuyển config vào kho sự kiện như backlog: kho cần đọc config để chạy (`eventStore`, `store`), và config là tệp người dùng mở ra sửa. Tách tệp config theo nhóm (`p-fvcfka7scy`): việc riêng, tách xong mỗi tệp vẫn bị cùng bệnh.

## 4. Quyết định đã chốt

| Id | Quyết định | Vì sao | Ngày |
|---|---|---|---|

Chưa có.

## 5. Q&A log

- 2026-12-31, vòng 1. Đề bài lấy từ dòng backlog, owner nói với secretary: config cũng gặp vấn đề giống backlog, chặn main và lead không commit được. Shaper khảo sát code và checkout chính, ghi §3, hỏi Q1 (`q-23c2d4yb6n`).

## 6. Thiết kế đã chốt {#design}

Chưa chốt. Đề xuất hiện tại là dòng 2 đến 6 của §3.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; viết khi §6 chốt.
