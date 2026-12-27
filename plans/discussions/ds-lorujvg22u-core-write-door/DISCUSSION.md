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

Miền: coding. Vòng 9 (27/12). Đã chốt: WD-D1 (cửa cho mọi agent sửa tài liệu), WD-D3 (cửa kiểm ở hai đầu, agent tự viết; thay
WD-D2 vì owner nói rõ việc kiểm không giới hạn ở vị trí). Owner để shaper tư vấn các phép kiểm: bộ đề xuất nằm ở O8 và §6. Tạm chốt:
O4 (bắt buộc khi thêm file hoặc mục mới), O6 (tên `doc-writer-door`). Còn mở: O9 (phép kiểm là dữ liệu mở rộng được, owner gợi ý vòng
10), O5 (thước đo có ích). Kế hoạch vẫn `draft`;
`q-c5xmzcyh3a` chưa nên trả lời vì phạm vi sẽ đổi.

## 2. Mục tiêu & đề bài

Thiết kế cách agent ghi một điều mới vào tài liệu của dự án sao cho nó vào đúng chỗ đã có, thay vì tạo thêm một bản khác (owner xác
nhận 27/12). Thảo luận chốt ba điều: ai phải đi qua cửa và khi nào; cửa bắt buộc tới đâu; thế nào là cửa có ích để biết nên giữ,
sửa hay bỏ. Không thuộc phạm vi: ai duyệt việc mở tài liệu mới, gộp 479 tài liệu cũ, cách trình bày tài liệu cho người đọc.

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
| F10 | Trỏ locate từ phiên bị giới hạn sang main bằng `--dir` cũng hỏng: mỗi lần mở, nó ghi lại `profile.yaml` trong thư mục chỉ mục. Dùng chỉ mục của main mà không sửa mã là không được | rõ | chạy thật 27/12; `packages/semantic-search/rust/src/prepare.rs` |
| F11 | Chỉ mục của main nặng 395 MB; repo có 58 worktree (kể cả main). Mỗi worktree một chỉ mục là khoảng 22 GB, và lần dựng đầu mất 5 đến 20 phút | rõ về cỡ; tổng là ước tính | `du`; `git worktree list`; semantic-search spec mục 11, 12 |
| F12 | Dữ liệu chỉ mục của main ghi lần cuối 19/12; từ đó 113 file tài liệu đã đổi. Phần quét chữ đọc đĩa của worktree nên không cũ | rõ | ngày của `search.db`; `git log` |
| F13 | Head có kênh nhờ máy chủ chạy lệnh; worker của một lượt chạy thì không. Cách sửa chỉ qua kênh đó sẽ bỏ sót worker | rõ theo chú thích mã, chưa chạy thử với worker | `apps/fgos/src/routing.rs`, `head-request.v1.json` |
| F14 | Từ 01/12 có 622 commit chạm tài liệu trong corpus: 9 thêm file mới, 72 thêm mục mới (số tiêu đề thêm nhiều hơn số bỏ), 541 chỉ sửa chữ. Mức bắt buộc đề xuất ở O4 đụng tới 81 commit, khoảng 13%. Đếm theo tiêu đề nên là ước tính; cổng commit cho tài liệu đã có sẵn | gần đúng | `git log -p --since=2026-12-01`; `.githooks/pre-commit`, đoạn documentation gate |
| F15 | Cổng tài liệu lúc commit đã có và từ chối thật: liên kết sống, phần đầu file, đường dẫn chết, lệnh `fgos` có thật, một mã quy tắc chỉ một nơi định nghĩa. Nó chỉ chạy trong repo fgOS (thoát sớm khi không có `apps/fgos/Cargo.toml`) và là script Node; chạy tay trong worktree bị giới hạn thì hỏng vì không ghi được git-addon | rõ | `.githooks/pre-commit`, `documentationRefusal`; doc-checks spec mục 6, 12; chạy thật 27/12 |
| F16 | `verify` tách kiểm gì (`verify.checks`: tên và lệnh) khỏi khi nào (`verify.moments`: nhóm tên theo thời điểm); mặc định là dữ liệu của gói coding, dự án ghi đè theo tên hoặc thêm; đọc từ main checkout nên nhánh không tự hạ mức kiểm. Nó thuộc domain coding, chỉ trả qua hoặc không qua theo lệnh | rõ | `core/config-schema/verify.schema.yaml`; `domains/coding/checks.yaml`; D-ADR0103, component-authority spec luật 18 |
| O1 | Ý thiết kế của owner cho cửa ghi | hỏi hẹp lại thành O2, O4; Q1 (`q-kfc7wye4u6`) đã rút | |
| O2 | Cửa phục vụ ai trước | đã chốt: WD-D1 | F4, F8 |
| O3 | Phiên trong worktree lấy chỉ mục ở đâu | đề xuất của shaper: đọc chỉ mục sẵn của main mà không ghi gì, phần quét chữ vẫn đọc worktree. Chưa kiểm: thư viện tìm (pkm) có mở được chỉ mục khi không có quyền ghi không, và model có nạp được trong sandbox không. Loại: mỗi worktree một chỉ mục (F11); chỉ nhờ máy chủ (F13) | F2, F10-F13 |
| O4 | Cửa bắt buộc tới đâu | owner vòng 6 hỏi lại: thả cho bỏ qua thì phục vụ mục tiêu gì. Shaper rút đề xuất "chỉ đếm": nó không phục vụ mục tiêu nào của cửa. Đề xuất mới, chờ owner: thêm file hoặc thêm mục mới thì bắt buộc đã tìm, thiếu thì commit bị từ chối; sửa chữ trong mục đã có thì không bắt, chỉ đếm. Bật sau khi lệnh tìm chạy được trong worktree. Việc này kéo một phần của bước 4 lên sớm (D4 của kế hoạch). Chưa kiểm: cổng commit nối lượt tìm với commit bằng cách nào | F1, F14 |
| O7 | Hình thái của cửa | đã chốt: WD-D3. Chưa kiểm: phiếu lưu ở đâu để worker bị giới hạn ghi được và cổng commit đọc được | vòng 7, 8 |
| O8 | Kiểm những gì ở hai đầu | owner giao shaper tư vấn (vòng 9): dùng mọi phép kiểm đúng đắn. Bộ đề xuất ở §6, chưa chốt. Các phép kiểm đầu ra chạy trong bộ kiểm tài liệu sẵn có (doc-checks), không lập bộ thứ hai (doc-checks mục 7, quy tắc 1). Để cửa phục vụ được dự án khác, phần kiểm phải nằm trong lệnh của host, không chỉ trong hook của repo fgOS (F15). Chưa đo: thời gian tìm lại lúc commit, tỷ lệ báo nhầm | WD-D3; F15; document identity 8.1, 8.3 |
| O9 | Phép kiểm có thêm và mở rộng được như verify không | owner gợi ý vòng 10, để ngỏ bàn. Shaper đồng ý, đề xuất ở §6 "Mở rộng phép kiểm". Hỏi owner: dự án có được tắt phép kiểm mặc định không; đề xuất: được, trừ hai phép làm nên cửa (V2 đã tìm và xét, R1 ghi đúng chỗ). Để planner kiểm: phần chạy danh sách lệnh của `domains/coding/rust/src/checks.rs` có tách xuống chỗ dùng chung được không, để không có hai bộ chạy; cửa không được phụ thuộc domain coding | F16; design-principles 1, 2 |
| O5 | Thế nào là cửa có ích | đề xuất: đo hai tuần sau khi bản sửa lỗi tìm được phát hành; giữ cửa nếu ít nhất 1 trong 5 lượt dùng làm agent đổi chỗ ghi. Con số 1/5 là điểm khởi đầu, chưa có căn cứ đo | F3, F7 |
| O6 | Tên component | owner muốn đổi `write-door` thành `doc-writer-door` (vòng 5). Shaper đề xuất phạm vi: một tên ở mọi chỗ đang dùng, gồm hàng component và các bảng sinh từ nó, thư mục spec, đoạn quy trình chung `write-door.md`, các skill và spec trỏ tới, quy tắc `documentation-door`, `area` của dòng backlog đang mở; tên cũ giữ làm alias trong hàng component; tài liệu lịch sử và kế hoạch cũ không sửa. Tên mới chưa ai dùng; không thấy mã Rust nào dùng tên cũ. `fgos coding authority declare --update` không đổi được `id`, planner phải chọn cách khác (xem tiền lệ `099a04d71c`) | `rg write-door`; `packages/component-authority/model/components.yaml`, hàng `write-door`; help của `declare` |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng giữ | Nguồn |
|---|---|---|---|
| WD-D1 | Cửa ghi tài liệu phục vụ mọi agent sửa tài liệu khi đang làm việc; người viết rút kinh nghiệm là một trong các bên dùng, không phải đích riêng | 3-4 | owner chọn A vòng 3, xác nhận lại trong đề bài vòng 4; cùng hướng "cửa chung" owner chốt 24/11 |
| WD-D2 | Cửa giữ hai đầu: đầu vào tìm và lưu phiếu chọn chỗ, đầu ra đối chiếu lúc commit. Việc viết để agent tự do bằng công cụ thường; cửa chỉ kiểm tính đúng của vị trí. Không có lệnh ghi hộ nội dung | 7-8 | shaper đề xuất vòng 7, owner đồng ý và nêu lý do vòng 8 |
| WD-D3 | Thay WD-D2. Cửa kiểm ở hai đầu: trước khi viết và lúc commit; việc viết ở giữa để agent tự do bằng công cụ thường, không có lệnh ghi hộ nội dung. Phép kiểm không giới hạn ở vị trí: dùng mọi phép kiểm đúng đắn | 7-9 | owner vòng 8, nói rõ lại vòng 9 |

