---
id: ds-zbaxjxckhe
title: "Ids, names, branches and herdr pane labels do not show which backlog row, discussion, plan and lead belong together"
status: settled
source:
  - p-p2fgejsyoe
created: 2026-12-24
---

discussion: open

## Hand-off

**Outcome.** Nhìn vào tên hay nhãn của bất kỳ thứ gì (item, discussion, plan, nhánh, worktree, head, tab, pane) là biết nó thuộc việc nào, và tra được các thứ còn lại bằng một lệnh. Mỗi item có tối đa một discussion và đúng một plan. Gom nhóm, xử lý trùng và tách item có quy trình riêng trong pack `work`.

**Constraints.** D1 đến D7 (§4). Thứ đã có giữ nguyên tên và id. Đổi luật nào thì chuyển mọi nơi gọi và xoá đường cũ cùng đợt (L10). Pack `work` ở hạng mục này không có Rust và không có lệnh riêng.

**Non-goals.** Dời `work-item` và xếp thứ tự (`p-mekssqwdnq`); orchestration (`p-qofizegss3`); đổi `fgos backlog` thành `fgos work`; đổi tên thứ đã có; lỗi `p-elpp5kv3nx`.

**Acceptance criteria.**

1. [core] Với item mới, discussion, plan, nhánh, worktree, head và nhãn tab đều chứa cùng id item và cùng tên ngắn.
2. [core] Đưa một tên bất kỳ ở trên cho `fgos backlog show` thì in ra item, discussion, plan, nhánh và head của cùng việc; tên kiểu cũ vẫn tra được.
3. [core] Mở discussion hoặc plan thứ hai cho một item bị từ chối và nêu tên cái đang có, kể cả khi hai máy cùng mở.
4. [core] Plan nhanh vượt khung được viết thành plan đầy đủ trong chính thư mục đó, không sinh plan thứ hai.
5. [core] Workflow `backlog-refinement` biên dịch được và chạy được cả ba hoạt động trên item của `coding`; bước gộp ở skill thư ký chỉ còn trỏ sang đây.
6. [core] Tên nhánh plan và phase có một luật do Convention giữ; tạo, đẩy và land nhánh plan cùng dùng luật đó, không nơi nào tự đọc tên nhánh theo cách riêng.
7. [debt-ok] Khi tab bị cắt, phần còn lại vẫn đọc được tên ngắn.

**Open points, để planner giải.** Thứ tự dừng lead và trả claim khi plan đang chạy về `draft`. Claim theo id item trên origin làm thế nào cho cả cửa mở tay. Cách thư ký gọi workflow của `domains/work` trên item của `coding`: mới đọc mã, chưa chạy thử.

**Source ids.** p-p2fgejsyoe; D1 đến D7.

## 1. Trạng thái hiện tại

Vòng 17 (2026-12-24): thiết kế đầy đủ ở §6 và §7, đã đối chiếu với nội dung gốc của row `p-p2fgejsyoe`. Không còn câu hỏi nào mở. Bước tiếp: owner duyệt.

Hai mặc định shaper tự chọn, owner chưa phản đối: khi tách item, discussion đã có ở lại với item gốc; tên ngắn do agent đặt, tối đa 19 ký tự, không đổi sau đó.

Pack tên `work` (D7); hai item `p-mekssqwdnq`, `p-qofizegss3` còn ghi "portfolio pack" thì hiểu là pack `work`.

## 2. Mục tiêu & đề bài

Một việc đi qua nhiều thứ: row trong backlog, discussion, plan, lead, nhánh git, worktree và pane herdr. Mỗi thứ hiện có tên riêng, sinh theo luật riêng, nên nhìn tên người ta không biết chúng thuộc cùng một việc và phải mở từng file `source:` để lần. Mục tiêu là nhìn vào một tên hay một nhãn bất kỳ thì nhận ra ngay việc nào, và từ đó tới được các thứ còn lại, mà không làm hỏng việc máy tra ngược từ tên về đúng discussion hoặc plan.

## 3. Vấn đề rõ / chưa rõ

