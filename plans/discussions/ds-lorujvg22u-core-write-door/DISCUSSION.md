---
id: ds-lorujvg22u
title: "Cửa ghi tài liệu của lõi (documentation H2, bước 2): ý thiết kế của owner"
status: settled
source:
  - p-ixrbglli5o
created: 2026-12-27
---

# Cửa ghi tài liệu của lõi — Discussion

discussion: open

## Hand-off

- **Kết quả cần đạt:** agent nào thêm một ý mới vào tài liệu cũng tìm trước, chọn đúng chỗ đã có, và bị kiểm lại lúc commit; việc
  viết để agent tự do. Chi tiết ở §6.
- **Ràng buộc:** WD-D1, WD-D3 đến WD-D7. Không cấp thêm quyền ghi cho sandbox. Bật mức từ chối chỉ sau khi lệnh tìm chạy được
  trong worktree. D1-D11 của kế hoạch giữ nguyên, trừ các chỗ §6 "Đổi so với kế hoạch" nêu.
- **Ngoài phạm vi:** người duyệt mở tài liệu mới (bước 4), kỹ năng và mẫu tài liệu (bước 5), gộp 479 tài liệu cũ (bước 6), đổi cách
  xếp hạng tìm kiếm.
- **Nghiệm thu:** §7.
- **Planner thử trước khi viết pha:** ba điểm ở §6 "Phải thử trước".
- **Miền:** coding. **Nguồn:** `p-ixrbglli5o`; kế hoạch cần cập nhật `plans/261127-1003-h2-step2-core-write-door`. Câu duyệt cũ
  `q-c5xmzcyh3a` nói về phạm vi cũ: planner rút và hỏi lại.

## 1. Trạng thái hiện tại

