# Brainstorm: trách nhiệm của land, và phân chia giữa fgOS core và domain

Ngày 2026-12-15, bản 2. Bản 1 (11:37) đặt việc settle bản ghi của `work-item` sau một port mà land gọi. Owner bác bỏ:
work-item không liên quan tới land, và test là việc của coding, không phải của cổng land. Bản này viết lại theo đó.
Bằng chứng: `packages/supervision/rust/src/land.rs`, `packages/component-authority/model/`, `.fgos/config.yaml`, và
các lần land sáng 2026-12-15.

## Hợp đồng brainstorm

- **Outcome:** land chỉ làm một việc là ghi một thay đổi vào trunk một cách an toàn, trong vài giây và không phụ
  thuộc cỡ thay đổi. Kiểm chứng là việc của domain tạo ra thay đổi, làm trước khi land và không giữ khoá chung. Các
  hệ quả (đóng item, plan done, render) là việc của component sở hữu chúng, làm sau khi land và cũng không giữ khoá.
- **Constraints:** luật bottom-up layering; L9 (run ≠ merge ≠ durable); L10 (chuyển hết caller, xoá đường cũ trong
  cùng đợt); RUL104; D-ADR0086 (trunk đỏ có owner, release chứng nhận trunk); quyết định 79 Q4 a; giao dịch merge và
  push giữ nguyên độ an toàn.
- **Non-goals:** tách repo; WASM; plugin do người dùng cài; workflow engine cho land.
- **Acceptance:** thời gian giữ lượt merge của một land không còn phụ thuộc vào test hay regenerate (đo bằng `steps
  reached` của land); land một file tài liệu không chạy bước nào của coding; land của nhánh A không bao giờ bị chặn
  bởi file của plan hoặc item khác; component-authority model ghi đúng các owner dưới đây.

## Sự thật đo được: land hiện ôm gì, và ôm trong lúc giữ khoá

- Cửa land có **2 lượt** (`TARGET_POOL_SLOTS = 2`). Một land lấy lượt **trước** khi dựng ứng viên
  (`take_target_slot`, dòng 2905), và giữ nó qua toàn bộ regenerate và gate, chỉ trả **sau** gate cuối cùng (dòng 3204).
- Trong lúc giữ lượt, land chạy:
  - regenerate: `cargo fmt`, `npm run build:skills`, mutation census, `fgos authority render`. Sáng nay mất 392 giây.
  - 7 gate trong `.fgos/config.yaml`, gồm `cargo test {crates}` và `run-tests.mjs`.
  - đọc và đối chiếu mọi file render của plan và backlog (`door_files_in`, reverse load, backlog index).
- Hệ quả: hai land nặng là đủ chặn mọi luồng khác, kể cả một lần land chỉ xoá 4 file markdown. Nếu `main` đổi trong
  lúc chạy gate, land có thể phải chạy lại gate (`Attempt::Regate`).
- Land theo path (`land --paths`, dùng cho tài liệu, backlog, discussion) cũng chạy gate có `when` khớp.
- Sáng nay land bị chặn hai lần bởi việc của người khác: một field của plan khác (`land-question-ref-missing`) và
  một trạng thái item mà release đang active chưa biết (`status-unknown 'delivered'`). Cả hai đều do land đọc những
  file nó không ghi.
- Test của coding đã có chỗ chạy riêng ngoài khoá: phase verify, `test-affected run`, và cổng đóng plan
  `fgos release check --worktree` (D-ADR0086). Vậy gate test trong land là chạy **lặp lại** lần nữa, lần này dưới khoá.

## Định nghĩa land

Land là đưa một thay đổi đã được chấp nhận vào trunk chung để nó bền (bậc merge → durable của L9). Land không thuộc
domain nào, nhưng gắn với git: một domain dùng land khi sản phẩm của nó nằm trong repo. Coding land code. Marketing
land `content/published/**` (unit publish của `marketing/content-publish`). Secretary land backlog. Shaper land
discussion. Việc đăng nội dung lên kênh bên ngoài không phải land.

Vì mọi luồng đều đi qua land, **land phải nhỏ nhất có thể.** Mỗi thứ thêm vào land là thêm cho tất cả mọi người.

## Phân chia trách nhiệm