| Vấn đề | Trạng thái |
|---|---|
| Hiện trạng: mỗi thứ một luật đặt tên | rõ, xem bảng "Hiện trạng" |
| Quan hệ đã có trong bản ghi (`source:` của plan và discussion, `fgos backlog link`); cái thiếu là phần nhìn thấy được | rõ |
| Một plan có thể phục vụ nhiều row: 66 trong 173 plan tháng 12 có nhiều row trong `source`, 106 có một, 1 không có. Vì vậy id của một row không đủ làm tên chung cho plan | rõ (đếm trên frontmatter của plan ngày 2026-12-24) |
| Sợi chỉ chung là gì | tạm: `<id của row>-<tên ngắn>` (owner nghiêng về, 2026-12-24); chưa mint D-ID vì mới qua một vòng |
| Discussion và plan có dùng luôn id của row thay cho id riêng không | **đang hỏi owner**, đề xuất: dùng cả cụm `<id của row>-<tên ngắn>` làm định danh; id trần không đủ |
| Một row có nhiều discussion | rõ: 11 row, gồm `p-xz3rns7o52` có ba (`work-item-record`, `work-pull`, `workflow-chaining`). Một trong 11 là trùng do máy mở hai lần (`p-5tprbf4be4`). Ngoài ra 24 trong 159 discussion có nhiều row, 44 không ghi row nào trong `source` |
| Giới hạn 32 ký tự của tên head | rõ: bỏ `forgent-` khỏi tên, vì id item đã là duy nhất giữa các dự án; còn 19 ký tự cho tên ngắn, không phải nới giới hạn |
| Plan đang chạy quay về `draft` | rõ một phần: hợp đồng plan đã có đường đưa plan `done` về `draft` (`core/skills/_shared/plan-contract.md`); thứ tự dừng lead và trả claim khi plan đang chạy để planner thiết kế |
| Có đổi tên những thứ đang có không | giả định: không, chỉ áp dụng cho thứ tạo mới |
| `p-elpp5kv3nx` (tên head bị cắt không tra ngược về discussion) có gộp không | giả định: để riêng. Đó là lỗi có cách sửa rõ và đang chặn việc thật (mọi discussion `discover-p-`), không nên chờ thiết kế này. Thiết kế này phải giữ một luật tra ngược duy nhất |
| Hai máy cùng mở discussion cho một row | ngoài phạm vi về cơ chế claim; là ví dụ thật cho đề bài: hai tên thư mục không có gì chung |

Hiện trạng (đọc từ mã):

| Thứ | Tên hiện nay | Chỗ mất dấu |
|---|---|---|
| Discussion | `ds-<id>-<chữ>`; discovery sinh `ds-<id>-discover-p-<id row>` (29 trong 158) | tên discovery không có chữ nào nói về việc |
| Plan | `<ngày-giờ>-<chữ>`; fast lane sinh `<ngày-giờ>-fast-<id row>` | từ tháng 12 chỉ 50 trong 173 plan nhắc tới discussion trong frontmatter, và 7 dùng lại đúng phần chữ của discussion đó |
| Head | tối đa 32 ký tự, trong đó `forgent-` chiếm 8 (`portfolio::head_name`) | plan dài bị cắt, ví dụ thật: `lead-forgent-261222-1321-free-a-c802f`, chỉ còn "free-a" là chữ |
| Nhánh | `discussion/<thư mục>`, `<chữ>/plan` hoặc `<ngày-giờ>-<chữ>/plan` | hai kiểu cùng tồn tại cho nhánh plan |
| Tab herdr của head | `<vai>: <24 ký tự đầu>` (`Display::tab_label`, `subject_of`) | với discussion, 14 ký tự đầu là id; với discovery nhãn thành `shaper: ds-q6kga54hr6-discover-p`, mất hẳn id của row |

Các hướng:

- **A. Tên ngắn bằng chữ (đề xuất).** Row nhận một tên ngắn khi bắt đầu làm (khoảng 16 ký tự, ví dụ `related-names`); discussion, plan, nhánh, head và nhãn tab đều mang tên đó. Id vẫn là thứ máy dùng để phân biệt. Plan phục vụ nhiều row mang tên của việc chính. Giá: thêm một trường trên row, sửa luật đặt tên ở các chỗ trong bảng trên.
- **B. Id của row.** Mọi thứ mang `p-<id>`. Ít việc hơn, tìm bằng `grep` là ra, nhưng người đọc phải nhớ mã 10 ký tự, và plan nhiều row vẫn phải chọn một.
- **C. Giữ tên, sửa nhãn.** Nhãn tab bỏ id và hiện chữ, thêm một lệnh in cả nhóm từ một tên bất kỳ. Rẻ nhất, nhưng tên nhánh và thư mục vẫn không cho thấy gì.

### Vì sao một row có nhiều discussion

| Nguyên nhân | Số row | Ví dụ |
|---|---|---|
| Discussion gom nhiều row, chồng lên discussion khác cũng nhắc row đó | 8 | `p-6sd4fslxv7`, `p-g6heszkdc7`, `p-7nja6ilwkr`, `p-7pjiqfoj7v`, `p-esa3lau6kd`, `p-wb6rkwpjsg`, `p-vyzy7isj3z`, `p-7ww4jlg745` |
| Row quá rộng, mỗi discussion lấy một phần | 2 | `p-xz3rns7o52` (ba), `p-2qle2tjflb` (hai) |
| Mở trùng | 1 | `p-5tprbf4be4`: hai bản do discovery ghi cách nhau 51 giây |

