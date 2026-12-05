# Component authority thành cổng kiến trúc chủ động, sớm trong đợt ổn định

discussion: open

Nguồn: backlog `p-dcht2cwhlm` (P1); lệnh chủ dự án 2026-12-05 18:50 trong `plans/standing-orders.md`. Thiết kế đã settle làm nền: `ds-at6x3xj2ng` (component authority), `ds-zfqskcns7j` (phạm vi, layering, bước A/B: CAS-D23, CAS-D24), `ds-p4ne2byuez` (declare --update). Domain: coding (`domains/coding/AGENTS.md`). Chủ của chủ đề: hàng `component-authority` của mô hình (`packages/component-authority/model/components.yaml:1`).

## 1. Trạng thái hiện tại

2026-12-05 round 2 (head:shaper-component-authority-active-gate, sau rotation). Q1 `q-ibpo55wijp` vẫn treo. Round 2 đối chiếu §7 với các plan ổn định mới trên main: `p-5bqyx2ukp7` (render qua cửa) đã thuộc plan `261205-0611` phase 9 (đang chạy, q-vzneisaq66 A: mỗi land model tự render qua `land.regenerate`), nên rút khỏi §7. `p-glsrogszi7`, `p-yd2a2j6ruy`, `p-kconyfduxm` không thuộc plan nào. Chưa chốt D-ID nào.

Điểm mấu chốt tìm được: luật layering hiện chỉ chặn khi số vi phạm về 0 (spec §4 mục 4; đáp án q-rvwbfgqkyh A). `hexagon` còn 225 + 478 vi phạm, `orchestration-ring` 4, `domain-scope` 1, nên theo luật hiện tại các luật này **không bao giờ chặn** cho tới khi mọi hàng tách code xong. Đó là lý do component authority đang là sổ ghi, không phải cổng. Đề xuất: chặn **cạnh vi phạm mới do diff sinh ra** ở cửa land, báo cáo cạnh cũ, và chấm điểm theo thời gian bằng số đếm (§6).

Đang mở:
- Q1 `q-ibpo55wijp` (đã hỏi chủ dự án 2026-12-05, xem §3 hàng 8; mặc định nếu chưa trả lời tới 2026-12-06 12:00: lấy phương án A của Q1 (chặn vi phạm mới) làm tạm, settle phần còn lại, giao planner với Q1 là điểm mở duy nhất, chỉ chặn phase chặn-land): chặn vi phạm mới theo diff thay cho "chỉ báo tới khi về 0". Đổi một đáp án cũ của chủ dự án nên phải hỏi.
- Thứ tự các hàng backlog (§7), nháp; chốt sau khi Q1 có đáp án.

Không chặn bởi Q1: §3 hàng 9-12 (shaper tự quyết trong khung lệnh, ghi ở đây để chủ dự án đọc).

## 2. Mục tiêu & đề bài

