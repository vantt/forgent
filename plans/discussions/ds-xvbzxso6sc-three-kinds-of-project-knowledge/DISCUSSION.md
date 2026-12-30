---
id: ds-xvbzxso6sc
title: "Three kinds of project knowledge: contributions, current truth, and documents for a reader"
status: open
domain: coding
source:
  - p-xfmgdaml2u
created: 2026-12-30
planner: head:shaper-ds-xvbzxso6sc
host: fg-server-sqs7es
---

discussion: open

# Three kinds of project knowledge: contributions, current truth, and documents for a reader

## 1. Trạng thái hiện tại

Tách từ `plans/discussions/ds-tdrfqhgen4-attest-only-registered-units/DISCUSSION.md` ngày 2026-12-30, owner đồng ý; bản trước khi tách nằm ở commit `007ae08770`. Thảo luận cũ giữ bản vá nhỏ cho attest và locate. Tên D-ID giữ nguyên; quyết định mới đánh số tiếp từ KD-D5.

Tên gọi đã chốt (KD-D7): **Spec** là mảnh 2, **Change** là mảnh 1, **View** là mảnh 3. Các dòng cũ trong mục 3, 4, 5 vẫn ghi mảnh 1, 2, 3.

Đã chốt: ba loại tri thức (KD-D1 đến KD-D3), thời điểm nhập Change vào Spec (KD-D4), hai mốc đăng ký Change (KD-D5), Spec là mục chính của sổ (KD-D6), tên gọi (KD-D7), lịch sử ra khỏi Spec (KD-D8), nguồn của View (KD-D9), luật viết View (KD-D10), View khi Spec đổi (KD-D11).

Đang mở, theo thứ tự nên bàn:

1. Sổ là gì: máy dựng từ thông tin có sẵn, hay nơi đăng ký bằng tay (đang hỏi owner, vòng 23).
2. Các Spec đang quá dài được tách thế nào. Shaper gợi ý thử tay trên một mảng trước, `docs/platform/supervision/spec.md`; owner chưa trả lời.
3. 479 trang trong sổ tri thức hiện nay là loại nào trong ba loại, và xử lý ra sao.

Giả định shaper tự đặt, owner có thể sửa: (a) mã nói "đang thế nào", quyết định đã duyệt nói "phải thế nào"; lệch nhau thì Spec ghi điều đang có và nêu khoảng cách. (b) Mỗi Change nói rõ nó thêm, sửa, bỏ câu nào của Spec.

## 2. Mục tiêu & đề bài