Phân loại dựa trên số row trong `source`, ngày và tiêu đề; chưa đọc nội dung từng discussion. 10 trường hợp đầu đều có từ tháng 11 tới 2026-12-04.

Các cửa mở discussion:

- Discovery của máy (`apps/fgos/src/wiring/item_discovery.rs`): chủ ý không mở cái thứ hai cho item đã có discussion. Nhưng khoá nằm trong `.fgos/locks` của từng máy, nên hai máy vẫn có thể cùng mở.
- Thư ký hoặc supervisor mở bằng tay: chưa thấy bước kiểm nào. Đây là cách `ds-zbaxjxckhe` và `ds-6bnithjpxv` cùng ra đời.
- Bàn tiếp sau khi đã `settled`: luật shaping bắt mở discussion mới, nhưng không nói dùng lại item cũ hay mở item mới. Đây là đường hợp lệ duy nhất có thể sinh ra cái thứ hai.

Luật đề xuất: một item có tối đa một discussion. Chủ đề khác, hoặc bàn tiếp sau khi `settled`, là item mới nối về item cũ (`--parent` đã có). Discussion gom nhiều row có item chính của riêng nó. Khi đó id của item đủ làm khoá của discussion, tên ngắn chỉ để đọc, và cửa mở kiểm được trùng theo id. Luật này thay phần discussion trong bảng dưới. 

Plan thì tương tự: trong 37 row có từ hai plan tháng 12, 25 có plan gom nhiều row, 11 chỉ còn nhiều nhất một plan sau khi bỏ các plan `withdrawn` (làm lại), 1 thật sự chia hai (`p-swtkbr2abm`). 

Xem 11 plan bị rút: 10 là plan fast lane. 7 trong số đó được thay bằng một plan đầy đủ (luật fast lane hiện nay bắt rút plan khi việc lớn hơn khung), 1 làm lại bằng plan fast khác, 2 là mở trùng hoặc đã được plan khác làm. Còn 1 là plan đầy đủ viết lại ngay sau khi `ready`.

Đề xuất (thay bản vòng 8 và 9): một item có đúng một plan, và cập nhật plan đó thay vì rút rồi viết plan mới. Fast lane vượt khung thì chính plan đó về `draft`, đổi sang plan đầy đủ, rồi hỏi owner duyệt như thường. Đổi kết quả cuối sau khi đã duyệt thì hỏi duyệt lại, vẫn trên plan đó. `withdrawn` chỉ dùng khi bỏ hẳn item hoặc item đã gộp vào item khác. Khi đó tên plan là `<id row chính>-<tên ngắn>`, không cần ngày-giờ, giống discussion. Chưa kiểm: cửa trạng thái có cho plan `ready` hoặc `running` về `draft` không. Owner đồng ý ở vòng 11 (D4).

### Quy trình đặt ở đâu (đang bàn)

| Phần | Nơi đặt | Lý do |
|---|---|---|
| Các bước gộp, xử lý trùng, tách: xét gì, ai quyết, làm theo thứ tự nào | workflow (YAML) và skill | là quy trình, sẽ còn đổi; đổi không cần build |
| Phép kiểm "item đã có discussion khác thì từ chối" và claim theo id item | Rust, trong cửa của component `work-item` | là ràng buộc dữ liệu: phải đúng với mọi người gọi, kể cả người không đi qua workflow, và giữa các máy |
| Quan hệ `source`, `related`, `parent`, `merged-into`, `discovered-from` | đã có trong `fgos backlog link` | dùng lại |

Nơi chứa workflow:

- **Chọn (D3, D7): pack riêng `domains/work`.** Owner: quản lý việc là một mảng riêng, không phải core. Dạng giống `domains/council`: `AGENTS.md`, `workflows/`, `compiled.json`, không có Rust. Bắt đầu bằng một workflow, ba hoạt động: gom nhóm, xử lý trùng, tách. Workflow đó tên `backlog-refinement`, từ quen thuộc của Scrum cho đúng việc này (đề xuất của shaper).
- Đã xét và bỏ: `core/workflows` (chạy được về kỹ thuật, nhưng owner xác định đây không phải core); `domains/coding` (item của domain khác không dùng được).
- Pack giữ quy trình; bản ghi và luật đúng đắn của item vẫn ở component `work-item` theo D1.
- Cần `fgos coding authority declare` cho pack khi hình dạng đã ổn, căn cứ là D3.
- Không tạo crate trong `packages/`: `work-item` đã giữ dữ liệu item, `supervision` đã giữ thứ tự và nhận plan; thêm crate là thêm người giữ thứ hai cho cùng việc.

