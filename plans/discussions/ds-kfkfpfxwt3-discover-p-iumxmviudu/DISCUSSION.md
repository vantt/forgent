---
id: ds-kfkfpfxwt3
title: "Discovery: Component platform-foundations has no covered file left: decide its model shape"
status: settled
source:
  - p-iumxmviudu
created: 2026-12-24
case: wf-run-1798155792720-e8c08222
---

# Discovery: Component platform-foundations has no covered file left: decide its model shape

discussion: open

## Hand-off

**Kết quả cần có.** Hàng `platform-foundations` trong model thành phần nói đúng cái nó đang giữ: các luật nền L1-L10 và các quyết định áp cho cả nền tảng. Nó không còn nhận là chủ của hàm tiện ích, không còn mang nợ. Bốn quyết định có chủ hẹp hơn được tra ra ở đúng chủ đó.

**Ràng buộc.** Không sửa nội dung luật L1-L10. Không thêm lệnh, tính năng, crate hay thành phần mới. Sửa model qua `fgos coding authority declare`, bảng trong tài liệu qua `fgos coding authority render`, danh sách quyết định qua `fgos decision-index`. Nội dung quyết định được chuyển nguyên văn.

**Không làm.** Nhà Rust chung cho hàm tiện ích. Đổi scope của quyết định nào ngoài bốn cái nêu ở tiêu chí 5. Thêm khả năng xoá hàng cho `declare`. Dọn bản sao cũ của danh sách quyết định ở `docs/knowledge/decisions-index/`.

**Tiêu chí nghiệm thu** (thay phần "Done when" của row p-iumxmviudu).

1. [core] Trong `packages/component-authority/model/components.yaml`, hàng `platform-foundations` không còn nhắc hàm tiện ích ở `meaning`, `summary`, `owns`; `owns` nêu luật L1-L10 và các quyết định áp cho cả nền tảng; `reason` không còn nêu nợ p-iumxmviudu.
2. [core] Hàng đó `live`, nhờ một contract nó cung cấp trỏ tới `docs/platform/platform-foundations.md`, có ít nhất một bên dùng thật.
3. [core] `fgos coding authority check --all` trả 0 problem và không có violation mới; `fgos coding authority render --check` và `fgos decision-index --check` không báo lệch.
4. [core] Scope `platform-foundations` và ba alias hiện có vẫn dẫn tới `docs/platform/platform-foundations.md` trong bảng của `docs/platform/governance.md`.
5. [core] Trong `docs/decisions/index.md`, D-ADR0055 có scope `store`, D-ADR0057 và D-ADR0058 có scope `git`, D-ADR0009 có scope `packaging-distribution`. Bảy quyết định còn lại giữ scope `platform-foundations`.
6. [core] Nội dung D-ADR0009 nằm nguyên văn ở nơi giữ quyết định của `packaging-distribution` và chỉ có một bản; mọi chỗ dẫn tới nó, kể cả test giữ kho quyết định cũ, trỏ tới nơi mới.
7. [core] `docs/platform/governance.md` ghi ngoại lệ: scope của một quyết định cũ chỉ được sửa khi owner duyệt, để đưa quyết định về đúng thành phần chủ.

**Điểm còn mở, không chặn.** Planner chọn câu chữ, tên contract, và chỗ đặt D-ADR0009 (mục lịch sử quyết định trong spec, hay `decisions/`).

**Nguồn.** p-iumxmviudu, ds-kfkfpfxwt3.

## 1. Trạng thái hiện tại

Vòng 2026-12-27: owner chọn hướng A trong chat (giữ hàng, đưa bốn quyết định về đúng chủ) và yêu cầu đọc lại code vì main đã đổi nhiều. Đã đọc main 4fc936b37b, hơn 800 commit sau lần rẽ nhánh, và thử lại phần model và nhãn trên bản sao tạm của đúng bản đó: sạch. Hướng A vẫn đúng với main mới; phạm vi được viết lại ở Hand-off. Còn chờ owner duyệt chính thức ở Q2 (q-mfqtm65tz2), câu hỏi thay cho Q1 (q-m7rej36ikg, đã quá hạn, phạm vi cũ).

## 2. Mục tiêu & đề bài

