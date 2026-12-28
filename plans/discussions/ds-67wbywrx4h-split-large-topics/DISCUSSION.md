---
id: ds-67wbywrx4h
title: "Shaper tự làm trọn việc của mình: tách vấn đề lớn, tự tạo discussion, router nhận ý định, discover biết khi nào đủ tự tin"
status: settled
domain: coding
source:
  - p-oeoxkrbqg6
  - p-ek72npfrkg
  - p-d755jkcoyt
  - p-xhjljneehs
created: 2026-12-28
planner: head:planner-ds-67wbywrx4h
host: fg-server2-jdp2bv
---

discussion: open

# Tách vấn đề quá lớn, và những gì shaper cần để tự làm

## Hand-off

- **Outcome:** owner gọi shaper cho một item là shaper vào việc ngay, tự tạo thư mục discussion của mình, tự tách khi vấn đề
  quá lớn, không bước nào chờ phiên khác. Item owner không gọi shaper thì discover quyết: đủ tự tin thì sang planner, còn
  nghi ngờ thì sang shaper. Đường đi do một router quyết, đọc ý định và bối cảnh, khai trong workflow chứ không trong code.
- **Constraints:** D1-D6, D8-D19 (mục 4). Trần quyền không nới. Chỉ owner `Approve` mới `settled`.
- **Non-goals:** đo và chuyển mọi quy trình khác đang nằm trong code (row `p-ccrjnfiha7`); điểm tự tin bằng số; ngôn ngữ biểu
  thức trong bảng route; đổi thứ tự ưu tiên giữa các item; bật lại `maxDiscoveries`.
- **Acceptance criteria:** mục 6.6, chờ owner đánh dấu `core` hay `debt-ok` khi duyệt.
- **Open points:** mục 3, phần "Còn cho planner".
- **Domains:** coding (router và quyền là phần lõi dùng chung). **Source:** p-oeoxkrbqg6, p-ek72npfrkg,
  p-d755jkcoyt, p-xhjljneehs.

## 1. Trạng thái hiện tại

Vòng 10, 2026-12-28. Các hướng chính owner đã đồng ý trong chat. Thiết kế đầy đủ ở mục 6 chờ owner đọc và duyệt. Discussion mở
rộng từ "tách vấn đề lớn" sang bốn phần theo lệnh owner (chọn gộp router vào đây, vòng 8).

## 2. Mục tiêu & đề bài