## 5. Q&A log

- 2026-12-27 08:28Z, vòng 1. Shaper soát hiện trạng (F1-F5) và hỏi owner Q1: những ý thiết kế nào của owner cho cửa ghi tài
  liệu chưa có trong kế hoạch. Chưa có trả lời.

- 2026-12-27, vòng 2. Owner: "chúng ta đang có 1 plan dang dở của thảo luận này, em đọc lại để nắm thêm chi tiết". Shaper đọc
  hết kế hoạch, thêm F6-F9, và hỏi O2: cửa phục vụ trước hết người rút kinh nghiệm hay mọi agent sửa tài liệu khi làm việc.
- 2026-12-27, vòng 3. Owner: "A" (mọi agent sửa tài liệu khi đang làm việc). Shaper thử `--dir` sang main (F10), đo cỡ chỉ mục
  (F11), viết §6 nháp và hỏi O4.
- 2026-12-27, vòng 3b. Owner: "mục tiêu của thảo luận này nhằm thiết kế cái gì". Shaper nói lại đề bài bằng lời thường.
- 2026-12-27, vòng 4. Owner: "đúng." Đề bài được xác nhận, WD-D1 được chốt; hỏi lại O4, kèm đề xuất O5.
- 2026-12-27, vòng 5. Owner hỏi tên component: `write-door`, con của `documentation`. Owner: "anh muốn đổi tên thành
  doc-writer-door". Ghi O6.