Miền: coding. Vòng 17 (27/12). Đã chốt: WD-D1, WD-D3 đến WD-D7. O5 (thước đo) và cách xử lý commit của người là đề xuất, nằm trong
lần duyệt cuối. §6 và §7 đã cập nhật theo WD-D6, WD-D7. Bước tiếp: owner duyệt cả thảo luận.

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
| F17 | Giả định "sửa trong mục đã có thì đã đúng chỗ" không đứng vững: trong 541 commit chỉ sửa chữ, 311 có ít nhất một chỗ dài thêm từ 40 từ, 171 không có chỗ nào thêm tới 25 từ. Nhiều lần sửa thật ra là thêm ý mới | gần đúng, đếm số từ thêm trừ số từ bỏ ở từng chỗ | `git log -p -U0 --since=2026-12-01` |
| F18 | Dời chỗ gần như không xảy ra: 2 commit đổi chỗ hoặc đổi tên file, 0 commit chuyển nguyên một dòng từ 12 từ trở lên sang file khác. Spec đã ký còn cấm người viết tự dời (write-door 6.2), vì trước đây agent đổi cấu trúc để lách lời từ chối (document identity mục 2, điểm 4) | rõ về số; không đếm được đoạn dời có viết lại | như trên; write-door spec 6.2 |
| O1 | Ý thiết kế của owner cho cửa ghi | hỏi hẹp lại thành O2, O4; Q1 (`q-kfc7wye4u6`) đã rút | |
| O2 | Cửa phục vụ ai trước | đã chốt: WD-D1 | F4, F8 |
| O3 | Phiên trong worktree lấy chỉ mục ở đâu | đề xuất của shaper: đọc chỉ mục sẵn của main mà không ghi gì, phần quét chữ vẫn đọc worktree. Chưa kiểm: thư viện tìm (pkm) có mở được chỉ mục khi không có quyền ghi không, và model có nạp được trong sandbox không. Loại: mỗi worktree một chỉ mục (F11); chỉ nhờ máy chủ (F13) | F2, F10-F13 |
| O4 | Cửa bắt buộc tới đâu | đã chốt: WD-D6 | F1, F14, F17 |
| O7 | Hình thái của cửa | đã chốt: WD-D3. Chưa kiểm: phiếu lưu ở đâu để worker bị giới hạn ghi được và cổng commit đọc được | vòng 7, 8 |
| O8 | Kiểm những gì ở hai đầu | owner giao shaper tư vấn; bộ mặc định ở §6 | WD-D3, WD-D4; F15 |
| O9 | Phép kiểm có thêm và mở rộng được như verify không | đã chốt: WD-D4 | F16 |
| O10 | Lần sửa có phải qua cửa không | đã chốt: WD-D6 | F9, F17 |
| O11 | Dời chỗ khi sửa | đã chốt: WD-D7 | F18 |
| O5 | Thế nào là cửa có ích | đề xuất: đo hai tuần sau khi bản sửa lỗi tìm được phát hành; giữ cửa nếu ít nhất 1 trong 5 lượt dùng làm agent đổi chỗ ghi. Con số 1/5 là điểm khởi đầu, chưa có căn cứ đo | F3, F7 |
| O6 | Tên component | đã chốt: WD-D5. `fgos coding authority declare --update` không đổi được `id`, planner chọn cách khác (tiền lệ `099a04d71c`) | hàng `write-door` trong `packages/component-authority/model/components.yaml` |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng giữ | Nguồn |
|---|---|---|---|
| WD-D1 | Cửa ghi tài liệu phục vụ mọi agent sửa tài liệu khi đang làm việc; người viết rút kinh nghiệm là một trong các bên dùng, không phải đích riêng | 3-4 | owner chọn A vòng 3, xác nhận lại trong đề bài vòng 4; cùng hướng "cửa chung" owner chốt 24/11 |
| WD-D2 | Cửa giữ hai đầu: đầu vào tìm và lưu phiếu chọn chỗ, đầu ra đối chiếu lúc commit. Việc viết để agent tự do bằng công cụ thường; cửa chỉ kiểm tính đúng của vị trí. Không có lệnh ghi hộ nội dung | 7-8 | shaper đề xuất vòng 7, owner đồng ý và nêu lý do vòng 8 |
| WD-D3 | Thay WD-D2. Cửa kiểm ở hai đầu: trước khi viết và lúc commit; việc viết ở giữa để agent tự do bằng công cụ thường, không có lệnh ghi hộ nội dung. Phép kiểm không giới hạn ở vị trí: dùng mọi phép kiểm đúng đắn | 7-9 | owner vòng 8, nói rõ lại vòng 9 |
| WD-D4 | Phép kiểm là dữ liệu mở rộng được, hai cấu hình riêng như verify: `checks` (kiểm gì) và `moments` (khi nào, thứ tự nào). fgOS có bộ mặc định; dự án thêm, ghi đè hoặc bỏ, trừ hai phép làm nên cửa là "đã xét các chỗ tìm được" và "ghi đúng chỗ đã chọn"; thiếu một trong hai thì cấu hình bị từ chối | 10-13 | owner gợi ý vòng 10, nói rõ hai cấu hình vòng 11, chọn A vòng 13 |
| WD-D5 | Component `write-door` đổi tên thành `doc-writer-door`, một tên ở mọi chỗ đang có hiệu lực; tên cũ giữ làm alias, tài liệu lịch sử không sửa | 5-13 | owner vòng 5; phạm vi do shaper đề xuất, nhắc lại vòng 9 |
| WD-D6 | Cửa xét theo lượng ý mới, không theo tạo hay sửa. File hoặc mục mới: phải có phiếu từ trước. Sửa làm một chỗ dài thêm từ 40 từ (ngưỡng cấu hình được): không cần phiếu trước, lúc commit cửa tìm bằng đoạn vừa viết; chỗ đang sửa vắng khỏi kết quả thì trả lại để agent giữ kèm lý do hoặc dời. Sửa nhỏ hơn: miễn. Với lần sửa, bắt đầu ở mức chỉ ghi nhận, đo rồi mới bật trả lại | 16-17 | owner nêu vấn đề vòng 16, đồng ý vòng 17 |
| WD-D7 | Agent được dời một mục sang chỗ khác trong cùng commit: viết ở chỗ mới, để lại liên kết ở chỗ cũ, sửa các liên kết trỏ tới. Dời cả file hoặc sang khu vực khác chỉ mở yêu cầu, chờ bước 4. Sửa luật "người viết không dời" của write-door spec 6.2 (ký 12/11) | 16-17 | owner nêu nhu cầu vòng 16, đồng ý rõ vòng 17 |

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
- 2026-12-27, vòng 13. Owner: "A" (được tắt phép mặc định, trừ hai phép). Chốt WD-D4, WD-D5; viết lại §6 và §7; chuyển sang xin duyệt.
- 2026-12-27, vòng 14. Owner trong chat: "đồng ý đề xuất. còn gì cần bàn không." Cửa trạng thái không nhận bản shaper ghi hộ
  (`q-w3rawl5odk`), nên shaper hỏi lại để owner tự bấm (`q-gemibfzfzh`). Owner chọn "Sửa thêm", ghi chú kèm theo nói về việc của một
  phiên khác, không nêu điểm nào của thiết kế. Thảo luận vẫn mở, chờ owner nói rõ.
