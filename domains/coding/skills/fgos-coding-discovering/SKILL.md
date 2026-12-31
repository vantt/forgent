---
name: fgos-coding-discovering
user-invocable: false
description: >-
  Own the machine-only stage `discovery`: soi ambiguity còn lại từ những gì
  đã clarify, gọi helper `fgos-researching` bao nhiêu lần tuỳ nhu cầu, rồi
  tự phán clear/unclear rồi ghi verdict và trả về caller. Use when
  a claimed item's stage is `discovery` and needs the machine-alone pass
  before either skipping straight to `planning` or falling to `shape`
  for a person. Examples: "item vừa qua clarify, còn gì mơ hồ không", "chạy
  pha discovery cho item này", "tự phán rồi tự chuyển stage, không cần hỏi
  người ở bước này".
---

# fgos-coding-discovering

Skill chủ (stage owner) cho stage `discovery` — pha **máy một mình**:
dispatch headless được, không cần người ngồi cạnh. Đọc thông tin đã
clarify, soi chỗ còn ambiguous, gọi helper `fgos-researching` (tool, không
phải stage) bao nhiêu lần tuỳ nhu cầu để thu bằng chứng, rồi tự phán
`clear`/`unclear` từ chính bằng chứng đó, ghi verdict vào artifact của
item rồi trả về caller. Verdict quyết định **cạnh
đi**, không chỉ đi-hay-dừng: `clear` bỏ qua `shape`, nhảy thẳng sang
`planning`; `unclear` sang `shape` để một người cùng làm rõ.

Skill này cũng là nơi phán `size`/`rigor`/`kind`/`risk` (`risk` trước
verdict, ba giá trị kia sau một `clear`): trên bằng
chứng đã research xong ở bước 3, không phải suy đoán từ text submit —
đọc vựng `kind`/`risk` từ khối `classification` của
`domains/<domain>/registry.yaml` trong payload fgOS, không hardcode mảng
giá trị. Xem bước 4/5.

Hợp đồng đầu việc: `domains/coding/task-specs/judge-ambiguity.md`
(input, output, gate, verify-template).

## Hard rules

- Tự làm phần soi-ambiguity/đọc-bằng-chứng trực tiếp (Read/Grep/`rg` trên
  chính verdict cũ và thảo luận của item đã có) — không bao giờ giao việc
  đó cho Agent/Task tool như một dispatch tuỳ tiện. Việc RESEARCH THẬT (tìm
  trong repo, tra ngoài) là việc của helper `fgos-researching` — gọi nó,
  không tự làm lại; nhưng việc ĐỌC LẠI những gì item đã có sẵn (title,
  `refs`, verdict cũ) là việc của chính skill này, làm trực tiếp.
- Luôn chạy, và chỉ phán từ bằng chứng THẬT `fgos-researching` trả về ở
  bước 3, không từ suy đoán hợp lý. Chỉ ghi lại khi giá trị phán ra
  khác giá trị đang mang.
- Không mở lại hay diễn giải khác một quyết định đã khoá trong thảo luận của item
  (nếu item đã có, từ một vòng `shape`/`discovery` trước) — trích D-ID,
  không bao giờ ghi đè ở đây.
- `title`/`description` của item: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- Không có nhánh hỏi người ở skill này — đây là pha máy một mình. `clear` chỉ khi không còn nghi ngờ nào, còn
  nghi ngờ thì `unclear` (bước 4) — cả hai đều trả về ngay, không dừng
  lại chờ ai (xem bước 5).
- Research chưa xong (lỗi, hết ngân sách, còn điểm chưa xem) là **chưa hoàn
  tất**, không bao giờ là `unclear`: không trả verdict, nói rõ còn lại gì.
- Kết thúc bằng việc tự phán, ghi verdict rồi trả về caller (xem Flow) —
  không bao giờ để caller tự phán lại mù (đúng tinh thần Native-First).
- Mỗi lần gọi helper `fgos-researching` ở bước 3 là một `consult` thật; finding
  của nó nằm trong `RESEARCH.md` nó tự ghi. Cách dispatch và ghi verdict vào
  case: skill `fgos-workflow`.

## Flow

1. **Orient.** Đọc title và `refs` của item (`fgos backlog show <id>`),
   rồi thảo luận của item nếu đã có từ một vòng trước (verdict và bằng
   chứng cũ) và `docs/history/<feature>/RESEARCH.md`. Không suy đoán lại những gì item đã biết
   sẵn.

2. **Soi ambiguity.** Từ thông tin đã clarify (title/description/refs),
   liệt kê cụ thể những gì còn mơ hồ — một khái niệm chưa rõ, một pattern
   chưa biết có tồn tại trong repo không, một quyết định phạm vi chưa
   chốt. Không liệt kê một câu hỏi mà chính repo đã trả lời sẵn.

