---
id: p-facyj76gb4
title: Cập nhật narrative "Lớp còn thiếu" của D0026 trong docs/specs/runner.md sau khi 4/5 pha đã…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cập nhật narrative "Lớp còn thiếu" của D0026 trong docs/specs/runner.md sau khi 4/5 pha đã delivered + cross-link dispatch-control-plane-redesign.md

Kind: bug (docs accuracy — narrative mô tả gap không theo kịp 4 work item đã done mà chính nó liệt kê)
Risk: standard (docs-only, không sửa code/logic dispatch)

## Vấn đề

docs/specs/runner.md dòng 1787-1810 (mục "Lớp còn thiếu — LLM đủ thông
minh để tự nhận ra khi nào dùng nhánh nào") mở đầu: "Hôm nay CHƯA có lớp
quyết định nào tự động áp quy tắc 1-4 ở trên" — nhưng ngay bên dưới, cùng
file, dòng 1852-1868 ("Kế hoạch triển khai 5 pha") tự liệt kê 5 tsk-id mà
trạng thái thật (tra qua fgos state) là:

- tsk-1ni: done (Pha 1)
- tsk-27y: done (Pha 2 — caller-supplied verdict protocol)
- tsk-53h: done (Pha 3 — shared helper phát hiện native-vs-cli/spawn,
  hiện thân là src/runner/dispatch/mechanism.mjs's decideDispatchMechanism/
  decideExecutorDispatchMechanism, expose qua `node src/runner/dispatch.mjs
  decide` — cổng BẮT BUỘC cho mọi dispatch trong repo này hôm nay theo
  AGENTS.md's mục Dispatch, enforce bởi 1 PreToolUse hook)
- tsk-3ik: done (Pha 4 — hợp nhất capacities.<id> config-dispatch với lời
  gọi Task tool trực tiếp)
- tsk-6db: todo, NHƯNG tự ghi chú "deferred, low priority, YAGNI — no
  concrete consumer yet" (Pha 5 — mở rộng native detection sang agy)

4/5 pha đã xong, chỉ Pha 5 còn mở — và Pha 5 mở CÓ CHỦ ĐÍCH (đã ghi rõ
trong chính plan), không phải bị bỏ quên. Đoạn mở đầu "CHƯA có lớp quyết
định" vì vậy stale, dẫn người đọc (kể cả review độc lập gần đây) hiểu sai
là toàn bộ gap còn treo nguyên.

Thêm vào đó, cái ĐÃ build (tsk-53h/tsk-3ik) là 1 BẢN THU HẸP có chủ đích
so với tầm nhìn gốc của D0026 (LLM tự phán 4 yếu tố: capacity có cần soul/
có native mechanism/config có ép cli-spawn/có đáng dùng native vì lý do cô
lập-tài-nguyên) — thực tế build ra: 3 yếu tố đầu giải quyết CƠ HỌC tại
thời điểm cấu hình (agentType-shaped vs command-shaped, D0033's cli-spawn-
shaped-luôn-thắng), chỉ còn đúng 1 yếu tố runtime thật sự cần phán đoán
("tôi có đang là soul sống, có Task tool sẵn không") được thu hẹp thành 1
flag tự khai của LLM gọi (--has-live-task-access, self-declaration, never
probed/guessed). Đây là quyết định hợp lý, đã ship — nhưng chưa từng được
NÓI THẲNG là "bản thu hẹp có chủ đích", đọc narrative gốc dễ hiểu lầm còn
thiếu 1 lớp AI-judgment phức tạp hơn thực tế cần.

docs/architect/dispatch-control-plane-redesign.md (2026-08-26, doc kiến
trúc mới nhất) nhắc tới chính cơ chế `decide` trong Problem Statement
("a `decide` command that chooses whether a target should run native/
in-process or out-of-process" — liệt kê như 1 mảnh sẵn có) nhưng KHÔNG
cross-reference lại D0026/tsk-1ni/27y/53h/3ik/6db hay nói rõ `decide`
chính là thứ đóng gap D0026 — 0 hit khi grep các tsk-id này trong file.
Người đọc redesign doc mới không có cách biết lịch sử này, dễ tưởng gap
D0026 là 1 vấn đề riêng, chưa động tới.

## Việc cần làm

1. Tra lại 1 lần nữa (không tin số liệu trong item này là còn đúng tại
   lúc thực thi) trạng thái thật của tsk-1ni/27y/53h/3ik/6db qua fgos
   state/show — xác nhận đúng vẫn 4 done + 1 deferred, hoặc cập nhật nếu
   đã đổi.
2. Sửa đoạn mở đầu docs/specs/runner.md dòng ~1789 ("Hôm nay CHƯA có lớp
   quyết định...") — đổi thì (tense) phản ánh đúng: gap ĐÃ có lớp quyết
   định cơ học + self-declaration protocol qua 4 pha done, chỉ còn Pha 5
   (agy) hoãn có chủ đích. KHÔNG xoá phần mô tả tầm nhìn gốc 4-yếu-tố (vẫn
   có giá trị lịch sử/tài liệu) — chỉ sửa để không đọc như "còn treo
   nguyên".
3. Thêm 1 dòng làm rõ: cái đã build là bản THU HẸP có chủ đích (3 yếu tố
   cơ học tại config-time + 1 self-declaration flag), không phải bản đầy
   đủ 4-yếu-tố LLM-judgment nguyên gốc — trỏ thẳng tới
   src/runner/dispatch/mechanism.mjs's decideDispatchMechanism/
   decideExecutorDispatchMechanism làm bằng chứng.
4. Bảng "Kế hoạch triển khai 5 pha" (dòng ~1852-1868) — thêm 1 cột/ghi chú
   trạng thái (done/deferred) cho từng pha, để bảng tự đủ thông tin, không
   cần người đọc tự tra state riêng.
5. docs/architect/dispatch-control-plane-redesign.md's Problem Statement
   (dòng ~15, bullet "a `decide` command...") — thêm 1 cụm ngắn cross-
   reference sang docs/specs/runner.md's mục D0026 "Lớp còn thiếu" (đường
   dẫn + tên mục), nêu rõ `decide` chính là kết quả của 4 pha D0026 đã
   done, Pha 5 (agy) là phần duy nhất còn mở, cố ý hoãn.

## Acceptance criteria

- docs/specs/runner.md's mục "Lớp còn thiếu" không còn đọc như gap hoàn
  toàn chưa xây — phản ánh đúng 4/5 pha done + lý do Pha 5 hoãn.
- Bảng 5 pha có trạng thái tường minh cho từng dòng.
- dispatch-control-plane-redesign.md's Problem Statement có tối thiểu 1
  câu trỏ ngược sang lịch sử D0026 + trạng thái thật.
- Không đổi bất kỳ quyết định/logic dispatch nào — thuần cập nhật
  narrative cho khớp thực tế đã ship.
- Không mở lại debate Pha 5 (agy) — giữ nguyên trạng thái deferred/YAGNI
  đã chốt, chỉ phản ánh đúng nó trong doc.

## Verify

Đọc lại 2 file sau khi sửa, xác nhận không còn câu nào đọc như "gap còn
treo nguyên" trong khi 4/5 pha đã done; không cần chạy test (docs-only).

## Footprint

docs/specs/runner.md
docs/architect/dispatch-control-plane-redesign.md

## Original submission context (superseded framing, kept for evidence trail)

D0026/Native-First Dispatch Doctrine ghi rõ còn thiếu một lớp quyết định
tự động áp rule 1-4, đặc biệt phát hiện caller đang là soul sống cùng
provider hay không trước khi chọn native vs cli/spawn. Quyết định sau đó
(0033, 0034, DispatchPlan redesign) đã thu hẹp/canonical hóa dispatch —
việc cần làm ở trên đã cụ thể hóa thành: viết rõ trong docs rằng gap đã
được đóng qua 4/5 pha done (thu hẹp có chủ đích) + Pha 5 hoãn có chủ đích,
không phải một debate "supersede vs defer" trừu tượng nữa.

Additional evidence từ lần scan đầu:
- Current contract: docs/how-to/wire-a-skill-through-the-native-vs-cli-spawn-dispatch-decision.md:33
  nói --has-live-task-access là self-declaration, không env probe.
- Current mechanism code: src/runner/dispatch/mechanism.mjs:14 nhận
  hasLiveTaskAccess như input.

## Legacy verify command (grep sweep — dùng để double-check không sót câu văn stale)

rg -n "CHƯA có lớp quyết định|has-live-task-access|live Task access|soul sống|Native-First" docs src/runner/dispatch
-- mọi hit nên nói nhất quán: đã đóng qua 4/5 pha done, hay đang là caller
contract hiện hành, hay Pha 5 hoãn có chủ đích.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-17m
old status: blocked
kind: bug
deps: none
refs: tsk-1ht