Model thành phần là bản ghi ai sở hữu cái gì. Hàng `platform-foundations` trong đó còn nhận là chủ của các hàm tiện ích về đường dẫn và văn bản, nhưng file cuối cùng của phần đó đã bị xoá ngày 2026-12-16. Cái còn lại là tài liệu luật L1-L10 và 11 quyết định chung của nền tảng. Cần chọn hình dạng cuối cho hàng này để model khớp thực tế và khoản nợ được đóng.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Không cần nhà Rust chung: các hàm tương ứng đã nằm trong những thành phần khác. | rõ | trích discovery bên dưới; q-ah2p6wkbyp |
| 2 | Bỏ hàng không cần tính năng mới: spec quy định xoá hàng khỏi file model rồi chuyển id thành alias của hàng kế thừa, và đã có hơn 20 hàng bị xoá như vậy. Discovery nói cần thêm khả năng cho `declare` là chưa đúng. | rõ | `docs/platform/component-authority/spec.md:164`; commit a6b3605d22 |
| 3 | Bỏ hàng làm lệch đường dẫn quyết định. `platform-foundations` là scope của 11 quyết định trong `docs/decisions/index.md`. Alias phải nằm trên một hàng thành phần, không nằm được trên tài liệu như câu hỏi cũ mô tả. Thử với `component-authority` làm hàng kế thừa: check sạch, nhưng 11 quyết định đó bị dẫn sang spec của `component-authority`, trong khi nội dung vẫn ở tài liệu luật. | rõ, đã thử | bản sao tạm, 2026-12-25 |
| 4 | Giữ hàng và sửa mô tả làm được bằng `declare` hiện có: khai một contract trỏ tới tài liệu luật, rồi `declare --update` cho hàng. Check trả 0 problem, không violation mới; bảng scope không đổi. | rõ, đã thử | bản sao tạm, 2026-12-25 |
| 5 | Contract phải có ít nhất một bên dùng. `convention` được nhận vì file luật của nó có ghi đường dẫn tài liệu này; đây là liên hệ mỏng (quy định chỗ đặt file, không đọc nội dung luật). | rõ | `packages/convention/contracts/convention.rules.v1.json:105` |
| 6 | Đã có tiền lệ: `project-direction` là thành phần chỉ có tài liệu và dữ liệu, `live` nhờ contract nó cung cấp. | rõ | `packages/component-authority/model/components.yaml:1499` |
| 7 | Spec của `component-authority` đã ghi Platform Foundations là chủ duy nhất của các luật, nên giữ hàng khớp với spec. | rõ | `docs/platform/component-authority/spec.md:55` |
| 8 | Một violation có sẵn trên trunk (`packages/supervision/rust/src/watcher.rs`) không thuộc việc này. | rõ | `fgos coding authority check --all`, 2026-12-25 |
| 9 | Quét lại trên main 432e69e156: hàng `platform-foundations` không đổi, `src/` không còn file nào, 11 quyết định vẫn dùng scope này. | rõ | `packages/component-authority/model/components.yaml:618`; `docs/decisions/index.md:18-28` |
| 10 | Ngoài `convention` còn hai bên có ghi đường dẫn tài liệu luật để siết thay đổi: `supervision` (chặn fast lane) và domain coding (xếp vào loại `contract`, rigor high). Đây là bên dùng rõ hơn cho contract ở dòng 5; planner chọn. | rõ | `packages/supervision/contracts/plan-vocabulary.v1.json:17`; `domains/coding/slice-kinds.yaml:39` |
| 11 | Trong các hàm slug xem lại, một cặp trùng thuật toán: `slugify` ở host và `slug` ở `identity`, chỉ khác giá trị khi rỗng. Các hàm slug còn lại làm việc khác nhau. Không đủ lý do cho nhà chung; nếu gom thì host gọi hàm của `identity`, ngoài phạm vi việc này. | rõ | `apps/fgos/src/wiring/portfolio.rs:484`; `packages/identity/rust/src/text.rs:41` |
| 12 | Nếu chuyển luật đi thì chưa có thành phần nào nhận trọn. Gần nhất là `project-direction` (cùng tầng kernel, T0, chỉ có tài liệu), nhưng nó giữ tầm nhìn, sứ mệnh, chủ đề chiến lược của từng project; nhận luật thì phải mở rộng nghĩa của nó. `component-authority` tự ghi không được giữ L1-L10. `agent-context-engine` giữ cơ chế luật cho agent, không giữ nội dung kiến trúc. `documentation` giữ kho tài liệu và còn `designed`. | rõ (đọc model, chưa thử chuyển) | `packages/component-authority/model/components.yaml`; `docs/platform/component-authority/spec.md:55` |
| 13 | Đính chính dòng 3: không phải cả 11 quyết định đều có nội dung ở tài liệu luật. Ba cái đã nằm ở thành phần chủ của nó, chỉ còn nhãn scope cũ, nên bảng tra đang dẫn sai ngay hôm nay: D-ADR0055 ở `store`, D-ADR0057 và D-ADR0058 ở `git`. | rõ | `docs/platform/store/spec.md` §26; `docs/platform/git/spec.md:1023-1033` |
| 14 | Tám cái còn lại có nội dung ở tài liệu luật. D-ADR0009 (chống giao thoa lúc cài) hợp với `packaging-distribution`. D-ADR0035 (sứ mệnh) hợp chủ đề với `project-direction`, nhưng thành phần này giữ sứ mệnh bằng cách trỏ tới tài liệu luật. D-ADR0001, 0014, 0036, 0054, 0061, 0062 áp cho cả nền tảng, chưa có chủ hẹp hơn. | rõ, owner chọn 2026-12-27 | `docs/platform/platform-foundations.md`; `docs/platform/project-direction/spec.md:38` |
| 15 | Đổi scope của quyết định cũ vướng một câu trong governance: scope cũ không được đổi tên trong quyết định lịch sử. Muốn sửa nhãn thì phải được owner cho phép. | owner chọn ngoại lệ cho bốn nhãn, chờ duyệt ở Q2 | `docs/platform/governance.md:541` |
| 16 | Trên main mới, `event-store` đã đổi tên thành `store` (thêm `store-core`, `store-git`, `store-open`, `store-sqlite`) và có thêm `message-bus`. Chủ của D-ADR0055 vì vậy là `store`. Hàng `platform-foundations` và 11 quyết định không đổi. | rõ | main 4fc936b37b, `packages/component-authority/model/components.yaml` |
| 17 | Thử trên bản sao tạm của main 4fc936b37b: khai contract, sửa hàng, đổi bốn nhãn, sinh lại bảng. `authority check --all` 0 problem, 0 violation mới; `render --check` và `decision-index --check` sạch; 7 file, 32 dòng thêm, 19 dòng bỏ. Chưa thử phần chuyển nội dung D-ADR0009, chưa chạy test. | rõ, đã thử | bản sao tạm, 2026-12-27 |
| 18 | Bên dùng thật của contract là `supervision` và `coding-domain`: cả hai đọc đường dẫn tài liệu luật để siết thay đổi. Model nhận cả hai. | rõ, đã thử | `packages/supervision/contracts/plan-vocabulary.v1.json:17`; `domains/coding/slice-kinds.yaml:42` |
| 19 | Chuyển nội dung D-ADR0009 sẽ làm đỏ test giữ kho quyết định cũ, vì test chỉ tìm tiêu đề trong một danh sách file không có `packaging-distribution`. Phải thêm nơi mới vào danh sách đó, không bỏ kiểm tra. | rõ (đọc test) | `test/docs/decisions-corpus-retired.test.mjs:44-50` |
| 20 | D-ADR0009 tự ghi là chưa thực thi, nhưng việc STR10 đã xong và spec của `packaging-distribution` đã giữ quy tắc này. Nội dung lịch sử vẫn chuyển nguyên văn. | rõ | `plans/backlog.md` (STR10); `docs/platform/packaging-distribution/spec.md:446` |
| 21 | `docs/knowledge/decisions-index/decision-record.md` là bản sao cũ của danh sách quyết định, thiếu nhiều dòng so với bản chính. Ngoài phạm vi, ghi thành việc riêng. | rõ | so hai file trên main 4fc936b37b |

