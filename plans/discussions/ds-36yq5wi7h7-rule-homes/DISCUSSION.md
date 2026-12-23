---
id: ds-36yq5wi7h7
title: "Each rule about how work is done has one home, and workflow is the entry point"
status: settled
source:
  - p-ujgl4hfxm4
created: 2026-12-23
---

discussion: paused

> **Bàn giao cho planner**
>
> - **Kết quả:** workflow là bản đồ gốc của mọi chặng việc coding; mỗi câu về cách làm có một chỗ; feature và bug đi trọn chuỗi; triage, orchestrator và workflow tách ranh giới; quy trình không vào mã. Đầy đủ ở §6.
> - **Ràng buộc:** D1 đến D14 ở §4; tổng chữ của skill phải giảm; một lần đổi trọn, chuyển hết nơi gọi và xoá đường cũ trong cùng đợt.
> - **Không làm:** xem "Ngoài phạm vi" ở §6. Tách mã triage và rút quy trình khỏi mã keeper là row `p-ccrjnfiha7`.
> - **Nghiệm thu:** 17 tiêu chí ở §6, owner duyệt dấu ngày 2026-12-23, tất cả `core`.
> - **Còn mở, chỉ chặn từng phần:** phần mốc của bug chờ plan `261222-1720-keeper-opens-the-discover-case`.
> - **Nguồn:** row `p-ujgl4hfxm4`.

## 1. Trạng thái hiện tại

Mọi điểm thiết kế đã chốt sau mười sáu vòng; chỉ phần mốc của bug chờ plan `261222-1720`. Đang tạm dừng theo lệnh owner ngày
2026-12-23: planner chỉ mở khi owner bảo mở lại và bản này đã lên main.

## 2. Mục tiêu & đề bài

