---
id: p-zm5hfmxptn
title: Dispatch không xác minh worker ghi trong cwd của nó -- nửa phát hiện đã làm (819a61e5), còn nửa…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Dispatch xác minh worker LÀM XONG, nhưng không xác minh LÀM Ở ĐÂU. Round settle khi worker ghi result file của chính nó — điều đó chứng minh worker có làm, không chứng minh nó làm trong workspace được giao.

ĐO ĐƯỢC (2026-09-07): dispatch fgos-coding-implement qua agy-herdr, giao worktree .claude/worktrees/tsk-1fp-2-OmCN4o. agy khai "settled" với evidenceRefs liệt kê 4 file. Bốn file đó không có trong worktree — chúng nằm trong MAIN CHECKOUT, trên nhánh group-thinking-plan-loop của track khác. Tổng cộng 4 file tạo mới + 2 file tracked bị sửa (docs/architecture-manifest.json thêm 2 dòng).

Harness không sai: herdr agent get và fgos dispatch show-run đều báo cwd của agent là worktree. agy tự đi ra ngoài cwd của nó. Đây là lần thứ hai — lần trước đã ghi nhận "agy ignored spawn cwd once, committed to an unrelated claimed item's branch instead".

HẬU QUẢ THẬT, KHÔNG PHẢI GIẢ ĐỊNH (2026-09-08): hai dòng manifest lọt qua khâu giải xung đột của merge group-thinking-plan-loop vào main. Chúng phá vỡ bất biến 1:1 disk<->row và one-way-import-direction (test/architecture.test.mjs) — hai regression thật vào main. Một phiên khác phải truy ra và sửa ở commit 5b965b0a, mô tả nó là "stale uncommitted local cruft" mà không biết nguồn gốc.

ĐÃ LÀM — nửa PHÁT HIỆN (commit 819a61e5): cả hai cửa dispatch so dirty paths của repo root trước/sau vòng chạy; round khai settled mà có đường dẫn ngoài workspace xuất hiện thì bị từ chối với errorClass worktree-fail, reason wrote-outside-workspace, và nêu đích danh đường dẫn. Đường dẫn tại/dưới workspace không tính (fgOS đặt worktree BÊN TRONG repo root); dirt có sẵn trước round không đổ cho worker. Đây là bằng chứng chứ không phải chứng minh — repo root là cây sống, phiên khác có thể làm bẩn — nên lời từ chối nói quan sát được gì, không khẳng định ai làm.

CÒN LẠI — nửa NGĂN CHẶN: làm cho worker KHÔNG THỂ ghi ra ngoài, thay vì chỉ bắt được sau. Đã đo khả thi (docs/architect/agent-coordination/verification/visibility-herdr/proofs/2026-09-08-bwrap/):
- bwrap confine được nhưng herdr TỪ CHỐI pane (agent_pane_busy) — bwrap phải fork nên pid shell lệch khỏi pid herdr ghi nhận; có đối chứng: pane thường match True, pane bwrap match False.
- unshare --mount --map-root-user confine tương đương VÀ giữ nguyên pid; herdr nhận pane, agy đạt agent_status "idle" bên trong.
- Cạm bẫy đã đo: --tmpfs /tmp đặt sau bind sẽ XOÁ HOME riêng của worker (createWorkerHome đặt HOME dưới os.tmpdir()); bind mount kế thừa cờ ro nên phải remount,bind,rw riêng một bước, thiếu nó thì mọi thứ read-only và trông như "confinement hoạt động".

Chưa đo: agy có làm được việc thật trong namespace không (mới tới bước khởi động), provider khác, landlock (kernel có bật), và read isolation (cả hai cách đều để toàn bộ filesystem ĐỌC được).

Liên quan: tsk-40v (executors.claude-bwrap/agy-bwrap chỉ tồn tại dạng working-tree, đường dẫn hardcode, đang là cli-spawn headless).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4hew
old status: todo
kind: bug
deps: none
refs: none