Hai tầng lập kế hoạch:

| Tầng | Câu hỏi | Kết quả | Nơi hiện có |
|---|---|---|---|
| Portfolio | có những item nào, gộp, tách, bỏ, thứ tự ra sao | item và quan hệ giữa chúng | rải rác: `work-item` giữ dữ liệu, skill của thư ký giữ vài bước |
| Plan của một item | làm item này thế nào | `plan.md`, chia thành phase | `coding/plan` |

Shaper hay planner thấy item quá rộng hoặc trùng thì gọi sang quy trình portfolio, không tự xử lý.

Quan hệ với thành phần đã có: `work-item` là bản ghi từng item (cửa `fgos backlog`); portfolio là cả tập item cùng plan. `packages/supervision/rust/src/portfolio.rs` đọc phần plan của tập đó, `apps/fgos/src/wiring/portfolio.rs` kiểm và tạo dòng của tập đó. Tên pack: xem D7.

Đã có sẵn, phải dời chứ không chép: bước gộp hai item trùng nằm ở skill của thư ký (`core/skills/fgos-secretary/references/row-facts-and-order.md`: `--merged-into` rồi `--status wontfix`). Chưa thấy bước nào cho gộp nhóm và tách. `fgos-coding-shaping` trỏ tới phần "split-list" ở bước 4 của `fgos-coding-planning`, nhưng tìm trong skill đó không thấy; con trỏ có vẻ đã cũ.

Tiền lệ: ds-ipvis4jkpc D10 đã xác định quy trình chuẩn bị backlog là workflow không thuộc riêng domain nào.

Chạy trên item của `coding` (đọc từ mã, chưa chạy thử): bảng `workflowFor` của một domain chỉ được trỏ tới workflow của chính domain đó (`definition/catalog.rs`, `route_table`), và `workflow start --item` chỉ nhận workflow loại case ở `item:init`. Vì vậy workflow này được thư ký gọi theo tên, kèm item liên quan; keeper chưa tự gọi được. Đủ dùng, vì gộp và tách cần người phán đoán, không phải bước tự động của mọi item.

### Work-item thuộc core hay pack (đang bàn)

Đo trên mã ngày 2026-12-24:

| Ai | Cần `work-item` không | Bằng chứng |
|---|---|---|
| Engine `workflow` | không link crate; chỉ nhúng danh sách stage từ contract của work-item lúc build | `packages/workflow/rust/src/definition/validate.rs:64` |
| `execution`, `questions`, `session-host`, `identity`, `git`, `land`, `run-supervisor`, `mailbox` | không | không file nào dùng `fgos_work_item` |
| `supervision` | có | 6 file; đọc item để xếp thứ tự và nhận plan |
| Host `apps/fgos` | có | 14 file dưới `wiring/`, gồm cửa backlog, land, head relay, presence |
| `work-item` cần gì | chỉ `fgos-graph` và `fgos-yaml-doc` | `packages/work-item/rust/Cargo.toml` |

Kết luận: phần dưới không cần work-item; phần trên (`supervision`, host) thì cần. Dời vào pack là đúng hướng. Tiền lệ: component authority đã chuyển từ `packages/` vào pack coding (2026-12-17).

Việc phải làm khi dời:

- Engine nhận danh sách stage từ bên ngoài, thay vì nhúng contract của work-item.
- `supervision` không được phụ thuộc ngược vào pack: phần xếp thứ tự thuộc pack (D5), `supervision` chỉ hỏi "việc tiếp theo là gì" qua một port.
- Theo tiền lệ của pack coding, host không chạy mã của pack trong tiến trình mình, nên 14 file ở host phải đổi cách gọi. Chưa đo ảnh hưởng tốc độ.

Đường cắt trong `supervision` (đọc mã):

| Về phía pack | Ở lại `supervision` |
|---|---|
| thứ tự item: đã nằm sẵn trong `work-item` (`query/order.rs`, `value.rs`, `unblock.rs`); `pull_order.rs` ghi rõ "Nothing here orders" | trông head đang chạy, đánh thức, hàng đợi sự kiện: `wake.rs`, `watcher.rs`, `keep.rs`, `keeper.rs`, `queue.rs` |
| đọc và lọc plan: `portfolio.rs`, `portfolio_verdict.rs`, `pull_order.rs`, `pull_notice.rs`, `discussion_source.rs`, `standing_order_source.rs`, `fast_lane.rs`, `pending.rs`, `plan_guard.rs` (khoảng 4.700 trong 9.250 dòng; xếp theo tên và phụ thuộc, chưa đọc hết từng file) | còn chỗ trên máy hay không |

Khó ở chỗ 13 trong 17 file của crate đang gọi `portfolio` hoặc `pull_order`, nên phải có port trước rồi mới dời.