| Lúc nào | Việc | Owner | Có giữ lượt merge? |
|---|---|---|---|
| Trước land | Kiểm chứng thay đổi: test, fmt, authority check, regenerate file sinh ra, footprint, plan contract | domain tạo ra thay đổi (coding: phase verify, `release check`); tài liệu: kiểm tra riêng của nó nếu có | Không. Chạy trong worktree của nhánh. |
| Trước land | Ghi bằng chứng kiểm chứng gắn với tree hash của nhánh | domain | Không |
| **Land** | Lấy lượt; kiểm thay đổi merge sạch lên `main` hiện tại; kiểm bằng chứng khớp đúng tree sẽ land (một phép so hash, không chạy lại test); ff và push; phục hồi nếu đứt; trả lượt; ghi sự kiện `landed` | `land` (platform, T8, không thuộc domain nào) trên giao dịch của `git` + `holder-lock` | **Có, chỉ trong vài giây.** |
| Sau land | Đóng item được trích dẫn, đánh dấu plan done | `work-item` và `supervision`, mỗi bên phản ứng với sự kiện `landed` | Không |
| Sau land | Render backlog/plan ra markdown và đưa lên trunk | `work-item`, như mọi client khác: tự land file của mình (`land --paths`) ở checkpoint | Chỉ trong lần land của chính nó |
| Sau land | Nhập lại chỉnh tay trong file render (reverse load) | `work-item`, khi nó đọc file của chính nó | Không bao giờ trong land của người khác |
| Sau land | Chứng nhận trunk xanh toàn bộ | release (D-ADR0086), như hiện nay | Không |

**Work-item không có mặt trong land.** Nó là một client của land như mọi client khác, và là một bên nghe sự kiện
`landed`. Land không đọc plan, backlog hay bất kỳ file render nào.

**Test không có mặt trong land.** Test là việc của coding, làm trước land, trong worktree của nhánh. Land chỉ kiểm bằng
chứng đó có khớp đúng tree sẽ land hay không.

## Trade-off chịu lực: bỏ test khỏi land thì trunk có thể đỏ

Hai nhánh xanh riêng rẽ có thể đỏ khi gộp lại (xung đột ngữ nghĩa, không phải xung đột text). Hôm nay gate dưới khoá
chặn được một phần trường hợp đó, với cái giá là mọi luồng phải xếp hàng. Các cách xử lý, từ rẻ đến đắt:

| Cách | Giả định chịu lực | Hỏng trước tiên khi |
|---|---|---|
| **A. Kiểm chồng lấn path dưới khoá:** nếu các commit đã vào `main` kể từ base mà nhánh đã kiểm chứng có đụng cùng path hoặc cùng crate với nhánh, thì land từ chối và yêu cầu kiểm chứng lại; không chồng lấn thì land ngay. Sau land, trunk được kiểm bất đồng bộ; đỏ thì có owner (D-ADR0086). | Phần lớn các nhánh song song không đụng nhau. Owner đã chấp nhận trunk đỏ tạm thời kèm owner (D-ADR0086). | Nhiều nhánh cùng đụng một crate nóng (ví dụ `apps/fgos`), làm kiểm chứng lại thường xuyên |
| B. Bắt buộc base phải đúng là `main` hiện tại (rebase và kiểm chứng lại mỗi khi `main` đổi) | `main` đổi chậm | `main` đổi nhanh như hiện nay (ngày 2026-11-25 có khoảng 21 commit một giờ): nhánh không bao giờ đuổi kịp |
| C. Hàng đợi merge kiểm theo lô (merge queue) | Đáng xây một cơ chế mới | Đây là thêm cơ chế lớn; chưa có bằng chứng cần |

Khuyến nghị: **A.** Nó bỏ test khỏi khoá mà vẫn chặn được trường hợp rủi ro nhất (hai nhánh đụng cùng chỗ), và khớp
với D-ADR0086 đã duyệt. Phép kiểm chồng lấn đã có cửa sẵn (`footprint-write-scope-overlap-rule`, `fgos_write_scope`).

## Phân chia giữa core và domain sau khi land đã nhỏ lại

