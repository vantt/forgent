---
id: p-7mgq6ic5dx
title: Dispatch không biết model nào THẬT SỰ đã chạy -- chỉ biết model đã YÊU CẦU, nên toàn bộ kinh tế…
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Dispatch không biết model nào THẬT SỰ đã chạy -- chỉ biết model đã YÊU CẦU, nên toàn bộ kinh tế "model rẻ làm việc" đang dựa trên giả định không kiểm được. Học deriveEconomics của beehive: hệ tự khai mức tin của chính nó thay vì im lặng giả định đúng.

== VẤN ĐỀ THẬT ==

fgOS resolve model qua modelForTier/rigorOverrides rồi truyền vào args của executor ({model} trong invocations[].args). Kết quả execute trả về field model/provider -- nhưng đó là thứ ta YÊU CẦU, không phải thứ đã CHẠY. Nếu agy (hoặc bất kỳ provider cli-spawn nào) âm thầm rơi về model khác -- hết quota, tên model sai, fallback nội bộ, cờ bị bỏ qua -- fgOS không có đường nào biết. Event executor.dispatch ghi lại model đã yêu cầu, nên cả audit trail cũng mang cùng giả định đó.

Vì sao đây không phải chuyện nhỏ: D2 của docs/history/dispatch-activation-and-handoff-redesign/CONTEXT.md (phân vai theo trí tuệ -- model mạnh planning/split, model rẻ thực thi) là mô hình KINH TẾ của cả hệ dispatch. Nếu không đo được "model rẻ có thật sự làm việc không" thì không có cách nào biết mô hình đó đang lãi hay lỗ. Đây là lỗ hổng ĐO LƯỜNG, không phải lỗ hổng cơ chế -- cơ chế dispatch vẫn chạy đúng, chỉ là ta đang mù về chi phí thật.

== BEEHIVE ĐÃ LÀM GÌ (distill, ghi đủ để sau này không phải tra lại) ==

Nguồn: docs/distillery/sources/beehive.md muc dispatch-prepare-payload-builder (Seen: 05a131f), va checkout song /home/vantt/projects/beegog tag v2.7.0.

deriveEconomics là một phần của prepareDispatch() -- nơi duy nhất sinh payload cho mọi dispatch bee sở hữu (Agent / spawn_agent / Bash). Nó phân biệt BỐN mức tin, nguyên văn distill: "pinned / unverified / inherited-or-unknown / native-requested -- hệ thống tự khai mức tin của chính nó về việc dispatch có thật sự chạy đúng model không, thay vì giả định".

Đọc bốn mức đó theo nghĩa: (1) pinned = dispatch mang một hiện thân agent đã gắn cứng model, nên model chạy là xác định; (2) unverified = có khai model nhưng không có gì chứng minh nó được áp; (3) inherited-or-unknown = không khai gì, chạy dưới model mặc định của runtime -- đúng cái bug gốc beehive ghi lại: "dispatch trần âm thầm thừa hưởng model đắt nhất của phiên"; (4) native-requested = đường native, model do runtime tự quyết.

Bối cảnh vì sao họ cần nó: beehive vá lỗ theo hai nhịp. Nhịp 1 (model-guard-tier-transport) khai tier trong prompt -- không đủ. Nhịp 2 (pinned-tier-agent-types) nhận ra "khai tier trong prompt là chưa đủ, phải có HIỆN THÂN AGENT gắn model", và dispatch mang marker tier nhưng subagent_type "general-purpose" bị deny (generic-type-denied) vì type chung không mang danh tính tier nên sẽ chạy dưới model mặc định của runtime. deriveEconomics là thứ ghi lại, cho từng lần dispatch, ta đang đứng ở nhịp nào -- thay vì giả định luôn là nhịp 2.

Xác nhận còn sống ở v2.7.0: docs/knowledge/areas/workflow-state/dispatch.md mô tả "bee dispatch wave" trả về {wave, skipped, economics}; docs/knowledge/areas/advisor-protocol/slots-and-tiers.md nói prepare "emits the guard-conformant payload ... a dispatch id, and the economics block", và nguồn của nó ghi rõ "dispatch-prepare native branch + honest economics" (cell cnt-3). Tức đây không phải cơ chế đã bị bỏ, nó vẫn là một phần hợp đồng đầu ra của prepare sau hơn 1200 commit.

