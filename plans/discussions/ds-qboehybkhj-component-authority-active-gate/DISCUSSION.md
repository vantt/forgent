---
id: ds-qboehybkhj
title: "Component authority as an active architecture gate early in the stability work"
status: settled
source:
  - p-dcht2cwhlm
created: 2026-12-05
---

# Component authority thành cổng kiến trúc chủ động, sớm trong đợt ổn định

discussion: settled

Nguồn: backlog `p-dcht2cwhlm` (P1); lệnh chủ dự án 2026-12-05 18:50 trong `plans/standing-orders.md`. Thiết kế đã settle làm nền: `ds-at6x3xj2ng` (component authority), `ds-zfqskcns7j` (phạm vi, layering, bước A/B: CAS-D23, CAS-D24), `ds-p4ne2byuez` (declare --update). Domain: coding (`domains/coding/AGENTS.md`). Chủ của chủ đề: hàng `component-authority` của mô hình (`packages/component-authority/model/components.yaml:1`).

## Hand-off to the planner

- **Outcome:** component authority là cổng kiến trúc có hiệu lực từ đầu đợt ổn định. Một lệnh Rust `fgos authority check` (bước B của CAS-D24, kéo lên sớm) chạy ở ba chỗ với cùng luật: (1) duyệt plan kiểm chỗ đặt code mới; (2) cửa land chặn mọi cạnh vi phạm layering mà diff thêm vào, kể cả với luật còn nợ cũ, còn nợ cũ chỉ báo (D1); (3) release check quét toàn bộ, ghi một sự kiện đo vào event store và báo số đếm nào tăng. Cổng chạy được trên project khác, không chỉ repo fgOS.
- **Constraints:** Rust, một lệnh, không twin Node (D2; spec §7 quyết định 2). Không baseline, không danh sách vi phạm lưu sẵn: so base với head của diff (settled fact 11). Bốn chủ và các loại luật giữ nguyên (CAS-D25, settled fact 9). Test kiến trúc Node trùng luật bị xoá trong cùng thay đổi (CAS-D24, L10). Phase chạm cửa land đợi các phase land door của plan `261205-0611` land trước (cùng file land door của `supervision`); vị trí trong thứ tự ổn định: ngay sau plan `261205-0611`, như câu hỏi seed số 4 đề nghị; cổng gắn vào chỗ cửa land đang chạy gate, không mở cửa thứ hai (L10). Ranh giới sứ mệnh D-ADR0035.
- **Non-goals:** các hàng tách code (Đợt 3 ở §7: plan riêng, xếp theo điểm của cổng); `p-5bqyx2ukp7` (plan `261205-0611` phase 9 làm); các hàng làm cổng kiểm đúng sự thật ở Đợt 2 §7 (plan kế tiếp, secretary xếp); quyền runtime; đổi loại luật; baseline.
- **Acceptance criteria** (chưa đánh dấu nên đều tính `core`; chủ dự án đánh dấu `debt-ok` nếu muốn):
  1. Một test Rust và một lần chạy thật: land của một diff thêm cạnh vi phạm `hexagon` bị từ chối, thông báo nêu luật và cạnh; cạnh cũ trên cùng file chỉ hiện trong báo cáo. Báo cáo đóng plan ghi ít nhất một vi phạm thật bị từ chối hoặc gắn cờ (doneWhen của `p-dcht2cwhlm`).
  2. Không có file baseline hay danh sách vi phạm nào được thêm vào.
  3. Một dòng `exceptions` mới trong diff thiếu `reason` hoặc thiếu hàng backlog sẽ gỡ nó thì land bị từ chối; đủ cả hai thì land qua và kết quả land liệt kê dòng đó (D4).
  4. 34 file bị "giữ" mang giá trị thật; guard tay trong `test/architecture.test.mjs` trùng luật bị xoá trong cùng thay đổi; không còn lý do "held" nào nhắc q-rvwbfgqkyh (D3).
  5. `plan-contract-check` gọi `fgos authority check --plan`: giá trị layering không hợp lệ hoặc mâu thuẫn ring/stack của chỗ đặt code mới trong authority map bị trả về; cạnh dự kiến được kiểm khi plan khai (D5).
  6. Release check ghi một sự kiện đo mỗi lần quét toàn bộ (số vi phạm theo layering và luật, số `exceptions`, số `unchecked`), báo số đếm nào tăng so với lần đo trước, và in top component tệ nhất kèm hàng backlog sửa nó (D6).
  7. Thư mục model đọc từ cấu hình project qua một cửa (`p-glsrogszi7`, `p-yd2a2j6ruy`): một fixture project khác fgOS có authority `active` và cổng chạy (D7).
  8. Spec component-authority §4 mục 4 ghi luật mới; lịch sử quyết định ghi D1 thay đáp án q-rvwbfgqkyh A; hàng `component-authority` có thêm alias "architecture gate", "layering check" (§3 hàng 13).
  9. `cargo test --workspace` và `npm test` xanh.
