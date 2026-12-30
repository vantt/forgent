---
id: ds-tdrfqhgen4
title: "The retrospective writer attests only registered units, and locate tells it which ones they are"
status: open
domain: coding
source:
  - p-nqu7y7rr3j
created: 2026-12-30
---

discussion: open

# The retrospective writer attests only registered units, and locate tells it which ones they are

## 1. Trạng thái hiện tại

Vòng 7 (2026-12-30): chốt thời điểm hợp nhất 1 -> 2 (KD-D4). Đang mở: các luật còn lại của 1 -> 2, luật 1 + 2 -> 3, đồ thị mối nối, và phạm vi của thảo luận này.

Vòng 6 (2026-12-30): mô hình ba mảnh đã chốt (KD-D1 đến KD-D3). Đang mở: luật 1 -> 2, luật 1 + 2 -> 3, đồ thị mối nối, và phạm vi của thảo luận này.

Vòng 5 (2026-12-30): owner diễn đạt lại mô hình ba loại, khớp với đề xuất; còn chờ owner xác nhận hai điểm làm rõ ở mục 5.

Vòng 4 (2026-12-30): owner nêu hai dạng spec; shaper đề xuất tách ba loại tài liệu và chưa mở rộng sổ, chờ ý kiến owner.

Vòng 3 (2026-12-30): đã quét lại vision và mã theo yêu cầu của owner, kết quả ở mục 3; vẫn chưa chốt gì.

Vòng 2 (2026-12-30): owner cho bối cảnh gốc của cả hệ quản trị tài liệu và nói rõ là **chưa chốt gì, chưa cần làm gì**. Khối hand-off và câu xin duyệt q-ntas3af3t3 của vòng 1 đã rút lại. Hướng P1-P3 ở mục 4 chỉ còn là một phương án hẹp để tham khảo. Điểm đang mở: sổ đăng ký tri thức đóng vai gì so với chỉ mục tìm kiếm, khi điều owner cần là một nơi biết mọi tài liệu.

## 2. Mục tiêu & đề bài