`graph` ở lại core: crate không biết gì về work-item, và `resource-referee`, `supervision`, `work-item` cùng dùng.

Theo D2, đây là chủ đề khác nên là một item riêng, `--discovered-from` item này. Các luật D1, D2, D4 không phụ thuộc việc `work-item` nằm ở đâu.

### Hướng A+B (đang bàn)

| Thứ | Id và tên đề xuất | Lý do |
|---|---|---|
| Row | `p-<id>`, thêm trường tên ngắn, đặt một lần | gốc của cả nhóm |
| Discussion | `p-<id>-<tên ngắn>`; discussion đầu lấy tên ngắn của row, discussion sau đặt tên theo chủ đề của nó | một row có thể có nhiều discussion, mỗi cái một chủ đề, nên tên ngắn phân biệt được |
| Plan | `p-<id của row chính>-<tên ngắn>`, cùng luật; các row khác vẫn ở `source` | 37 trong 580 row có từ hai plan, 66 trong 173 plan có nhiều row |
| Nhánh, worktree, head, nhãn pane | lấy từ tên trên, không có luật riêng | một luật sinh tên, một luật tra ngược |
| Câu hỏi owner, run, claim, session | giữ id riêng, chỉ trỏ về row | một row có rất nhiều cái, máy sinh liên tục trên nhiều máy |

Không đánh số `-2`: hai máy không phối hợp có thể cùng lấy một số cho hai việc khác nhau, trái luật mint id (không đọc số lớn nhất rồi cộng một).

Mở trùng: khi hai máy cùng lấy tên ngắn của row thì ra cùng định danh và đụng nhau. Nếu mỗi máy tự đặt tên khác thì không đụng, nên cửa mở discussion vẫn phải kiểm row đã có discussion đang mở hay chưa.

Ràng buộc: `docs/platform/identity/spec.md` §4a cấm sinh id từ tiêu đề hay nội dung. Phần id của row vẫn là id đã mint; phần tên ngắn nay thuộc định danh, nên phải cố định sau khi đặt, và luật §4a phải ghi rõ trường hợp này.

Giá: khoảng 13 file mã nguồn đang nhận dạng tiền tố `ds-` (grep, chưa đọc từng chỗ). Thứ cũ giữ nguyên tên nên bộ đọc phải hiểu cả hai dạng.

Thành phần sở hữu: `fgos coding authority locate` trả `work-item` đứng đầu cho phần sinh tên từ một việc; chưa thấy cần thành phần mới.

Tiền lệ: cuộc rà soát id cũ (`docs/platform/documentation/history/id-systems-audit.md` §2) đã bỏ phần chữ khỏi id của việc vì tiêu đề là trường riêng, và không mã hoá vào id thứ còn đổi được. Hướng A giữ luật đó: id không đổi, tên ngắn là một trường riêng và không đổi sau khi đặt.

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày | Căn cứ |
|---|---|---|---|
| D1 | Rust giữ vòng đời và tính đúng đắn của work-item. Quy trình làm việc của agent và người được đóng gói bằng workflow khi có thể, không viết cứng vào Rust. Phép thử: nếu có người bỏ qua workflow mà dữ liệu sai thì phần đó thuộc Rust; nếu chỉ là làm khác đi thì thuộc workflow. | 2026-12-24 | Owner nêu ở vòng 6 và nhắc lại, nói rõ hơn ở vòng 8. Phép thử do shaper thêm |
| D2 | Một item có tối đa một discussion. Chủ đề khác, hoặc bàn tiếp sau khi `settled`, là item mới nối về item cũ. Cửa item từ chối cái thứ hai. | 2026-12-24 | Owner chọn A ở vòng 5, giữ nguyên tới vòng 8 |
| D3 | Quy trình quản lý việc (gom nhóm, xử lý trùng, tách item) là một pack riêng, không nằm trong core. | 2026-12-24 | Owner nói thẳng ở vòng 9, là chỉ đạo chứ không phải câu trả lời thăm dò |
| D4 | Một item có đúng một plan, và cập nhật plan đó tại chỗ. Plan fast lane vượt khung thì chính nó về `draft` và thành plan đầy đủ; đổi kết quả cuối đã duyệt thì xin duyệt lại. `withdrawn` chỉ khi bỏ hẳn item hoặc item đã gộp vào item khác. Tên plan là `<id item>-<tên ngắn>`, không có ngày-giờ. | 2026-12-24 | Bàn từ vòng 8, sửa ở vòng 10 theo câu hỏi của owner, owner "đồng ý" ở vòng 11 |
| D5 | Component `work-item` và việc xếp thứ tự việc thuộc pack quản lý việc. `graph` ở lại core. Workflow engine phải chạy được khi không có work-item. | 2026-12-24 | Owner nêu ở vòng 12, xác nhận ở vòng 13; số đo ở §3 |
| D6 | Dời `work-item` và xếp thứ tự vào pack là item riêng (`p-mekssqwdnq`), không thuộc phạm vi hạng mục này. | 2026-12-24 | Shaper đề xuất ở vòng 12 và 13, owner chọn ở vòng 14 |
| D7 | Pack quản lý việc tên là `work`. | 2026-12-24 | Owner thấy `portfolio` không quen và chọn `work`. Kiểm: chưa có lệnh, component hay domain nào trùng tên; `work:<id>` trong mã đã chỉ đúng work-item |