Workflow, task-spec, skill và persona đang kể lặp và nói ngược nhau về cách làm việc. Cần một luật đặt chỗ để mỗi câu
có một chủ, rồi dọn các mâu thuẫn bằng cách xoá và trỏ, không thêm cơ chế (RUL104 (tốt hơn, không to hơn)).
`AGENTS.md` ngoài phạm vi.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái |
|---|---|---|
| 1 | Sáu chỗ đặt, hỏi từ trên xuống, đúng câu nào thì dừng | **Rõ** (owner, chat 2026-12-23): (1) mã chỉ giữ thứ không được phép sai (quyền, việc không đảo ngược, owner đồng ý, đúng dữ liệu) và đưa công cụ, bằng chứng, không hardcode phán đoán; (2) đúng cho nhiều việc: luật chung; (3) ràng buộc kết quả một việc: task-spec; (4) thứ tự bước: workflow; (5) cách làm: skill; (6) giọng và thái độ: persona. Có sẵn một phép thử ba ngả (task-spec / skill / context) trong `docs/knowledge/how-to-write-a-task-spec/write-a-task-spec.md`: mở rộng chỗ đó, không viết luật thứ hai |
| 2 | Workflow là entry point và phần quản chính | **Owner chọn A** (`q-q2bnou3t23`, 2026-12-23): có; sửa workflow và task-spec theo cách đang chạy, bỏ đường `CONTEXT.md`, rút thứ tự bước khỏi persona. Chờ vững thêm một vòng. Ranh giới đã có: D-ADR0070 (workflow guide + admission ledger) nói workflow giữ việc cho phép và sổ tiến độ, còn agent chọn thứ tự. "Entry point" không được đảo điều đó |
| 3 | Một file workflow chứa cả `steps` lẫn phần `kind: guide` | **Tạm quyết: không phải tả hai lần.** `steps` khai mỗi việc dùng vai, task-spec và skill nào; `activities` khai mốc vào, mốc ra và trỏ về `steps` qua `operation: <step>/<op>`. Giữ cả hai. Chữ `guide` là tên cũ theo D-ADR0073 (bộ từ workflow / case / unit / pattern / run); đổi giá trị khoá này là việc đổi tên vật lý, không thuộc đây |
| 4 | Hai chỗ nói khác nhau thì bên nào thắng | **Tạm quyết: không có thứ hạng chung.** Dùng sáu câu hỏi để biết câu đó thuộc chỗ nào; chỗ đó thắng, bản kia bị xoá và thay bằng một con trỏ. Hai câu cùng một chỗ: quyết định ghi sau thắng. Đảo lại nếu gặp một câu mà sáu câu hỏi xếp được vào hai chỗ |
| 5 | `core/agents/lead.yaml` `on_wake` với `fgos-lead` | **Đúng là mâu thuẫn.** `on_wake` bảo kết thúc bằng phase `done` trong file plan, land bằng `land --paths`; `fgos-lead` bảo land đó không bao giờ dùng cho trạng thái. Theo luật chung `writes-to-main`, `fgos-lead` đúng. `on_wake` đang giữ thứ tự bước, sai chỗ |
| 6 | `shape-plan.md` với `fgos-coding-planning` về `CONTEXT.md` | **Đúng, và rộng hơn.** Task-spec chỉ biết `CONTEXT.md` và `docs/history/<feature>/plan.md`. Skill có thêm đường thứ hai "No claimed item: the plan path", nơi không có `CONTEXT.md` |
| 7 | `shape.yaml` với shaper thật (mới thấy) | **Mâu thuẫn.** Workflow gọi skill `fgos-coding-exploring` và task-spec `lock-decisions`, đầu ra `CONTEXT.md`. Shaper được khởi động với `fgos-shaping`, đầu ra `DISCUSSION.md`. Đầu vào và đầu ra khai trên đầu chính `shape.yaml` lại là `discussion` |
| 8 | `fgos-shaping` với `fgos-coding-exploring` về lúc cấp D-ID | **Đúng là khác nhau**: một bên chờ điểm đứng vững qua hơn một vòng, bên kia khoá ngay sau câu trả lời. Hai skill cho hai đường; mâu thuẫn chỉ lộ ra vì dòng 7 |
| 9 | `fgos-coding-validating` cấm lượt đọc thứ hai | **Đúng.** Skill cấm người đọc thứ hai trên plan; `plan.yaml` và `deliver.yaml` khai `validate-plan` với `pattern: reviewed`, tức có người đọc thứ hai. Số lượt đọc là chuyện của workflow, nên câu cấm trong skill phải bỏ |
| 10 | `fix-verify-red.md` nhắc `land --test` | **Đúng, chữ chết.** `docs/platform/land/spec.md` ghi cờ này đã bỏ và host từ chối nó |
| 11 | Khoảng 8% hồ sơ giao việc nhắc task-spec | **Xác nhận**: 66 trên 800 unit mới nhất ở máy này. Chỉ đếm chữ trong hồ sơ, không đo worker có đọc hay không |
| 12 | Đường `CONTEXT.md` còn sống không | **Tạm quyết: đã bị thay trên thực tế.** Từ 2026-11-01 có 1 `CONTEXT.md` mới và 128 `DISCUSSION.md` mới. Bỏ hẳn, theo câu trả lời A ở dòng 2; việc cũ còn dựa vào nó chuyển trong cùng đợt |
| 13 | Luồng bug gần như chưa chạy thật | **Rõ.** Lên main 2026-12-23, có tác dụng khi bản phát hành chứa nó được bật. Không thấy row nào ghi `bug` trong file backlog. Cần một lần chạy thật làm bằng chứng |
| 14 | Chặng đầu không tự để lại thảo luận | **Rõ.** Phần `discover` do plan `261222-1720-keeper-opens-the-discover-case` làm (đang chạy); không làm lại ở đây |
| 15 | `investigate` không được tự mở | **Rõ.** Plan 261222-1720 chỉ tự mở runner `case` có `maxRounds`; `investigate.yaml` không có và nằm ngoài footprint plan đó. Đã báo supervisor |
| 16 | `discover`: workflow nói để lại thảo luận, skill và task-spec dặn viết `CONTEXT.md`, bước 5 của skill hỏi owner dù chính skill cấm | **Rõ**, sửa theo workflow. Phần hỏi owner trùng phạm vi plan 261222-1720: planner đối chiếu trước khi viết phase |
| 17 | Bước tái hiện lỗi không đi tiếp | **Rõ.** `investigate-cause.md` nói bản sửa phải làm nó xanh; `shape-plan.md` và `implement-item.md` không nhắc. Hướng: với bug, plan chép bước tái hiện vào tiêu chí nghiệm thu, và bằng chứng xong là nó đỏ trước, xanh sau |
| 18 | `deliver` xét độ rõ và kiểm plan lần nữa sau `plan` | **Rõ (D12).** Số đo dẫn tới quyết định: trong 37 phiên planner gần nhất có transcript trên máy này, chỉ 1 phiên có dấu hiệu gọi kiểm plan, dù `plan.yaml` khai bước đó và đường "No claimed item" của `fgos-coding-planning` không nhắc. Ở `deliver`: 29 case, 70 lượt kiểm, khoảng 7,5 giờ; kết luận đầu tiên là `findings` ở 21 case (một phần chỉ sai mẫu báo cáo); `judge-ambiguity` qua cả 28 trên 28 lượt |
| 19 | Exploring và shaping | **Rõ (D2).** Một việc, một tên `shape`, người chạy là shaper. Đồ cũ còn sót: skill `fgos-coding-exploring`, task-spec `lock-decisions`, cổng `contextApprove`, file `CONTEXT.md`, stage `exploring` |
| 20 | Người mở shaper khác gì tạo item | **Rõ, owner đồng ý vòng 4.** Cùng một chuỗi, khác chỗ vào: item vào chặng 1, mở shaper vào chặng 2. Thảo luận nào cũng có row làm gốc (hiện 83 trên 129 file có); đã chốt (D7) |
| 21 | Bug phức tạp mà người mở thẳng shaper | **Rõ (D3, D4).** Phải qua mốc nguyên nhân đã chứng minh, khai trong `shape.yaml` bằng `variants` của điểm rẽ. Kernel đã nhận và kiểm cú pháp khoá này, nhưng chưa workflow nào khai và chưa chỗ nào trong engine làm theo: phải nối nốt. Giới hạn: `shape` do một phiên chạy, không có case, nên hôm nay engine chưa chặn được phiên bỏ qua mốc |
| 22 | Doctrine cố định về hệ workflow | **Rõ (D5).** Một skill duy nhất cho mọi workflow: cú pháp, tiêu chuẩn và chất lượng của file workflow, và cách dùng engine để vận hành. Nâng từ `_shared/coordination-driver.md` (hiện chỉ `fgos-cook` và `fgos-advise` nạp); phần trùng ở `fgos-cook`, `fgos-run`, `fgos-lead` bước 2, `fgos-routing` bỏ và trỏ về. Tổng chữ phải giảm |
| 23 | Harness ôm quá nhiều quy trình | **Rõ (owner chọn A, vòng 6).** Thảo luận này gọn phần chữ (skill khoảng 534 KB, workflow và task-spec coding khoảng 44 KB, đo 2026-12-23). Phần mã: row `p-ccrjnfiha7`, bắt đầu bằng đo |
| 24 | Skill chuyên môn của từng workflow | **Rõ (D5).** Loại thứ hai, riêng cho từng workflow, không gom chung |
| 25 | Workflow nào thiếu hoặc trỏ nhầm skill chuyên môn | **Rõ (D13, D14).** `investigate` đang dùng `fgos-researching`, chỉ dạy tra cứu. `deliver` nêu `fgos-coding-implement` (nghề viết code), còn cách giao plan nằm trong `fgos-lead`, chỉ persona trỏ tới; `fgos-lead` lẫn điều phối chung với việc riêng của coding và mặc định coding khi plan không nêu domain. `review` dùng skill kiểm plan. `cleanup` trỏ tới `fgos-supervisor`, nơi không nói gì về dọn dẹp. Council và marketing ngoài phạm vi |
| 26 | Keeper nắm quy trình (owner nêu, vòng 7) | **Đúng một nửa, và có chỗ nặng hơn.** Chọn chặng kế đã là dữ liệu: bảng `workflowFor`. Nhưng mã supervision vẫn giữ: chuỗi item, thảo luận, plan và cách nhận ra item đang ở đâu (`preparation` trong `pull_order.rs`); điều kiện đầu vào của planner (`PLANNER_INPUTS` trong `portfolio.rs`); lead phải chờ duyệt (`keeper_form`). Có ba lối đi không qua bảng: row có `Done when` tới thẳng planner, làn nhanh, và standing order. Cùng một row, bảng nói vào `discover` còn skill secretary nói vào planner. Hướng ở §6; sửa mã thuộc row `p-ccrjnfiha7` |
| 27 | Workflow là góc nhìn chính, các góc nhìn khác gắn vào nó | **Rõ**, là D1 nói rộng ra. Ghi ở §6 |
| 28 | Công cụ kiểm chất lượng một mảnh việc theo tiêu chí của nó | **Rõ (D8): một skill.** Hiện chỉ có kiểm riêng cho code (`review-item`) và cho plan (`validate-plan`); không có cách chung cho báo cáo, thảo luận, file workflow hay skill. Tiêu chí lấy từ task-spec; skill giữ cách phán; máy kiểm trước phần đếm được. Dùng lại bảng finding đã có (D-ADR0097 (review trả lời bằng bảng finding; chỉ P0, P1 còn mở mới chặn)) |
| 29 | Chồng lấp về điều phối | **Rõ (D6).** Ba hệ, không phải hai: triage chọn việc, orchestrator lo tài nguyên và môi trường, workflow là bước đi theo domain. Ghi ở §6 |
| 30 | Triage hiện ở đâu | **Đã có lõi, chưa có ranh giới riêng.** Thứ tự giá trị là `owner_lens` trong crate work-item (`query/value.rs`), tách sạch khỏi supervision; supervision gọi nó qua `pull_order.rs`, nơi trộn cả lọc theo ceiling lẫn suy ra chặng (`preparation`). Tiêu chí chung cho mọi domain, chưa có adapter theo domain. Tên `triage` chưa component nào dùng; skill `distill` dùng chữ này cho hàng chờ nguồn học |
| 31 | Quy trình đi vào mã Rust | **Đúng.** Từ 2026-12-01 có 11 commit sửa file workflow, bảng tuyến hoặc registry; 9 commit phải sửa kèm file `.rs`. Một nguyên nhân rõ: `packages/workflow/rust/tests/definition.rs` chép lại nội dung từng workflow đang giao, và `DEFAULT_GUIDE` trong `propose/mod.rs` ghi cứng `coding/deliver`. Từ 2026-11-01 tới 2026-12-23: dòng Rust 198 nghìn thành 712 nghìn, test Rust 2236 thành 6938; test Node 8194 còn 1410, tổng giảm khoảng 20%. Một phần là chuyển từ Node sang, chưa tách được bao nhiêu |
| 32 | Skill và doctrine quá to, có nên tách references | **Rõ (D11).** Ba file lớn nhất không có reference nào: `fgos-supervisor` 30 KB, `fgos-lead` 24 KB, `fgos-secretary` 20 KB. 10 trên 25 `SKILL.md` lớn hơn 10 KB. Supervisor được đánh thức theo từng loại sự kiện nhưng lần nào cũng nạp cả file. Các mảnh dùng chung trong `_shared` thêm 133 KB |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Căn cứ |
|---|---|---|
| D1 | Workflow là bản đồ gốc của mọi chặng việc coding: nhận gì, ai làm, task-spec và skill nào, để lại gì. Agent vẫn tự chọn thứ tự việc trong chặng. File khác sửa theo cách đang chạy (`DISCUSSION.md`), bỏ đường `CONTEXT.md`, rút thứ tự bước khỏi persona | owner nghiêng từ đầu, chọn A ở vòng 2, giữ nguyên ở vòng 3 sau khi nghe giải thích |
| D2 | Exploring và shaping là một việc, một tên `shape`, do shaper chạy | owner nêu ở vòng 3, xác nhận ở vòng 4 |
| D3 | Bug phải có nguyên nhân đã chứng minh trước khi bàn cách sửa hay viết plan, dù vào chuỗi từ chỗ nào | tuyến `investigate` có từ trước (owner chốt trong chat 2026-12-23), nêu lại ở vòng 3, xác nhận ở vòng 4 |
| D4 | Mốc phải qua của một loại việc là dữ liệu trong workflow. Engine chỉ kiểm mốc đã khai; không đưa luật của loại việc vào mã, cũng không lặp nó trong skill | owner nói ở chat đầu (mã không hardcode phán đoán) và nói lại ở vòng 4 |
| D5 | Hai loại doctrine, không gom: một doctrine cố định về hệ workflow (cú pháp, tiêu chuẩn chất lượng, vận hành bằng engine), và skill chuyên môn riêng của từng workflow, được file workflow nêu tên | owner nêu ở vòng 5, tách rõ ở vòng 6, duyệt ở vòng 9 |
| D6 | Ba hệ điều phối: triage chọn việc đáng làm nhất, orchestrator lo tài nguyên và môi trường, workflow là bước đi theo domain. Orchestrator không biết giá trị của việc hay thứ tự chặng | owner nêu ở vòng 7, sửa ở vòng 8, duyệt ở vòng 9 |
| D7 | Người mở shaper và tạo item đi cùng một chuỗi, khác chỗ vào; thảo luận mới nào cũng nêu row gốc | nêu ở vòng 3, owner đồng ý ở vòng 4, duyệt ở vòng 9 |
| D8 | Kiểm chất lượng một mảnh việc là một skill: phán theo task-spec của nó, kèm bằng chứng, người kiểm không phải người làm; máy chỉ kiểm phần đếm được | owner nêu ở vòng 7, duyệt ở vòng 9 |
| D9 | Quy trình không vào mã: thêm hay sửa workflow không cần sửa file Rust; test Rust chứng minh engine bằng workflow mẫu | owner nêu ở vòng 8, duyệt ở vòng 9; cùng hướng với D4 |
| D10 | Đổi tên stage `exploring` thành `shape` làm trong cùng đợt này, không ghi nợ | hệ quả của D2; owner quyết ở vòng 9 |
| D11 | Thu nhỏ skill và doctrine theo thứ tự: xoá phần trùng và phần sai chỗ, rồi mới tách phần chỉ cần trong một tình huống ra `references/`. Phần không được bỏ sót ở lại `SKILL.md` | tổng chữ phải giảm: duyệt ở vòng 6 và 9; owner thêm việc tách ở vòng 10 |
| D12 | Hai lần kiểm plan trả lời hai câu khác nhau. Cuối `plan`: máy kiểm hợp đồng plan, rồi review, thêm red-team khi plan rủi ro cao hoặc chạm nhiều phần. Đầu `deliver`: plan còn cần không và còn đúng với code mới nhất không, không xét lại thiết kế; lệch thì trả về `plan`. Plan làn nhanh được review một lần ở `deliver` | owner nêu ở vòng 12, đồng ý bảng đầy đủ ở vòng 13 |
| D13 | Lead là phiên điều phối, không thuộc domain nào: nhận việc, tra bảng tuyến để biết workflow, rồi đi theo workflow đó. `fgos-lead` không còn: phần điều phối chung vào doctrine về hệ workflow, phần riêng của việc giao code vào domain coding (bảng ở §6), quyền và giọng ở persona `lead` | owner nêu ở vòng 15, duyệt bảng chia ở vòng 16 |
| D14 | Skill của các workflow còn lại: `investigate` có skill riêng, ngắn; `review` và bước `review-item` của `deliver` dùng skill kiểm chất lượng (D8); `cleanup` khai rõ là không cần skill vì chỉ chạy lệnh | shaper đề xuất ở vòng 11; owner chọn `investigate` ở vòng 13, duyệt phần còn lại ở vòng 16 |

