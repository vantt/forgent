---
name: fgos-coding-discovering
user-invocable: false
description: >-
  Own the machine-only stage `discovery`: soi ambiguity còn lại từ những gì
  đã clarify, gọi helper `fgos-researching` bao nhiêu lần tuỳ nhu cầu, rồi
  tự phán clear/unclear rồi ghi verdict và trả về caller. Use when
  a claimed item's stage is `discovery` and needs the machine-alone pass
  before either skipping straight to `planning` or falling to `exploring`
  for a person. Examples: "item vừa qua clarify, còn gì mơ hồ không", "chạy
  pha discovery cho item này", "tự phán rồi tự chuyển stage, không cần hỏi
  người ở bước này".
---

# fgos-coding-discovering

Skill chủ (stage owner, D7) cho stage `discovery` — pha **máy một mình**
(D6): dispatch headless được, không cần người ngồi cạnh. Đọc thông tin đã
clarify, soi chỗ còn ambiguous, gọi helper `fgos-researching` (tool, không
phải stage — D4) bao nhiêu lần tuỳ nhu cầu để thu bằng chứng, rồi tự phán
`clear`/`unclear` từ chính bằng chứng đó, ghi verdict vào artifact của
item rồi trả về caller (lead của plan hoặc Workflow run đã dispatch
stage). Skill không bao giờ tự chuyển stage. Verdict quyết định **cạnh
đi**, không chỉ đi-hay-dừng: `clear` bỏ qua `exploring`, nhảy thẳng sang
`planning`; `unclear` sang `exploring` để một người cùng làm rõ (D2).

Định nghĩa "skill chủ" (D7): skill tự phán verdict của stage, tự ghi nó
vào artifact mình sở hữu và trả nó về caller — có thì là chủ, không thì
chỉ là helper trả finding về cho skill chủ. `fgos-coding-discovering` là
chủ; `fgos-researching` vẫn là helper.

Skill này cũng là nơi phán `size`/`rigor`/`kind`/`risk` (Phase 3): trên bằng
chứng đã research xong ở bước 3, không phải suy đoán từ text submit —
đọc vựng `kind`/`risk` từ khối `classification` của
`domains/<domain>/registry.yaml` trong payload fgOS, không hardcode mảng
giá trị. Xem bước 4/5.

Hợp đồng đầu việc: `domains/coding/task-specs/judge-ambiguity.md` (D6/D9)
— input/output/gate/verify-template và bảng `## Collaboration` mà bước 3
dưới đây thực thi. Đọc file đó trước khi sửa prose ở bước 3, để không
lệch khỏi hợp đồng đã khoá (tsk-2t9c D16 — task-spec này đã tồn tại từ
`taskSpecMap` nhưng chưa từng được trích dẫn ở đây).

## Hard rules

- Khi một lệnh `fgos` skill này gọi bị từ chối, relay mã từ chối nguyên
  văn trong hand-back — không bao giờ gói lại thành "blocked" chung chung
  (tsk-1c6 D2/D4).
- Tự làm phần soi-ambiguity/đọc-bằng-chứng trực tiếp (Read/Grep/`rg` trên
  chính verdict cũ và `docs/history/<feature>/` đã có) — không bao giờ giao việc
  đó cho Agent/Task tool như một dispatch tuỳ tiện. Việc RESEARCH THẬT (tìm
  trong repo, tra ngoài) là việc của helper `fgos-researching` — gọi nó,
  không tự làm lại; nhưng việc ĐỌC LẠI những gì item đã có sẵn (title,
  `refs`, verdict cũ) là việc của chính skill này, làm trực tiếp.
- Luôn chạy, và chỉ phán từ bằng chứng THẬT `fgos-researching` trả về ở
  bước 3, không từ suy đoán hợp lý. Chỉ ghi lại khi giá trị phán ra
  khác giá trị đang mang.
- Không mở lại hay diễn giải khác một quyết định đã khoá ở `CONTEXT.md`
  (nếu item đã có, từ một vòng `exploring`/`discovery` trước) — trích D-ID,
  không bao giờ ghi đè ở đây.