3. **Gọi helper `fgos-researching`.** Luôn hỏi câu footprint, kể cả khi
   không có gì mơ hồ: thay đổi này chạm những file và component nào, kèm
   neo file:dòng. Ngoài câu đó, tự quyết bước 2 và 3 cần bao nhiêu: mỗi
   điểm mơ hồ một lời gọi (độc lập, không dồn các điểm không phụ thuộc
   nhau), với goal cụ thể + mọi thứ item đã biết. Helper đó tự ghi
   `docs/history/<feature>/RESEARCH.md` (tích luỹ, không đè) và trả về
   `{clear, verify?, question?}` cho TỪNG điểm — never tự đi research trực
   tiếp thay cho nó.

4. **Tự phán.** Câu phải trả lời: đã đủ tự tin để làm chưa. Từ TOÀN BỘ finding thật vừa thu (không phải từ suy đoán
   hợp lý), làm theo đúng thứ tự, xong mới kết luận:
   1. Viết ra kết quả, tiêu chí xong, cách làm. Mỗi phần phải đoán là một nghi ngờ.
   2. Phán độ khó và `risk`. Rủi ro cao (mức cao nhất của `risk`, hoặc làm sai thì hậu quả nặng) tự nó không phải
      nghi ngờ, nhưng đòi bằng chứng cao hơn: chỉ ra được cách làm an toàn và đường lùi đã kiểm chứng, kèm bằng
      chứng của việc kiểm chứng. Thiếu một trong hai là một nghi ngờ.
   3. Tự phản biện: điều gì sai thì kết luận này sai? Tra được thì tra tiếp (bước 3).
   4. Còn lựa chọn chỉ owner quyết được là `unclear`, dù bằng chứng kỹ thuật đã đủ.

   Rồi kết luận:
   - **`clear`** — không còn nghi ngờ nào. Verify: lấy
     `verify` thật do `fgos-researching` đề xuất nếu có và item chưa có
     verify thật (một lệnh chạy được, không phải placeholder) của riêng
     nó — không tự chế một verify mới đè lên verify đã thật.
   - **`unclear`** — đã xem hết mọi điểm mở mà vẫn còn ít nhất một nghi ngờ (kể cả bằng chứng mâu thuẫn
     nhau). Missing point: nêu đúng câu cần hỏi, để `shape` hỏi được ngay, và
     trích dẫn lại bằng chứng đã có (để không phải scout lại từ đầu) — không nêu chung chung. Trích dẫn theo
     self-contained citations (`../_shared/citation-format.md`).

   **Chỉ khi `clear`: phán luôn `size`/`rigor`/`kind`** —
   trên CÙNG bằng chứng của bước 3: câu footprint cấp bằng chứng đó, không
   cần vòng riêng cho classification.
   Tiêu chí phán `rigor`: độ nghiêm là hậu quả khi làm sai (blast radius,
   contract công khai, bảo mật, dữ liệu), **không phải** độ lớn việc.
   `size` là độ lớn, công sức (ước lượng, chia việc).
   Đọc vựng `kind`/`risk` từ `classification.kind` / `classification.risk`
   của `domains/<domain>/registry.yaml` (không hardcode mảng giá trị);
   `size` là `light`/`standard`/`heavy`; `rigor` là
   `low`/`standard`/`high`/`critical`. Một verdict `unclear` không trả
   classification — chưa đủ bằng chứng.

5. **Ghi verdict và trả về.** Ngay sau bước 4, không dừng lại chờ gì thêm.
   Không hỏi ai và không park item: `unclear` trả điểm còn thiếu và bằng chứng
   của nó cho caller, và caller đưa item sang `shape`.
   - **Được host dispatch** (worker chỉ đọc): trả field `discovery` trong result JSON đúng như prompt nêu, cạnh
     `verdict`; không ghi file, không gọi verb ghi nào. Field nào bắt buộc theo verdict: task-spec `judge-ambiguity`;
     `footprint` là các path lấy từ câu footprint ở bước 3, `valueFacts` là dòng `value-facts:` theo
     [`value-facts.md`](../_shared/value-facts.md). Thiếu một phần hoặc dùng từ lạ là chưa hoàn tất. Research chưa
     xong: `status: "blocked"`, `blocker` nói còn lại gì, không có `discovery`.
   - **Chạy trong session ghi được:** trả verdict kèm lý do ngắn; với `clear`
     thêm `verify` và `size`/`rigor`/`kind`/`risk` đã phán ở bước 4 (bỏ qua giá trị
     trùng với giá trị đã ghi).
   - **`clear`:** kết bằng dòng `value-facts:` theo
     [`value-facts.md`](../_shared/value-facts.md), hoặc tự ghi vào row theo
     file đó khi session ghi được. `unclear` không có dòng, không ghi.
   - Trả verdict về caller. Verdict `clear` bỏ qua `shape`, verdict `unclear` sang `shape`
   cho một người.

## Red flags

- tự đi research trực tiếp thay vì gọi helper `fgos-researching`, hoặc phán `clear` từ suy đoán hợp lý
- phán khi chưa chạy câu footprint, hoặc phán classification cho một verdict `unclear`
- gọi research chưa xong là `unclear`
- chèn thẳng `title`/`description` chưa quote vào lệnh shell

Violating the letter of the rules is violating the spirit of the rules.

Verdict tự phán, tự ghi, đã trả về: caller đưa item sang `planning` (verdict
`clear`) hoặc `shape` (verdict `unclear`). Không cần bàn giao thêm gì.