Một shaper thấy vấn đề quá lớn phải tách được nó thành các phần nhỏ, chuyển nội dung đã bàn sang chỗ mới và để lại tham chiếu,
tự làm từ đầu tới cuối. Hôm nay shaper không làm được: lệnh land chỉ nhận thư mục của chính nó, nó không lấy được mã cho
discussion mới, và không mở được trên một item chưa có discussion. Cùng gốc đó, hệ chọn đường không phân biệt owner chủ động
gọi shaper với việc hệ thống tự lấy, và một số quy trình bị viết cứng trong code. Discover thì kết luận "rõ" mà chưa hỏi mình
còn nghi ngờ gì. Sửa bốn chỗ này để người làm việc tự làm được việc của mình, và owner chỉ bị gọi khi thật sự cần.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng / kết luận |
|---|---|---|---|
| 1 | Shaper có tạo và land được discussion mới không | Rõ | Sandbox cho ghi cả `plans/discussions/` trong worktree (thử thật). `land --branch` chỉ nhận thư mục của chính nó (`packages/run-supervisor/rust/src/head_relay.rs`, hàm land). Shaper gọi `identity mint` thì thành câu hỏi owner, và lệnh đó không có loại discussion |
| 2 | Ai mở shaper cho phần con | Rõ | Keeper tự mở khi item con có `ceiling` từ `plan` trở lên và discussion con `open` (`docs/platform/supervision/spec.md`, Preparation pull) |
| 3 | Mục "split-list" mà `fgos-coding-shaping` trỏ tới | Rõ | "Step 4: Decide the split" đã bị bỏ ở b5d13c5ce1 (2026-12-23). Con trỏ cũ, sửa sang quy trình tách mới |
| 4 | Một discussion nêu nhiều item | Rõ | Một plan nêu discussion được tính là đáp cho mọi item của nó (`packages/supervision/rust/src/pull_order.rs`, `plan_items`). Item cần plan riêng phải có discussion riêng |
| 5 | Mở shaper bằng mã item | Rõ | Hôm nay bị từ chối `row-not-shapeable`, không có discussion thì `discussion-not-found` (`apps/fgos/src/wiring/head_relay.rs`) |
| 6 | Router đọc bối cảnh gì | Rõ | `ItemFacts` (`packages/workflow/rust/src/records.rs`): loại việc, artifact và trạng thái, ceiling. Không có ý định. Thêm `mayInstead` ở `item:init` thì keeper thôi tự chạy discover |
| 7 | Lối vào không hỏi router | Rõ | Mở phiên trực tiếp, làn nhanh, standing order, item có `Done when` tới planner |
| 8 | Đổi workflow có phải build Rust không | Rõ | Không: `fgos workflow compile` rồi land (RUL-WF-45). Bảng quyền thì phải, vì nhúng bằng `include_str!` |
| 9 | Discover đánh giá rủi ro thế nào | Rõ | Phán sau khi đã `clear`. Đo 172 item `clear`: 62 item ghi risk high (36%) |
| 10 | Planner tách một discussion đã settled | Tạm | Hiếm (owner). Tạm: phần đã chốt thì mỗi phần một item và một plan trỏ về discussion cũ, cùng planner viết trong một lượt vì điểm 4; phần còn phải bàn thì ra discussion mới. Đảo khi việc này xảy ra thường xuyên |
| 11 | Nhánh discussion cũ hơn main, shaper không tự cập nhật được | Rõ | Gặp ở chính phiên này: discussion lên main lúc 22:33:07, nhánh được cắt lúc 22:33:24 từ `origin/main` còn cũ, bản ghi `origin/main` cập nhật lúc 22:33:26 (reflog). `ensure_worktree` (`apps/fgos/src/wiring/head_session/start.rs`) lấy trunk đang biết, không kiểm nhánh có chứa discussion chưa. Git dir của shaper và supervisor chỉ đọc. Ba item đã ghi cùng lỗi: p-ek72npfrkg, p-d755jkcoyt, p-xhjljneehs. Cách vòng đã dùng được: land một bản giống hệt main trước, rồi land bản đầy đủ |

**Còn cho planner:**
- P1. Sửa tay `compiled.json` rồi land có bị phát hiện không. Trần quyền vẫn chặn, nhưng phạm vi land đọc từ file này.
- P2. Hình dạng của việc shaper tự cập nhật nhánh (6.2): bước sẵn trong lưu và land, hay một lệnh riêng. Ưu tiên không thêm lệnh.
- P3. Đường từ item đã rõ sẵn: standing order và item có `Done when` hiện tới thẳng planner; khi đi qua router phải giữ hành vi.

## 4. Quyết định đã chốt

