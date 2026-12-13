---
id: p-ydoixpsy37
title: Hậu kiểm (post-hoc audit) bộ task đã tách module boundary cho merge cluster của fgOS, đã merge xong
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Hậu kiểm (post-hoc audit) bộ task đã tách module boundary cho merge cluster của fgOS, đã merge xong vào main — và fix trực tiếp nếu tìm ra bug thật.

Phạm vi lớp 1 (tsk-49i, đã audit 1 lần sạch): tách 5 cạnh import state/->runner/, gộp Iron Law check, tách tầng use-case src/verbs/merge/*.mjs. Report gốc: plans/reports/from-execution-to-final-review-260815-1616-tsk-49i-parent-branch-regression-audit-report.md

Phạm vi lớp 2 (CHƯA audit độc lập, trọng tâm): port logic tsk-1y6-1 (Iron Law scoped to trunk boundary, ironLaw.level) vào kiến trúc use-case mới lúc merge tsk-49i vào main -- conflict tại bin/fgos.mjs's case 'approve'/'sync-root'/'merge'. Checklist: plans/reports/from-execution-to-final-review-260815-2209-tsk-49i-iron-law-port-followup-audit-report.md

SHA tham chiếu: main hiện tại = bf8d6fb9b476ee7b3988d09943c75a4463441b3d. Lớp 1 trước port = 7c8108df9d2be8d51bd237d83cc5e432ea33a5ec. Sau port (merge commit) = 5f4005fa945877c7a6b249f44891b465dda48aaf. main gốc tự viết lớp 2 (tham chiếu đối chiếu) = d694a7d2737c0a43cab2e62399243726078b109e. main tip trước merge = ede5994b5c11873c6f8a6fd57a7a9b8a874f8c6d.

Việc: (1) đọc 2 report trên, đừng làm lại. (2) đối chiếu 6 file lớp 2 (src/verbs/merge/iron-law-level.mjs, approve.mjs, sync-root.mjs, merge.mjs, CHANGELOG.md, docs/architecture-manifest.json) với bản gốc d694a7d2 -- tương đương ngữ nghĩa, đúng discriminator từng call site (resolveRoot(view,id)===id cho approve, !item.parent cho sync-root -- khác nhau có chủ ý), message refusal/warn đúng chữ. (3) quét d694a7d2 có đụng file nào khác ngoài bin/fgos.mjs mà lớp 2 bỏ sót (vd src/setup/checks.mjs's ensureSharedConfigDefaults có phụ thuộc readIronLawLevel không). (4) xác minh .fgos/ sạch trong merge commit 5f4005fa (git show --stat so với ede5994b phải rỗng). (5) npm test phải xanh thật, tự chạy lại. (6) bug thật thì fix ngay trong nhánh của item này, test lại, commit.

Ràng buộc: KHÔNG động vào tsk-49i/tsk-1y6-1 hay item delivered/retrospective khác -- đã tiêu thụ xong cửa approve. Bug tìm được fix trong nhánh của CHÍNH item mới này, không cherry-pick ngược, không đụng worktree cũ tsk-49i (.claude/worktrees/tsk-49i-j2D6lz -- bỏ qua). npm test là proof bắt buộc. Không tìm ra bug thật thì verify vẫn phải có npm test xanh + evidence cụ thể (file:line, lệnh đã chạy), không tự khai đã audit suông.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-bc7
old status: blocked
kind: bug
deps: none
refs: none
