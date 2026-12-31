---
id: ds-7hwyqa42ms
title: "Config changes land themselves: a changed project config file never waits in the main checkout"
status: open
domain: coding
source:
  - p-hhswbrlecm
created: 2026-12-31
planner: head:shaper-p-hhswbrlecm
host: fg-server-sqs7es
---

discussion: open

# Thay đổi config tự lên main, không nằm lại ở checkout chính

## Hand-off

Chỉ có hiệu lực sau khi owner chọn `Approve`.

- **Kết quả:** đổi config ở bất kỳ máy nào không còn để lại tệp sửa dở làm land của head khác hoặc việc kéo origin về bị từ chối, và thay đổi không bị mất.
- **Ràng buộc:** D1. Một khoá chỉ nằm ở một tệp cấp dự án. Danh sách khoá được bảo vệ và quyền của head không nới ra. Không khoá nào rơi về giá trị mặc định trong lúc các máy nâng cấp lệch nhau.
- **Không làm ở đây:** backlog và trạng thái plan (`261231-1228-backlog-view-off-main`); chia config thành nhiều nhóm hơn (`p-fvcfka7scy`); lỗi gợi ý cờ khi `config patch` gặp chú thích (phần còn lại của `p-lg2tc6b7rz`); đồng bộ núm vận hành giữa các máy; bỏ dòng `@fgos:doc`.
- **Tiêu chí:** cuối §7. **Việc theo bước:** §7.
- **Khó quay lại nhất:** xoá khoá vận hành khỏi tệp trong git. Vì vậy bước này đứng riêng và làm sau cùng; giá trị cũ còn trong lịch sử git.
- **Chưa kiểm:** danh sách đủ các chỗ đọc thẳng `.fgos/config.yaml` mà không qua Config (có nhiều tệp nhắc tên này; chưa đọc từng chỗ); tác động của việc nâng cấp không còn ghi `distribution.json` lên các dự án khác đang dùng fgOS.
- **Câu hỏi còn mở chặn thiết kế:** không có. **Mảng:** coding. **Nguồn:** `p-hhswbrlecm`.

## 1. Trạng thái hiện tại

Vòng 5 (2026-12-31). Thiết kế đầy đủ ở §6, dựa trên D1; vòng này thêm ba mức áp dụng, chỗ của bộ account và rủi ro mất tệp local. Chờ owner duyệt; các dòng 2 đến 12 của §3 đi theo §6 và chỉ có hiệu lực khi được duyệt.
Mảng: coding. Thảo luận trước được dùng lại: `ds-qrbrstb7ej-backlog-view-off-main` (cùng bệnh, với backlog).

## 2. Mục tiêu & đề bài