| ID | Quyết định | Nguồn |
|---|---|---|
| D1 | Không agent nào tự tách: owner yêu cầu, hoặc agent đề nghị cách cắt và owner đồng ý. | owner, chat 2026-12-28 |
| D2 | Chuyển hẳn nội dung sang chỗ mới, không đánh dấu rồi giữ: mỗi nội dung chỉ có một chỗ chứa. | owner, chat 2026-12-28 |
| D3 | Chỗ cũ chỉ còn tham chiếu: quyết định đã chuyển giữ mã và nơi mới thay cho chữ, nhật ký thành một dòng trỏ, kèm commit trước khi tách. | owner, chat 2026-12-28 |
| D4 | Nội dung dùng chung cho nhiều phần nằm một chỗ, các phần khác trỏ về. | owner, chat 2026-12-28 |
| D5 | Discussion đã settled và có plan đang chạy thì không tách. | owner, chat 2026-12-28 |
| D6 | Luật chỉ ghi thêm của bảng quyết định và nhật ký hỏi đáp có đúng một ngoại lệ là việc tách này. | owner, chat 2026-12-28 |
| D7 | Làm bằng prose và skill, không thêm code. **Được D8 thay.** | owner, chat 2026-12-28 |
| D8 | Thay D7: được sửa code, chỉ ở những chỗ thiết kế mục 6 cần để shaper tự làm trọn và để luật rời khỏi code. | owner đồng ý vòng 2, 3, 5, 10 |
| D9 | Ai làm việc thì tự làm trọn trong phiên của mình, tự tạo được file của việc đó; không bước nào chờ phiên khác. | owner vòng 2, nhắc lại vòng 4 |
| D10 | Discussion được giao cả thư mục. `DISCUSSION.md` là file chính; thêm file khác được. | owner vòng 2 |
| D11 | Hai lối vào: owner chủ động gọi shaper nghĩa là việc khó và muốn bàn trực tiếp, shaper tự tạo discussion, discover chỉ là quét điền sẵn không bắt buộc. Owner không gọi thì discover quyết. | owner vòng 4, giữ ở vòng 9 |
| D12 | Quy trình không nằm trong code: khai trong workflow, code chỉ thi hành chung và không nêu tên persona. | owner vòng 5, giữ tới vòng 10 |
| D13 | Quyền có hai lớp: trần ở bảng quyền nhúng trong chương trình; phạm vi của từng bước khai trong workflow và chỉ được thu hẹp trong trần. | owner đồng ý vòng 7 |
| D14 | Router phải nhận ra ý định có chủ đích của owner và dùng thêm bối cảnh; thiết kế router làm trong discussion này. | owner vòng 7, 8 |
| D15 | Bảng route khai ý định bằng `onIntent`, theo ý định chứ không theo tên workflow. | owner đề nghị vòng 8, đồng ý thiết kế vòng 10 |
| D16 | Khó hay rủi ro không phải tín hiệu rẽ đường của router. Discover trả lời một câu: đã đủ tự tin để làm chưa; còn nghi ngờ thì sang shaper hỏi người. | owner vòng 4, 9 |
| D17 | Rủi ro cao không tự là nghi ngờ, nhưng đòi bằng chứng cao hơn: phải chỉ ra cách làm an toàn và đường lùi đã kiểm chứng. | owner đồng ý vòng 10 |
| D18 | Item cần plan riêng thì có một thư mục discussion riêng; các phần chốt và làm cùng nhau thì chia file trong cùng thư mục. | owner tạm đồng ý vòng 3, không đổi tới vòng 10 |
| D19 | Lỗi nhánh discussion cũ hơn main và shaper không tự cập nhật được thì giải quyết trong discussion này. | owner yêu cầu vòng 10 |

## 5. Q&A log

- 2026-12-28 (trước khi mở): owner chọn cách chuyển hẳn sau khi hỏi về rủi ro trùng kiến thức và agent đọc nhầm bản cũ.
- 2026-12-28 vòng 1: shaper soát ba điểm còn mở, đề xuất nhờ supervisor đưa discussion con lên main; hỏi planner tách thế nào.
- 2026-12-28 vòng 2: owner: planner ít khi tách; nhờ người khác là vớ vẩn và phân tán quy trình; discussion nên được giao thư mục.
- 2026-12-28 vòng 3: owner tạm đồng ý ba chỗ sửa code; nêu shaper không tự tạo được discussion là sai.
- 2026-12-28 vòng 4: shaper đề xuất chạy discover trước khi mở shaper; owner bác, phân hai lối vào (D11).
- 2026-12-28 vòng 5: owner: hai chỗ đang hardcode, quy trình phải nằm trong workflow (D12).
- 2026-12-28 vòng 6: owner hỏi về compile workflow và về đường tự động; shaper đo và trả lời (mục 3, điểm 6 và 8).
- 2026-12-28 vòng 7: owner đồng ý phần quyền (D13); yêu cầu router thông minh hơn và nhận ra ý định (D14).
- 2026-12-28 vòng 8: owner chọn B, gộp thiết kế router vào đây; đề nghị `onIntent` (D15).
- 2026-12-28 vòng 9: owner chọn A, discover quyết; chỉnh doctrine của discover thay vì thêm luật vào router (D16).
- 2026-12-28 vòng 10: owner đồng ý luật rủi ro cao đòi bằng chứng cao hơn (D17); shaper viết thiết kế đầy đủ.
- 2026-12-28 vòng 10: owner hỏi lỗi nhánh không cập nhật được có giải quyết luôn ở đây không; shaper tìm ra nguyên nhân, gộp ba
  item cũ vào nguồn (D19), và tự nối được nhánh bằng cách vòng, không cần lệnh của owner.

## 6. Thiết kế đã chốt {#design}

Trạng thái: bản đầy đủ đầu tiên, chờ owner duyệt.

```mermaid
flowchart TD
  O[Owner nói] --> S[Surface: nhận ra ý định, ghi vào item]
  K[Keeper tự lấy item] --> R
  S --> R{Router trong workflow engine}
  R -->|onIntent: discuss| SH[Shaper: tự tạo thư mục discussion]
  R -->|không có ý định| DI[Discover]
  DI -->|đủ tự tin| P[Planner]
  DI -->|còn nghi ngờ| SH
  SH -->|owner Approve| P
  SH -->|quá lớn, owner đồng ý| T[Tách: item và thư mục mới]
  T --> R
```