## 5. Q&A log

- **2026-12-23, trước vòng 1 (chat, do secretary ghi):** owner đồng ý sáu chỗ đặt luật, chỉnh một điểm: mã không
  hardcode phán đoán.
- **2026-12-23, vòng 1 (shaper đọc, chưa hỏi trực tiếp):** kiểm năm mâu thuẫn được báo, thấy thêm dòng 7. Đo: 33 thư mục
  case trên máy này, 32 đọc được tên workflow và cả 32 là `coding/deliver`; 147 trên 800 unit mới nhất nhắc id một case.
  Đầu bài mở phiên của chính shaper này không nêu tên workflow nào.
- **2026-12-23, vòng 2 (chat):** owner: "A có nha. giúp anh làm rõ vấn đề em nêu ra là gì". Ghi A vào kho câu hỏi; shaper
  giải thích lại vấn đề bằng ví dụ chặng thảo luận.
- **2026-12-23, vòng 2, đính chính:** câu A chưa vào kho câu hỏi. Cửa `questions answer` từ chối shaper (`answer-not-owner`
  khi có `--dir`, từ chối linked worktree khi không có), dù `can-i` trả `allow`. `q-q2bnou3t23` vẫn mở; đã báo supervisor.
- **2026-12-23, vòng 3 (chat):** owner bảo đọc hai luồng feature và bug, rồi: "ok fix tất cả những vấn đề em tìm được
  luôn"; nhờ kiểm exploring chính là shaping để chuẩn hoá; hỏi mở shaper khác gì máy tự tạo item và người yêu cầu tạo item.