- 2026-12-27, vòng 6. Owner: "tại sao vẫn để thả cho agent bỏ qua cửa ghi, mục tiêu gì?" Shaper đo F14, rút đề xuất chỉ đếm, đề xuất
  bắt buộc khi thêm file hoặc mục mới.
- 2026-12-27, vòng 7. Owner: "hình thái của cửa ghi là gì, nó chỉ giúp xác định, tìm ra vị trí rồi agent ghi theo cách thông thường
  hay việc ghi cũng phải thông qua nó?" Shaper đề xuất cửa giữ hai đầu (O7). O4 còn chờ.
- 2026-12-27, vòng 8. Owner: "đồng ý 2 đầu, anh nghĩ như vậy tốt vì chúng ta không nên làm việc ghi, vốn nên để agent tự do, chúng ta
  chỉ kiểm tra tính đúng của vị trí." Chốt WD-D2; hỏi O8.
- 2026-12-27, vòng 9. Owner: "kiểm đúng vị trí là anh nói theo em thôi, chứ không phải giới hạn trong đó nha, có bao nhiêu phép kiểm
  đúng đắn thì nên dùng. ý anh chỉ đồng ý là kiểm 2 đầu. cac phép kiểm thì open cho em advise." WD-D3 thay WD-D2; viết bộ phép kiểm.