- **Open points:** không có. Đáp án Q1 chủ dự án trả lời trong chat 2026-12-05; question store cần ghi lại: `fgos questions answer q-ibpo55wijp --option A` (shaper không có quyền verb này).
- **Source ids:** `p-dcht2cwhlm`, `p-kconyfduxm`, `p-glsrogszi7`, `p-yd2a2j6ruy`; nền `ds-zfqskcns7j` (CAS-D23, CAS-D24, CAS-D25), `ds-at6x3xj2ng`, `ds-p4ne2byuez`; câu hỏi `q-ibpo55wijp`.

## 1. Trạng thái hiện tại

2026-12-05 round 3: settled. Chủ dự án chấp nhận A cho Q1 (D1). Shaper rà các vấn đề còn lại mà D1 kéo theo và tự quyết trong khung lệnh (D2-D7, §3 hàng 14-16). Không còn điểm mở. Giao planner qua hand-off ở trên.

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
| 8 | Q1: chặn vi phạm mới theo diff | rõ, D1 | Chủ dự án chọn A (chat 2026-12-05, `q-ibpo55wijp`). Thay đáp án q-rvwbfgqkyh A. |
| 9 | Cổng land xây trên Node hay Rust | rõ, D2 | CAS-D24 đã chốt bước B Rust ở cửa land; nguyên tắc 4 (Rust trước) và cấm twin (spec §7 quyết định 2). Làm một lớp Node rồi port lại là việc vứt đi. Bước B kéo từ "sau" lên đầu đợt ổn định. Đảo lại nếu: bước B ước tính vượt khung đợt ổn định, khi đó hỏi chủ dự án. |
| 10 | Cổng duyệt plan làm gì thêm | rõ, D5 | Plan thêm file hoặc component phải ghi, ở authority map, giá trị bốn layering của chỗ đặt code mới; checker gọi `fgos authority check --plan` (cùng luật, chạy trên cạnh dự kiến khai trong plan) và trả lại vi phạm trước khi có code. Đây là phần "giúp thiết kế cấu trúc tốt hơn": chỉ hướng lúc plan, chặn lúc land. Tạm: cần planner xác nhận plan có đủ dữ liệu cạnh dự kiến; nếu không, ở duyệt plan chỉ kiểm giá trị layering có hợp lệ và không mâu thuẫn ring/stack (như `declare` đã kiểm). |
| 11 | Chấm điểm theo thời gian | rõ, D6 | Điểm = số vi phạm theo từng layering và luật, số dòng `exceptions`, số file `unchecked`, số file bị "giữ". Mỗi lần quét toàn bộ (release check) ghi một sự kiện đo vào event store (log, L1), không ghi file vào main (luật writes-to-main). `architecture-map.md` render xu hướng từ sự kiện; release check báo nếu một số đếm tăng giữa hai release. Mỗi lần chạy in top component tệ nhất kèm hàng backlog sửa nó, để secretary xếp các hàng tách code theo điểm. |
| 12 | Phạm vi project khác | rõ, D7 | Trong phạm vi plan: `p-glsrogszi7` + `p-yd2a2j6ruy` (đọc model dir từ cấu hình project, một cửa). Không có thì cổng chỉ phục vụ chính fgOS, trái D-ADR0035. |
| 13 | `locate` yếu với câu hỏi về chính nó | rõ, vào acceptance 8 | `fgos authority locate "check and rate the foundation architecture ..."` (2026-12-05 11:47) không trả hàng `component-authority` trong top; khớp toàn door điểm 2. Thêm alias/meaning ("architecture gate", "layering check") khi declare --update ở plan. |
| 14 | 34 file "giữ" làm cổng theo diff đo sai | rõ, D3 | Các file này mang giá trị hexagon sai chỉ để guard tay cũ không vỡ, lý do ghi "guard stays under q-rvwbfgqkyh (A)" (`plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md:21,39`). Với D1, cạnh mới ở các file này bị chấm theo giá trị sai: chặn nhầm (file thật là infra bị coi là use-case) hoặc lọt (kernel import một file thật là infra). D1 cũng xoá lý do giữ: vi phạm cũ chỉ báo, nên giá trị thật an toàn. |
| 15 | Lối thoát `exceptions` dễ thành cửa sau | rõ, D4 | Spec §4: một vi phạm thật là một dòng `exceptions` có lý do. Nếu thêm một dòng là qua được land thì cổng yếu. Cách chặn rẻ: dòng mới phải có lý do và tên hàng backlog sẽ gỡ nó; kết quả land liệt kê nó; điểm số đếm nó. |
| 16 | Va chạm với plan `261205-0611` ở cửa land | rõ, ràng buộc | Plan 0611 (đang chạy) sửa land door của `supervision` (phase 1, 9). Phase chạm cửa land của plan này đợi các phase đó land; ghi ở Constraints của hand-off. |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Nguồn | Ngày |
|---|---|---|---|
| D1 | Ở cửa land, một cạnh vi phạm luật layering mà diff thêm vào (có ở head, không có ở base) bị từ chối, với mọi luật kể cả luật còn vi phạm cũ; cạnh cũ chỉ báo. Không baseline. Thay đáp án q-rvwbfgqkyh A và spec §4 mục 4. | chủ dự án, chat 2026-12-05 ("ok, chấp nhận A"), `q-ibpo55wijp` | 2026-12-05 |
| D2 | Cổng là `fgos authority check` bằng Rust (bước B của CAS-D24), kéo lên đầu đợt ổn định; không làm lớp Node trước. | shaper, §3 hàng 9; CAS-D24, nguyên tắc 4 | 2026-12-05 |
| D3 | 34 file "giữ" trở về giá trị thật trong cùng thay đổi bật D1 và xoá guard tay trùng luật. | shaper, hệ quả của D1, §3 hàng 14 | 2026-12-05 |
| D4 | Một dòng `exceptions` mới trong diff phải có `reason` và tên hàng backlog sẽ gỡ nó, nếu không land bị từ chối; kết quả land liệt kê nó, điểm số đếm nó. | shaper, §3 hàng 15 | 2026-12-05 |
| D5 | Duyệt plan gọi `check --plan`: kiểm giá trị layering hợp lệ và không mâu thuẫn của chỗ đặt code mới; kiểm cạnh dự kiến khi plan khai được. | shaper, §3 hàng 10 | 2026-12-05 |
| D6 | Điểm số là các số đếm (vi phạm theo layering và luật, `exceptions`, `unchecked`); mỗi lần quét toàn bộ ở release check ghi một sự kiện đo vào event store (L1, writes-to-main), báo số đếm nào tăng, in top component tệ nhất kèm hàng backlog. | shaper, §3 hàng 11 | 2026-12-05 |
| D7 | `p-glsrogszi7` và `p-yd2a2j6ruy` nằm trong plan: model dir đọc từ cấu hình project qua một cửa, để cổng phục vụ project khác. | shaper, §3 hàng 12; D-ADR0035 | 2026-12-05 |

