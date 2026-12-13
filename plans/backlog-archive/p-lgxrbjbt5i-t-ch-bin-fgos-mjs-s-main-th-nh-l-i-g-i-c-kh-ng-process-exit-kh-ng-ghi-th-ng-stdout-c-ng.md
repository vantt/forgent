---
id: p-lgxrbjbt5i
title: Tách bin/fgos.mjs's main() thành lõi gọi-được (không process.exit()/không ghi thẳng stdout) cộng…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Tách bin/fgos.mjs's main() thành lõi gọi-được (không process.exit()/không ghi thẳng stdout) cộng CLI wrapper mỏng, để test/cli+test/setup's run() helper gọi in-process thay vì spawn subprocess thật. Bối cảnh (tsk-25b D5): mỗi lần fgos <verb> spawn thật tốn ~155ms (24ms Node startup + ~46ms load bin/fgos.mjs's 66 import, riêng src/state/store.mjs không lazy-load được vì mọi verb đều cần), test/cli+test/setup có ~1468 lần gọi run() -> ~230s CPU chỉ từ chi phí spawn, trần thật của npm test giờ là tổng CPU/16 core chứ không còn là 1 file chậm nhất. Đây là lý do D4's ngưỡng tuyệt đối 68s không còn đạt được dù đã chẻ hết mọi file lớn. Rủi ro cao: đụng điểm vào của TOÀN hệ thống (không chỉ test) -- ~30 verb, phải verify từng verb cho output byte-identical qua cả 2 đường (CLI thật vs in-process). Quy mô nhiều giờ/nhiều phiên, cần plan+validate riêng trước khi làm, không phải quyết định vội trong 1 phiên. Xem docs/history/tsk-25b-test-wallclock-split/CONTEXT.md D5 cho số đo đầy đủ.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5fp
old status: todo
kind: docs
deps: none
refs: none