Chủ dự án ra lệnh: component authority là phép kiểm và đánh giá chất lượng kiến trúc nền của hệ thống; trong kế hoạch ổn định nó phải có mặt sớm và chủ động gác cổng, giúp đánh giá và thiết kế một cấu trúc tốt dần lên theo thời gian, không phải một việc refactor nháp để làm sau. Hôm nay nó chủ yếu là mô hình cấu trúc (ai sở hữu gì, bốn layering) với các phép kiểm rải rác: `test/architecture.test.mjs` trong `npm test`, kiểm hình dạng mục "authority map" của plan (`scripts/plan-contract-check.mjs:417-452`), và `render --check` làm release check đỏ khi bản render cũ. Discussion này phải chốt: cổng kiểm gì; chạy lúc nào (duyệt plan, land, release check); chặn gì và chỉ báo gì; chất lượng được chấm thế nào qua thời gian và chỉ hướng cấu trúc tốt hơn ra sao; thứ tự các hàng backlog đang mở; và một plan đặt sớm trong hàng ổn định. Xong khi cổng chạy thật và đã từ chối hoặc gắn cờ ít nhất một vi phạm thật (doneWhen của `p-dcht2cwhlm`). Theo ranh giới sứ mệnh (D-ADR0035), cổng phục vụ project khác, không chỉ repo fgOS.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Bằng chứng / ghi chú |
|---|---|---|---|
| 1 | Phép kiểm cấu trúc đang ở đâu | rõ | `test/architecture.test.mjs` (Node, trong `npm test`): coverage mỗi file một chủ, door check, contract một provider, luật layering. Spec §4 mục 4. |
| 2 | Luật nào chặn, luật nào chỉ báo | rõ | `stack` order-downward: 0 vi phạm, chặn. `hexagon` order-downward 225, port-wiring 478, `orchestration-ring` 4 (`src/runner/operation-choice.mjs`), `domain-scope` 1 (`src/workflow/propose-classify.mjs`): chỉ báo theo q-rvwbfgqkyh A; guard tay cũ vẫn chặn. Nguồn: `plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md`. 34 file bị "giữ" giá trị hexagon sai để không vỡ guard cũ. |
| 3 | Luật "chặn khi về 0" khiến cổng không bao giờ bật | rõ | Spec §4 mục 4: "The rule blocks only once its count is zero". Với 700+ vi phạm hexagon, việc về 0 phụ thuộc mọi hàng tách code (`p-3kjg52xfaa`, `p-4vrkzdsrop`, `p-fzuhplcgan`, `p-eoxnl7prii`, `p-5tpnkvzorq`, P2-P3). Trong lúc đó code mới có thể thêm vi phạm mà không ai chặn. |
| 4 | Duyệt plan kiểm gì | rõ | `plan-contract-check.mjs` chỉ kiểm mục authority map có tên hàng thật hoặc dòng `declare:`, và overlap có survivor. Không kiểm file mới sẽ xếp ở đâu trên các layering. |
| 5 | Release check | rõ, đã có chủ | Bản render cũ làm release check đỏ; `authority render` không gọi được qua socket của supervisor nên lead:SUPERVISOR render tay (`p-5bqyx2ukp7`, P1; thấy 2026-12-04 19:58, 21:33). Round 2: plan `261205-0611` phase 9 sửa (land model chạy render qua `land.regenerate`); plan của discussion này không làm lại, chỉ dựa vào kết quả đó. |
| 6 | Project khác | rõ | `MODEL_DIR` cứng ở `packages/component-authority/rust/src/model.rs:15` nên ở mọi project khác authority luôn `inactive` (`p-glsrogszi7`); `portfolio.rs` có lối tìm model riêng (`p-yd2a2j6ruy`). Cổng hôm nay không phục vụ mission #1. |
| 7 | Bước B đã có hình dạng chốt | rõ | CAS-D24 (`ds-zfqskcns7j`): `fgos authority check` bằng Rust, cửa land chạy trên file của diff, quét toàn bộ chạy tay hoặc CI, xoá test kiến trúc trùng cùng đợt, file không có reader báo `unchecked` kèm số đếm. Hàng `p-kconyfduxm` (P2, "sau khi A ổn định"). Hình dạng này chính là cổng land; không cần bàn lại. |
| 8 | **Q1: chặn vi phạm mới theo diff** | mở, đã hỏi `q-ibpo55wijp` | Đề xuất: ở land, một cạnh vi phạm luật layering mà diff **thêm vào** (không có ở base) thì chặn, với mọi luật kể cả luật còn vi phạm cũ; cạnh cũ chỉ báo. Không cần baseline lưu trữ (so base với head của diff), nên giữ đúng settled fact 11 "không có danh sách vi phạm, không baseline". Lối thoát duy nhất: một dòng `exceptions` có lý do trong mô hình, land cùng diff, hiện trong điểm số. Đổi đáp án q-rvwbfgqkyh A ("luật còn vi phạm thì chỉ báo"), nên hỏi chủ dự án. |
| 9 | Cổng land xây trên Node hay Rust | shaper quyết: Rust (bước B) | CAS-D24 đã chốt bước B Rust ở cửa land; nguyên tắc 4 (Rust trước) và cấm twin (spec §7 quyết định 2). Làm một lớp Node rồi port lại là việc vứt đi. Bước B kéo từ "sau" lên đầu đợt ổn định. Đảo lại nếu: bước B ước tính vượt khung đợt ổn định, khi đó hỏi chủ dự án. |
| 10 | Cổng duyệt plan làm gì thêm | shaper quyết, tạm | Plan thêm file hoặc component phải ghi, ở authority map, giá trị bốn layering của chỗ đặt code mới; checker gọi `fgos authority check --plan` (cùng luật, chạy trên cạnh dự kiến khai trong plan) và trả lại vi phạm trước khi có code. Đây là phần "giúp thiết kế cấu trúc tốt hơn": chỉ hướng lúc plan, chặn lúc land. Tạm: cần planner xác nhận plan có đủ dữ liệu cạnh dự kiến; nếu không, ở duyệt plan chỉ kiểm giá trị layering có hợp lệ và không mâu thuẫn ring/stack (như `declare` đã kiểm). |
| 11 | Chấm điểm theo thời gian | shaper quyết, tạm | Điểm = số vi phạm theo từng layering và luật, số dòng `exceptions`, số file `unchecked`, số file bị "giữ". Mỗi lần quét toàn bộ (release check) ghi một sự kiện đo vào event store (log, L1), không ghi file vào main (luật writes-to-main). `architecture-map.md` render xu hướng từ sự kiện; release check báo nếu một số đếm tăng giữa hai release. Mỗi lần chạy in top component tệ nhất kèm hàng backlog sửa nó, để secretary xếp các hàng tách code theo điểm. |
| 12 | Phạm vi project khác | shaper quyết, tạm | Trong phạm vi plan: `p-glsrogszi7` + `p-yd2a2j6ruy` (đọc model dir từ cấu hình project, một cửa). Không có thì cổng chỉ phục vụ chính fgOS, trái D-ADR0035. |
| 13 | `locate` yếu với câu hỏi về chính nó | ghi nhận | `fgos authority locate "check and rate the foundation architecture ..."` (2026-12-05 11:47) không trả hàng `component-authority` trong top; khớp toàn door điểm 2. Thêm alias/meaning ("architecture gate", "layering check") khi declare --update ở plan. |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| | (chưa có; điểm nào giữ ổn qua hơn một round mới mint) | | |