## 5. Q&A log

- 2026-12-05 round 3: chủ dự án hỏi trình bày lại Q1 (shaper sửa lỗi báo cáo trước đã ghi sai phương án mặc định), rồi chấp nhận A và hỏi còn vấn đề liên quan nào. Shaper tìm thêm §3 hàng 14-16, quyết D2-D7, settle.
- 2026-12-05 round 2: sau rotation. Q1 vẫn treo. Đối chiếu §7 với plan trên main: rút `p-5bqyx2ukp7` (plan `261205-0611` phase 9 làm); `261205-1709` (cài lên project khác) không chứa `p-glsrogszi7`/`p-yd2a2j6ruy`, nên hai hàng ở lại Đợt 1. Plan của discussion này dựa vào `land.regenerate` của plan `261205-0611` làm điểm gắn có sẵn của land door, không mở cửa mới.
- 2026-12-05 11:50 round 1: mở discussion từ `p-dcht2cwhlm`. Dò mô hình, spec, ba discussion nền, 14 hàng backlog. Đề xuất hình dạng §6. Hỏi chủ dự án Q1 qua question store: `q-ibpo55wijp`.

## 6. Thiết kế đã chốt {#design}

Cổng là một lệnh `fgos authority check` (Rust, D2) chạy ở ba chỗ, cùng luật, khác phạm vi:

