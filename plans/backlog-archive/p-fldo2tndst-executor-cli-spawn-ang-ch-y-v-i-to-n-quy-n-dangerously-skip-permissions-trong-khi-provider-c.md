---
id: p-fldo2tndst
title: Executor cli-spawn đang chạy với toàn quyền (--dangerously-skip-permissions) trong khi provider có…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Executor cli-spawn đang chạy với toàn quyền (--dangerously-skip-permissions) trong khi provider có thể diễn đạt được allowlist năng lực qua chính cờ CLI -- ranh giới worker đang dựa vào prose thay vì capability.

Bằng chứng: .fgos/config.json khai executor agy với args ["-p","{prompt}","--dangerously-skip-permissions","--new-project","--model","{model}"]. Cờ đó tắt hẳn lớp permission của provider, nên mọi dispatch out-of-process hôm nay chạy với toàn quyền tiến trình, và thứ duy nhất giữ worker trong khuôn là câu dặn trong prompt (ranh giới là footprint).

Vì sao đây là gap thật chứ không phải lựa chọn: upstream beehive đã ghim nguyên tắc 'ranh giới ép bằng CAPABILITY, không bằng câu dặn' (docs/distillery/sources/beehive.md, pinned-tier-agent-types / read-only-analyst-fanout) nhưng cơ chế của họ là tools: trong frontmatter subagent native của Claude, nên trước đây fgOS kết luận không áp dụng được cho executor cli-spawn. Upstream pi (docs/distillery/sources/pi.md, e5dde9a, muc built-in-tool-set) lat lai ket luan do: mot agent cli-spawn-shaped VAN nhan duoc allowlist qua co CLI -- 'pi --tools read,grep,find,ls -p "Review the code"' la mot worker read-only ep bang chinh tien trinh. fgOS da co san dung cai xe do: invocations[].args la mang template per-executor.

Phạm vi cần discovery THẬT trước khi làm, không giả định: (1) agy có bề mặt permission nào diễn đạt được allowlist không -- chính sự tồn tại của cờ --dangerously-skip-permissions hàm ý có một lớp đang bị tắt, nhưng chưa ai kiểm bề mặt thật của nó; (2) nếu có thì allowlist tối thiểu đủ cho một worker thi hành hợp đồng là gì (đọc/ghi trong footprint, chạy verify, commit) mà không mở rộng hơn; (3) nếu agy không diễn đạt được thì ghi nhận trung thực là provider-limitation và để nguyên, không bịa lớp giả.

KHÔNG trùng tsk-49o: item đó là sandbox mức OS (bubblewrap/firejail/sandbox-exec) và tự khai là 'defense-in-depth on top of allowedTools' -- tức nó GIA DINH lop allowlist da ton tai. Lop do chinh la thu dang thieu, va la tien de cua tsk-49o.

Liên quan (không phải dependency cứng): tsk-2uf-2 viết hợp đồng worker với ranh giới footprint bằng prose; item này làm cho ranh giới đó được ép bằng máy thay vì chỉ được mô tả. Hai việc khác cơ chế và khác file hoàn toàn (config executor args vs skill prose + seam registry).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1xm
old status: blocked
kind: feature
deps: none
refs: none