- 2026-12-27, vòng 10. Owner: "các phép kiểm này có thể thêm và mở rộng dạng như verify/test được không. này anh chỉ đề xuất thôi, anh
  sợ hardcode thì cứng. open for discuss." Shaper đọc verify (F16), đồng ý theo cùng dạng, nêu ba điểm khác và hỏi O9.
- 2026-12-27, vòng 11. Owner: "verify chia phép kiểm và thời điểm ra 2 cấu hình riêng". Ví dụ vòng 10 của shaper gộp thời điểm vào từng
  phép là sai dạng; sửa §6 thành hai cấu hình. Câu O9 về tắt phép mặc định còn chờ.
- 2026-12-27, vòng 12. Owner: "chỗ chúng ta có nên học không" (shaper hiểu: có nên học cách tách hai cấu hình của verify không). Trả lời:
  nên; ghi thêm phần nào học, phần nào không.

## 6. Thiết kế đã chốt {#design}

**Bản nháp: mới chốt WD-D1 và WD-D3; các điểm khác là đề xuất.**

Cửa ghi tài liệu là cửa chung: agent nào sửa tài liệu trong lúc làm việc cũng tìm nơi đã giữ ý đó trước khi viết. Người viết rút
kinh nghiệm là một trong các bên dùng. Thứ tự việc:

1. **Chạy được ở nơi agent làm việc.** `fgos doc locate` trả ứng viên theo nghĩa từ head và worker bị giới hạn ghi, trong
   worktree, bằng chỉ mục sẵn của main (O3). Không cấp thêm quyền ghi. Khi chỉ mục chưa sẵn hoặc cũ, câu trả lời nói rõ.
2. **Đếm đúng.** Mọi lượt gọi, kể cả lượt hỏng, để lại bản ghi nối được với phiên hoặc kế hoạch đã gọi (F3).
3. **Đường rút kinh nghiệm chạy được:** pha 8 của kế hoạch, giữ nguyên (D11).
4. **Đo hai nhóm, theo O5:** 5 plan đã xong (pha 6), và các thay đổi tài liệu đi kèm mã: bao nhiêu có qua cửa, cửa có đổi quyết định không.

```mermaid
flowchart LR
  A[agent sửa tài liệu trong worktree] --> L[fgos doc locate]
  R[người viết rút kinh nghiệm] --> L
  L -->|đọc, không ghi| I[(chỉ mục của main)]
  L -->|quét chữ| T[tài liệu trong worktree]
  L --> C[bản ghi lượt gọi, kể cả lượt hỏng]
  L --> P[agent chọn chỗ, cửa lưu phiếu]
  P --> W[agent tự viết]
  W --> G{commit: qua các phép kiểm?}
  G -->|qua| D[commit]
  G -->|không qua| P
```

Tên component là `doc-writer-door` (đổi từ `write-door`, O6), dùng một tên ở mọi chỗ đang có hiệu lực.

Hình thái (WD-D3): cửa giữ hai đầu, tìm và lưu phiếu chọn chỗ ở đầu vào, đối chiếu phiếu lúc commit ở đầu ra; phần viết ở giữa
dùng công cụ thường.

Các phép kiểm (O8, đề xuất). "Có" là đã chạy hôm nay, "mới" là phải làm.

