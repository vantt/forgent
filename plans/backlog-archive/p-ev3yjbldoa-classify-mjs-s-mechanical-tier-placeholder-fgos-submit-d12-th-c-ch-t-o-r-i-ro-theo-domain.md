---
id: p-ev3yjbldoa
title: classify.mjs's mechanical tier placeholder (fgos submit, D12) thực chất đo rủi ro-theo-domain…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

classify.mjs's mechanical tier placeholder (fgos submit, D12) thực chất đo rủi ro-theo-domain (HEAVY_KEYWORDS: security/auth/payment/migration/data-loss/irreversible/credentials/encryption/external-system/bypass-validation/audit — src/intake/risk-keywords.mjs) và quy mô-nhỏ (LIGHT_KEYWORDS: typo/docs/rename/formatting), không đo công sức/quy mô thật. risk = tier (classify.mjs:98, D5) vì cả hai cùng một tín hiệu HEAVY_KEYWORDS, không phải hai khái niệm bị gộp nhầm. Hệ quả: một refactor lớn nhưng an toàn (vd đổi 50 file test helper, không chạm domain nhạy cảm) ra tier:standard dù quy mô lớn; một sửa một dòng nhưng nhắc 'auth' ra tier:heavy dù quy mô nhỏ. D12 nói đây chỉ là placeholder, fgos-coding-discovering phán lại thật từ bằng chứng ở Discovery -- nhưng câu hỏi mở: có nên cải thiện placeholder cơ học này (tách tín hiệu quy-mô khỏi tín hiệu rủi ro-domain thay vì để tier gánh cả hai), hay giữ nguyên vì luôn được Discovery sửa lại nên placeholder không cần chính xác? Tìm thấy khi thảo luận tsk-34n (capability/capacity remodel) -- không liên quan, tách riêng.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-41b2
old status: todo
kind: bug
deps: none
refs: none