| Owner | Sở hữu |
|---|---|
| `git` (T2) + `holder-lock` | giao dịch: lượt, ứng viên, ff/push, phục hồi |
| `land` (T8, platform, tách khỏi `supervision`) | trình tự ngắn ở trên, kiểm bằng chứng, kiểm chồng lấn, sự kiện `landed` |
| `work-item` (T8, platform) | bản ghi item, render và reverse load của chính nó, phản ứng với `landed` |
| `supervision` (T8, orchestrator) | quyết định khi nào land, phản ứng với `landed` và lần land bị từ chối |
| `coding-domain` (T7, pack) | kiểm chứng: chọn test theo ngôn ngữ (cargo, npm…), footprint, plan contract, regenerate; ghi bằng chứng |
| project config | lệnh kiểm chứng và regenerate riêng của repo (ví dụ `cargo fmt`, `build:skills` của fgOS) |

Phần coding giờ chạy ngoài land. Vì vậy pack coding có thể là binary riêng, không compile chung với `fgos`, mà
không cần một contract phức tạp với land: contract duy nhất là định dạng bằng chứng (tree hash, base, danh sách
kiểm tra đã đạt).

## Better approaches

So với bản 1: bản 1 thu nhỏ land bằng cách chuyển các bước ra pack nhưng vẫn chạy trong land. Bản 2 đưa chúng ra
khỏi land hẳn, trước hoặc sau. Bằng chứng: lượt merge chỉ có 2 và bị giữ suốt gate; test đã chạy một lần ở cổng đóng
plan; cả hai lần chặn sáng nay đều là land đọc file không phải của nó.

## Câu hỏi owner cần quyết

- **Q1. Chấp nhận cách A** (bỏ test khỏi land, kiểm chồng lấn dưới khoá, trunk kiểm bất đồng bộ và đỏ thì có owner)?
  Mặc định: có.
- **Q2. Tách `land` khỏi `supervision` thành component platform ở T8.** Mặc định: có.
- **Q3. Regenerate** (skills, census, authority render) chuyển hết về nhánh, làm trước land; land chỉ kiểm file sinh ra
  có khớp nguồn không (nếu kiểm này rẻ), hoặc bỏ hẳn và để kiểm ở trunk. Mặc định: chuyển về nhánh, land không kiểm.
- **Q4. "Plan" thuộc platform hay coding:** khung plan và admission thuộc platform; nội dung contract thuộc coding.
  Mặc định: như vậy.

## Quyết định của owner (2026-12-15)

- Namespace route theo domain: `fgos coding <verb>`, `authority` chuyển vào đó trước (xem mục namespace bên dưới).
- Nhanh trước, chuẩn sau: việc bỏ test khỏi land không phải chờ bộ kiểm trunk. Bộ kiểm trunk là việc làm tiếp theo,
  đã ghi thành item `p-ch3ylgdvwj` (P1). Item đó gồm: kiểm trunk sau mỗi lần land code, quy lỗi đỏ về commit và plan
  đã land nó, và raise khi CI trên `main` đỏ.

## Nguyên tắc nền (owner, 2026-12-15): bin là phần cứng, vận hành được khai báo

Binary chỉ cung cấp công cụ, sự tất định, độ ổn định và tốc độ cho agent. Việc vận hành, tức làm gì, khi nào, theo thứ
tự nào, gặp lỗi thì xử lý ra sao, được khai bằng instruction, luật và config, để agent dùng được trí thông minh của nó
và để đổi luật không cần build hay ra release.

Phép thử cho mỗi thứ định đưa vào binary: nếu agent làm sai thì có mất dữ liệu hay phá một bất biến không?

| Vào binary (phải tất định) | Khai báo (agent vận hành) |
|---|---|
| Giao dịch land: lượt, ff/push, phục hồi | Khi nào land, land gì, gặp từ chối thì làm gì |
| So bằng chứng kiểm chứng với tree hash | Kiểm chứng gồm những bước nào, cho domain nào, project nào |
| Kiểm chồng lấn path (truy vấn nhanh, tất định) | Chồng lấn thì kiểm chứng lại phần nào |
| Chọn test theo file đổi (`fgos-coding` trả lời câu hỏi "test nào") | Chạy test nào, lúc nào, kết quả đỏ thì quy cho ai |
| Ghi sự kiện `landed`, ghi item qua cửa backlog | Phản ứng với `landed`: đóng item, đánh dấu plan done |