Agent ghi tài liệu liên tục nên tài liệu dễ trùng, manh mún và rải rác. Owner muốn một nơi biết dự án đang có tài liệu nào, viết gì, nằm ở đâu, để khi thêm hay sửa thì biết chỗ hoặc xin chỗ; và từ một nguồn tri thức gốc có thể viết nhiều tài liệu cho nhiều loại người đọc. Hiện một spec mảng gánh cả ba việc: ghi từng plan đã đổi gì, nói điều đang đúng, và kể chuyện cho người đọc. Thảo luận này định ra ba loại tri thức, luật chuyển từ loại này sang loại kia, và cách ghi mối nối giữa chúng.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Bằng chứng |
|---|---|---|
| Mục đích gốc (owner, vòng 2) | Hai ý. (1) Một nơi quản lý chung: có tài liệu nào, viết cái gì, nằm ở đâu, để biết chỗ hoặc xin chỗ mà ghi. (2) Từ một nguồn tri thức gốc, viết nhiều tài liệu cho nhiều loại người dùng và mục tiêu dùng | mục 5; khớp A1, A4 và A6 của `docs/platform/proposals/documentation-system-unification.md` |
| Nơi quản lý chung hiện nay là gì? | **Chưa rõ, đang mở.** Chỉ mục của locate trả lời "ở đâu, viết gì" cho phần lớn docs/ (bỏ history, proposals, distillery). Sổ đăng ký giữ danh tính, vòng đời và bằng chứng, nhưng chỉ cho 479 trang. Không nơi nào có cả hai | `document-identity/spec.md` 5.3-5.4; `fgos knowledge status` |
| Sổ có từng định phủ spec không? (quét vòng 3) | **Có.** Đề xuất gốc muốn mở rộng chính sổ này thành sổ nhiều hồ sơ, có hồ sơ `platform-docs` chứa cả spec. Spec tài liệu hiện hành ghi hồ sơ đó là phần để sau. Vì vậy "spec ở ngoài sổ" là trạng thái hiện nay, không phải bằng chứng rằng nó mãi ở ngoài | `docs/platform/proposals/documentation-system-unification.md` 4.3, 4.7.1; `docs/platform/documentation/spec.md:142` |
| How-to có từng sinh từ quy trình retrospective không? (quét vòng 3) | **Có, một phần.** Quy trình cũ tổng hợp capture thành tutorial, how-to, reference, explanation; một số trang trong docs/how-to có commit gốc "retrospective synthesis". Trang `use-fast-test-feedback-commands.md` và ba spec thì viết tay | `knowledge-registry.md`, phần End-user documentation carriage; git log |
| Spec là render hay mảnh gốc? (vòng 4) | Đề xuất của shaper, chưa chốt: tách ba loại. (1) Mảnh ghép của plan: log, đúng tại lúc viết. (2) Hiện trạng của mảng: state, ngắn, là chủ của sự thật, agent đọc. (3) Tài liệu cho người đọc: có cấu trúc và kể chuyện, viết khi chủ đề đủ chín, dựa trên (2). Spec mảng hiện nay gộp (2), (3) và một phần (1) | L1 trong `docs/platform/platform-foundations.md`; 61 spec, 17 cái trên 60 KB, lớn nhất 491 KB; `docs/platform/supervision/spec.md` 173 KB, 231 commit từ 2026-11-18 |
| Đã đến lúc mở rộng sổ chưa? (vòng 4) | Đề xuất của shaper, chưa chốt: chưa. Chưa rõ sổ sẽ ghi loại nào trong ba loại; bước xét duyệt chưa có; sổ hiện tại còn lỗi hình dạng (479 chủ đề cho 479 trang, 332 trang còn tạm). Nên mở khi cần biết tài liệu (3) đã lỗi thời so với những mảnh nào | `documentation-system-unification.md` 4.7.1 (sửa lỗi của sổ trước khi mở rộng) |
| Đã có đồ thị cho ba loại chưa? (vòng 6) | Chưa. `graph.db` của locate có 1.011 trang trong docs/ và 1.109 cạnh, tất cả cùng một loại `link`; plans/ không nằm trong đó. Bộ máy pkm đã có loại cạnh như `source`, `supports`, `superseded_by` nhưng tài liệu chưa dùng. Quan hệ của work item (`source`, `supersedes`...) nằm ở kho khác | đọc `graph.db` ngày 2026-12-30; `packages/work-item/contracts/work-item-vocabulary.v2.json` |
| Luật 1 -> 2 (vòng 6; thời điểm đã chốt ở KD-D4, phần còn lại chờ owner) | Có luật rời, thiếu bước bắt buộc: L1 (hiện trạng ghi đè), governance (quyết định mới thay cũ, mâu thuẫn là lỗi), DoD câu 6. Các skill lập plan, thực hiện và giao plan không nhắc việc cập nhật spec. Đề xuất, chờ owner: plan xong phải khai câu nào của mảnh 2 được thêm, sửa, bỏ, hoặc không đổi và vì sao; mã quyết định "đang thế nào", quyết định đã duyệt nói "phải thế nào", lệch thì ghi là khoảng cách; ghi đè, không chép lịch sử; mỗi câu truy được mảnh 1; không phân xử được thì hỏi | `docs/platform/governance.md` mục 4; grep 5 skill và plan-contract |
| Plan đang cập nhật mảnh 2 thế nào? (đo vòng 9) | Trong 10 ngày tới 2026-12-30 có 41 lần land nhánh plan có đổi file mã hoặc test. 27 lần có sửa docs/platform; 14 lần không sửa gì, và không thư mục plan nào trong 14 cái đó nhắc tới spec. Một số chỉ đổi test nên có thể đúng là không cần sửa; chưa phân xử từng cái. Khi có sửa thì chủ yếu viết thêm: khoảng 17.300 từ thêm, 2.000 từ bỏ trong các `spec.md`, không tính một lần dọn lớn (`ba0b3552c1`, bỏ khoảng 23.400 từ) | `git diff --word-diff` trên các commit `land .../plan` của main; grep `spec.md`, `documentation`, `no doc`, `no spec` trong 14 thư mục plan |
| Viết thêm thì spec trông ra sao? (vòng 9) | `docs/platform/supervision/spec.md` có khoảng 26.000 từ, phần "Lịch sử quyết định" khoảng 7.800 từ (30%). Phần thân cũng lẫn chuyện cũ: câu dạng "moved off the tick by plan ...", "`wait_due` is gone", "removed in ...". Người đọc phải tự lọc điều đang đúng | đọc mục 1, 1.2 và 8 của file đó |
| Thay câu cũ hay viết thêm, lịch sử ở đâu? (vòng 9; đã chốt ở KD-D8) | Thân spec chỉ nói điều đang đúng, plan thay thẳng câu cũ; lịch sử chuyển sang `decisions/` cạnh spec. Không phải đổi luật: DoD câu 6 đã cho phép `decisions/`. Việc dọn các spec cũ thuộc điểm mở 2 | `core/instructions/definition-of-done.md` câu 6 |
| Mảnh 2 cập nhật theo từng lần land hay một lần? (vòng 10-11) | Owner: một lần, khi plan xong; khi plan chưa xong thì tìm sự thật trong plan. Giữ nguyên KD-D4; đề xuất "mỗi lần land mang phần mảnh 2 của nó" của shaper đã rút. Số đo ủng hộ owner: 21 ngày qua chỉ 5 trong 48 plan land hơn một lần, khoảng cách từ lần đầu tới lần cuối dài nhất 25 giờ | `git log --first-parent`, các commit `land .../plan` |
| Mảnh 1 được đăng ký vào sổ khi nào? (vòng 11; đã chốt ở KD-D5) | Đăng ký cả plan như một mục, không theo từng lần sửa, với hai mốc. Khi plan được duyệt để làm (`ready`): ghi "đang làm" và mảng nó sẽ đổi. Khi plan xong: ghi "đã hợp nhất" hoặc "không đổi". Plan bỏ: ghi "đã bỏ". Nháp thì chưa đăng ký. Mốc đầu cần vì chỉ nhờ nó người đọc mảnh 2 mới biết có plan phải đọc thêm. Sổ nào giữ mục này còn mở (điểm mở 1) | `plan.md` đã khai `footprint`, thường có cả spec sẽ sửa; sổ tri thức hiện chỉ giữ trang tài liệu |
| Sổ ghi cả mảnh 1 và mảnh 2, hay chỉ mảnh 2? (vòng 12; đã chốt ở KD-D6) | Cả hai, nhưng khác vai. Mảnh 2 là mục chính, mỗi mảng một mục lâu dài, là nơi tìm sự thật. Mảnh 1 là dòng nối gắn dưới mục mảnh 2: plan nào đang đổi hoặc đã đổi mảng này. Sổ chỉ giữ mối nối; plan đang làm, xong hay bỏ thì đọc từ trạng thái có sẵn của plan, không chép sang. Khi tìm kiếm, mảnh 1 của plan đã xong không hiện như một nơi chứa sự thật | trang tri thức hiện nay đã có hình dạng này: một điều khẳng định kèm danh sách bằng chứng nối tới work item (`document-identity/spec.md`, đoạn "User knowledge units") |
| Thuật ngữ chuẩn cho ba mảnh (vòng 15; đã chốt ở KD-D7) | **Spec** (mảnh 2), **Change** (mảnh 1), **View** (mảnh 3). OpenSpec dùng đúng cặp spec và change với cùng cách vận hành: spec là nguồn sự thật, mô tả hệ thống đang chạy thế nào, xếp theo mảng; change nằm riêng, chỉ mô tả phần khác biệt (ADDED, MODIFIED, REMOVED), và được nhập vào spec khi change được lưu trữ. "View" theo ISO/IEC/IEEE 42010: cách trình bày trả lời mối quan tâm của một nhóm người liên quan. Vướng: L3 đã dùng "view" cho bản dựng lại từ Store (cùng ý "dẫn xuất"); spec tài liệu gọi nhóm này là "reading surfaces" | https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/docs/glossary.md ; https://openspec.dev/docs/core-concepts ; https://en.wikipedia.org/wiki/IEEE_1471 (nguồn thứ cấp, chưa đọc nguyên văn tiêu chuẩn) |
| View hiện nay có lỗi thời không? (đo vòng 17) | Có. Trong 24 trang ở docs/how-to và docs/user, 8 trang nhắc lệnh mà `fgos` đang cài trả lời "unknown verb" (`coordination`, `events`, `setup`); ít nhất 4 trang không có lời cảnh báo nào. Trang `run-a-coordination-session.md` có ghi ở đầu là lệnh đã thu hồi. Chưa đo docs/knowledge và docs/explanation | so tên lệnh trong trang với bảng lệnh, rồi chạy thử ba lệnh đó |
| Spec đổi thì View xử lý thế nào? (vòng 17; đã chốt ở KD-D11) | Đề xuất: View ghi nó dựa vào phần nào của Spec; phần đó đổi thì View tự bị đánh dấu "có thể đã cũ", viết lại khi có người cần. Việc đánh dấu cần View có mục trong sổ, dưới Spec nó dựa vào | dòng trên; đề xuất vòng 6 |
| Spec và View khác nhau ở đâu? (vòng 18; đã chốt ở KD-D9) | Owner: cả hai đều phụ thuộc Change, khác góc nhìn. Spec cô đọng, chính xác, cho developer và agent; View kể chuyện, cho một nhóm người đọc và mục tiêu sử dụng cụ thể. Shaper đồng ý, giữ một điểm của KD-D3: View lấy chuyện và lý do từ Change, còn sự thật thì qua Spec, để việc phân xử các Change mâu thuẫn chỉ làm một lần. Hệ quả: chỉ cần theo dõi Spec là biết View nào có thể đã cũ | KD-D2, KD-D3 |
| Ý kiến của shaper về góc nhìn View của owner (vòng 21; owner đồng ý vòng 22, chốt ở KD-D10) | Đồng ý phần chính, ba điểm bổ sung hoặc phản biện. (1) Mục tiêu đứng trước đối tượng: mục tiêu quyết định cấu trúc bài, đối tượng quyết định từ ngữ và độ sâu. (2) Kể chuyện không phải bản chất của View, chỉ hợp khi mục tiêu là hiểu vì sao; bài làm theo hoặc tra cứu mà kể chuyện thì khó dùng. (3) Đối tượng nhân mục tiêu dễ sinh quá nhiều bài: chỉ viết khi có người đọc thật, mặc định mỗi mục tiêu một bài, tách theo đối tượng khi một bài không phục vụ nổi | docs/knowledge và docs/explanation có 468 trang, trong khi chỉ thấy 2 trang ở docs có dòng khai đối tượng ở đầu dòng; `document-identity/spec.md` mục 5.1-5.2 ghi các trang này viết như chuyện, mỗi work item một chuyện, và đó là lý do khó biết nên thêm vào đâu |
| Sổ là gì? (vòng 23, chờ owner) | Đề xuất: danh mục do máy dựng, không ai ghi tay. Spec: từ các file spec đang có; Change: từ plan (trạng thái và danh sách file sẽ sửa); View: từ dòng "dựa vào" ở đầu bài. Hai mốc của KD-D5 khi đó là hai trạng thái có sẵn của plan. Khớp phán quyết cũ là đồ thị được dựng ra, không lưu riêng (tsk-1lv). Ngược với đề xuất gốc muốn mở rộng sổ đăng ký hiện có | `docs/platform/documentation/spec.md` mục 8; `documentation-system-unification.md` 4.3; trong các plan `2612*` đã xong, 135 trên 212 đã khai một spec, hoặc cả thư mục chứa spec, trong danh sách file sẽ sửa; 63 file spec trong docs/platform; sổ hiện có 479 trang, 332 còn tạm, có 1 trang trỏ tới file không tồn tại |
| Mảng, Change, Spec quan hệ thế nào? (vòng 24, chờ owner) | Đề xuất: Change là cả một việc, không phải một loại file. Nó gồm Discussion (vì sao, muốn gì; con người làm việc ở đây), Plan (làm thế nào; agent làm việc ở đây), báo cáo, và mọi tài liệu riêng của việc đó. Mảng là phần lâu dài của hệ thống, có Spec của nó. Một Change có thể đổi nhiều mảng, một mảng nhận nhiều Change. Nếu sau này có Design hay spec nội bộ của plan thì nó nằm trong Change; phép thử: tài liệu chỉ nói về một việc thì thuộc Change, nói điều đang đúng của mảng thì thuộc Spec. Mục 6 của Discussion hiện đã đóng vai Design. Để khỏi lẫn, chữ "Spec" chỉ dùng cho mảng | plan `2612*` đã xong: 212, có 61 cái khai nguồn là discussion; 96 cái khai file tài liệu của từ hai mảng trở lên, 37 cái một mảng, 79 cái không khai mảng nào; 38 trong 39 discussion chỉ sinh một plan; chỉ 1 thư mục plan có `design.md` |
| Luật 1 + 2 -> 3 (vòng 6) | Mới có nguyên tắc "surface được link hoặc sinh ra", chưa có cơ chế. Đề xuất, chờ owner: khai người đọc và mục đích trước; sự thật chỉ từ 2, chuyện từ 1 và nói rõ là chuyện cũ; viết khi có người cần và mảng đủ ổn định; ghi đã dựa vào phần nào, bản nào của 2; phần đó đổi thì đánh dấu cũ, không tự viết lại; thấy sai thì sửa 2 trước | doc-writer-door spec mục 5, 7; documentation spec mục 6 |
| Nhiều tài liệu từ một nguồn | Nguyên tắc đã ký (audience chỉ quyết định cách hiển thị); phần xây (reading surfaces) chưa có spec | `docs/platform/documentation/spec.md` mục 2, 4 (bước 7), 6 |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng giữ | Nguồn |
|---|---|---|---|
| KD-D1 | Tri thức của dự án có ba loại. **Mảnh 1**: phát sinh liên tục theo plan, có thể mâu thuẫn theo thời gian. **Mảnh 2**: hợp nhất các mảnh 1 có liên quan, nói điều đang đúng. **Mảnh 3**: render lại cho một loại người đọc và một mục đích | 4-6 | owner nêu hai dạng vòng 4, tự diễn đạt ba loại vòng 5, đồng ý vòng 6 |
| KD-D2 | Mảnh 2 phân xử mâu thuẫn và đối chiếu với mã thật, không chỉ gộp. Agent lấy sự thật hiện tại từ mảnh 2, không từ mảnh 1 | 4-6 | shaper đề xuất, owner đồng ý vòng 6 |
| KD-D3 | Mảnh 3 lấy sự thật từ mảnh 2, lấy câu chuyện và lý do từ mảnh 1. Khi lệch nhau, mảnh 2 đúng | 5-6 | shaper đề xuất, owner đồng ý vòng 6 |
| KD-D4 | Hợp nhất 1 -> 2 **ngay khi từng plan xong**: chính plan đó cập nhật mảnh 2 (spec của mảng) rồi mới được đóng; không đổi gì thì ghi "không đổi" và vì sao. Loại: gom theo đợt, vì giữa hai đợt agent đọc phải sự thật sai và người gom phải đoán lại ý của plan. Chỉ chốt thời điểm, chưa chốt cách làm | 7 | shaper đề xuất, owner chọn A vòng 7 |
| KD-D5 | Mảnh 1 được đăng ký vào sổ ở hai mốc: khi plan được duyệt để làm, kèm mảng nó sẽ đổi; và khi plan xong (đã hợp nhất, hoặc không đổi và vì sao). Nháp thì chưa đăng ký; sửa tài liệu trong lúc làm không phải đăng ký lại. Loại: chỉ đăng ký khi xong, vì trong lúc plan chạy người đọc mảnh 2 không biết có thay đổi | 11-14 | shaper đề xuất, owner chọn A vòng 12 |
| KD-D6 | Mảnh 2 là mục chính của sổ và là nơi tìm sự thật. Mảnh 1 chỉ có tên plan ghi dưới mảng nó sửa; nội dung ở lại thư mục plan. Khi plan đang chạy, phần nó đang đổi thì đọc trong plan | 11-14 | owner nêu (vòng 11, 13), shaper cụ thể hóa |
| KD-D7 | Tên gọi: **Spec** (mảnh 2, chính), **Change** (mảnh 1), **View** (mảnh 3). "Render" chỉ dùng cho hành động máy sinh ra file. Loại: đánh số, vì làm người đọc tưởng mảnh 1 là chính; Render và Read làm tên mảnh 3 | 14-17 | owner yêu cầu tên đúng thuật ngữ, shaper tra và đề xuất, owner "Chốt" vòng 17 |
| KD-D8 | Spec chỉ nói điều đang đúng: khi plan xong, câu cũ được thay thẳng, lịch sử chuyển sang `decisions/` cạnh spec. Áp dụng cho các plan về sau; dọn spec cũ bàn riêng. Loại: để lịch sử ở cuối spec, vì file dài dần; để lẫn như nay | 9-17 | shaper đề xuất vòng 9, owner chọn A vòng 14 |
| KD-D9 | View cần cả Spec và Change: điều nói về hiện tại phải khớp Spec, chuyện và lý do lấy từ Change (làm rõ KD-D3). Cách viết tùy loại tài liệu, do mục tiêu sử dụng và đối tượng sử dụng quyết định. Spec thì cô đọng, chính xác, cho developer và agent | 18-20 | owner nêu vòng 18, chốt vòng 20; shaper thêm điểm sự thật qua Spec |
| KD-D10 | Luật viết View, thay phần cách viết của KD-D9: mục tiêu sử dụng quyết định cấu trúc, đối tượng quyết định cách nói; kể chuyện là một lối viết, dùng khi người đọc cần hiểu vì sao. Chỉ viết khi có người đọc thật đang cần; mặc định mỗi mục tiêu một bài, tách theo đối tượng khi một bài không phục vụ nổi | 18-22 | owner nêu mục tiêu và đối tượng, shaper phản biện vòng 21, owner đồng ý vòng 22 |
| KD-D11 | Khi phần Spec mà một View dựa vào thay đổi, View được tự động đánh dấu "có thể đã cũ" và viết lại khi có người cần. View có mặt trong sổ, dưới Spec nó dựa vào. Loại: plan phải sửa hết View trước khi đóng, vì plan nặng thêm và dễ ra bài vá víu; để như nay | 17-23 | shaper đề xuất từ vòng 6, owner chọn A vòng 23 |