## 5. Q&A log

- 2026-12-24 10:33, shaper hỏi: lấy gì làm sợi chỉ chung (A tên ngắn bằng chữ, B id của row, C giữ tên và sửa nhãn)? Đề xuất A.
- 2026-12-24, owner: "A+B được không [itemId]-shortname? thậm chí có nên điều chỉnh lại quy tắc đặc id của các việc liên quan đều dùng itemId gốc đó thì có nên không?"
- 2026-12-24, shaper: được. Với id: nên cho discussion và plan, không nên cho câu hỏi, run và claim. Hỏi lại owner ranh giới này.
- 2026-12-24, owner: "chưa bao giờ thấy 1 work-item có nhiều discussion?"
- 2026-12-24, shaper: có, 11 row. Số vòng 2 chỉ tính discussion tạo trong tháng 12 nên gây hiểu sai. Đổi đề xuất: định danh là cả cụm id và tên ngắn, bỏ số thứ tự.
- 2026-12-24, owner: "à, vậy cần làm rõ vì chưa rõ luồng dùng nào tạo ra n discussion (shaper) từ 1 work-item?"
- 2026-12-24, shaper: không thấy luồng nào chủ ý. 8 row do gộp chéo, 2 do row quá rộng, 1 do mở trùng. Đề xuất luật một item tối đa một discussion.
- 2026-12-24, owner: "Anh có muốn A, nhưng các case trên cho thấy kẽ hở cần xử lý trong hạng mục này luôn. Rõ ràng thì: case 1) 1 discussion gom nhiều rows, xử lý sao, dùng quan hệ related ? case 2) item trùng, xử lý giống 1? case 3)  row quá rộng sẽ có nhu cầu tách discussion, như vậy luồng tách phải tạo work-item tương ứng (bao gồm cả set luôn phần discussion đã có vào work-item hoặc discussion của work-item)."
- 2026-12-24, shaper: đề xuất cách xử lý ba trường hợp (§3). Hỏi owner: khi tách, discussion đã có ở lại item gốc (đề xuất) hay chuyển sang item mới.
- 2026-12-24, owner: "đây là quy trình, nếu được thì nên dùng workflow, đừng hard code vào rust, có nên tạo một package là pm hoặc portfolio?"
- 2026-12-24, shaper: đồng ý dùng workflow; Rust chỉ giữ phép kiểm ràng buộc. Đề xuất domain pack `domains/pm`, không tạo crate, không dùng tên `portfolio`. Hỏi owner nơi đặt.
- 2026-12-24, owner: "thật ra việc này liên quan tới planning chứ gì? portfolio có liên quan work-item không?"
- 2026-12-24, shaper: có, là planning ở tầng portfolio, trước `coding/plan`. Portfolio là tập các work-item và plan. Rút lại ý kiến tránh tên `portfolio`; đề xuất `domains/portfolio`.
- 2026-12-24, owner: "làm tới đây anh mới nhận ra thì rust nên quản lý chặt phần lên xuống và tính đúng đắn của work-item, nhưng quy trình làm việc dành cho agent và human nếu có thể đóng gói bằng workflow thì sẽ rất flexible và giải phóng code khỏi rust mà thậm chí còn uyển chuyển hơn vì agent thông minh hơn."
- 2026-12-24, shaper: ghi D1, D2. Đặt quy trình portfolio ở `core/workflows`.
- 2026-12-24, owner: "phần quản lý việc là một pack riêng, nó không phải core."
- 2026-12-24, shaper: ghi D3, rút đề xuất `core/workflows`.
- 2026-12-24, owner: "chưa hiểu: ` Muốn làm lại thì rút plan cũ trước`. Việc này khác gì với update vào plan?"
- 2026-12-24, shaper: phần lớn không khác về mục đích. 7 trong 11 lần rút là do plan fast vượt khung. Đổi đề xuất: cập nhật tại chỗ, `withdrawn` chỉ khi bỏ hẳn hoặc gộp item.
- 2026-12-24, owner: "đồng ý. tên pack nên là portfolio hay work hay pm?"
- 2026-12-24, shaper: ghi D4. Đề xuất `portfolio`: `work` lẫn với `work-item` và ref `work:<id>`, và chỉ một việc chứ không phải cả tập; `pm` đọc được là project, product hoặc người quản lý.
- 2026-12-24, owner: "thật ra tới đây thì nhận ra có thể sẽ move component work-item vào pack luôn đó, nên không, vì thực chất work-item là phần riêng độc lập core, độc lập workflow. hệ thống phía dưới (workflow engine) có thể làm việc mà không cần work-item?"
- 2026-12-24, shaper: engine gần như không cần, còn `supervision` và host thì cần. Nên dời, nhưng là một item riêng.
- 2026-12-24, owner: "à, đúng gom việc xếp thứ tự vào pack này luôn là đúng. graph thì vẫn là core nha."
- 2026-12-24, shaper: ghi D5. Hỏi lại: dời mã ở item riêng hay trong item này.
- 2026-12-24, owner: "để xuất là item riêng. thậm chí orchestration sẽ là một pack riêng."
- 2026-12-24, shaper: mở `p-mekssqwdnq` (dời work-item và xếp thứ tự) và `p-qofizegss3` (orchestration thành pack riêng, đi sau). Ghi D6.
- 2026-12-24, owner: "sao anh cảm thấy portfolio không thân quen. thế giới dùng tên gì"
- 2026-12-24, shaper: portfolio thường chỉ tầng nhiều dự án; đề xuất `work-management`.
- 2026-12-24, owner: "work được không"
- 2026-12-24, shaper: được, ghi D7.
- 2026-12-24, owner: "như vậy mai mốt pack work sẽ có namespace cho fgos là fgos work xxxx?"
- 2026-12-24, shaper: có, theo cơ chế pack sẵn có (`domains/<pack>/pack.yaml`, binary `fgos-<pack>`). Chỉ có khi `work-item` đã dời, tức thuộc `p-mekssqwdnq`; hạng mục này chưa tạo lệnh mới. Hướng đề xuất cho item đó: `fgos backlog <verb>` thành `fgos work <verb>`, chuyển mọi nơi gọi và xoá tên cũ cùng lúc (L10); khoảng 90 file đang nhắc `fgos backlog`.
- 2026-12-24, owner: "ok đồng ý, giờ còn gì thảo luận không"
- 2026-12-24, shaper: không còn chủ đề lớn. Khảo sát xong ba điểm kỹ thuật, viết §6 và §7.
- 2026-12-24, owner dán nội dung gốc của row `p-p2fgejsyoe` từ fg-server. "Done when" có ba ý: từ một thứ bất kỳ nhận ra việc và tìm được các thứ kia mà không mở file; tên nhánh plan và phase có một chủ là Convention; quyết định rõ với tên đã có.
- 2026-12-24, shaper: bổ sung ba ý thiếu vào §6 và tiêu chí 2, 6.