Hệ quả cho pack coding: `fgos-coding` là **hộp công cụ**, không phải engine vận hành. Nó trả lời những câu hỏi tất
định (test nào bị ảnh hưởng, footprint có bị vượt không, plan có đúng contract không, bằng chứng có khớp không). Trình
tự "kiểm chứng rồi land rồi kiểm trunk" nằm trong doctrine, skill và workflow YAML của `domains/coding/`. Agent đọc và
làm theo, và có thể đổi bằng cách sửa văn bản.

Bản 1 và đầu bản 2 đề xuất một "danh sách bước có kiểu" chạy bên trong land. Theo nguyên tắc này thì không cần: land
chỉ còn giao dịch và các kiểm tra bất biến; mọi bước khác là việc agent làm theo doctrine, trước hoặc sau land.

## Code riêng của coding: nằm ở đâu, chạy dạng nào

Sự thật hôm nay:

- `domains/coding/` chỉ có dữ liệu (AGENTS.md, registry, workflows, skills, task-specs, observe), không có dòng code
  nào. Code mang luật coding đang nằm trong core: luật land trong `packages/supervision/rust/src/land.rs`,
  `scripts/plan-contract-check.mjs`, `scripts/test-affected.mjs`, và footprint trong `src/intake/plan.mjs`.
- `fgos` route verb theo `packages/host-runtime/contracts/command-routes.json`: 34 route native (Rust), 53 route sang
  payload Node. Adapter ExternalProcess (`packages/host-runtime/rust/src/providers/external_process/`) đã có và có
  test tích hợp, nhưng chưa được nối vào đường chạy thật. ExternalWasm chưa có dòng code nào.
- Gate và regenerate của land đã gọi chương trình ngoài bằng lệnh. Đó đã là ranh giới tiến trình, không cần plugin.

Đề xuất bố cục:

```
domains/coding/
  AGENTS.md, registry.yaml, workflows/, skills/, task-specs/   (dữ liệu, giữ nguyên)
  pack.yaml        manifest: tên, phiên bản, binary, các lệnh pack cung cấp, quyền cần
  rust/            crate fgos-coding -> binary fgos-coding (một member riêng của workspace)
```

- Binary `fgos-coding` gom các luật coding đang nằm ở core: chọn test theo ngôn ngữ, footprint, plan contract,
  bước kiểm chứng trước land (verify và regenerate), và sau này bộ kiểm trunk. Harness cũ đã gỡ không quay lại.
- Compile riêng: pack là một member riêng của workspace. Sửa pack chỉ build lại `fgos-coding`, không đụng tới `fgos`.
  Pack chỉ được phụ thuộc thư viện core ở tầng thấp (ví dụ `write-scope`, `git`), không bao giờ phụ thuộc `apps/fgos`.
  Core không bao giờ phụ thuộc pack: luật `domain-scope` của component-authority kiểm điều này trong
  `fgos authority check`.
- fgOS gọi pack theo hai bước:
  1. Ngay bây giờ: gọi như một lệnh, khai trong config hoặc workflow. Không cần cơ chế mới.
  2. Khi agent cần gọi pack như một verb (ví dụ `fgos coding verify`): nối adapter ExternalProcess đã có vào route.
- Pack được đọc từ payload của fgOS đang chạy, không từ project (quyết định 79 Q4 a). Pack vẫn đi chung release cho
  tới khi có bằng chứng cần ghim phiên bản riêng.

### Đã chốt (owner, 2026-12-15)

- Component-authority chuyển nguyên khối sang pack coding (B). `area` trên work-item chỉ còn là nhãn tự do. Việc đổi
  `area` ra component và path là công cụ của pack.
- Tách ở mức 2: dời code và build thành binary riêng, bỏ khỏi `fgos`. Mức 1 (chỉ dời thư mục) bị loại vì không giảm
  compile và phạm luật `domain-scope`.

### Namespace route cho domain: `fgos coding <verb>` (owner chọn A, 2026-12-15)