- 2026-12-27, vòng 15. Owner: ghi chú ở vòng 14 là dán nhầm, bỏ qua. Hỏi lại, owner vẫn chọn "Sửa thêm" (`q-gemibfzfzh`). Chưa duyệt;
  shaper hỏi owner muốn sửa điểm nào.
- 2026-12-27, vòng 16. Owner: "lúc đầu em nói chỉ áp dụng khi tạo mới, còn lúc edit thì không. lý do nào cho quyết đinh này? anh thấy
  khi edit đôi khi cũng có nhu cầu relocate vị trí tài liệu thì sao?" Shaper đo F17, F18; đề xuất O10, O11.
- 2026-12-27, vòng 17. Owner: "Đồng ý". Chốt WD-D6, WD-D7; cập nhật §6, §7; gửi duyệt lại.

## 6. Thiết kế đã chốt {#design}

`doc-writer-door` là cửa mà mọi agent đi qua khi thêm một ý vào tài liệu được bảo trì (WD-D1). Cửa kiểm ở hai đầu; ở giữa agent tự viết
bằng công cụ của mình (WD-D3).

```mermaid
flowchart LR
  A[agent có ý cần ghi] --> L[tìm: fgos doc locate]
  L -->|đọc, không ghi| I[(chỉ mục của main)]
  L -->|quét chữ| T[tài liệu trong worktree]
  L --> P[chọn chỗ, lưu phiếu]
  P --> K1{thời điểm write}
  K1 -->|qua| W[agent tự viết]
  K1 -->|không qua| P
  W --> K2{thời điểm commit}
  K2 -->|qua| D[commit]
  K2 -->|trả lại, từ chối| P
```

**Đầu vào.** Agent đưa ý cần ghi, cửa trả các chỗ có thể đã nói về ý đó: ứng viên theo nghĩa và mọi chỗ có cùng tên gọi. Agent đọc,
chọn một trong năm: ghi thêm, dời, hỏi, xin mở mới, không có chỗ. **Phiếu chọn chỗ** ghi: ý, chỗ ghi, lý do không chọn các chỗ khác, và
các chỗ sẽ sửa theo. Phiếu có cùng nội dung với file locate mà `attest` và `handoff` đang nhận (D2, D9 của kế hoạch), không có dạng
thứ hai.

**Đầu ra.** Phần kiểm là một lệnh của host `fgos`, để mọi dự án gọi được. Agent tự chạy lệnh này trước khi báo xong, vì với worker thì
runner mới là bên commit và lúc đó worker không còn để sửa. Hook commit gọi lại đúng lệnh đó làm chốt chặn. Hiện chỉ repo fgOS có hook
(F15); dự án khác tự gọi lệnh từ hook, CI hoặc `verify.checks` của mình.

**Khi nào cửa xét (WD-D6).** Theo lượng ý mới, không theo tạo hay sửa:

| Thay đổi | Số commit từ 01/12, trên 622 | Cửa làm gì |
|---|---|---|
| File mới hoặc mục mới | 81 | phải có phiếu trước khi viết, rồi qua đủ các phép lúc commit |
| Sửa, có một chỗ dài thêm từ 40 từ | 311 | không cần phiếu trước; lúc commit cửa tìm bằng đoạn vừa viết |
| Sửa nhỏ hơn | 230 | chỉ chạy phép `links` |

Với hàng giữa, chỗ đang sửa có trong kết quả tìm thì cho qua. Vắng thì trả lại, và agent giữ kèm lý do hoặc dời. Mức này bắt đầu là chỉ
ghi nhận: mẫu đo cũ cho thấy tài liệu đúng vắng khỏi 10 kết quả đầu ở 6/17 ca (F9). Số trong bảng là ước tính (F14, F17). Commit của
người, không có phiên agent: chỉ ghi nhận, không từ chối (giả định của shaper).

**Dời (WD-D7).** Agent dời một mục trong cùng commit: viết ở chỗ mới, để lại liên kết ở chỗ cũ, sửa các liên kết trỏ tới. Phép `links`
bắt liên kết chết; `target-matches` kiểm cả chỗ mới lẫn chỗ cũ. Dời cả file hoặc sang khu vực khác chỉ mở yêu cầu, chờ người duyệt ở
bước 4. Lời từ chối của cửa không gợi ý tạo khu vực, tách hay đổi loại tài liệu, vì đó là cách agent từng dùng để lách.

**Phép kiểm (WD-D4).** Hai cấu hình riêng:

- `checks`: tên, cách chạy, áp dụng cho loại thay đổi nào, khi không qua thì sao (từ chối, trả lại, chỉ ghi nhận).
- `moments`: `write` và `commit`, mỗi thời điểm là các nhóm tên. Một nhóm chạy hết và báo chung; nhóm trước còn lỗi thì nhóm sau chưa
  chạy.

Bộ mặc định (tên là nháp):

| Phép | Thời điểm | Kiểm gì | Không qua thì |
|---|---|---|---|
| `search-complete` | write | chỉ mục sẵn sàng, kết quả không dở dang | ghi nhận trên phiếu |
| `candidates-reviewed` (không tắt được) | write | mọi chỗ đứng đầu và chỗ cùng tên gọi đều được xét, có lý do | từ chối |
| `target-writable` | write | chỗ chọn còn hiệu lực, không phải file sinh tự động hay lịch sử | từ chối |
| `new-file-admitted` | write | file mới: đường dẫn đúng quy ước, có yêu cầu xin mở | từ chối |
| `links` | commit, nhóm 1 | các luật của doc-health đang có | từ chối |
| `target-matches` (không tắt được) | commit, nhóm 1 | file hoặc mục mới nằm đúng chỗ trên phiếu; mục được dời có liên kết ở chỗ cũ | từ chối |
| `promised-edits` | commit, nhóm 1 | chỗ phiếu nói sẽ sửa theo thì có thay đổi | từ chối |
| `search-again` | commit, nhóm 2 | có phiếu: tìm lại bằng đoạn vừa viết, không lộ chỗ nào chưa xét. Sửa từ 40 từ: chỗ đang sửa có trong kết quả | trả lại |
| `near-copy` | commit, nhóm 2 | không gần như chép một đoạn ở nơi khác | trả lại |

Có hai loại: phép có sẵn (hiểu phiếu và kết quả tìm) và lệnh của dự án (danh sách từ, không qua shell). Lệnh của dự án nhận phiếu cùng
các chỗ thay đổi, trả từng phát hiện kèm file, dòng, lý do. Phép chỉ dựa vào độ giống không bao giờ từ chối, chỉ trả lại để agent giải
thích. Điều cần phán đoán (hai chỗ nói ngược nhau, ý có đúng không) không chặn commit. Cấu hình đọc từ main checkout; phép khai mà không
xếp vào thời điểm nào thì cảnh báo; tên lạ thì từ chối; lỗi có sẵn từ trước không tính cho người đang sửa. Không làm: hệ plugin, ngôn
ngữ luật riêng, phép kiểm gọi agent. Mỗi phép có giới hạn thời gian.

**Tìm chạy được ở nơi agent làm việc.** `fgos doc locate` đọc chỉ mục sẵn của main mà không ghi gì; phần quét chữ đọc worktree. Mỗi
worktree một chỉ mục bị loại (F11), và nhờ máy chủ chạy hộ bỏ sót worker (F13). Mọi lượt gọi, kể cả lượt hỏng, đều được đếm (F3).

**Chủ sở hữu.** `doc-writer-door` giữ quy trình, phiếu và hai thời điểm; doc-checks giữ bộ kiểm duy nhất; document-identity giữ lệnh
tìm; semantic-search giữ chỉ mục. Không có component mới. Cửa không phụ thuộc domain coding; planner xem phần chạy danh sách lệnh của
verify có tách xuống chỗ dùng chung được không.

**Đổi so với kế hoạch.** Thêm: tìm không cần quyền ghi, phiếu và lệnh kiểm, cấu hình phép kiểm, đổi tên. Sửa D4: việc từ chối bằng mã
được kéo lên cho file và mục mới; người duyệt vẫn ở bước 4. Sửa write-door spec 6.2: người viết được dời một mục (WD-D7). Giữ: pha 8 (đường rút kinh nghiệm chạy được, D11) và pha 6 (đo), thêm nhóm
agent sửa tài liệu kèm mã. Kéo theo một quyền mới của lead, như bản cũ đã nêu: `knowledge attest` và `knowledge handoff`.

**Phải thử trước.** Nếu một điểm không được thì cách làm phải đổi, và planner quay lại hỏi khi kết quả cần đạt bị ảnh hưởng:

1. pkm mở được chỉ mục của main và nạp được model khi không có quyền ghi, từ cả head lẫn worker.
2. Phiếu lưu ở đâu để worker bị giới hạn ghi được và lệnh kiểm lúc commit đọc được.
3. `search-again` và `near-copy` tốn bao lâu và báo nhầm bao nhiêu. Hai phép này bắt đầu ở mức chỉ ghi nhận, lên mức trả lại sau khi đo.