## 5. Q&A log

Các vòng 2 đến 7 chuyển nguyên văn từ thảo luận cũ; "vòng 1" ở đó là phương án hẹp P1-P3, vẫn nằm lại bên đó.

- 2026-12-30, vòng 2, owner (tóm ý): agent ghi tài liệu liên tục nên dễ trùng, manh mún, rải rác; vì vậy cần một nơi quản lý chung biết đang có tài liệu nào, viết gì, nằm ở đâu, để khi thêm hay sửa thì biết chỗ hoặc xin chỗ phù hợp. Ngoài ra, từ một nguồn tri thức gốc có thể có nhiều loại tài liệu cho người dùng và mục tiêu khác nhau. Owner cần hiểu mục đích gốc và bối cảnh trước, chưa chốt gì.
- 2026-12-30, vòng 3, owner (tóm ý): những gì đã nói là trí nhớ, cần quét lại xem vision có đúng không và mã đã làm tới đâu; owner chưa hiểu vì sao locate tìm ra cả hai loại trang rồi có lỗi, và lỗi đó nghĩa là gì. Shaper quét và sửa lại điều mình nói ở vòng 2 (hai dòng "quét vòng 3" ở mục 3). Chưa chốt gì.
- 2026-12-30, vòng 4, owner (tóm ý): hỏi đã đến lúc mở rộng sổ chưa, và spec là render hay mảnh tri thức gốc. Owner nêu hai dạng spec: spec của plan/item là một mảnh nhỏ, cần chính xác, ngắn gọn cho agent; spec của một mảng cần tích lũy có khi cả tháng, có cấu trúc, cách tiếp cận và xen kể chuyện cho người đọc. Shaper đề xuất ba loại và chưa mở rộng sổ (mục 3).
- 2026-12-30, vòng 5, owner (tóm ý, dạng câu hỏi xác nhận): mảnh 1 phát sinh liên tục và có thể mâu thuẫn theo thời gian; mảnh 2 hợp nhất mọi mảnh 1 có liên quan; mảnh 3 là render lại có mục đích riêng cho người đọc. Shaper: đúng, kèm hai điểm làm rõ. Mảnh 2 phải phân xử mâu thuẫn và khớp với thực tế (mã), không chỉ gộp. Mảnh 3 lấy sự thật từ 2, lấy câu chuyện và lý do từ 1. Hệ quả đang xét: thứ sổ nên ghi là hai mối nối 1 -> 2 và 2 -> 3; attest bị từ chối ở phase 6 chính là mối nối 1 -> 2. Chưa mint D-ID.
- 2026-12-30, vòng 6, owner: đồng ý mô hình ba mảnh và hai điểm làm rõ; yêu cầu concept rõ ràng cho ba mảnh; hỏi đã có graph cho loại này chưa, 1 -> 2 theo luật gì, 1 + 2 -> 3 theo luật gì. Shaper tra mã và ghi kết quả cùng luật đề xuất ở mục 3.
- 2026-12-30, vòng 7: shaper hỏi khi nào cập nhật spec của mảng: A, ngay khi từng plan xong; B, gom theo đợt. Owner: "A". Shaper có nêu khi hỏi: việc dọn cho gọn (bỏ trùng, sắp lại bố cục) vẫn có thể làm theo đợt; đây là ghi chú, chưa phải quyết định riêng. Giá đã nói rõ: mỗi plan thêm một bước, hai plan cùng sửa một spec có thể phải chờ nhau.
- 2026-12-30, vòng 8: shaper đề xuất tách bản vá nhỏ khỏi mô hình ba mảnh. Owner: "đồng ý tách." Phần mô hình thành thảo luận này, với row riêng p-xfmgdaml2u.
- 2026-12-30, vòng 9: shaper đo cách các plan gần đây cập nhật spec (ba dòng "vòng 9" ở mục 3) rồi hỏi: A, thân spec chỉ nói điều đang đúng, lịch sử sang `decisions/`; B, cũng thay câu cũ nhưng lịch sử ở lại cuối spec; C, giữ như nay. Shaper khuyến nghị A. Chờ owner trả lời.
- 2026-12-30, vòng 10, owner: hỏi câu vòng 9 nói về mảnh 1 hay 2 (shaper: mảnh 2; phần lịch sử lẫn trong đó là mảnh 1). Owner hỏi tiếp (tóm ý): tài liệu riêng của plan, sửa đi sửa lại khi đang làm, có phải mảnh 1 không, và mảnh 1, mảnh 2 được cập nhật lúc nào. Shaper: đúng là mảnh 1; thời điểm như dòng "vòng 10" ở mục 3. Câu A/B/C của vòng 9 vẫn chờ owner.
- 2026-12-30, vòng 11, owner (tóm ý): khi plan chưa xong thì sự thật nên tìm trong plan, cập nhật mảnh 2 liên tục không phù hợp; điều quan trọng là khi nào mảnh 1 được đăng ký vào sổ. Shaper đo lại, đồng ý, rút đề xuất ở vòng 10 và đề xuất hai mốc đăng ký (mục 3). Chờ owner.
- 2026-12-30, vòng 12, owner: "Chọn A" (đăng ký mảnh 1 ở hai mốc). Hỏi tiếp: cả mảnh 1 và 2 đều ghi sổ hay chỉ mảnh 2. Shaper: cả hai, khác vai (mục 3). Hai mốc chưa mint D-ID, chờ giữ qua thêm một vòng.
- 2026-12-30, vòng 13, owner: chưa hiểu phần mảnh 1; shaper giải thích lại bằng ví dụ một plan (sổ chỉ ghi tên plan dưới mảng nó sửa, nội dung vẫn ở thư mục plan). Owner hỏi xác nhận: "vậy tính ra thì mảnh 2 mới là chính?" Shaper: đúng, mảnh 2 là mục chính của sổ và là nơi tìm sự thật; ngoại lệ là phần mà một plan đang chạy đang đổi.
- 2026-12-30, vòng 14, owner: "Đồng ý A" (lịch sử sang `decisions/`, mảnh 2 chỉ còn điều đang đúng). Nêu: gọi 1, 2, 3 tạo cảm giác 1 là chính, có nên đặt tên dễ hiểu hơn. Shaper: nên; đề xuất Hiện trạng, Thay đổi, Bài đọc ("Thay đổi" thay cho "Đóng góp" đã đề xuất trước đó, vì mỗi plan là một thay đổi lên hiện trạng). Chờ owner.
- 2026-12-30, vòng 15, owner: "Tên đúng thuật ngữ đi." Shaper tra thuật ngữ sẵn có và đề xuất Spec, Change, View (mục 3). Chờ owner.
- 2026-12-30, vòng 16, owner: "Spec, Change, View hay Render hay Read". Hai tên đầu không bị phản đối; tên thứ ba còn cân. Shaper khuyến nghị View: "render" trong fgOS đang chỉ file máy tự sinh, không sửa tay, còn mảnh 3 là bài có người hoặc agent viết; "read" là động từ, đứng một mình không rõ là tài liệu gì. Chờ owner.
- 2026-12-30, vòng 17, owner: "Chốt" bộ tên Spec, Change, View. Shaper đo View hiện có rồi hỏi khi Spec đổi thì View xử lý thế nào: A, đánh dấu có thể đã cũ và viết lại khi cần; B, plan phải sửa mọi View liên quan trước khi đóng; C, như nay. Khuyến nghị A. Chờ owner.
- 2026-12-30, vòng 18, owner (tóm ý, dạng câu hỏi): View phụ thuộc Change dưới góc nhìn kể chuyện cho người đọc và mục tiêu cụ thể; Spec phụ thuộc Change dưới góc nhìn cô đọng, chính xác, cho developer và agent. Shaper: đúng, thêm một điểm là sự thật trong View đi qua Spec (mục 3). Câu A/B/C của vòng 17 vẫn chờ.
- 2026-12-30, vòng 19-20, owner hỏi lại View lấy từ Spec chứ không phải Changes à; shaper: từ cả hai, chỉ câu nói về hiện tại phải khớp Spec. Owner: "ok vậy View cần cả Spec và Changes. Còn cách viết thì tùy loại tài liệu, chủ yếu là mục tiêu sử dụng và đối tượng sử dụng sẽ ảnh hưởng tới cách viết." Shaper: hệ quả là mỗi View phải khai hai điều đó trước khi viết. Câu A/B/C của vòng 17 vẫn chờ.
- 2026-12-30, vòng 21, owner: "Em không có ý kiến hay advise nào về góc nhìn View của anh à?" Shaper nhận là đã ghi quyết định mà chưa nêu ý kiến; nêu ba điểm (mục 3). Có thể phải sửa cách ghi KD-D9. Chờ owner.
- 2026-12-30, vòng 22, owner: "Đồng ý." Shaper hiểu là đồng ý câu luật gộp và hai lời khuyên ở điểm 3, và nói lại cách hiểu đó cho owner. Câu A/B/C của vòng 17 vẫn chờ.
- 2026-12-30, vòng 23, owner: "A" (View được đánh dấu có thể đã cũ). Shaper tra sổ hiện có và hỏi sổ là gì: A, máy dựng từ thông tin có sẵn; B, mở rộng sổ đăng ký hiện có. Khuyến nghị A. Hai luật Change -> Spec còn lại ghi thành giả định ở mục 1. Chờ owner.
- 2026-12-30, vòng 24, owner (tóm ý): muốn mô tả lại quan hệ giữa Mảng, Changes (Plan, Discussion) và Spec; plan có cả discussion, con người chủ yếu làm việc trên discussion; chưa rõ cách viết tài liệu của plan, và sau này cải tiến shaper có sinh thêm tài liệu Design hoặc spec nội bộ của plan không. Shaper: đề xuất ở mục 3. Câu sổ do máy dựng hay đăng ký (vòng 23) vẫn chờ.