## 6. Thiết kế đã chốt {#design}

Mỗi việc có một item, và mọi thứ sinh ra từ việc đó mang cùng một tên: `<id item>-<tên ngắn>`, ví dụ `p-p2fgejsyoe-related-names`. Id là khoá để máy tra; tên ngắn để người đọc. Tên ngắn dài tối đa 19 ký tự (chữ thường, số, gạch nối), do agent đặt theo tiêu đề khi việc bắt đầu, và không đổi sau đó.

| Thứ | Tên |
|---|---|
| Discussion | `plans/discussions/<tên>/`, địa chỉ `discussion:<id item>` |
| Plan | `plans/<tên>/`, không có ngày-giờ; ngày nằm ở trường `created` |
| Nhánh | `discussion/<tên>`, `<tên>/plan`, `<tên>/p01` |
| Worktree | `<tên>`, `<tên>-plan`, `<tên>-p01` |
| Head | `lead-<tên>`, `planner-<tên>`, `shaper-<tên>`; vừa 32 ký tự nên không cắt và không cần mã băm |
| Nhãn tab herdr | `<vai>: <tên ngắn> · <id item>`; nếu phải cắt thì mất phần id, không mất chữ |
| Nhãn pane của worker | `<vai> · <tên ngắn> · <model>` |

Luật sinh tên và tên nhánh có một chủ: component Convention (`fgos convention`). Tạo, đẩy và land nhánh plan đều hỏi luật đó. Hiện nay tên nhánh chỉ là văn xuôi trong `core/skills/_shared/plan-contract.md` và skill giao hàng, còn mã đọc theo hai cách khác nhau: `apps/fgos/src/wiring/plan_branch_push.rs` và `land_plan` trong `apps/fgos/src/wiring/land.rs`.