Sau khi một plan xong, một agent viết lại điều plan đó cho thấy (claim) vào tài liệu đã mang sẵn điều ấy, rồi lead ghi nhận bằng `fgos knowledge attest`. Lần đo ngày 2026-12-30 trên 5 plan cho 10 claim; cả 10 được viết vào 4 trang nằm ngoài sổ đăng ký, nên cả 10 lần ghi nhận bị từ chối. Các dòng bằng chứng vẫn ở trên main. Việc cần làm là để người viết biết trước trang nào ghi nhận được, và biết phải làm gì khi trang đó không ghi nhận được.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Bằng chứng |
|---|---|---|
| Có nên đưa 4 trang này vào sổ không? | Rõ: không. Ba trang là spec, một trang là guide; thiết kế đã ký gọi đó là tài liệu tổng hợp, khác với đơn vị tri thức mang đúng một claim | `docs/platform/documentation/subcomponents/document-identity/spec.md:137-138` |
| Claim nằm ở trang ngoài sổ thì làm gì? | Đã quyết từ trước: ghi tên trang và mục, không attest; tài liệu tổng hợp chỉ sửa khi claim làm đổi điều nó nói | D3 của `plans/261127-1003-h2-step2-core-write-door/plan.md`; bước 6 của `core/skills/_shared/doc-writer-door.md` |
| Vì sao người viết vẫn nộp phiếu? | Rõ, hai nguyên nhân. (a) Câu trả lời của locate không có trường nào về đăng ký. (b) Văn bản mâu thuẫn: skill và task-spec nói trang ngoài sổ không cần phiếu, nhưng luật cứng của skill và phần verify của task-spec đòi phiếu cho mọi claim | `packages/documentation/rust/src/port.rs` (`Candidate`); `domains/coding/task-specs/compound-learn.md`, Verify-template |
| Có thể đoán theo thư mục không? | Không chắc chắn: doc-checks spec ghi còn 20 tài liệu người dùng chưa đăng ký | `docs/platform/documentation/subcomponents/doc-checks/spec.md:207` |
| Mục đích gốc (owner, vòng 2) | Hai ý. (1) Một nơi quản lý chung: có tài liệu nào, viết cái gì, nằm ở đâu, để biết chỗ hoặc xin chỗ mà ghi. (2) Từ một nguồn tri thức gốc, viết nhiều tài liệu cho nhiều loại người dùng và mục tiêu dùng | mục 5; khớp A1, A4 và A6 của `docs/platform/proposals/documentation-system-unification.md` |
| Nơi quản lý chung hiện nay là gì? | **Chưa rõ, đang mở.** Chỉ mục của locate trả lời "ở đâu, viết gì" cho phần lớn docs/ (bỏ history, proposals, distillery). Sổ đăng ký giữ danh tính, vòng đời và bằng chứng, nhưng chỉ cho 479 trang. Không nơi nào có cả hai | `document-identity/spec.md` 5.3-5.4; `fgos knowledge status` |
| Sổ có từng định phủ spec không? (quét vòng 3) | **Có.** Đề xuất gốc muốn mở rộng chính sổ này thành sổ nhiều hồ sơ, có hồ sơ `platform-docs` chứa cả spec. Spec tài liệu hiện hành ghi hồ sơ đó là phần để sau. Vì vậy "spec ở ngoài sổ" là trạng thái hiện nay, không phải bằng chứng rằng nó mãi ở ngoài | `docs/platform/proposals/documentation-system-unification.md` 4.3, 4.7.1; `docs/platform/documentation/spec.md:142` |
| How-to có từng sinh từ quy trình retrospective không? (quét vòng 3) | **Có, một phần.** Quy trình cũ tổng hợp capture thành tutorial, how-to, reference, explanation; một số trang trong docs/how-to có commit gốc "retrospective synthesis". Trang `use-fast-test-feedback-commands.md` và ba spec thì viết tay | `knowledge-registry.md`, phần End-user documentation carriage; git log |
| Spec là render hay mảnh gốc? (vòng 4) | Đề xuất của shaper, chưa chốt: tách ba loại. (1) Mảnh ghép của plan: log, đúng tại lúc viết. (2) Hiện trạng của mảng: state, ngắn, là chủ của sự thật, agent đọc. (3) Tài liệu cho người đọc: có cấu trúc và kể chuyện, viết khi chủ đề đủ chín, dựa trên (2). Spec mảng hiện nay gộp (2), (3) và một phần (1) | L1 trong `docs/platform/platform-foundations.md`; 61 spec, 17 cái trên 60 KB, lớn nhất 491 KB; `docs/platform/supervision/spec.md` 173 KB, 231 commit từ 2026-11-18 |
| Đã đến lúc mở rộng sổ chưa? (vòng 4) | Đề xuất của shaper, chưa chốt: chưa. Chưa rõ sổ sẽ ghi loại nào trong ba loại; bước xét duyệt chưa có; sổ hiện tại còn lỗi hình dạng (479 chủ đề cho 479 trang, 332 trang còn tạm). Nên mở khi cần biết tài liệu (3) đã lỗi thời so với những mảnh nào | `documentation-system-unification.md` 4.7.1 (sửa lỗi của sổ trước khi mở rộng) |
| Đã có đồ thị cho ba loại chưa? (vòng 6) | Chưa. `graph.db` của locate có 1.011 trang trong docs/ và 1.109 cạnh, tất cả cùng một loại `link`; plans/ không nằm trong đó. Bộ máy pkm đã có loại cạnh như `source`, `supports`, `superseded_by` nhưng tài liệu chưa dùng. Quan hệ của work item (`source`, `supersedes`...) nằm ở kho khác | đọc `graph.db` ngày 2026-12-30; `packages/work-item/contracts/work-item-vocabulary.v2.json` |
| Luật 1 -> 2 (vòng 6; thời điểm đã chốt ở KD-D4, phần còn lại chờ owner) | Có luật rời, thiếu bước bắt buộc: L1 (hiện trạng ghi đè), governance (quyết định mới thay cũ, mâu thuẫn là lỗi), DoD câu 6. Các skill lập plan, thực hiện và giao plan không nhắc việc cập nhật spec. Đề xuất, chờ owner: plan xong phải khai câu nào của mảnh 2 được thêm, sửa, bỏ, hoặc không đổi và vì sao; mã quyết định "đang thế nào", quyết định đã duyệt nói "phải thế nào", lệch thì ghi là khoảng cách; ghi đè, không chép lịch sử; mỗi câu truy được mảnh 1; không phân xử được thì hỏi | `docs/platform/governance.md` mục 4; grep 5 skill và plan-contract |
| Luật 1 + 2 -> 3 (vòng 6) | Mới có nguyên tắc "surface được link hoặc sinh ra", chưa có cơ chế. Đề xuất, chờ owner: khai người đọc và mục đích trước; sự thật chỉ từ 2, chuyện từ 1 và nói rõ là chuyện cũ; viết khi có người cần và mảng đủ ổn định; ghi đã dựa vào phần nào, bản nào của 2; phần đó đổi thì đánh dấu cũ, không tự viết lại; thấy sai thì sửa 2 trước | doc-writer-door spec mục 5, 7; documentation spec mục 6 |
| Phạm vi thảo luận | Đề tài đã rộng hơn row p-nqu7y7rr3j. Có tách bản vá nhỏ khỏi mô hình ba mảnh không: cần owner đồng ý trước khi tách | mục 7 |
| Nhiều tài liệu từ một nguồn | Nguyên tắc đã ký (audience chỉ quyết định cách hiển thị); phần xây (reading surfaces) chưa có spec | `docs/platform/documentation/spec.md` mục 2, 4 (bước 7), 6 |
| Có verb nào tra một trang không? | Không thấy. `fgos knowledge status` chỉ cho tổng số (479) và danh sách lỗi | đã chạy verb |
| Đọc sổ làm locate chậm thêm bao nhiêu? | Chưa đo riêng. Một lần đo: cả lệnh `knowledge status` 3,2 giây, cả lệnh locate 1,8 giây | kế hoạch phải đo |
| Đọc được sổ từ sandbox của worker không? | Chưa kiểm tra ở worker; từ phiên shaper thì được | kế hoạch phải thử; nếu không được, dấu là "không biết" và lead kiểm tra |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng giữ | Nguồn |
|---|---|---|---|
| KD-D1 | Tri thức của dự án có ba loại. **Mảnh 1**: phát sinh liên tục theo plan, có thể mâu thuẫn theo thời gian. **Mảnh 2**: hợp nhất các mảnh 1 có liên quan, nói điều đang đúng. **Mảnh 3**: render lại cho một loại người đọc và một mục đích | 4-6 | owner nêu hai dạng vòng 4, tự diễn đạt ba loại vòng 5, đồng ý vòng 6 |
| KD-D2 | Mảnh 2 phân xử mâu thuẫn và đối chiếu với mã thật, không chỉ gộp. Agent lấy sự thật hiện tại từ mảnh 2, không từ mảnh 1 | 4-6 | shaper đề xuất, owner đồng ý vòng 6 |
| KD-D3 | Mảnh 3 lấy sự thật từ mảnh 2, lấy câu chuyện và lý do từ mảnh 1. Khi lệch nhau, mảnh 2 đúng | 5-6 | shaper đề xuất, owner đồng ý vòng 6 |
| KD-D4 | Hợp nhất 1 -> 2 **ngay khi từng plan xong**: chính plan đó cập nhật mảnh 2 (spec của mảng) rồi mới được đóng; không đổi gì thì ghi "không đổi" và vì sao. Loại: gom theo đợt, vì giữa hai đợt agent đọc phải sự thật sai và người gom phải đoán lại ý của plan. Chỉ chốt thời điểm, chưa chốt cách làm | 7 | shaper đề xuất, owner chọn A vòng 7 |