- **2026-12-23, vòng 4 (chat):** owner: "đồng ý cả 3, tên shaper là phù hợp hơn. bug đương nhiên phải điều tra [...] quan
  trong là nó được quy định bởi workflow, không phải hardcode, có hardcode là do kiểm soát của workflow engine, không phải
  đưa fix luật vào code".
- **2026-12-23, vòng 5 (chat):** owner: cần một doctrine (skill) để agent hiểu cách dùng file workflow và dùng workflow
  engine để điều phối; đang muốn thu nhỏ, làm gọn, làm chắc harness vì thấy harness ôm quá nhiều quy trình.
- **2026-12-23, vòng 6 (chat):** owner: "A đồng ý", và nhấn mạnh có hai thứ: một doctrine cố định giúp agent hiểu hệ
  workflow (cú pháp, tiêu chuẩn, chất lượng) và cách dùng engine để vận hành; một loại khác là skill của chính workflow, là
  chuyên môn riêng của từng workflow, không gom chung được.
- **2026-12-23, vòng 7 (chat):** owner nêu bốn điểm: (1) keeper nắm quy trình là không ổn; (2) workflow nên là góc nhìn chính
  quản các góc nhìn khác; (3) chưa có công cụ kiểm chất lượng một mảnh việc theo tiêu chí, nên là skill hoặc doctrine vì máy
  không đủ thông minh, kèm bản phát biểu lại sáu chỗ đặt luật; (4) supervision và workflow chồng nhau về điều phối: cả hệ
  thống nhìn ở quy mô bảng việc theo outcome và impact, còn từng giai đoạn của một việc do workflow của domain chi phối.