| Đầu | Phép kiểm | Có sẵn | Khi không qua |
|---|---|---|---|
| Vào | V1. Lượt tìm đầy đủ: chỉ mục sẵn sàng, không trả kết quả một phần | trạng thái có, chưa ai kiểm | ghi rõ trên phiếu là thiếu |
| Vào | V2. Mỗi chỗ đứng đầu và mỗi chỗ có cùng tên gọi đều được xét, kèm lý do không chọn | có cho tài liệu tri thức, mới cho spec | từ chối phiếu |
| Vào | V3. Chỗ chọn ghi được: còn hiệu lực, không phải file sinh tự động, không phải lịch sử | mới | từ chối phiếu |
| Vào | V4. File mới: đường dẫn đúng quy ước, có yêu cầu xin mở kèm theo | quy ước có, phần nối vào phiếu mới | từ chối phiếu |
| Ra | R1. File hoặc mục mới nằm đúng chỗ trên phiếu | mới | từ chối commit |
| Ra | R2. Tìm lại bằng đoạn vừa viết: không còn chỗ đứng đầu nào phiếu chưa xét | mới | trả lại để đọc và ghi lý do |
| Ra | R3. Đoạn vừa viết không gần như chép lại một đoạn ở nơi khác | mới | trả lại: dẫn liên kết thay vì chép |
| Ra | R4. Chỗ nào phiếu nói là sẽ sửa theo thì có thay đổi thật | mới | từ chối commit |
| Ra | R5. Liên kết, phần đầu file, đường dẫn, lệnh, mã quy tắc trùng | có | từ chối commit |

Nguyên tắc: điều máy biết chắc thì từ chối; điều chỉ là giống nhau thì trả lại để agent giải thích, không từ chối vì điểm số; điều
cần phán đoán (hai chỗ nói ngược nhau, ý có đúng không) thì không chặn commit, để người duyệt mở tài liệu mới (bước 4) và bước rà
soát định kỳ (bước 6). R5 chạy cho mọi lần sửa; các phép còn lại chạy khi thêm file hoặc mục mới.

Mở rộng phép kiểm (O9, đề xuất). Danh sách phép kiểm là dữ liệu, cùng dạng với verify, không nằm cứng trong mã:

- Hai cấu hình riêng, như verify (owner, vòng 11): `checks` nói kiểm gì, `moments` nói khi nào và theo thứ tự nào.
- `checks`: mỗi phép khai tên, cách chạy, áp dụng cho loại thay đổi nào (file mới, mục mới, mọi lần sửa), khi không qua thì sao (từ
  chối, trả lại, chỉ ghi nhận). Không khai thời điểm ở đây.
- `moments`: hai thời điểm `write` và `commit`, mỗi thời điểm là các nhóm tên phép kiểm. Các phép trong một nhóm chạy hết và báo chung;
  nhóm trước còn lỗi thì nhóm sau chưa chạy, nên phép rẻ xếp trước phép tìm lại tốn thời gian. Một phép dùng được ở cả hai thời điểm.
- Học thêm từ verify: phép đã khai mà không có trong thời điểm nào thì cảnh báo; tên không tồn tại thì từ chối cấu hình; lỗi có sẵn từ
  trước không tính cho người đang sửa. Không học: cách chạy dự phòng khi thiếu `moments` (verify giữ để tương thích, cửa này chưa có gì
  phải tương thích).
- Hai loại: có sẵn (cần hiểu phiếu và kết quả tìm, như V2, R1, R2) và lệnh của dự án (một danh sách từ, chạy không qua shell).
- Lệnh của dự án nhận phiếu và danh sách chỗ thay đổi, trả về từng phát hiện kèm file, dòng, lý do. Chỉ qua hoặc không qua là không
  đủ, vì "trả lại để giải thích" cần biết giải thích điều gì.
- Bộ mặc định đi theo fgOS; dự án thêm phép mới hoặc ghi đè theo tên. Đọc từ main checkout, nên nhánh không tự hạ mức kiểm của mình.
- Không làm: hệ plugin, ngôn ngữ luật riêng, phép kiểm gọi agent. Mỗi phép có giới hạn thời gian.

Mức bắt buộc (O4, đề xuất): sau khi việc 1 xong, commit thêm file hoặc mục mới mà chưa tìm thì bị từ chối; sửa chữ trong mục đã có
chỉ được đếm.

Ngoài phạm vi: ai duyệt việc mở tài liệu mới (bước 4, admission), gộp 479 tài liệu cũ (bước 6), đổi cách xếp hạng.

## 7. Danh mục hạng mục / task {#tasks}