## 4. Quyết định đã chốt

Owner đã chọn hướng A trong chat ngày 2026-12-27. Các quyết định dưới đây có hiệu lực khi owner duyệt Q2:

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Giữ hàng `platform-foundations` làm chủ của luật L1-L10 và các quyết định áp cho cả nền tảng; bỏ phần nhận là chủ hàm tiện ích. Thay câu trả lời A của q-ah2p6wkbyp. | §3 dòng 4, 7, 12 |
| D2 | Không xây nhà Rust chung cho hàm tiện ích. | §3 dòng 1 |
| D3 | Đưa D-ADR0055 về `store`, D-ADR0057 và D-ADR0058 về `git`, D-ADR0009 về `packaging-distribution` (kèm nội dung). Bảy quyết định còn lại ở nguyên. | §3 dòng 13, 14, 16 |
| D4 | Cho phép sửa scope của quyết định cũ khi owner duyệt, để đưa về đúng chủ; ghi ngoại lệ này vào governance. Lần này chỉ dùng cho bốn quyết định ở D3. | §3 dòng 15 |

## 5. Q&A log

- 2026-12-19: owner chọn "Retire the row" (q-ah2p6wkbyp). Câu hỏi khi đó chưa nêu 11 quyết định đang dùng hàng này làm scope.
- 2026-12-20: plan 261219-2306 đóng mà chưa bỏ hàng, giữ p-iumxmviudu mở (`plans/261219-2306-component-authority-small-fixes/reports/closing.md`).
- 2026-12-25, vòng 1: shaper thử hai hướng và hỏi owner duyệt hướng giữ hàng (Q1).
- 2026-12-25 07:53 UTC: q-m7rej36ikg hết hạn, chưa có câu trả lời của owner; mặc định áp dụng: "The discussion stays open."
- 2026-12-25: owner yêu cầu quét lại code; kết quả ở §3 dòng 9-11, đề xuất không đổi.
- 2026-12-25: owner hỏi nếu chuyển các luật đi thì có thành phần nào phù hợp chưa. Kết quả dò: chưa có chủ nhận trọn (§3 dòng 12). Đây là câu hỏi, chưa phải câu trả lời cho Q1.
- 2026-12-27: owner hỏi có phải một số tài liệu của platform-foundations nên chuyển sang thành phần tương ứng. Shaper dò từng quyết định trong 11 cái: đúng với một phần (§3 dòng 13-15). Đề xuất mở rộng: giữ hàng, và đưa D-ADR0055, 0057, 0058, 0009 về đúng chủ. Chưa phải câu trả lời cho Q1.
- 2026-12-27: owner trả lời "A. main đã có nhiều thay đổi cần đọc code để reflect lại thực tế". Đọc lại main 4fc936b37b và thử lại (§3 dòng 16-21): hướng A giữ nguyên, phạm vi viết lại, hỏi duyệt ở Q2.