- **2026-12-23, vòng 8 (chat):** owner: việc gì cũng build Rust lại, test tăng mạnh, cảm nhận quy trình đang đi vào mã; và sửa
  mô hình: keeper, supervisor, watcher là máy điều phối, không phải hệ chọn việc; chọn việc là một công cụ độc lập (triage),
  có thể có adapter theo domain, được orchestrator gọi; workflow là bước đi chi tiết theo chuyên môn domain.
- **2026-12-23, vòng 9 (chat):** owner duyệt mô hình ba hệ và thiết kế: "đúng và chịu khó đưa việc đổi tên trong lần làm này
  luôn đi, không sao đâu". Tiêu chí 8 đổi từ `debt-ok` thành `core`.
- **2026-12-23, vòng 10 (chat):** owner thêm một việc: kích thước skill và doctrine hiện quá to, có nên tách thành references.
  Shaper đo và trả lời: nên, nhưng cắt trước rồi mới tách.
- **2026-12-23, vòng 11 (chat):** owner hỏi vì sao không bàn §3 dòng 18 và 25 ngay tại đây, rồi bảo tạm ngăn discussion để
  planner khoan mở. Trạng thái đã chuyển từ `settled` sang `paused`, chưa planner nào nhận. Shaper đo và ghi đề xuất vào hai dòng.
- **2026-12-23, vòng 12 (chat):** owner hỏi kiểm plan cụ thể làm gì, và nêu: "nếu plan xong thì nên có bước plan-contract
  check, review/ redteam tùy quy mô, ở bước deliver thì nên kiểm tra xem plan còn relevent và đúng với code base mới nhất
  không". Owner chưa hiểu chữ "mượn skill" ở dòng 25; shaper giải thích lại bằng ví dụ.
- **2026-12-23, vòng 13 (chat):** owner: "1 đồng ý; 2A, nhưng chổ này mới nói investigate cái bảng kia thì sao". Ghi D12 và lựa
  chọn cho `investigate`; shaper trả lời ba dòng còn lại của bảng và hỏi riêng phần phải sửa tiêu chí nghiệm thu.
- **2026-12-23, vòng 14 (chat):** owner: "chưa hiểu sao delivery lại có fgos-lead?". Shaper thấy đề xuất chỉ ghi thêm tên
  `fgos-lead` là chưa đúng với D5 (skill gắn với việc, không gắn với vai) và sửa đề xuất ở §3 dòng 25.
- **2026-12-23, vòng 15 (chat):** owner: "lead là 1 phiên điều phối việc và domain-agnostic khi vào việc nó mới deteect workflow và
  route qua đó". Thay cách hiểu của shaper ở vòng 14 (lead là người làm việc `deliver`).
- **2026-12-23, vòng 16 (chat):** owner hỏi phần coding trong `fgos-lead` sẽ vào đâu; shaper trình bảng chia; owner: "A". Duyệt cả
  ba: lead và `deliver` (D13), `cleanup` không cần skill cùng tiêu chí 10 sửa lại (D14), và tiêu chí 17 (D12). Owner chưa bảo mở
  lại cho planner.

## 6. Thiết kế đã chốt {#design}

**Kết quả mong muốn.** Mỗi câu về cách làm việc có một chỗ. Muốn biết một chặng việc coding nhận gì, ai làm, dùng gì, để lại
gì thì đọc workflow, và workflow nói đúng cách hệ đang chạy. Feature và bug đi trọn chuỗi, không bỏ mốc nào đã khai.

**Chỗ đặt luật** (lời owner, vòng 7). Hỏi từ trên xuống, đúng câu nào thì dừng:

| Câu này nói về | Chỗ |
|---|---|
| ranh giới không được phép sai: quyền, việc không đảo ngược, tính đúng tất định và an toàn dữ liệu | mã |
| điều đúng cho nhiều việc | luật chung |
| luồng việc, thứ tự, bước, vòng lặp | workflow |
| ràng buộc kết quả và tiêu chuẩn của một việc | task-spec |
| cách làm, kinh nghiệm, tri thức, độ uyển chuyển | skill |
| giọng và thái độ | persona |

Câu ở sai chỗ thì xoá và thay bằng con trỏ. Không có thứ hạng chung giữa các file. Workflow là góc nhìn chính: từ file workflow
đi tới được task-spec, skill và persona của chặng; không chỗ nào khác kể lại chuỗi đó.

**Ba hệ điều phối.**

| | Triage | Orchestrator | Workflow |
|---|---|---|---|
| Trả lời | việc nào đáng làm nhất kế tiếp | có đủ chỗ và điều kiện để việc chạy nhanh, nhịp nhàng, an toàn không | việc này đi từng bước thế nào |
| Là gì | một công cụ độc lập, được gọi thì trả lời | keeper, watcher, supervisor | file và engine, theo chuyên môn của domain |
| Giữ | cách tính outcome và impact; adapter theo domain nếu cần | sức chứa, claim, mở và dừng phiên, phát hiện kẹt, dọn dẹp | chặng, mốc, điểm rẽ, ai làm, thế nào là xong |
| Không giữ | chặng, sức chứa | giá trị của việc, chặng nào sau chặng nào | thứ tự giữa các việc, sức chứa |

