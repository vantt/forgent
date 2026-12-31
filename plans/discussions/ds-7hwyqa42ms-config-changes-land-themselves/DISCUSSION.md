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

Vòng 3 (2026-12-31). Owner chọn tách đôi config (D1). Bước tiếp: ranh giới từng nhóm khoá, tên tệp, cách chuyển đổi khi nâng cấp, và các dòng 6 đến 9 của §3. Không có câu hỏi nào đang chờ owner.
Mảng: coding. Thảo luận trước được dùng lại: `ds-qrbrstb7ej-backlog-view-off-main` (cùng bệnh, với backlog).

## 2. Mục tiêu & đề bài

Một thay đổi config, do bất kỳ ai làm trên bất kỳ máy nào, không được để checkout chính ở trạng thái làm việc land của head khác hoặc việc kéo origin về bị từ chối; và chính thay đổi đó không bị mất. Hôm nay các lệnh `fgos config` ghi thẳng vào `.fgos/config.yaml` ở checkout chính rồi dừng. Tệp này có trong git, nên từ lúc đó tới khi có người land nó, mọi land hoặc lần kéo về có chạm cùng tệp đều bị từ chối. Tệp `.fgos/distribution.json` (bản phát hành mà dự án muốn dùng) bị cùng bệnh khi một máy nâng cấp fgOS.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Đề xuất hoặc bằng chứng |
|---|---|---|---|
| 1 | Config đang chạy có nằm trong git không | rõ, D1 | Tách đôi. Núm vận hành (`supervisor`, `watcher`, `scheduler`, `sessionRotation`, `cleanup`, `mailbox`, `eventStore`, `store`; khoảng 40 trên 368 dòng giá trị) sang tệp riêng của máy, git bỏ qua. Luật dự án (`verify`, `release`, `riskPaths`, `runner`, `invariantChecks`, `authority`, `docRegistry`, `gateBypass`) ở lại git, đổi thì tự lên main (dòng 2). Ranh giới từng khoá do planner soát, khai trong schema. Giá phải trả: núm vận hành không tự sang máy khác |
| 2 | Ai đưa lên main | đề xuất | Chính lệnh ghi config: kéo về, sửa đúng khoá trên bản mới nhất, land một tệp, xong mới báo thành công. Không land được thì trả tệp về như cũ và báo từ chối. Không để lại bước "nhớ land" cho ai |
| 3 | Dùng lại gì | rõ | `publish_edit` (`apps/fgos/src/wiring/session_write_publish.rs:119`) đã làm đúng chuỗi này cho một tệp, kể cả hoàn tác; hiện chỉ còn một test gọi. Planner đối chiếu với phase 9 của plan `261231-1228-backlog-view-off-main`, phase đó cũng chạy test của tệp này |
| 4 | Các lệnh ghi khác cùng tệp | đề xuất | `set`, `unset`, `patch`, `refresh-docs`, `migrate`, `doctor --fix` đi cùng một đường, không chừa lệnh nào |
| 5 | Head trong sandbox | đề xuất | Supervisor và secretary có `config patch` nhưng không có đường land riêng cho tệp config (`p-lg2tc6b7rz`, kẹt khoảng 8 giờ ngày 2026-12-29). Khi lệnh tự land thì không cần cấp thêm quyền land `.fgos/`; danh sách khoá được bảo vệ giữ nguyên |
| 6 | `.fgos/distribution.json` | đề xuất, chưa chắc | Nâng cấp từ bản phát hành tải về ghi đè tệp này (`packages/distribution/rust/src/init.rs:1937`); từ bản build trong máy thì không. Đề xuất: nâng cấp một máy chỉ ghi vào bản kích hoạt riêng của máy; đổi bản mà cả dự án muốn dùng là một việc riêng, có chủ ý và được land. Cần xem ảnh hưởng tới dự án khác đang dựa vào cách cũ |
| 7 | Không tới được origin, hoặc khoá land bận | **chưa rõ** | Từ chối và trả tệp về là an toàn nhất, nhưng khi mất mạng thì không tắt gấp được một thiết lập |
| 8 | Dự án không có remote, tệp config chưa vào git, hoặc checkout chính không đứng ở nhánh đích | **chưa rõ** | Đề xuất: ghi như hôm nay và nói rõ "chưa lên main" trong câu trả lời |
| 9 | Người sửa tay tệp ở checkout chính | **chưa rõ** | Máy không đoán được đã sửa xong chưa. Đề xuất: không tự land; keeper báo tên tệp và lệnh land |
| 10 | Các bản sao lưu `.fgos/config.yaml.fgos-backup-*` | ngoài phạm vi | Có 8 tệp chưa vào git ở checkout chính. Không chặn land (tệp chưa theo dõi dưới `.fgos/` được bỏ qua) |
| 11 | Chuyển đổi khi nâng cấp | đề xuất | Nâng cấp tự chuyển giá trị vận hành từ tệp cũ sang tệp mới, qua cửa `fgos config migrate` đã có (`fgos init` và `fgctl upgrade` đã gọi cửa này cho đợt JSON sang YAML). Khi hai máy lên bản mới lệch nhau, bản cũ còn đọc tệp cũ: planner phải xử lý |
| 12 | Tệp khác cùng bệnh | đề xuất | Xem bảng "Tệp na ná" dưới đây. Luật chung: fgOS đang chạy không để lại thay đổi chưa land trong một tệp git theo dõi; hoặc tệp đó được git bỏ qua, hoặc chính lệnh ghi đưa nó lên main |
| 13 | Dòng chú thích sinh tự động (`@fgos:doc`) trong config | **chưa rõ**, ngoài Q1 | 19 trên 85 commit chỉ đổi chú thích. Bỏ chúng khỏi tệp thì đụng quyết định của owner ngày 2026-10-21 (chú thích nằm trong tệp), nên chỉ ghi lại |