## 7. Danh mục hạng mục / task {#tasks}

### Task: tìm không cần quyền ghi, đếm đủ {#task-locate-read-only}
Locate chạy từ head và worker trong worktree bằng chỉ mục của main; lượt hỏng cũng có bản ghi. WD-D1. Làm trước, các task khác dựa vào.
Verify nháp: test của `fgos-semantic-search` và `fgos-documentation` với thư mục chỉ mục chỉ đọc; một lượt chạy thật từ worker.

### Task: đổi tên thành doc-writer-door {#task-rename}
WD-D5. Gồm component, thư mục spec, đoạn quy trình chung, skill, quy tắc nhắc, liên kết. Đi trước task phiếu để không sửa hai lần.
Verify nháp: `rg` tên cũ ở phần đang có hiệu lực chỉ còn alias; `fgos coding authority render --check`; `npm run build:skills` không lệch.

### Task: phiếu và lệnh kiểm hai đầu {#task-ticket-and-checks}
WD-D3, WD-D4, WD-D6, WD-D7. Phiếu, hai thời điểm, dời một mục, bộ mặc định, cấu hình, lệnh kiểm, hook gọi lệnh. Sau hai task trên. Verify nháp: test từng phép một ca
qua và một ca không qua; một ca commit thật bị từ chối vì thiếu phiếu.

### Task: đường rút kinh nghiệm chạy được {#task-retro}
Pha 8 của kế hoạch, giữ nguyên (D11). Độc lập với task phiếu. Verify nháp: như pha 8.

### Task: đo {#task-measure}
Pha 6 mở rộng: 5 plan đã xong, và các thay đổi tài liệu kèm mã trong hai tuần sau khi phát hành. Cuối cùng.

### Tiêu chí nghiệm thu

Dấu là đề xuất của shaper; owner xác nhận khi duyệt.

1. [core] Từ một head và một worker bị giới hạn ghi, trong worktree, `fgos doc locate` trả ứng viên theo nghĩa bằng chỉ mục của main,
   không ghi gì vào main và không cần thêm quyền ghi.
2. [core] Mọi lượt locate, kể cả lượt hỏng, có bản ghi nối được với phiên đã gọi.
3. [core] Commit của agent thêm file hoặc mục mới mà không có phiếu, hoặc ghi khác chỗ trên phiếu, bị từ chối; thông báo nói rõ cần làm
   gì. Sửa trong mục đã có vẫn commit được khi không có phiếu; khi một chỗ dài thêm từ ngưỡng, cửa tìm bằng đoạn vừa viết và ghi nhận
   chỗ đang sửa có trong kết quả hay không.
4. [core] Agent chạy được cùng phép kiểm đó bằng một lệnh `fgos` trước khi báo xong, ở một dự án không phải fgOS.
5. [core] Dự án thêm được phép kiểm của mình, ghi đè và bỏ phép mặc định chỉ bằng cấu hình; cấu hình thiếu `candidates-reviewed` hoặc
   `target-matches` bị từ chối; cấu hình trên nhánh không có tác dụng với chính nhánh đó.
6. [core] Lỗi có sẵn từ trước trong tài liệu không chặn người sửa chỗ khác.
7. [core] Không phép kiểm nào từ chối commit chỉ vì điểm giống nhau.
8. [core] Tên đang có hiệu lực là `doc-writer-door` ở mọi chỗ; tìm theo tên cũ vẫn ra component.
9. [core] Quy trình `coding/retro` chạy được và lead ghi sổ được từ phiếu của worker (tiêu chí 11-14 của kế hoạch).
10. [core] Báo cáo đo 5 plan đã xong: ý được ghi thêm, xin mở, đã có sẵn; số quyết định lead phải sửa.
11. [core][live-proof: secretary] Sau hai tuần từ khi phát hành: bao nhiêu lần thêm file hoặc mục mới có phiếu, bao nhiêu lần cửa làm agent
    đổi chỗ ghi, bao nhiêu lần trả lại là nhầm. Giữ cửa nếu ít nhất 1 trong 5 lượt làm đổi chỗ ghi (con số khởi đầu, chưa có căn cứ đo);
    thấp hơn thì hỏi owner sửa hay bỏ.
12. [core] Agent dời được một mục trong một commit khi chỗ cũ có liên kết và không còn liên kết chết; dời cả file hoặc sang khu vực khác
    bị từ chối kèm cách mở yêu cầu.
13. [debt-ok] `search-again` và `near-copy` lên mức trả lại, với ngưỡng đã đo.
