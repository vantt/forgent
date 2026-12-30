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

## Hand-off

**Outcome.** Người viết retrospective biết ngay từ câu trả lời của `fgos doc locate` nơi nào là đơn vị có trong sổ đăng ký tri thức (knowledge registry), và biết phải làm gì cho từng trường hợp. Không còn phiếu ghi nào được nộp chỉ để bị `fgos knowledge attest` từ chối vì trang chưa đăng ký.

**Constraints.**

- Dấu "đã đăng ký" dùng đúng luật mà `attest` dùng (`resolve_doc_path`, đường dẫn hiện hành của đúng một tài liệu còn hiệu lực). Không viết luật thứ hai, không đoán theo thư mục.
- Không đọc được sổ thì dấu là "không biết", và locate vẫn trả lời như thường.
- Cổng `attest` giữ nguyên độ chặt (knowledge-registry contract, mục 8).
- Sửa mọi nơi nói quy trình này trong cùng một thay đổi: skill `fgos-coding-knowledge`, fragment `doc-writer-door.md`, task-spec `compound-learn.md`.

**Non-goals.** Không đăng ký thêm trang nào. Không thêm verb. Không đổi thứ hạng của locate. Không dọn 10 dòng bằng chứng đã nằm trên main. Không xử lý 20 tài liệu người dùng chưa đăng ký mà doc-checks spec đang chờ owner.

**Acceptance criteria.**

1. `[core]` Mỗi ứng viên và mỗi mention trong câu trả lời `fgos doc locate --json` cho biết nơi đó đã đăng ký, chưa đăng ký hay không biết; bản cho người đọc cũng hiện điều đó với ứng viên. Có test cho: đường dẫn hiện hành, trang ngoài sổ, đường dẫn cũ (alias), sổ không đọc được.
2. `[core]` Với cùng một sổ, nơi được báo là đã đăng ký thì `attest` không từ chối vì lý do đăng ký, và ngược lại. Có test giữ hai bên khớp nhau.
3. `[core]` Skill, fragment và task-spec nêu cùng một cách làm cho hai trường hợp (mục 6), không còn chỗ nào đòi phiếu cho mọi claim.
4. `[core][live-proof: lead]` Trên bản phát hành đã kích hoạt, chạy lại retro cho một plan đã `done`: mỗi claim cho ra một attest được nhận, hoặc một dòng báo cáo nêu trang ngoài sổ; không có phiếu nào bị từ chối.

**Open points.** Hướng ở mục 4 chờ owner duyệt. Không điểm nào khác chặn việc lập kế hoạch.

**Domain:** coding. **Source:** p-nqu7y7rr3j.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-30): đã đọc mã, spec, báo cáo gốc và 10 phiếu bị từ chối. Hướng đề xuất đã rõ: giữ nguyên sổ, để locate nói nơi nào đã đăng ký, và sửa ba văn bản quy trình. Chờ owner duyệt.

## 2. Mục tiêu & đề bài

Sau khi một plan xong, một agent viết lại điều plan đó cho thấy (claim) vào tài liệu đã mang sẵn điều ấy, rồi lead ghi nhận bằng `fgos knowledge attest`. Lần đo ngày 2026-12-30 trên 5 plan cho 10 claim; cả 10 được viết vào 4 trang nằm ngoài sổ đăng ký, nên cả 10 lần ghi nhận bị từ chối. Các dòng bằng chứng vẫn ở trên main. Việc cần làm là để người viết biết trước trang nào ghi nhận được, và biết phải làm gì khi trang đó không ghi nhận được.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Bằng chứng |
|---|---|---|
| Có nên đưa 4 trang này vào sổ không? | Rõ: không. Ba trang là spec, một trang là guide; thiết kế đã ký gọi đó là tài liệu tổng hợp, khác với đơn vị tri thức mang đúng một claim | `docs/platform/documentation/subcomponents/document-identity/spec.md:137-138` |
| Claim nằm ở trang ngoài sổ thì làm gì? | Đã quyết từ trước: ghi tên trang và mục, không attest; tài liệu tổng hợp chỉ sửa khi claim làm đổi điều nó nói | D3 của `plans/261127-1003-h2-step2-core-write-door/plan.md`; bước 6 của `core/skills/_shared/doc-writer-door.md` |
| Vì sao người viết vẫn nộp phiếu? | Rõ, hai nguyên nhân. (a) Câu trả lời của locate không có trường nào về đăng ký. (b) Văn bản mâu thuẫn: skill và task-spec nói trang ngoài sổ không cần phiếu, nhưng luật cứng của skill và phần verify của task-spec đòi phiếu cho mọi claim | `packages/documentation/rust/src/port.rs` (`Candidate`); `domains/coding/task-specs/compound-learn.md`, Verify-template |
| Có thể đoán theo thư mục không? | Không chắc chắn: doc-checks spec ghi còn 20 tài liệu người dùng chưa đăng ký | `docs/platform/documentation/subcomponents/doc-checks/spec.md:207` |
| Có verb nào tra một trang không? | Không thấy. `fgos knowledge status` chỉ cho tổng số (479) và danh sách lỗi | đã chạy verb |
| Đọc sổ làm locate chậm thêm bao nhiêu? | Chưa đo riêng. Một lần đo: cả lệnh `knowledge status` 3,2 giây, cả lệnh locate 1,8 giây | kế hoạch phải đo |
| Đọc được sổ từ sandbox của worker không? | Chưa kiểm tra ở worker; từ phiên shaper thì được | kế hoạch phải thử; nếu không được, dấu là "không biết" và lead kiểm tra |

## 4. Quyết định đã chốt

Chưa có D-ID mới. Hướng dưới đây là đề xuất, chờ `Approve`:

- **P1.** Sổ giữ nguyên phạm vi: chỉ đơn vị tri thức một claim. Spec và guide ở ngoài.
- **P2.** `fgos doc locate` cho biết mỗi nơi nó trả về đã đăng ký hay chưa, theo đúng luật của `attest`.
- **P3.** Trang đã đăng ký: một dòng bằng chứng, một phiếu, lead attest. Trang ngoài sổ: theo bước 6 của fragment, không phiếu, báo cáo nêu `đường dẫn#mục` và lý do.

Bị loại:

- Đăng ký các trang này: phá luật một đơn vị một claim, và mở thêm chủ đề mà thiết kế đang muốn giảm.
- Cho `attest` nhận trang ngoài sổ: nới cổng mà contract yêu cầu phải chặt.
- Chỉ sửa văn bản: người viết vẫn không có cách tra chắc chắn.

## 5. Q&A log

- 2026-12-30: row hỏi "sổ nên giữ các trang này, hay skill thôi đòi attest". Shaper trả lời từ tài liệu đã ký (mục 3) và đề xuất vế sau; chưa có câu trả lời của owner.

## 6. Thiết kế đã chốt {#design}

Đề xuất, chờ duyệt.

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