```mermaid
sequenceDiagram
  participant O as Orchestrator
  participant T as Triage
  participant W as Workflow
  O->>T: việc nào đáng làm nhất?
  T-->>O: item X, kèm lý do
  O->>W: item X kế tiếp cần gì?
  W-->>O: chặng này, vai này, vào mốc này
  O->>O: còn chỗ? claim, mở phiên
  Note over W: phiên chạy chặng theo workflow
  W-->>O: xong, kẹt, hay chờ owner
```

Orchestrator chỉ biết hai câu hỏi và các câu trả lời, không biết tên chặng hay loại việc. Mọi lối vào, kể cả row rõ sẵn, làn
nhanh và standing order, đi qua hai câu hỏi đó. Secretary nói chuyện với owner và ghi ý owner thành dữ liệu cho triage. Lead
hay head cầm một việc đứng ở phía workflow. Thảo luận này chốt ranh giới và sửa phần chữ; tách mã là row `p-ccrjnfiha7`.

**Quy trình không vào mã.** Thêm hay sửa một workflow là sửa dữ liệu, không kéo theo file Rust nào. Test Rust chứng minh engine
bằng workflow mẫu, không chép lại nội dung workflow đang giao. Workflow đang giao được engine kiểm khi nạp, và được skill kiểm
chất lượng đọc khi thay đổi.

**Kích thước skill và doctrine.** Tách không làm tổng chữ nhỏ đi, chỉ làm phần nạp mỗi lần nhỏ đi, nên làm theo thứ tự:

1. Xoá câu trùng và câu sai chỗ theo bảng chỗ đặt luật.
2. Phần còn lại hỏi: lần chạy nào cũng cần không? Cần thì ở `SKILL.md`. Chỉ cần trong một tình huống thì ra `references/`, và
   `SKILL.md` có một dòng nói **khi nào** phải mở nó.
3. Điều cấm và ranh giới luôn ở `SKILL.md`, vì agent có thể không mở reference.

Mốc hướng dẫn: `SKILL.md` khoảng 10 KB; vượt thì nêu lý do. Skill kiểm chất lượng xét mốc này, không thêm luật vào mã.
Doctrine về hệ workflow theo cùng cách: phần vận hành ở `SKILL.md`, phần cú pháp đầy đủ và cách viết file ở `references/`.

**Kiểm chất lượng một mảnh việc.** Một skill nhận hai thứ: sản phẩm và task-spec của nó. Nó cho máy kiểm phần đếm được, rồi phán
từng tiêu chí kèm bằng chứng, và trả bảng finding theo mẫu đã có. Người kiểm không phải người làm. `review-item` và
`validate-plan` giữ tiêu chí riêng, dùng chung cách phán này. Bảng chỗ đặt luật ở trên là tiêu chí khi sản phẩm là một file
workflow, task-spec, skill hay persona.

**Hai lần kiểm plan** (D12).

| Lúc | Câu hỏi | Ai kiểm |
|---|---|---|
| cuối `plan` | đúng mẫu không | máy, `fgos coding plan check` (đã có) |
| cuối `plan` | làm được và đủ tốt không | một reviewer; thêm red-team khi rủi ro cao hoặc chạm nhiều phần |
| đầu `deliver` | còn cần không, còn đúng với code mới nhất không | một lượt đọc ngắn; lệch thì trả về `plan` |

`judge-ambiguity` ở `deliver` nhập vào câu "còn cần không". Plan làn nhanh không qua chặng `plan`, nên review một lần ở `deliver`.

**Hai loại doctrine, không gom.**

| | Doctrine về hệ workflow | Skill chuyên môn của một workflow |
|---|---|---|
| Số lượng | một, cố định, dùng cho mọi domain | mỗi workflow một, thuộc domain của nó |
| Trả lời | file này đọc thế nào, viết sao cho đạt, vận hành bằng engine ra sao | làm việc này sao cho giỏi |
| Nội dung | cú pháp; tiêu chuẩn chất lượng; chọn việc kế, giao việc, kiểm bằng chứng, xử lý từ chối, đóng | phán đoán nghề, mẹo, dấu hiệu sai, khi nào rẽ nhánh nào |
| Đổi khi | hệ workflow hoặc engine đổi | hiểu biết về việc đó đổi |
| Ai nạp | mọi phiên điều phối; phần viết file chỉ nạp khi viết workflow | phiên hoặc worker đang chạy workflow đó |

Phép thử cho một câu: đổi sang workflow khác thì câu này còn đúng không? Còn đúng thì thuộc doctrine cố định; không còn
đúng thì thuộc skill của workflow. Doctrine cố định không nhắc tên workflow nào như một luật; skill chuyên môn không kể lại
cú pháp hay lệnh của engine. File workflow là chỗ nối: nó nêu skill chuyên môn của mình bằng khoá `skill` đã có.

**Lead và phần đang nằm trong `fgos-lead`** (D13). Lead đọc theo thứ tự: doctrine về hệ workflow, bảng tuyến, file workflow, rồi
luật domain và skill mà workflow chỉ tới. Với domain khác, chỉ phần sau bảng tuyến thay đổi.