== VÌ SAO KHÔNG LÀM CÙNG tsk-2uf ==

Quyết định có ý thức, không phải bỏ sót. Ghi rõ ở đây để sau này không ai tưởng là quên: xây bốn mức tin TRƯỚC khi biết provider nói được gì là bịa tầng. Mức "pinned" chỉ có nghĩa nếu provider cho ta một cách gắn cứng model và một cách xác nhận nó đã áp -- đúng ẩn số mà tsk-1xm phải discovery (bề mặt permission/CLI thật của agy). Làm ngược thứ tự sẽ ra một enum 4 giá trị mà 3 giá trị không bao giờ phân biệt được trên thực tế.

== PHẠM VI, CẦN DISCOVERY THẬT TRƯỚC KHI LÀM ==

1. Provider có trả về model đã thật sự dùng không: agy/gemini có in ra model thật trong stdout/stderr, hay có cờ nào bắt nó khai không. Kiểm thật, không suy từ tài liệu.
2. Nếu KHÔNG có: mức tin cao nhất fgOS thành thật đạt được là gì -- có lẽ chỉ "requested, unverified" -- và ghi đúng như vậy, không tự nâng cấp thành "pinned".
3. Chỗ ghi: mở rộng payload của event executor.dispatch (logExecutorDispatch, src/runner/dispatch.mjs:1786) thêm một field mức tin, thay vì log riêng. Payload hiện có id/executorId/provider/command/model/baseCommit/headRef -- thêm vào đây thì mọi consumer sẵn có đọc được ngay.
4. Ai đọc: [ĐÍNH CHÍNH 2026-08-25, tsk-5x7] Tiền đề gốc của mục này SAI.
Nguyên văn cũ: "hiện KHÔNG có consumer nào đọc executor.dispatch (không
dashboard, không notification -- đã xác nhận khi làm tsk-3kl)". Thực tế đo
được: src/runner/attestation-guard.mjs (tsk-34o5) LÀ một consumer thật đang
sống -- nó readEvents(.fgos/events.jsonl), lọc type==="executor.dispatch"
theo payload.id, lấy bản ghi cuối (xử retry), rồi so baseCommit/headRef với
git state thật trước reap/return/approve. Hệ quả cho item này: (a) câu hỏi
"ghi trước đọc sau hay kèm đường đọc" phần lớn tự tan -- đường đọc đã có,
chỉ là nó đọc field khác; (b) XUẤT HIỆN một ràng buộc mới thay vào chỗ đó:
mở rộng payload phải THUẦN CỘNG THÊM, không được làm attestation-guard đỏ,
vì nó đang gác một invariant thật (halt khi attestation mâu thuẫn git,
skip khi thiếu). (c) attestation-guard cũng là tiền lệ đúng cho chính mức
tin mà item này muốn xây: nó đã phân biệt "mâu thuẫn" với "không biết"
thay vì gộp làm một.

== QUAN HỆ ==

- tsk-1xm (ranh giới ép bằng capability qua cờ CLI): CÙNG một ẩn số -- bề mặt CLI thật của agy. Nên làm tsk-1xm trước, discovery của nó trả lời luôn phần lớn câu 1 ở đây.
- tsk-2uf-1 (execute --work, builder đơn nhất): là chỗ tự nhiên để tính và ghi mức tin, vì builder là nơi duy nhất biết đầy đủ tier/model/provider/transport đã resolve. Không phải dependency cứng -- item này vẫn làm được sau, chỉ là sẽ phải chèn vào builder đó.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-492
old status: todo
kind: bug
deps: tsk-1xm
refs: none
Supervisor, 2026-12-25 on fg-server: two discovery rounds (case wf-run-1798160795138-9b6eea7a) ended blocked because a discovery worker may not run agy. The first half of the check is done: agy --help lists --model, --effort, --output-format (text, json, stream-json), --log-file and the subcommands models and usage; the help text names no option that reports the model that served a turn. Not run, because it spends account quota: one real headless turn with --output-format json and --log-file, to see whether the output or the log names the served model. A discovery worker cannot run that turn, so a repeat of the round cannot settle it.