Hướng P1-P3 dưới đây là đề xuất của vòng 1, chưa được duyệt; vòng 2 mở lại câu hỏi rộng hơn:

- **P1.** Sổ giữ nguyên phạm vi: chỉ đơn vị tri thức một claim. Spec và guide ở ngoài.
- **P2.** `fgos doc locate` cho biết mỗi nơi nó trả về đã đăng ký hay chưa, theo đúng luật của `attest`.
- **P3.** Trang đã đăng ký: một dòng bằng chứng, một phiếu, lead attest. Trang ngoài sổ: theo bước 6 của fragment, không phiếu, báo cáo nêu `đường dẫn#mục` và lý do.

Bị loại:

- Đăng ký các trang này: phá luật một đơn vị một claim, và mở thêm chủ đề mà thiết kế đang muốn giảm.
- Cho `attest` nhận trang ngoài sổ: nới cổng mà contract yêu cầu phải chặt.
- Chỉ sửa văn bản: người viết vẫn không có cách tra chắc chắn.

## 5. Q&A log

- 2026-12-30: row hỏi "sổ nên giữ các trang này, hay skill thôi đòi attest". Shaper trả lời từ tài liệu đã ký (mục 3) và đề xuất vế sau; chưa có câu trả lời của owner.

- 2026-12-30, vòng 2, owner (tóm ý): agent ghi tài liệu liên tục nên dễ trùng, manh mún, rải rác; vì vậy cần một nơi quản lý chung biết đang có tài liệu nào, viết gì, nằm ở đâu, để khi thêm hay sửa thì biết chỗ hoặc xin chỗ phù hợp. Ngoài ra, từ một nguồn tri thức gốc có thể có nhiều loại tài liệu cho người dùng và mục tiêu khác nhau. Owner cần hiểu mục đích gốc và bối cảnh trước, chưa chốt gì.
- 2026-12-30, vòng 3, owner (tóm ý): những gì đã nói là trí nhớ, cần quét lại xem vision có đúng không và mã đã làm tới đâu; owner chưa hiểu vì sao locate tìm ra cả hai loại trang rồi có lỗi, và lỗi đó nghĩa là gì. Shaper quét và sửa lại điều mình nói ở vòng 2 (hai dòng "quét vòng 3" ở mục 3). Chưa chốt gì.
- 2026-12-30, vòng 4, owner (tóm ý): hỏi đã đến lúc mở rộng sổ chưa, và spec là render hay mảnh tri thức gốc. Owner nêu hai dạng spec: spec của plan/item là một mảnh nhỏ, cần chính xác, ngắn gọn cho agent; spec của một mảng cần tích lũy có khi cả tháng, có cấu trúc, cách tiếp cận và xen kể chuyện cho người đọc. Shaper đề xuất ba loại và chưa mở rộng sổ (mục 3).
- 2026-12-30, vòng 5, owner (tóm ý, dạng câu hỏi xác nhận): mảnh 1 phát sinh liên tục và có thể mâu thuẫn theo thời gian; mảnh 2 hợp nhất mọi mảnh 1 có liên quan; mảnh 3 là render lại có mục đích riêng cho người đọc. Shaper: đúng, kèm hai điểm làm rõ. Mảnh 2 phải phân xử mâu thuẫn và khớp với thực tế (mã), không chỉ gộp. Mảnh 3 lấy sự thật từ 2, lấy câu chuyện và lý do từ 1. Hệ quả đang xét: thứ sổ nên ghi là hai mối nối 1 -> 2 và 2 -> 3; attest bị từ chối ở phase 6 chính là mối nối 1 -> 2. Chưa mint D-ID.
- 2026-12-30, vòng 6, owner: đồng ý mô hình ba mảnh và hai điểm làm rõ; yêu cầu concept rõ ràng cho ba mảnh; hỏi đã có graph cho loại này chưa, 1 -> 2 theo luật gì, 1 + 2 -> 3 theo luật gì. Shaper tra mã và ghi kết quả cùng luật đề xuất ở mục 3.
- 2026-12-30, vòng 7: shaper hỏi khi nào cập nhật spec của mảng: A, ngay khi từng plan xong; B, gom theo đợt. Owner: "A". Shaper có nêu khi hỏi: việc dọn cho gọn (bỏ trùng, sắp lại bố cục) vẫn có thể làm theo đợt; đây là ghi chú, chưa phải quyết định riêng. Giá đã nói rõ: mỗi plan thêm một bước, hai plan cùng sửa một spec có thể phải chờ nhau.