## 5. Q&A log

- 2026-12-05 round 2: sau rotation. Q1 vẫn treo. Đối chiếu §7 với plan trên main: rút `p-5bqyx2ukp7` (plan `261205-0611` phase 9 làm); `261205-1709` (cài lên project khác) không chứa `p-glsrogszi7`/`p-yd2a2j6ruy`, nên hai hàng ở lại Đợt 1. Plan của discussion này dựa vào `land.regenerate` của plan `261205-0611` làm điểm gắn có sẵn của land door, không mở cửa mới.
- 2026-12-05 11:50 round 1: mở discussion từ `p-dcht2cwhlm`. Dò mô hình, spec, ba discussion nền, 14 hàng backlog. Đề xuất hình dạng §6. Hỏi chủ dự án Q1 qua question store: `q-ibpo55wijp`.

## 6. Thiết kế đã chốt {#design}

**Nháp, chưa chốt.** Cổng là một lệnh `fgos authority check` (Rust, bước B của CAS-D24) chạy ở ba chỗ, cùng luật, khác phạm vi:

| Chỗ chạy | Phạm vi | Chặn | Chỉ báo |
|---|---|---|---|
| Duyệt plan (`plan-contract-check`) | Chỗ đặt code mới mà plan khai | Giá trị layering sai hoặc mâu thuẫn; cạnh dự kiến vi phạm (nếu plan khai được) | Component sẽ xấu đi |
| Land (land door, theo diff) | File của diff, so base với head | Cạnh vi phạm mới (Q1); file không có chủ; contract không provider; door bị vượt | Vi phạm cũ còn lại trên file chạm tới |
| Release check (quét toàn bộ) | Toàn repo | Render cũ (đã tự render ở land model, plan `261205-0611`) | Điểm số, xu hướng, top component tệ, ghi sự kiện đo |

```mermaid
flowchart LR
  P[Plan ready] -->|check --plan| G1{giá trị layering hợp lệ?}
  G1 -->|không| R1[trả về planner]
  D[Diff land] -->|check --diff| G2{cạnh vi phạm mới?}
  G2 -->|có, không exception| R2[land từ chối]
  G2 -->|không| L[land]
  REL[Release check] -->|check --all| S[sự kiện đo: số đếm theo layering]
  S --> M[architecture-map: xu hướng + top tệ]
  M --> B[secretary xếp hàng tách code]
```

Không thay đổi: bốn chủ (CAS-D25), luật kiểu cố định trong code (settled fact 9), không baseline (settled fact 11), component authority không cấp quyền runtime.

## 7. Danh mục hạng mục / task {#tasks}

Nháp thứ tự, chốt sau Q1. Nhóm theo cái cổng cần để chạy được.

### Đợt 1: cổng chạy được {#task-gate-runs}
- `p-kconyfduxm` bước B: `fgos authority check` Rust, `--diff` ở land, `--all` ở release; xoá test kiến trúc trùng cùng đợt.
- `p-glsrogszi7` + `p-yd2a2j6ruy` model dir từ cấu hình project, một cửa.
- Verify nháp: `cargo test --workspace` + `npm test`; một diff thử thêm cạnh hexagon ngược chiều bị land từ chối.

### Đợt 2: cổng kiểm đúng sự thật {#task-gate-truthful}
- `p-umgnowaomw` status khớp code; `p-jue66ckosx` door và contract ledger khớp cạnh code; `p-f5cdjbk5lq` quét `plugins/`.
- `p-43k6sgxn66` declare nhận D-ID đã settle; `p-5t2dc4k7va` thêm trường model trong một bước.

### Đợt 3: điểm số đi xuống {#task-score-down}
- Các hàng tách code `p-3kjg52xfaa`, `p-4vrkzdsrop`, `p-fzuhplcgan`, `p-eoxnl7prii`, `p-5tpnkvzorq`, xếp theo điểm của cổng; mỗi hàng xong thì guard tay cũ của nó bị xoá và file "giữ" về giá trị thật.
