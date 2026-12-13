---
id: p-i26q2eirrt
title: Đăng ký pi thành runtime capacity của fgOS -- và dùng nó làm phép thử chứng minh hợp đồng worker…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Đăng ký pi thành một executor/runtime capacity của fgOS, để bất kỳ đơn vị thực thi nào muốn chạy trong môi trường kiểu pi đều làm được mà không phải đổi hợp đồng worker.

== Ý TƯỞNG ==

pi không phải "thêm một provider nữa". Nó là provider ĐẦU TIÊN có thể thoả CẢ BA thứ mà thiết kế dispatch của ta vừa chốt nhưng chưa có ai thi hành được:
 1. nạp thẳng hợp đồng worker của fgOS, không cần dịch;
 2. nhận allowlist năng lực qua cờ CLI (ranh giới ép bằng capability, không bằng prose);
 3. trả về kênh có cấu trúc thay vì để ta grep token trong prose.

Nên đây là "capacity injects năng lực": đơn vị thực thi vẫn là work item/ad-hoc task như cũ, hợp đồng worker vẫn là một, chỉ có runtime bên dưới đổi -- và runtime đó cung cấp thêm năng lực mà agy hiện không có.

== BẰNG CHỨNG (docs/distillery/sources/pi.md, chưng cất e5dde9a 2026-08-18) ==

(1) pi ĐỌC ĐƯỢC .agents/skills CỦA TA, KHÔNG CẦN DỊCH -- muc skill-locations-and-discovery: skill nạp từ project ".agents/skills/ walking up to git root (only after project trust)", và Notable ghi rõ nó "explicitly supports pulling in Claude Code or OpenAI Codex skill directories unmodified via settings.json ('skills': ['~/.claude/skills', '~/.codex/skills']), rather than requiring format conversion". Muc agent-skills-standard-lenient: pi nới đúng một luật của chuẩn Agent Skills (name frontmatter không cần khớp tên thư mục) và tự khai lý do là để phục vụ "shared skill directories used across multiple agent harnesses". Tức pi được thiết kế để làm consumer skill xuyên-harness. .agents/skills là nguồn canonical của fgOS (tsk-1qi) nên hợp đồng worker của tsk-2uf-2 nằm sẵn đúng chỗ pi biết đọc.

(2) ALLOWLIST NĂNG LỰC QUA CỜ -- muc built-in-tool-set: bốn tool mặc định (read/write/edit/bash) cộng ba tool read-only opt-in (grep/find/ls); cờ --tools/-t là allowlist NGHIÊM (thay cả bề mặt tool, gồm cả extension/custom tool), --exclude-tools/-xt để lọc, --no-builtin-tools/-nbt bỏ built-in mà giữ extension/SDK tool, --no-tools/-nt bỏ hết. Read-only mode là công thức có tài liệu: "pi --tools read,grep,find,ls -p 'Review the code'". Đây chính là cơ chế tsk-1xm cần, và pi là bằng chứng sống rằng agent cli-spawn-shaped LÀM ĐƯỢC.

(3) KÊNH TRẢ VỀ CÓ CẤU TRÚC -- muc four-run-modes: một binary bốn chế độ (interactive TUI / print -p one-shot / --mode json event stream / --mode rpc JSONL stdin-stdout), tất cả là lớp trình bày mỏng trên CÙNG createAgentSessionRuntime(). Muc json-event-stream-mode: --mode json phát cùng bộ AgentSessionEvent như rpc, dạng JSON lines, và message_update cố ý bỏ snapshot tích luỹ để mỗi event có kích thước tuyến tính (consumer tự dựng lại bằng contentIndex+delta). Muc rpc-mode-jsonl-protocol: framing JSONL nghiêm, LF-only, và CẢNH BÁO thật là Node readline KHÔNG tuân thủ vì nó tách cả U+2028/U+2029 -- hai ký tự hợp lệ bên trong chuỗi JSON; "success:true" nghĩa là đã nhận/xếp hàng, KHÔNG phải đã xong.

(4) TRUST GATE HỢP VỚI DISPATCH HEADLESS -- muc project-trust-gate: project-local extension/settings chỉ nạp SAU khi trust; defaultProjectTrust (ask/always/never) điều khiển fallback cho chế độ không tương tác (-p/json/rpc không có prompt); --approve/--no-approve override một lần chạy. Tức dispatch headless của ta có đường khai trust tường minh thay vì treo.