Một thay đổi config, do bất kỳ ai làm trên bất kỳ máy nào, không được để checkout chính ở trạng thái làm việc land của head khác hoặc việc kéo origin về bị từ chối; và chính thay đổi đó không bị mất. Hôm nay các lệnh `fgos config` ghi thẳng vào `.fgos/config.yaml` ở checkout chính rồi dừng. Tệp này có trong git, nên từ lúc đó tới khi có người land nó, mọi land hoặc lần kéo về có chạm cùng tệp đều bị từ chối. Tệp `.fgos/distribution.json` (bản phát hành mà dự án muốn dùng) bị cùng bệnh khi một máy nâng cấp fgOS.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Đề xuất hoặc bằng chứng |
|---|---|---|---|
| 1 | Config đang chạy có nằm trong git không | rõ, D1 | Tách đôi. Núm vận hành (`supervisor`, `watcher`, `sessionRotation`, `cleanup`, `mailbox`, `eventStore`, `store`; khoảng 30 trên 368 dòng giá trị) sang tệp local của project, git bỏ qua. Luật dự án (`verify`, `release`, `riskPaths`, `runner`, `invariantChecks`, `authority`, `docRegistry`, `gateBypass`, `scheduler`) ở lại git, đổi thì tự lên main (dòng 2). Ranh giới từng khoá do planner soát, khai trong schema. Giá phải trả: núm vận hành không tự sang máy khác |
| 2 | Ai đưa lên main | đề xuất | Chính lệnh ghi config: kéo về, sửa đúng khoá trên bản mới nhất, land một tệp, xong mới báo thành công. Không land được thì trả tệp về như cũ và báo từ chối. Không để lại bước "nhớ land" cho ai |
| 3 | Dùng lại gì | rõ | `publish_edit` (`apps/fgos/src/wiring/session_write_publish.rs:119`) đã làm đúng chuỗi này cho một tệp, kể cả hoàn tác; hiện chỉ còn một test gọi. Planner đối chiếu với phase 9 của plan `261231-1228-backlog-view-off-main`, phase đó cũng chạy test của tệp này |
| 4 | Các lệnh ghi khác cùng tệp | đề xuất | `set`, `unset`, `patch`, `refresh-docs`, `migrate`, `doctor --fix` đi cùng một đường, không chừa lệnh nào |
| 5 | Head trong sandbox | đề xuất | Supervisor và secretary có `config patch` nhưng không có đường land riêng cho tệp config (`p-lg2tc6b7rz`, kẹt khoảng 8 giờ ngày 2026-12-29). Khi lệnh tự land thì không cần cấp thêm quyền land `.fgos/`; danh sách khoá được bảo vệ giữ nguyên |
| 6 | `.fgos/distribution.json` | đề xuất, §6 | Nâng cấp từ bản phát hành tải về ghi đè tệp này (`packages/distribution/rust/src/init.rs:1937`); từ bản build trong máy thì không. Đề xuất: nâng cấp một máy chỉ ghi vào bản kích hoạt riêng của máy; đổi bản mà cả dự án muốn dùng là một việc riêng, có chủ ý và được land. Cần xem ảnh hưởng tới dự án khác đang dựa vào cách cũ |
| 7 | Không tới được origin, hoặc khoá land bận | đề xuất, §6 | Luật dự án: từ chối và trả tệp về. Núm vận hành ghi tại máy nên không bị ảnh hưởng, vẫn tắt gấp được |
| 8 | Dự án không có remote, tệp config chưa vào git, hoặc checkout chính không đứng ở nhánh đích | đề xuất, §6 | Ghi như hôm nay và nói rõ "chưa lên main" trong câu trả lời |
| 9 | Người sửa tay tệp ở checkout chính | đề xuất, §6 | Máy không đoán được đã sửa xong chưa: không tự land; keeper báo tên tệp và lệnh land |
| 10 | Các bản sao lưu `.fgos/config.yaml.fgos-backup-*` | ngoài phạm vi | Có 8 tệp chưa vào git ở checkout chính. Không chặn land (tệp chưa theo dõi dưới `.fgos/` được bỏ qua) |
| 11 | Chuyển đổi khi nâng cấp | đề xuất | Nâng cấp tự chuyển giá trị vận hành từ tệp cũ sang tệp mới, qua cửa `fgos config migrate` đã có (`fgos init` và `fgctl upgrade` đã gọi cửa này cho đợt JSON sang YAML). Hai máy nâng cấp lệch nhau: chép trước, xoá sau (§6) |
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
- 2026-12-31, vòng 4. Shaper viết §6, §7 và Hand-off từ D1. Khác điều đã nói với owner ở vòng 3: lịch chạy (`scheduler`) ở lại git, vì việc nó chạy là script của dự án.
- 2026-12-31, vòng 5. Owner hỏi bộ account nên đặt đâu vì config dài thì khó cho người dùng; hỏi cái nào là machine, cái nào là project; và thấy lạ khi `.fgos/config.local.yaml` bị gọi là machine dù nằm trong dự án. Shaper đổi cách gọi thành ba mức, giữ account ở tệp hiện có. Owner nhắn lại đúng tên tệp `.fgos/config.local.yaml`; shaper hiểu là đồng ý tên và chỗ đặt, chưa phải duyệt thiết kế. Ý để riêng, chưa mở việc: lệnh ngắn `fgos account add|list|disable`, chờ owner trả lời.
- 2026-12-31, vòng 5, tiếp. Owner sửa lại: `.fgos/config.local.yaml` là project config, không phải machine config. Shaper sửa cách gọi: project config có bản chung (trong git) và bản local (git bỏ qua); machine config chỉ là các tệp dưới `~/.fgos/`.