## 6. Thiết kế đã chốt {#design}

Chưa chốt. Dưới đây là phương án hẹp của vòng 1, giữ để đối chiếu.

```mermaid
flowchart TD
  A[Claim] --> B[fgos doc locate: moi noi kem dau dang ky]
  B --> C{Noi mang claim}
  C -->|da dang ky| D[Dong bang chung + phieu] --> E[Lead attest sau khi land]
  C -->|ngoai so| F[Sua muc chi khi claim doi noi dung] --> G[Bao cao neu duong dan#muc va ly do]
  C -->|khong biet| H[Viet phieu, ghi ro khong biet] --> I[Lead kiem tra truoc khi land]
  C -->|khong co noi nao| J[Yeu cau admission, nhu hien nay]
```

Component `documentation` sở hữu cả locate lẫn luật tra sổ, nên không cần component mới. Host đọc sổ một lần cho mỗi lệnh locate và gắn dấu cho từng ứng viên và mention. Dấu chỉ là thông tin: nó không đổi thứ hạng và không thay việc đọc trang để quyết định. Một trang chưa đăng ký không phải lý do để chọn một trang đã đăng ký nhưng kém đúng hơn.

Trong dự án chưa bật `docRegistry.enforce` (mặc định), `attest` hiện trả `attested: false` cho trang ngoài sổ thay vì từ chối; cách làm hai trường hợp ở trên vẫn dùng được.

## 7. Danh mục hạng mục / task {#tasks}

### Locate cho biết trang nào đã đăng ký, và quy trình theo đó {#task-attest-only-registered-units}

- Mục tiêu: P1, P2, P3 trong một kế hoạch nhỏ; mã và văn bản đi cùng nhau.
- Chạm tới: `packages/documentation/rust` (kiểu câu trả lời), `apps/fgos/src/wiring/doc_locate.rs`, skill `fgos-coding-knowledge`, `core/skills/_shared/doc-writer-door.md`, `domains/coding/task-specs/compound-learn.md`, `document-identity/spec.md` mục 8.1, và các bản skill sinh ra bằng `npm run build:skills`.
- Verify nháp: `fgos coding test run --base <branch point>`, rồi `fgos coding verify --base origin/main`.