| Chỗ chạy | Phạm vi | Chặn | Chỉ báo |
|---|---|---|---|
| Duyệt plan (`plan-contract-check`, `--plan`) | Chỗ đặt code mới mà plan khai | Giá trị layering sai hoặc mâu thuẫn; cạnh dự kiến vi phạm khi plan khai (D5) | Component sẽ xấu đi |
| Land (`--diff`, so base với head) | File của diff | Cạnh vi phạm mới (D1); dòng `exceptions` mới thiếu lý do hoặc hàng backlog (D4); file không có chủ; contract không provider; door bị vượt | Vi phạm cũ trên file chạm tới; dòng `exceptions` mới hợp lệ |
| Release check (`--all`) | Toàn repo | Render cũ (đã tự render ở land model, plan `261205-0611`) | Sự kiện đo, số đếm tăng, top component tệ (D6) |

```mermaid
flowchart LR
  P[Plan ready] -->|check --plan| G1{giá trị layering hợp lệ?}
  G1 -->|không| R1[trả về planner]
  D[Diff land] -->|check --diff| G2{cạnh vi phạm mới?}
  G2 -->|có, không exception hợp lệ| R2[land từ chối]
  G2 -->|không| L[land]
  REL[Release check] -->|check --all| S[sự kiện đo vào event store]
  S --> M[báo số đếm tăng + top tệ]
  M --> B[secretary xếp hàng tách code]
```

Model dir đọc từ cấu hình project qua một cửa (D7). Không thay đổi: bốn chủ (CAS-D25), luật kiểu cố định trong code (settled fact 9), không baseline (settled fact 11), component authority không cấp quyền runtime.

## 7. Danh mục hạng mục / task {#tasks}

### Đợt 1: plan này, cổng chạy được {#task-gate-runs}
- `p-kconyfduxm` bước B: `fgos authority check` Rust với `--diff` (D1, D4), `--plan` (D5), `--all` + sự kiện đo (D6); xoá test kiến trúc trùng và trả 34 file "giữ" về giá trị thật cùng đợt (D3).
- `p-glsrogszi7` + `p-yd2a2j6ruy` model dir từ cấu hình project, một cửa (D7).
- Spec §4 mục 4 và lịch sử quyết định (D1); alias cho hàng `component-authority`.

### Đợt 2: plan kế tiếp, cổng kiểm đúng sự thật {#task-gate-truthful}
- `p-umgnowaomw` status khớp code; `p-jue66ckosx` door và contract ledger khớp cạnh code; `p-f5cdjbk5lq` quét `plugins/`.
- `p-43k6sgxn66` declare nhận D-ID đã settle; `p-5t2dc4k7va` thêm trường model trong một bước.

### Đợt 3: điểm số đi xuống {#task-score-down}
- Các hàng tách code `p-3kjg52xfaa`, `p-4vrkzdsrop`, `p-fzuhplcgan`, `p-eoxnl7prii`, `p-5tpnkvzorq`, xếp theo điểm của cổng (D6).