### 6.1 Tách

Hai mức. **Trong thư mục:** mỗi phần một file, `DISCUSSION.md` giữ trạng thái, quyết định chung và mục lục. Dùng khi các phần
chốt cùng nhau. **Ra discussion mới:** khi một phần cần chốt hoặc lập plan riêng. Shaper làm theo thứ tự:

1. Owner đồng ý cách cắt (D1). Lưu bản hiện tại; commit này là mốc để dẫn lại (D3).
2. Mỗi phần: mở item, nêu item gốc trong `discoveredFrom`, chưa đặt `ceiling`.
3. Tạo thư mục, chuyển nội dung, để tham chiếu ở chỗ cũ. Bản cũ luôn giữ ít nhất một phần.
4. Lưu mọi thư mục trong một commit, land một lần: main không lúc nào thiếu hay trùng nội dung.
5. Land xong mới nối item với discussion, ghi phụ thuộc giữa các item, và cho `ceiling` theo item gốc. Item gốc chưa có
   `ceiling` thì phần con chờ, và shaper nói rõ với owner.

Đứt giữa chừng: trước bước 4 main chưa đổi; sau bước 4 mà chưa xong bước 5 thì item con đứng yên vì chưa có `ceiling`, làm lại
bước 5 là đủ.

### 6.2 Shaper tự tạo discussion

- Mở shaper được bằng mã item. Chưa có discussion thì phiên vẫn có worktree và quyền ghi; shaper tự lấy mã, tạo thư mục, ghi.
- Item được giữ chỗ từ lúc mở, để discover tự động không chạy trùng.
- Lời giao việc trỏ vào thư mục (D10).
- Tạo lúc mở và tạo lúc tách dùng cùng một cách. Shaper lấy được mã discussion mà không thành câu hỏi cho owner.
- Điền sẵn là một hoạt động không bắt buộc trong `shape.yaml`, dùng lại task-spec `judge-ambiguity`; kết quả trả về cho shaper,
  không tự ghi, không tự chốt.

**Nhánh luôn dùng được, không cần ai chạy lệnh hộ (D19):**

- Shaper tự tạo discussion trên nhánh của mình thì main không có bản mở đầu nào, nên không thể đụng nhau.
- Discussion do cửa khác mở (discover, thư ký): nhánh phải bắt đầu từ commit có chứa discussion đó. Chưa thấy thì cập nhật
  trunk rồi thử lại; vẫn không thấy thì từ chối mở phiên và nói rõ, không mở một phiên thiếu file.
- Trong lúc bàn, main đi tiếp thì shaper tự đưa nhánh mình lên main mới nhất. Host làm phần ghi git ngoài sandbox, như lệnh lưu
  đang làm. Không xung đột thì xong ngay; xung đột trong thư mục của mình thì shaper tự giải; git dir vẫn chỉ đọc với shaper.

### 6.3 Luật rời khỏi code

- Phạm vi land của bước shape khai trong `shape.yaml`: thư mục của mình cộng thư mục discussion mới do chính nhánh tạo.
  Discussion có sẵn của người khác bị từ chối. Không khai thì chỉ được thư mục của mình. Vượt trần quyền thì bị từ chối (D13).
- Ai phải duyệt đọc từ `acceptedBy` của workflow dẫn artifact, thay cho danh sách persona trong code. Hành vi giữ nguyên:
  shaper và planner vẫn cần owner `Approve`; keeper chạy discover vẫn đặt được `settled`.
- Sau lần sửa Rust này, đổi hai luật trên chỉ cần `fgos workflow compile` rồi land.

### 6.4 Router

Là bộ chọn đã có trong workflow engine (quyết định cũ của owner, ds-mjoeii6rtx DB3). Không tạo component mới. Mọi lối vào hỏi nó.

- **Bối cảnh:** loại việc, artifact và trạng thái, ceiling, làn; thêm ý định, người nêu, và đã có discussion hay chưa.
- **Thứ tự:** hàng rào (quyền, duyệt, đầu vào của workflow), rồi ý định của owner, rồi dòng bảng khớp bối cảnh, rồi phán xét chỉ
  trong các tuyến đã khai. Không khớp thì hỏi, không đoán.