- `title`/`description` của item: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- Không có nhánh hỏi người ở skill này — đây là pha máy một mình (D6).
  Khác với `fgos-coding-exploring`/`fgos-coding-planning`, skill này KHÔNG
  gọi `fgos gate check` hay `fgos gate ask` — không có gate nào ở đây, vì không có gì cần một người approve trước khi verdict tự áp
  dụng. Nếu tìm thấy bằng chứng đủ rõ thì `clear`; đã xem hết mọi điểm mở mà
  vẫn không đủ để kết luận thì `unclear` — cả hai đều trả về ngay, không dừng
  lại chờ ai (xem bước 5).
- Research chưa xong (lỗi, hết ngân sách, còn điểm chưa xem) là **chưa hoàn
  tất**, không bao giờ là `unclear`: không trả verdict, nói rõ còn lại gì.
- Kết thúc bằng việc tự phán, ghi verdict rồi trả về caller (xem Flow) —
  không bao giờ để caller tự phán lại mù (đúng tinh thần Native-First,
  tsk-27y D1/D2).
- Mỗi lần gọi helper `fgos-researching` ở bước 3 là một `consult` thật
  (operation `resolve-question` mà workflow khai cho bước `discovery`): một
  subagent dispatch hoặc `fgos run`; finding của nó nằm trong
  `RESEARCH.md` nó tự ghi.

## Flow

1. **Orient.** Đọc title và `refs` của item (`fgos backlog show <id>`),
   rồi `docs/history/<feature>/` nếu đã có từ một vòng `clarify`/Init
   trước — gồm mục `## Discovery` của `CONTEXT.md` (verdict cũ, mới nhất
   cuối cùng) và `RESEARCH.md`. Không suy đoán lại những gì item đã biết
   sẵn.

2. **Soi ambiguity.** Từ thông tin đã clarify (title/description/refs),
   liệt kê cụ thể những gì còn mơ hồ — một khái niệm chưa rõ, một pattern
   chưa biết có tồn tại trong repo không, một quyết định phạm vi chưa
   chốt. Không liệt kê một câu hỏi mà chính repo đã trả lời sẵn (tránh
   đúng lỗi đã từng xảy ra ở vòng chạy hỏng ghi trong
   `plans/discussions/ds-jy5wi6oh3s-discover-stage-graph-and-skill-layering/DISCUSSION.md`
   §5 vòng 1-3 — hỏi người một câu scout đã trả lời sẵn).

3. **Gọi helper `fgos-researching`.** Luôn hỏi câu footprint, kể cả khi
   không có gì mơ hồ: thay đổi này chạm những file và component nào, kèm
   neo file:dòng. Ngoài câu đó, tự quyết bước 2 và 3 cần bao nhiêu: mỗi
   điểm mơ hồ một lời gọi (độc lập, không dồn các điểm không phụ thuộc
   nhau), với goal cụ thể + mọi thứ item đã biết. Helper đó tự ghi
   `docs/history/<feature>/RESEARCH.md` (tích luỹ, không đè) và trả về
   `{clear, verify?, question?}` cho TỪNG điểm — never tự đi research trực
   tiếp thay cho nó.

4. **Tự phán.** Từ TOÀN BỘ finding thật vừa thu (không phải từ suy đoán
   hợp lý), quyết:
   - **`clear`** — mọi điểm mơ hồ đã có bằng chứng giải quyết. Verify: lấy
     `verify` thật do `fgos-researching` đề xuất nếu có và item chưa có
     verify thật (một lệnh chạy được, không phải placeholder) của riêng
     nó — không tự chế một verify mới đè lên verify đã thật.
   - **`unclear`** — đã xem hết mọi điểm mở mà vẫn còn ít nhất một điểm không
     đủ thông tin để kết luận, hoặc bằng chứng mâu thuẫn nhau. Missing point:
     nêu đúng điểm còn mở, trích dẫn lại bằng chứng đã có (để `exploring`
     không phải scout lại từ đầu) — không nêu chung chung. Trích dẫn theo
     self-contained citations (`../_shared/citation-format.md`).

   **Chỉ khi `clear`: phán luôn `size`/`rigor`/`kind`/`risk`** (Phase 3) —
   trên CÙNG bằng chứng của bước 3: câu footprint cấp bằng chứng đó, không
   cần vòng riêng cho classification.
   Tiêu chí phán `rigor`: độ nghiêm là hậu quả khi làm sai (blast radius,
   contract công khai, bảo mật, dữ liệu), **không phải** độ lớn việc.
   `size` là độ lớn, công sức (ước lượng, chia việc).
   Đọc vựng `kind`/`risk` từ `classification.kind` / `classification.risk`
   của `domains/<domain>/registry.yaml` (không hardcode mảng giá trị);
   `size` là `light`/`standard`/`heavy`; `rigor` là
   `low`/`standard`/`high`/`critical`. Một verdict `unclear` không phán
   classification — chưa đủ bằng chứng.