## 6. Thiết kế đã chốt {#design}

D1 đã chốt; phần còn lại là đề xuất chờ duyệt.

**Hai tệp, đều là project config.** `.fgos/config.yaml` giữ luật của dự án, nằm trong git. `.fgos/config.local.yaml` giữ núm vận hành của dự án này trên máy này, chỉ có ở checkout chính, git bỏ qua. Schema khai mỗi khoá thuộc tệp nào bằng `x-fgos-file`, cơ chế đã dùng cho tệp tài khoản, nên không có danh sách trong code. Khoá đặt nhầm tệp bị từ chối bằng tên. Thứ tự ưu tiên: tệp của dự án (bản chung hoặc bản local, không trùng khoá), rồi config chung của máy, rồi mặc định.

| Tệp | Khoá |
|---|---|
| Project, bản local: `config.local.yaml` | `supervisor`, `watcher`, `sessionRotation`, `cleanup`, `mailbox`, `eventStore`, `store`, `runner.supervisorScope` |
| Project, bản chung: `config.yaml` | `verify`, `release`, `riskPaths`, phần còn lại của `runner`, `gateBypass`, `invariantChecks`, `authority`, `docRegistry`, `docWriterDoor`, `worktreeSetup`, `scheduler`, và mọi mục không nêu ở trên |

`scheduler` ở lại git vì việc nó chạy là script của dự án. Khoá mới không khai tệp thì thuộc dự án. Mọi khoá trong `protectedConfigPaths` ở lại git. Khoá đang khai `project-only` trong `mailbox` ở lại git; planner soát từng khoá.

**Ba mức áp dụng, gọi tên theo phạm vi, không theo chỗ đặt.**

| Mức | Tệp | Sang máy khác không |
|---|---|---|
| Chung cả máy | `~/.fgos/config.yaml`, `~/.fgos/private/accounts.yaml` | không |
| Project, bản local | `.fgos/config.local.yaml` | không, git bỏ qua |
| Project, bản chung | `.fgos/config.yaml` | có, đi theo git |

Cách xếp một khoá: hai máy đặt khác nhau mà kết quả công việc vẫn đúng thì là bản local; làm kết quả sai lệch thì là bản chung. Bộ account giữ nguyên ở tệp riêng của nó: dùng chung mọi dự án, cần giữ kín, và không gây kẹt main.

**Rủi ro mất tệp local.** `config.local.yaml` nằm trong thư mục dự án và bị git bỏ qua, nên xoá thư mục hoặc dọn tệp bị bỏ qua là mất, và các núm lặng lẽ quay về mặc định. Planner phải chọn cách để việc này không lặng lẽ, bằng cơ chế đang có.

**Ghi núm vận hành.** Ghi tệp local rồi xong: không commit, không cần mạng. Nhờ vậy tắt gấp được cả khi mất mạng. Head có quyền `config patch` hôm nay vẫn dùng đúng cửa đó, với đúng danh sách khoá được bảo vệ.

**Ghi luật dự án.** Mọi lệnh ghi (`set`, `unset`, `patch`, `refresh-docs`, `migrate`, `doctor --fix`) đi một đường: kéo origin về, sửa đúng khoá trên bản mới nhất, land một tệp, rồi mới báo thành công. Không land được thì trả tệp về như cũ và báo mã từ chối. Dùng lại chuỗi của `publish_edit`. Config không gọi Git: phần land được ghép ở tầng ngoài, như `session write` đang làm. Dự án không có remote, tệp chưa vào git, hoặc checkout chính không đứng ở nhánh đích thì ghi như hôm nay và câu trả lời nói rõ "chưa lên main". Đổi luật kèm code trong một plan vẫn sửa trên nhánh của plan.

**Sửa tay.** Tệp local sửa tay tự do. Tệp trong git bị sửa tay ở checkout chính thì không tự land; keeper nêu tên tệp và lệnh cần chạy.