| Phần | Chỗ mới |
|---|---|
| nhận ra workflow, mở case, giao việc, kiểm bằng chứng, từ chối chung (như `lock-busy`, chạy ngoài case), đóng | doctrine về hệ workflow |
| worktree cho phase, lúc gộp, lúc land, giao review diff, xử lý xung đột land (ở `references/`) | skill chuyên môn của `coding/deliver`, trong domain coding |
| thứ tự và mốc: làm phase, gộp, kiểm bản gộp, land, đóng | `deliver.yaml` |
| kiểm trước khi land, cập nhật nhánh theo target, cổng đóng | `domains/coding/AGENTS.md` (phần lớn đã có); skill trỏ về |
| review phải nộp gì, thế nào là đạt | task-spec `review-item` (đã có) |
| quyền hạn, giọng | persona `lead` |

`deliver.yaml` nêu skill giao plan cho lead và giữ `fgos-coding-implement` cho worker. `fgos workflow propose` tra bảng tuyến thay cho
`DEFAULT_GUIDE` ghi cứng `coding/deliver` (D9).

**Chuỗi chung và ba chỗ vào.**

```mermaid
flowchart LR
  M[máy tạo item] --> I[item:init]
  H[người yêu cầu tạo item] --> I
  S[người mở shaper] --> O[thảo luận mở, có row]
  I -->|loại khác| D[discover]
  I -->|bug| V[investigate]
  D -->|rõ| T[thảo luận đã chốt]
  D -->|chưa rõ| O
  V -->|một cách sửa rõ| T
  V -->|phải đánh đổi| O
  O --> P[shape]
  P --> T
  T --> L[plan] --> E[deliver] --> R[retro, cleanup]
```

**Loại việc là dữ liệu.** `shape.yaml` thêm mốc `cause-proven` và activity `investigate-cause` (dùng lại task-spec có sẵn).
Điểm rẽ đầu có `variants` cho `bug` chỉ tới activity đó; thảo luận đến từ `investigate` đã mang báo cáo nên mốc coi như đạt.
Engine hiện mới kiểm cú pháp `variants` (`definition/guide.rs`), chưa dùng khi tính việc kế tiếp (`projection.rs`,
`runtime.rs`): phải nối nốt, bằng một phép tra theo loại việc bất kỳ. Không mã sản phẩm nào nhắc chữ "bug"; bảng
`workflowFor` trong `registry.yaml` đã chạy theo đúng cách này ở chỗ chọn chặng. Chặng `plan` không cần biết loại việc: khi thảo luận mang báo cáo nguyên nhân thì bước tái
hiện trong đó thành một tiêu chí nghiệm thu, đỏ trước và xanh sau.

**Một tên `shape`.** Giữ `fgos-shaping` và lớp phủ `fgos-coding-shaping`. Chuyển sang đó: ba phép lọc câu hỏi (có đổi kết quả
không, có bằng chứng không, trả lời được không), cách vá khi plan thiếu quyết định, cập nhật value facts. Xoá
`fgos-coding-exploring`, `lock-decisions` và cổng `contextApprove`: thảo luận được owner chốt chính là sự chấp nhận đó.

**Giới hạn đã biết.** Engine chỉ kiểm mốc bên trong một case. `shape` và `plan` do phiên chạy, không có case, nên mốc của chúng
là điều phiên đọc và làm theo. Đầu bài mở phiên nêu tên workflow để phiên đọc đúng bản đồ. Bắt engine chặn cả các chặng này
là một cơ chế mới, nằm ngoài thảo luận này. Đo và gọn quy trình trong mã: row `p-ccrjnfiha7`.

**Ngoài phạm vi.** `AGENTS.md`; đổi giá trị khoá `kind: guide`; làm lại phần plan 261222-1720 đang làm; bắt agent chạy theo thứ
tự cứng; domain khác ngoài coding, trừ phần skill lõi dùng chung.

**Tiêu chí nghiệm thu (owner duyệt dấu ngày 2026-12-23; tiêu chí 10 sửa và 17 thêm ở vòng 16, cùng ngày).**

1. [core] Mọi skill, task-spec, đầu vào và đầu ra khai trong tám workflow coding khớp với thứ phiên thật dùng; không workflow, task-spec hay skill coding nào còn dặn viết `CONTEXT.md`.
2. [core] `shape` là tên duy nhất: không còn skill `fgos-coding-exploring`, task-spec `lock-decisions` hay cổng `contextApprove`.
3. [core] Engine trả việc kế tiếp theo `variants` của loại việc; một bug vào thẳng `shape` được chỉ tới `investigate-cause` trước; mã sản phẩm không có nhánh riêng cho `bug`.
4. [core] Plan viết từ thảo luận có báo cáo nguyên nhân mang bước tái hiện làm tiêu chí nghiệm thu.
5. [core] Các mâu thuẫn ở §3 dòng 5 đến 10 đã hết.
6. [core] `investigate` được tự mở như `discover`, và để lại thảo luận đúng như workflow khai.
7. [core] Thảo luận mới nào cũng nêu row gốc.
8. [core] Stage `exploring` đổi tên thành `shape`, dữ liệu cũ vẫn đọc được.
9. [core] Có đúng một doctrine về hệ workflow, đủ ba phần: cú pháp, tiêu chuẩn chất lượng, vận hành bằng engine; các skill khác trỏ về, không kể lại.
10. [core] Mỗi workflow coding nêu skill chuyên môn của nó trong file, trừ workflow chỉ chạy lệnh thì ghi rõ là không cần skill; skill đó không kể lại cú pháp hay lệnh của engine.
11. [core] Tổng dung lượng skill lõi và skill coding giảm so với điểm tách nhánh.
12. [core] Spec của supervision, work-item và workflow nêu cùng một ranh giới ba hệ; không skill nào của orchestrator kể lại chuỗi chặng hay cách tính giá trị.
13. [core] Có một skill kiểm chất lượng theo task-spec, đã chạy thử trên ít nhất ba loại sản phẩm: một plan, một thảo luận và một file workflow.
14. [core] Sửa nội dung một workflow coding hoặc bảng tuyến không cần sửa file `.rs` nào: thử bằng một thay đổi thật, bộ test vẫn xanh.
15. [core] Mọi `SKILL.md` lõi và coding khoảng 10 KB trở xuống, hoặc có lý do ghi trong plan; mỗi reference có một dòng ở `SKILL.md` nói khi nào mở.
16. [core][live-proof: supervisor] Một bug thật đi từ `item:init` tới `plan:done` qua `investigate`.
17. [core] Plan thường chỉ được `ready` khi đã qua kiểm mẫu và review. Đầu `deliver`, plan không còn cần hoặc đã lệch với code thì bị trả về `plan`. Plan làn nhanh được review một lần ở `deliver`.