## 6. Thiết kế đã chốt {#design}

Mới chốt phần khung; các điểm mở ở mục 1 còn nên chưa đủ để lập kế hoạch.

```mermaid
flowchart LR
  P[Plan, thao luan, quyet dinh] --> A[Change: thay doi cua tung plan]
  A -->|mot lan, truoc khi plan dong, KD-D4| B[Spec: dieu dang dung cua mot mang]
  M[Ma that] -->|doi chieu, KD-D2| B
  B -->|lich su, KD-D8| D[decisions/ canh spec]
  B -->|su that| C[View: ban viet cho mot loai nguoi doc]
  A -->|cau chuyen va ly do| C
  B --- S[So: moi mang mot muc chinh, KD-D6]
  B -.->|spec doi thi danh dau co the da cu, KD-D11| C
  A -.->|ten plan, luc bat dau va luc xong, KD-D5| S
```

**Spec** là chính: nó nói điều đang đúng của một mảng, khớp với mã, và là nơi người và agent tìm sự thật. Nó không kể chuyện cũ; lịch sử nằm ở `decisions/` cạnh nó. **Change** là nguồn làm Spec thay đổi: tài liệu riêng của plan được sửa tự do khi plan chạy và đứng yên khi plan đóng; các Change có thể mâu thuẫn nhau theo thời gian. Khi plan được duyệt để làm, tên nó được ghi vào sổ dưới mảng nó sẽ đổi, để người đọc Spec biết phải đọc thêm plan. Trước khi đóng, plan cập nhật Spec một lần, thay thẳng câu cũ, hoặc ghi "không đổi" và vì sao. Spec viết cô đọng, chính xác, cho developer và agent. **View** viết cho một mục tiêu sử dụng và một đối tượng: mục tiêu quyết định cấu trúc, đối tượng quyết định cách nói; kể chuyện chỉ dùng khi người đọc cần hiểu vì sao. View chỉ được viết khi có người đọc thật đang cần, mặc định mỗi mục tiêu một bài. Khi phần Spec nó dựa vào thay đổi, nó được đánh dấu "có thể đã cũ" và viết lại khi có người cần. Nó cần cả hai nguồn: điều nói về hiện tại khớp với Spec, chuyện và lý do lấy từ Change. Khi nó lệch với Spec thì Spec đúng.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có: chờ các điểm mở ở mục 1.