5. **Ghi verdict và trả về.** Ngay sau bước 4, không dừng lại chờ gì thêm.
   Không hỏi ai và không park item: `unclear` trả điểm còn thiếu và bằng chứng
   của nó cho caller, và caller đưa item sang `exploring`.
   - **Được host dispatch** (`fgos workflow start coding/discover --item <id>`,
     worker chỉ đọc): trả field `discovery` trong result JSON đúng như prompt
     nêu, cạnh `verdict` `clear`/`unclear`; không ghi file, không gọi verb ghi
     nào. Host viết discussion và ghi fact. Với `clear`, `discovery` mang đủ
     `decisions`, `verify`, `evidence`, `size`, `rigor`, `valueFacts` (dòng
     `value-facts:` theo [`value-facts.md`](../_shared/value-facts.md)) và
     `footprint` (các path thay đổi chạm, lấy từ câu footprint ở bước 3). Với
     `unclear`: `missing` và `evidence`. Thiếu một phần hoặc dùng từ lạ là
     chưa hoàn tất. Research chưa xong: `status: "blocked"`, `blocker` nói còn
     lại gì, không có `discovery`.
   - **Chạy trong session ghi được:** ghi vào mục `## Discovery` của
     `docs/history/<feature>/CONTEXT.md` (tạo file nếu chưa có) một dòng
     verdict kèm lý do ngắn; với `clear` thêm `verify` và
     `size`/`rigor`/`kind`/`risk` vừa phán (bỏ qua giá trị trùng với giá trị đã
     ghi).
   - **`clear`:** kết bằng dòng `value-facts:` theo
     [`value-facts.md`](../_shared/value-facts.md), hoặc tự ghi vào row theo
     file đó khi session ghi được. `unclear` không có dòng, không ghi.
   - Trả verdict về caller. Khi item chạy như một Workflow case
     (`coding/discover`) trong session ghi được:

    ```bash
    fgos workflow answer "<runId>" --step discovery --answer "<clear|unclear>"
    ```
   Verdict `clear` bỏ qua `exploring`, verdict `unclear` sang `exploring`
   cho một người (D2).

## Red flags

- tự đi research trực tiếp (search repo, tra online) thay vì gọi helper
  `fgos-researching`
- phán khi chưa chạy câu footprint (nó cấp bằng chứng, kể cả khi không có
  gì mơ hồ), hoặc phán classification cho một verdict `unclear`
- hardcode mảng giá trị `kind`/`risk` thay vì đọc `classification` trong
  `domains/<domain>/registry.yaml`
- mở lại một quyết định đã khoá ở `CONTEXT.md` thay vì trích D-ID
- dừng lại chờ người trả lời, hoặc gọi `fgos gate check` — không có gate nào ở stage
  này, đây là pha máy một mình
- phán `clear` từ suy đoán hợp lý thay vì từ finding thật `fgos-researching`
  đã trả về
- gọi research chưa xong là `unclear`
- trả về caller mà không tự phán trước — để caller tự phán mù (đúng thứ
  D7 tồn tại để tránh: helper không bao giờ ghi verdict, skill chủ luôn tự
  phán rồi ghi hoặc trả verdict ngay, không tách hai bước ra hai caller khác
  nhau)
- chèn thẳng `title`/`description` chưa quote vào lệnh shell

Violating the letter of the rules is violating the spirit of the rules.

Verdict tự phán, tự ghi, đã trả về — caller của skill này (lead của plan
hoặc Workflow run đã dispatch stage) đưa item sang `planning` (verdict
`clear`) hoặc `exploring` (verdict `unclear`). Không cần bàn giao thêm gì.