## 6. Thiết kế đã chốt {#design}

Bản chờ duyệt. Hàng `platform-foundations` giữ nguyên id, alias và các giá trị phân tầng. `meaning`, `summary`, `owns` chỉ còn nói về luật L1-L10 và quyết định áp cho cả nền tảng; `paths` trỏ tới `docs/platform/platform-foundations.md`; trạng thái chuyển từ `designed` sang `live`. Hàng này cung cấp một contract trỏ tới cùng tài liệu, bên dùng là `supervision` và `coding-domain`, vì model đòi mỗi thành phần phải sở hữu ít nhất một thứ và tài liệu không tính là code.

Mỗi quyết định được tra theo hai bước: scope trong `docs/decisions/index.md`, rồi bảng scope trong `docs/platform/governance.md`. Ba quyết định 0055, 0057, 0058 đã có nội dung ở `store` và `git`, nên chỉ sửa scope. D-ADR0009 sửa scope và chuyển nguyên văn nội dung sang `packaging-distribution`. D-ADR0035 ở nguyên vì `project-direction` giữ sứ mệnh bằng cách trỏ tới nó. Sáu quyết định 0001, 0014, 0036, 0054, 0061, 0062 ở nguyên vì áp cho cả nền tảng. Các bảng trong tài liệu được sinh lại từ model.

## 7. Danh mục hạng mục / task {#tasks}

### Sửa hàng platform-foundations và đưa bốn quyết định về đúng chủ {#task-platform-foundations-row}

- Mục tiêu: bảy tiêu chí ở Hand-off. Quyết định: D1-D4. Item: p-iumxmviudu.
- Thứ tự: khai contract trước, sửa hàng sau; ngược lại thì `declare` từ chối `owns-nothing`.
- Nơi chạm: `packages/component-authority/model/components.yaml`, `contracts.yaml`; `docs/decisions/index.md`; `docs/platform/platform-foundations.md` (chỉ gỡ phần D-ADR0009); nơi giữ quyết định của `packaging-distribution`; `docs/platform/governance.md`; `test/docs/decisions-corpus-retired.test.mjs`; phần sinh ra trong `docs/platform/README.md`, `architecture-map.md`, `component-boundary.md`, `system-overview/spec.md`.
- Lệnh kiểm tra nháp: `fgos coding authority check --all`, `fgos coding authority render --check`, `fgos decision-index --check`, và các test trong `test/docs/`.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Neither branch of the Done-when can be taken as written. Retire: the owner chose it (q-ah2p6wkbyp A), but declare refuses status 'retired' and its help shows no verb that deletes a row, so phase 5 was withdrawn and the row kept open (q-wlxtbhslmg A). Rust home: the five shared helpers last under src/util are deleted, and the Rust counterparts found sit inside other components, not in one shared home.

