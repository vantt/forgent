---
id: p-iedx7hgev5
title: scripts/fgos-shell-integration.sh's fgos() shell function resolves $root (git rev-parse…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

scripts/fgos-shell-integration.sh's fgos() shell function resolves $root (git rev-parse --path-format=absolute --git-common-dir + dirname) rồi gọi node "$root/bin/fgos.mjs" "$@" nhưng KHÔNG tự append --dir "$root" khi caller không truyền -- buộc mọi skill doc site tự làm lại việc resolve+truyền --dir bằng tay, đúng cái pattern (root=$(...) rồi node ... --dir "$root" trong CÙNG 1 compound command) mà worktree-isolation guard hay chặn ("too complex to verify... break it into plain separate commands"). Xác nhận: grep "root=$(git rev-parse" trong .agents/skills/ ra 21 file/nhiều chục call site đang dạy đúng pattern này. Gặp friction này >10 lần trong 1 phiên làm việc gần đây (tsk-3av's session) và lại gặp thêm nhiều lần trong đợt driving song song 4 item hôm nay (tsk-1am/tsk-13r/tsk-3ps/tsk-5zi).

Đề xuất (đã được Opus advisor verify code thật trước khi đề xuất, ROI cao nhất trong 1 danh sách nhiều đề xuất khác): sửa fgos() trong scripts/fgos-shell-integration.sh để tự append --dir "$root" khi caller không truyền cờ đó, rồi rewrite các doc site liên quan (21 file trong .agents/skills/) thành lệnh phẳng 1 dòng (vd "fgos list --id <id> --json" thay vì 2 bước root=$(...) + node ... --dir). KHÔNG vi phạm D5 (docs/history/... D5 cấm CLI tự git-resolve ngược lên) -- wrapper vẫn truyền --dir tường minh, bin/fgos.mjs vẫn không tự đoán gì. Rủi ro cần lường: chỉ append khi caller thật sự không truyền --dir (đừng ghi đè 1 giá trị --dir khác caller cố ý truyền, vd multi-repo/nested install case) -- cần test đúng case đó trước khi coi là xong.

Kèm theo, doc hoá scripts/write-wrapper-script.mjs (đã tồn tại sẵn, nhận --command/--dir/--name, in ra path script) -- hiện không ai biết nó tồn tại, nhiều session (kể cả chính tôi 2 lần) tự viết wrapper script tay từ đầu mỗi khi cần né guard cho lệnh dài/có $(cat file).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-577p
old status: blocked
kind: bug
deps: none
refs: none