**Bản fgOS dự án dùng (`distribution.json`).** Nâng cấp một máy chỉ ghi bản kích hoạt riêng của máy và để nguyên tệp này, như nâng cấp từ bản build trong máy đang làm. Đổi bản cho cả dự án là một lựa chọn nêu rõ khi nâng cấp. Lần đầu `fgctl init` ở dự án chưa có tệp vẫn tạo tệp.

**Chuyển đổi, hai bước.** Bước chép: khi nâng cấp, mỗi máy chép núm vận hành từ tệp trong git sang tệp local nếu tệp local chưa có khoá đó. Bản mới gặp khoá vận hành còn trong tệp git thì vẫn đọc, xếp dưới tệp local, và cảnh báo. Bước xoá: sau khi mọi máy của dự án đã lên bản mới, chạy một lệnh xoá các khoá đó khỏi tệp git và land. Lệnh này đòi xác nhận đã kiểm mọi máy, như `config migrate --finish --machine-checked` hiện nay. Xoá sớm thì máy còn bản cũ rơi về mặc định, ví dụ số lead từ 1 lên 4; đó là lý do tách bước.

```mermaid
flowchart LR
  C[fgos config set / patch] --> S{schema: khoá thuộc tệp nào}
  S -->|vận hành| L[config.local.yaml, git bỏ qua] --> D1[xong]
  S -->|luật dự án| P[kéo về, sửa khoá, land một tệp]
  P -->|được| D2[xong, đã lên main]
  P -->|không được| R[trả tệp về, báo mã từ chối]
```

## 7. Danh mục hạng mục / task {#tasks}

### Bước 1: luật dự án tự lên main {#task-rules-land}

Mọi lệnh ghi `.fgos/config.yaml` land trong cùng lệnh hoặc trả tệp về. Đứng riêng được và đã hết kẹt do lệnh ghi config. D1.

### Bước 2: tệp local của project {#task-machine-file}

Thêm `config.local.yaml` vào đọc, ghi, `explain`, `check` và doctor; khai `x-fgos-file` cho từng khoá; git bỏ qua tệp ở cả dự án mới và dự án đã cài; chép khi nâng cấp; cập nhật spec config và hướng dẫn cho agent. D1. Dựa trên bước 1 vì chung cửa ghi.

### Bước 3: nâng cấp không đụng `distribution.json` {#task-pin}

Độc lập với bước 1 và 2.

### Bước 4: xoá khoá vận hành khỏi tệp git {#task-finish}

Chạy sau khi fg-server và fg-server2 đều đã lên bản có bước 2. Là việc theo sau có chủ, không giữ plan mở.

### Tiêu chí

1. [core] Sau mỗi lệnh ghi config ở dự án có remote, thành công hay bị từ chối, `git status` của checkout chính không có tệp config nào sửa dở.
2. [core] Hai máy đổi hai khoá luật khác nhau cùng lúc: cả hai thay đổi đều có trên main, hoặc máy thua nhận mã từ chối; không thay đổi nào mất lặng lẽ.
3. [core] Đổi một núm vận hành không tạo commit, chạy được khi không có mạng, và không làm land nào bị từ chối.
4. [core] Head trong sandbox có quyền `config patch` đổi được núm vận hành; khoá được bảo vệ vẫn bị từ chối như trước.
5. [core] Nâng cấp một dự án có núm vận hành trong tệp git: giá trị hiệu lực trước và sau bằng nhau ở mọi khoá.
6. [core] Nâng cấp một máy để nguyên `.fgos/distribution.json` đã có, trừ khi người gọi nêu rõ muốn đổi.
7. [core] Máy mới clone có đủ luật kiểm tra, phát hành và mức rủi ro mà không cần tệp local.
8. [debt-ok] Keeper nêu tên tệp config trong git bị sửa tay ở checkout chính.
9. [core][live-proof: supervisor] Bước 4 đã chạy và trong bảy ngày sau đó không có lần land nào bị từ chối vì `.fgos/config.yaml` hoặc `.fgos/distribution.json`.

Kiểm nháp: `fgos coding verify --base origin/main`.