Tra cả nhóm: `fgos backlog show` nhận bất kỳ tên nào trong bảng trên (item, discussion, plan, nhánh, head, nhãn tab) và in ra các thứ còn lại, dựng từ quan hệ đã ghi trên item, để người không phải mở file.

Luật một-một (D2, D4): một item có tối đa một discussion và đúng một plan. Plan được cập nhật tại chỗ; plan nhanh vượt khung thì về `draft` và thành plan đầy đủ. `withdrawn` chỉ khi bỏ item hoặc item đã gộp. Cửa item từ chối cái thứ hai và nêu tên cái đang có, có hiệu lực giữa các máy nhờ claim theo id item trên origin.

Quan hệ: `source` chỉ dùng cho row mà discussion hoặc plan này giải quyết; row chỉ được nhắc tới dùng `related`. Plan và discussion phục vụ nhiều row mang tên item chính.

Pack `domains/work` (D3, D7) giữ workflow `backlog-refinement` với ba hoạt động:

- **Gom nhóm:** chọn item chính, hoặc mở item cha; các row kia trỏ `source` về discussion đó.
- **Xử lý trùng:** giữ một item, item kia `merged-into` rồi đóng; chép ý còn thiếu.
- **Tách:** tạo item mới (`parent` là item gốc) trước, rồi mở discussion cho nó, trích phần đã bàn kèm các quyết định. Discussion đã có ở lại với item gốc.

Bàn tiếp sau khi đã `settled`: item mới, `discovered-from` item cũ.

Phân chia (D1): Rust giữ luật đúng đắn; workflow giữ quy trình.

Thứ đã có: giữ nguyên tên và id, không đổi hàng loạt, vì id đã đi qua nhiều máy và được trích dẫn. Bộ đọc hiểu cả hai dạng.

```mermaid
flowchart TD
  I["Item p-xxx + tên ngắn"] --> D["Discussion (tối đa một)"]
  I --> P["Plan (đúng một, cập nhật tại chỗ)"]
  P --> L["Lead, nhánh, worktree, tab: cùng tên"]
  R["domains/work: backlog-refinement"] -->|gom, gộp, tách| I
  G["Cửa item (Rust)"] -->|từ chối cái thứ hai| D
  G --> P
```

Không làm ở đây: dời `work-item` và xếp thứ tự (`p-mekssqwdnq`), orchestration (`p-qofizegss3`), đổi `fgos backlog` thành `fgos work`, đổi tên thứ đã có, lỗi `p-elpp5kv3nx`.

Tiêu chí nghiệm thu:

1. [core] Với item mới, discussion, plan, nhánh, worktree, head và nhãn tab đều chứa cùng id item và cùng tên ngắn.
2. [core] Đưa một tên bất kỳ ở trên cho `fgos backlog show` thì in ra item, discussion, plan, nhánh và head của cùng việc; tên kiểu cũ vẫn tra được.
3. [core] Mở discussion hoặc plan thứ hai cho một item bị từ chối và nêu tên cái đang có, kể cả khi hai máy cùng mở.
4. [core] Plan nhanh vượt khung được viết thành plan đầy đủ trong chính thư mục đó, không sinh plan thứ hai.
5. [core] Workflow `backlog-refinement` biên dịch được và chạy được cả ba hoạt động trên item của `coding`; bước gộp ở skill thư ký chỉ còn trỏ sang đây.
6. [core] Tên nhánh plan và phase có một luật do Convention giữ; tạo, đẩy và land nhánh plan cùng dùng luật đó, không nơi nào tự đọc tên nhánh theo cách riêng.
7. [debt-ok] Khi tab bị cắt, phần còn lại vẫn đọc được tên ngắn.

## 7. Danh mục hạng mục / task {#tasks}

### Một tên cho cả nhóm {#task-one-name}

Trường tên ngắn trên item, một luật sinh tên ở Convention, một luật tra ngược và lệnh tra cả nhóm, áp cho discussion, plan, nhánh, worktree, head và nhãn tab. Căn cứ §6 bảng tên; D4. Kiểm nháp: test sở hữu của `portfolio::head_name`, `resolve_discussion`, `Display::tab_label` và `fgos convention path`.

### Một item, một discussion, một plan {#task-one-each}

Phép kiểm ở cửa item và claim theo id item; fast lane chuyển thành plan đầy đủ tại chỗ. Căn cứ D1, D2, D4. Đi sau hoặc cùng `#task-one-name`. Kiểm nháp: test của cửa backlog và của fast lane.

### Pack work và workflow backlog-refinement {#task-work-pack}

`domains/work` với hướng dẫn và một workflow; dời bước gộp từ skill thư ký. Căn cứ D1, D3, D7. Cần phép kiểm của `#task-one-each`. Kiểm nháp: `fgos workflow compile --check` và một lần chạy thử trên item của `coding`.