**Bằng chứng (đo 2026-12-31, máy fg-server).**

- Lệnh ghi config kết thúc ở việc thay tệp; `packages/config/rust/src/provider.rs` không land gì.
- Việc land chỉ bị từ chối bởi đường dẫn bẩn mà nó sẽ ghi (`packages/git/rust/src/land.rs`, `judge_main_checkout`). Nên một `config.yaml` bẩn chỉ chặn khi nhánh hoặc origin cũng đổi tệp đó, nhưng chuyện này hay xảy ra: từ 2026-12-01 có 85 commit (không tính merge) đổi `.fgos/config.yaml`.
- `config.yaml` sáng nay đã được land bằng tay lúc 15:27 (`eb4772f7ea`) và hiện sạch. `distribution.json` vẫn bẩn từ 2026-12-24: git ghi `v0.2.0-rc.15`, tệp ở máy ghi `v0.2.0-rc.53`. Hiện nó không chặn gì, vì main chưa đổi tệp này từ 2026-12-08; lần đổi tiếp theo trên main sẽ làm máy này không kéo về được.

**Tệp na ná (đo 2026-12-31).** Cột "commit" đếm từ 2026-12-01, không tính merge.

| Tệp | Commit | Kiểu kẹt | Hướng |
|---|---|---|---|
| `plans/backlog.md`, tệp của từng việc, phần trạng thái trong plan | 801 (riêng bảng) | in từ kho ra, nằm chờ | plan `261231-1228-backlog-view-off-main`, không làm ở đây |
| `.fgos/config.yaml` | 85 | lệnh ghi xong rồi dừng | thảo luận này |
| `.fgos/distribution.json` | 1 | nâng cấp ghi đè; đang bẩn từ 2026-12-24 | dòng 6, làm ở đây |
| `.fgos/instructions/effective/rules.json`, khối sinh trong `AGENTS.md`, `docs/reading-map.md` | 51, 46, 46 | tệp sinh ra; chủ yếu xung đột khi gộp nhánh, chưa thấy nằm bẩn | giữ trong git, sinh lại trên nhánh như hiện nay |
| `.claude/settings.json` | 3 | cài đặt hook ghi vào | theo luật chung; planner kiểm |
| Báo cáo của agent dưới `plans/*/reports/` | không đo | agent ghi thẳng ở checkout chính rồi bỏ đó; đang có một tệp bẩn | ngoài phạm vi, là thói quen của agent |

Nhật ký có 41 bản ghi `main-checkout-dirty-overlap`; 32 bản không nêu đường dẫn, 2 bản nêu config, 2 bản nêu backlog. Nên không kết luận được tệp nào gây kẹt nhiều nhất từ nguồn này. Số lần đổi giá trị theo mục của config: `release` 17, `land` (đã bỏ) 16, `runner` 9, `verify` 8, `supervisor` 5, `riskPaths` 5, `watcher` 4, năm mục còn lại mỗi mục 1.

**Hướng đã xét và không đề xuất.** Chuyển config vào kho sự kiện như backlog: kho cần đọc config để chạy (`eventStore`, `store`), và config là tệp người dùng mở ra sửa. Tách tệp config theo nhóm (`p-fvcfka7scy`): việc riêng, tách xong mỗi tệp vẫn bị cùng bệnh.

## 4. Quyết định đã chốt

| Id | Quyết định | Vì sao | Ngày |
|---|---|---|---|
| D1 | Tách config dự án làm hai. Núm vận hành nằm ở tệp riêng của từng máy, git bỏ qua. Luật của dự án ở lại `.fgos/config.yaml` trong git, và lệnh đổi nó tự đưa thay đổi lên main. Nâng cấp tự chuyển giá trị cũ sang tệp mới | Config đang chạy không được chặn main; luật kiểm tra và phát hành phải đi cùng code và có sẵn khi clone. Owner nêu ý ở vòng 2, chọn ở vòng 3, biết rằng núm vận hành không tự sang máy khác | 2026-12-31 |

## 5. Q&A log

- 2026-12-31, vòng 1. Đề bài lấy từ dòng backlog, owner nói với secretary: config cũng gặp vấn đề giống backlog, chặn main và lead không commit được. Shaper khảo sát code và checkout chính, ghi §3, hỏi Q1 (`q-23c2d4yb6n`).

- 2026-12-31, vòng 2. Owner: "còn thứ gì na ná config.yml có thể gây kẹt main không? và cách giải quyết là gì? config.yaml là config đang chạy, nhưng agent làm thì cứ fix trong đó, đúng thì config phải ignore và khi release thì có lệnh migrate config/data giống các app hay làm nhỉ?" Shaper liệt kê các tệp na ná, nhận gợi ý cho phần vận hành, nêu lý do giữ luật dự án trong git, và thay Q1.
- 2026-12-31, vòng 3. Shaper đưa ba hướng trong chat: A tách đôi, B giữ một tệp trong git, C bỏ cả tệp khỏi git. Owner: "A". Câu thay thế không vào được kho, và cửa câu hỏi không nhận shaper ghi thay owner (`answer-not-owner`), nên shaper rút `q-23c2d4yb6n`; lựa chọn của owner được ghi ở đây và ở D1.

## 6. Thiết kế đã chốt {#design}

Đã chốt hướng ở D1; bản thiết kế đầy đủ viết ở vòng sau. Đề xuất hiện tại là dòng 1 đến 6, 11 và 12 của §3.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; viết khi §6 chốt.