**Open: the missing point**

> Which end state should platform-foundations have, now that retirement cannot go through declare? (B, recommended) Keep the row as the owner of the laws L1-L10, drop the helper claims (owns, meaning, summary), back it with a provided contract on the laws document, and reword the Done-when; cost: a model change and new wording, with contract and owns update not yet tried against the door. (A) Carry out the retirement already chosen; cost: a new declare capability to remove a row, plus a choice of which component takes the aliases that now route decision scope to the laws document. (C) Build a shared Rust helper home; cost: a new component and moving callers, against RUL104 and one-door unless a real duplicate justifies it.

**Evidence**

> packages/component-authority/model/components.yaml:618 - row platform-foundations: paths [], status designed, owns 'pure foundation utilities' and 'common path and text helpers', reason names debt p-iumxmviudu
> domains/coding/rust/src/authority/model.rs:285 - check_not_retired refuses status retired and says to delete the row and add its id to the successor's aliases
> domains/coding/pack.yaml:20 - authority verbs are locate, model, declare (add or --update), render, check; none deletes a row
> domains/coding/rust/src/authority/model.rs:507 - a row with no code, contract or door passes only as designed/planned with a plan or backlog pointer
> plans/261219-2306-component-authority-small-fixes/plan.md:101 - owner answered q-ah2p6wkbyp with A on 2026-12-19: retire the row; helpers already live in T0 components
> plans/261219-2306-component-authority-small-fixes/reports/closing.md:34 - criterion 10 is named debt: declare --update refuses retired; phase 5 withdrawn, row stays open (owner answer to q-wlxtbhslmg)
> docs/platform/governance.md:589 - platform-foundations, platform-foundations-laws and core-platform-laws route to docs/platform/platform-foundations.md
> CHANGELOG.md:508 - five cross-cutting leaves had stayed in src/util under platform-foundations
> git log --diff-filter=D -- src/util - unique-tmp-tag (f751cc10c4), store-error (ac01b5ba9d), normalize-path (8b8c023a49), refuse-symlink and slug (58e6b52b91) deleted on 2026-12-16
> packages/durable-file/rust/src/lib.rs:15 - temporary naming lives in durable-file
> packages/identity/rust/src/text.rs:41 - a slug helper lives in identity
> packages/execution/engine/src/confinement/cleanup/agent_file.rs:58 - a symlink refusal lives in execution confinement

### Item gốc (trích)

**Outcome (the item as written)**

> Component platform-foundations has no covered file left: decide its model shape
> 
> 
> # Why
> 
> harden-next-round land point 2 deleted src/util/unique-tmp-tag.mjs, the last covered file under platform-foundations' paths. The model now carries platform-foundations as `designed` with no paths and a reason that names this row, and `fgos coding authority check --all` reports 0 violations and 0 problems (checked 2026-12-19), so the status-without-code problem is gone. What stays open is the named debt: the shared helpers the component describes (path and text helpers) have no Rust home, while the laws L1-L10 stay in docs/platform/platform-foundations.md.
> 
> # Done when
> 
> The shared helpers have a covered Rust home (a path, an owned door or a provided contract) and the component's paths and reason say so, or the owner retires the row and aliases it to its successor through fgos authority declare. `fgos coding authority check --all` stays at 0 problems.
> 
> # Notes
> 
> Opened by the harden-next-round land point 2 integrator, 2026-12-16. Rewritten 2026-12-19: the check-failure part of the original Done when is already met.

**Open point**

> Which end state should platform-foundations have, now that retirement cannot go through declare? (B, recommended) Keep the row as the owner of the laws L1-L10, drop the helper claims (owns, meaning, summary), back it with a provided contract on the laws document, and reword the Done-when; cost: a model change and new wording, with contract and owns update not yet tried against the door. (A) Carry out the retirement already chosen; cost: a new declare capability to remove a row, plus a choice of which component takes the aliases that now route decision scope to the laws document. (C) Build a shared Rust helper home; cost: a new component and moving callers, against RUL104 and one-door unless a real duplicate justifies it.

Source: p-iumxmviudu