Hôm nay mọi verb nằm phẳng trong `command-routes.json` (87 selector). Thêm một verb là thêm một dòng vào contract
của core. Nhiều verb đã mang nghĩa coding: `authority`, `plan-lint`, `merge`, `conflicts`, `catchup`,
`resync-worktree`, `review`. Sắp có thêm: chọn test, footprint, kiểm trunk.

Đề xuất: mỗi domain có **một** dòng route dạng tiền tố (`coding`, sau này `marketing`), chuyển nguyên phần argv còn lại
sang binary của pack. Pack tự khai các verb của nó trong `pack.yaml`; help và quyền (`fgos can-i`) đọc từ đó.

- Lợi: core thật sự đứng yên khi domain lớn thêm, vì thêm verb coding chỉ sửa manifest của pack. Ranh giới sở hữu
  nhìn thấy ngay trong tên verb. Không đụng tên giữa các domain. Cấp quyền theo domain được.
- Giá: `fgos authority` thành `fgos coding authority`. Phải chuyển khoảng 15 chỗ gọi trong skill, config và cấu hình
  release check trong cùng đợt, không giữ tên cũ song song (L10).
- Luật phân định: một verb vào `fgos <domain>` khi và chỉ khi nghĩa của nó cần kiến thức của domain đó. Verb của
  platform (`land`, `worktree`, `git`, `backlog`) giữ phẳng, dù coding dùng chúng nhiều nhất.
- Các verb coding phẳng đang có (`plan-lint`, `merge`, `conflicts`…) chưa chuyển ngay. Mỗi verb được chuyển trọn vẹn
  khi nó được động tới, kèm mọi chỗ gọi của nó.
- Cần kiểm khi plan: router hiện chọn route theo token đầu tiên; cần xác nhận cách chuyển nguyên argv cho một tiền tố,
  cách render help từ manifest của pack (`render-cli-help-from-the-manifest`), và cách bảng quyền của head nhận tiền tố.

### Test thuộc pack coding (owner, 2026-12-15)

fgOS dùng để phát triển phần mềm (mission #1); khi fgOS tự cải tiến, repo fgOS chỉ là một project như mọi project
khác và dùng pack coding. Vì vậy bộ dev và bộ test là năng lực của pack, không phải script riêng của repo fgOS.

- `scripts/test-affected.mjs` phần lớn là chung (3 tham chiếu đặc thù fgOS): đồ thị crate qua `cargo metadata`, bản
  đồ import Node, chọn test theo file đổi. Lõi này chuyển vào pack thành `fgos coding test …`, với adapter theo ngôn
  ngữ (bắt đầu: cargo, Node).
- `scripts/run-tests.mjs` phần lớn là riêng fgOS (54 tham chiếu: git-addon, dev-host, run root, suite baseline). Phần
  này ở lại làm adapter của project fgOS, khai qua config.
- Pack thêm `fgos coding verify`: chạy các lệnh kiểm chứng project khai, ghi bằng chứng gắn tree hash. Bộ kiểm trunk
  (`p-ch3ylgdvwj`) sau này cũng ở pack.

Cách chuyển (owner chọn a, 2026-12-15): viết lại lõi chọn test chung bằng Rust trong crate của pack, không ship
script Node trong pack.

Thứ tự (owner chọn A): **Plan 2** dựng khung pack (`domains/coding/rust`, binary `fgos-coding`, route tiền tố
`fgos coding`) và chuyển component-authority vào. **Plan 3** chuyển lõi chọn test vào pack, thêm `verify`.

Vì sao không phải WASM lúc này:

- Việc của coding là chạy git, cargo và npm, đọc ghi file, sinh tiến trình. WASI không có cách sinh tiến trình, nên mọi
  việc đó phải đi qua hàm host do fgOS cấp, tức là dựng lại API tiến trình bên trong fgOS. Như vậy WASM không cách ly
  hơn mà còn tốn hơn.
- WASM hợp với luật thuần, không đụng I/O. Ví dụ: từ danh sách path đã đổi và glob footprint, quyết định đạt hay không.
  Với loại luật đó WASM mới đáng giá: chạy trong sandbox, nạp được mà không cần tin binary.
- Hôm nay chưa có dòng code ExternalWasm nào. Chọn WASM là xây cơ chế mới trước khi có ca thứ hai cần đến nó.