- **Bảng:** đường tự động chỉ đọc `should`; ý định đọc `onIntent`, ví dụ ở `item:init`: `discuss` tới `coding/shape`,
  `investigate` tới `coding/investigate`, `plan` tới `coding/plan`. Tên ý định dùng chung mọi domain.
- **Ghi ý định trên item:** ý định, người nêu, thời điểm. Ý định tới chặng nào thì nâng `ceiling` ít nhất tới chặng đó.
- **Chỉ ý định của owner thắng mặc định**, trực tiếp hoặc do thư ký ghi lại lời owner. Agent không tự gắn ý định để đi tắt.
- Surface đổi lời nói thành ý định; router không đọc văn tự do. Mỗi câu trả lời kèm lý do.

### 6.5 Doctrine của discover

Đầu ra vẫn là rõ hoặc chưa rõ. Trước khi kết luận:

1. Viết ra kết quả, tiêu chí xong, cách làm. Phần nào phải đoán là một nghi ngờ.
2. Đánh giá độ khó và rủi ro. Rủi ro cao phải có cách làm an toàn và đường lùi đã kiểm chứng; không chỉ ra được là nghi ngờ (D17).
3. Tự phản biện: điều gì sai thì kết luận này sai? Tra được thì tra tiếp.
4. Còn lựa chọn chỉ owner quyết được là chưa rõ, dù đủ bằng chứng kỹ thuật.
5. Chưa rõ thì nêu đúng câu cần hỏi, để shaper hỏi được ngay.

### 6.6 Tiêu chí nghiệm thu

1. Từ một phiên shaper, tách một discussion thành ba bằng một lần land, không nhờ phiên khác và không có câu hỏi xin quyền nào.
2. Land bị từ chối khi nhánh sửa discussion có sẵn của người khác, hoặc khi `shape.yaml` khai vượt trần quyền.
3. Mở shaper bằng mã item chưa có discussion: phiên chạy, shaper tạo và land được discussion của mình; discover không chạy trùng.
4. Cùng một item ở `item:init`: không có ý định thì router trả `coding/discover` và keeper tự chạy; có ý định `discuss` của
   owner thì trả `coding/shape`. Ý định do agent tự gắn không được nhận.
5. Mở phiên trực tiếp, làn nhanh, standing order và keeper đều lấy đường đi từ router; hành vi hiện có không đổi.
6. Đổi người duyệt hay phạm vi land trong workflow có hiệu lực sau compile và land, không build Rust; code của hai luật này
   không còn so tên persona.
7. Shaper hoặc planner chưa có `Approve` của owner vẫn không đặt được `settled` hay `ready`.
8. Nhánh discussion không bao giờ thiếu file discussion của nó khi phiên mở, kể cả khi discussion lên main ngay trước đó. Nhánh
   cũ hơn main thì shaper tự cập nhật và land được, không có lệnh nào của owner hay phiên khác.
9. Skill shaping, planning, persona shaper và doctrine discover khớp mục 6; con trỏ "split-list" cũ không còn.

## 7. Danh mục hạng mục / task {#tasks}

Chủ quản tra bằng `fgos coding authority locate`: router thuộc `workflow`, phạm vi land thuộc `land` và hợp đồng
`session-host/head-permissions.v1`, mở phiên thuộc `session-host`. Không cần component mới.
Bốn phần đi chung một plan, vì một plan nêu discussion được tính là đáp cho mọi item của nó (mục 3, điểm 4).

### Luật trong workflow {#task-workflow-rules}
Mục 6.3; D12, D13. Làm trước, vì tách và router dựa vào nó. Verify: test của `fgos-workflow` và `fgos-run-supervisor`.

### Shaper tự tạo và tách {#task-shaper-self-serve}
Mục 6.1, 6.2; D1-D6, D8-D11, D18, D19. Sau `task-workflow-rules`. Verify: test của `fgos-run-supervisor`, và một lượt thật theo tiêu chí 1, 3, 8.

### Router nhận ý định {#task-router-intent}
Mục 6.4; D14, D15. Hợp đồng của ý định và bảng chốt trước; phần còn lại chạy song song được. Verify: test của `fgos-workflow`
và `fgos-supervision`.

### Doctrine discover {#task-discover-doctrine}
Mục 6.5; D16, D17. Độc lập, chỉ sửa skill và task-spec, làm ngay được. Verify: `npm run build:skills` và lần kiểm skill của dự án.