(5) RANH GIỚI TRUNG THỰC -- muc explicit-no-sandbox-stance: pi KHÔNG có sandbox nội bộ, và tài liệu security của họ lập luận rằng một sandbox nửa vời còn tệ hơn không có ("easy to misunderstand as a security boundary while still depending on the host shell, filesystem, package managers, credentials, and extension code"); cô lập thật phải ở tầng OS/VM/container (muc three-containerization-patterns: Gondolin micro-VM / Docker / OpenShell, trong đó chỉ OpenShell giữ được API key NGOÀI ranh giới cô lập bằng cách route inference qua gateway). Đọc cùng tsk-49o (sandbox mức OS của fgOS): pi xác nhận hướng của tsk-49o là đúng, và --tools là lớp trong, không thay thế được lớp ngoài.

== PHẠM VI ==

1. Xác minh sống trước: cài pi (@earendil-works/pi-coding-agent, npm), chạy thật một lần với --tools hẹp + --mode json trên một task vứt đi, đọc event stream ra. KHÔNG khai config trước khi thấy nó chạy.
2. Khai executor `pi` trong .fgos/config.json qua ĐÚNG cửa fgos setup configDefault (ADR0020 strip .fgos/ khỏi worktree; xem tsk-2uf-3 làm mẫu) -- kind agent, invocations[].via cli, args mang --tools <allowlist> và chế độ trả về.
3. Quyết allowlist tối thiểu cho một worker thi hành hợp đồng: đủ đọc/ghi trong footprint, chạy verify, commit -- không rộng hơn.
4. Nối kênh trả về: nếu dùng --mode json thì parser phải LF-only và KHÔNG dùng Node readline (bẫy U+2028/U+2029 ở trên).
5. Ghi tài liệu: pi là runtime tham chiếu cho hợp đồng worker -- provider đầu tiên thoả cả ba năng lực.

== VAI TRÒ LỚN NHẤT: PHÉP THỬ CỦA D4 (lý do nối deps sau tsk-2uf-2) ==

Giá trị lớn nhất của item này KHÔNG phải --tools hay --mode json. Nó là chỗ CHỨNG MINH D4.

D4 (docs/history/dispatch-activation-and-handoff-redesign/CONTEXT.md) khai hợp đồng worker là "cấu trúc tổng quát, nội dung của coding", và tsk-2uf-2 viết hợp đồng đó là "trung tính với provider". Với đúng MỘT provider (agy), "trung tính với provider" là một LỜI KHẲNG ĐỊNH, không phải một tính chất đã chứng minh. Provider thứ hai mới biến nó thành sự thật.

Và nếu hoá ra nó KHÔNG trung tính -- hợp đồng lén dựa vào thứ chỉ Claude/agy có -- ta muốn biết SỚM, lúc hợp đồng còn đúng một consumer và còn dễ sửa, chứ không phải sau khi đã có ba consumer bám vào.

pi là phép thử rẻ bất thường cho việc đó, vì nó đọc thẳng project .agents/skills đi ngược lên git root -- đúng nơi hợp đồng của tsk-2uf-2 sẽ nằm. Không phải viết adapter, không phải dịch format, không phải dựng môi trường riêng.

Hình dạng phép thử: chạy pi trên CHÍNH hợp đồng đó, với một item vứt đi (kiểu chore, verify "true"), rồi đọc kết quả từ evidence thật trong .fgos/events.jsonl -- cùng khuôn smoke-test mà docs/how-to/write-verify-for-a-skill-prose-change.md đã ghim cho thay đổi skill-prose ("verify không bao giờ chứng minh được prose chạy đúng lúc runtime -- smoke test thật và event log mới sở hữu phần đó").
 - XANH: D4 được chứng minh, hợp đồng thật sự trung tính, và fgOS có provider thứ hai chạy được nguyên trạng.
 - ĐỎ: chỉ ra chính xác chỗ hợp đồng đang lệ thuộc runtime cụ thể -- đó là kết quả CÓ GIÁ TRỊ, không phải thất bại, và là lý do phép thử phải chạy sớm.

Phụ phẩm: discovery của item này trả lời luôn phần lớn câu hỏi của tsk-1xm (allowlist năng lực qua cờ CLI khả thi tới đâu cho một agent cli-spawn-shaped) và cho tsk-492 nguồn sự thật đầu tiên về "model nào THẬT SỰ chạy".

Vì vậy deps = tsk-2uf-2: phải có hợp đồng thật rồi mới thử được nó.

== QUAN HỆ ==

- tsk-2uf-2 (hợp đồng worker): DEPENDENCY CỨNG, đã nối. pi là runtime thứ hai nạp

(truncated at import)

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-47r
old status: blocked
kind: feature
deps: tsk-2uf-2
refs: none