## 7. Danh mục hạng mục / task {#tasks}

### Luật đặt chỗ {#task-placement-rule}
Mở rộng phép thử ba ngả trong `docs/knowledge/how-to-write-a-task-spec/write-a-task-spec.md` thành sáu câu hỏi. D1, D4. Làm trước.

### Doctrine cố định về hệ workflow {#task-workflow-doctrine}
Nâng `coordination-driver.md` thành một skill; thêm phần cú pháp và tiêu chuẩn chất lượng; cắt phần trùng ở `fgos-cook`,
`fgos-run`, `fgos-lead`, `fgos-routing`. Tên skill do planner chọn. Làm ngay sau luật đặt chỗ.

### Skill chuyên môn của từng workflow {#task-workflow-expertise}
Tách `fgos-lead` theo bảng ở §6 rồi xoá nó và sửa mọi nơi gọi trong cùng đợt; viết skill ngắn cho `investigate` (tái hiện lỗi, lần
tới gốc, phân biệt nguyên nhân với triệu chứng); đổi skill của `review`; khai `cleanup` không cần skill; tách phần vận hành khỏi các
skill stage. D5, D13, D14. Tên skill do planner chọn. Kiểm nháp: `git grep -n 'fgos-lead' -- core domains packages apps` không còn kết quả sống. Council và marketing: ngoài phạm vi, ghi row nếu cần.

### Skill kiểm chất lượng {#task-quality-check}
Một skill, đầu vào là sản phẩm và task-spec; rút cách phán chung từ `fgos-coding-validating` và `review-item`, không viết bản thứ
hai. Kiểm luôn sản phẩm của chính plan này.

### Ranh giới ba hệ {#task-three-systems}
Sửa ba spec và phần chữ của `fgos-supervisor`, `fgos-secretary`, `fgos-routing`. Tách mã triage, bỏ quy trình khỏi keeper và
adapter theo domain: ghi phát hiện ở §3 dòng 26, 30 cho row `p-ccrjnfiha7`, không sửa ở đây.

### Test engine không chép workflow {#task-engine-tests}
Trong `packages/workflow/rust/tests/definition.rs`: giữ test chứng minh engine, chuyển sang workflow mẫu; bỏ phần chép nội dung
workflow đang giao, nêu rõ test nào giữ hành vi đó theo luật một bằng chứng cho một hành vi.

### Thu nhỏ skill và doctrine {#task-shrink-skills}
Bắt đầu từ `fgos-supervisor` (tách theo loại sự kiện), skill giao plan tách từ `fgos-lead` (mục "Per wave" 11 KB, "Land refusals" 4 KB) và
`fgos-secretary`; rồi `_shared/plan-contract.md`, `owner-communication.md`, `executor-dispatch-fallback.md`. Làm sau các việc xoá
và chuyển chỗ, để không tách phần sắp bị xoá. D11.

### Gộp exploring vào shape {#task-one-shape}
Chuyển ba phần tốt, xoá skill, task-spec, cổng và đường `CONTEXT.md`; sửa mọi nơi gọi trong cùng đợt. D1, D2. Liên quan row
`p-j25efa44vd` (đổi tên `validateApprove`): cùng cửa, nên làm chung hoặc nối tiếp.
Kiểm nháp: `git grep -nE 'fgos-coding-exploring|lock-decisions|contextApprove' -- core domains packages apps` không còn kết quả sống.

### Mốc của bug trong workflow {#task-bug-milestones}
Engine đọc `variants` khi tính việc kế tiếp; khai `variants` trong `shape.yaml`; tái hiện lỗi đi vào `shape-plan.md` và `implement-item.md`; `investigate` tự mở và để lại thảo luận.
D3, D4. Chờ plan 261222-1720 xong, vì cùng chạm `records.rs` và cách mở case.
Kiểm nháp: `cargo test -p fgos-workflow`.

### Dọn mâu thuẫn còn lại {#task-contradictions}
`on_wake` của lead, câu cấm người đọc thứ hai trong `fgos-coding-validating`, `land --test` trong `fix-verify-red.md`; đầu bài mở
phiên nêu tên workflow. Tách hai lần kiểm plan trong `plan.yaml`, `deliver.yaml`, `fgos-coding-planning` và `validate-plan.md`. D1, D12.

### Thảo luận nào cũng có row {#task-row-for-every-discussion}
Bước tạo thảo luận của `fgos-shaping` và `fgos-secretary` mở hoặc nêu row trước. Không sửa 46 thảo luận cũ.

### Đổi tên stage {#task-rename-stage}
`exploring` thành `shape` trong từ vựng work-item và cửa câu hỏi. Bắt buộc trong đợt này. Đo dữ liệu
cũ trước; đổi cùng lúc với phần gộp exploring vào shape nếu đo cho thấy được. D2, D10.
