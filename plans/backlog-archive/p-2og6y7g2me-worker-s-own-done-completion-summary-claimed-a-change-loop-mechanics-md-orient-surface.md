---
id: p-2og6y7g2me
title: Worker's own [DONE] completion summary claimed a change (loop-mechanics.md Orient-surface…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Worker's own [DONE] completion summary claimed a change (loop-mechanics.md Orient-surface insertion across 3 mirrored skill files) that its actual committed diff did not contain -- distinct from tsk-4oq/tsk-5gd (missing [DONE]/[BLOCKED] token entirely): here the literal [DONE] token WAS present and correctly formatted, but the accompanying prose summary listing what was delivered included an item never reflected in git show --stat on the worker's own commit. Confirmed live 2026-08-20 driving tsk-1el: dispatched fgos-coding-implement out-of-process via agy/gemini-3.6-flash-medium with an explicit 7-step directive (docs/history/postland-drift-consumer/plan.md). Worker's stdout summary claimed step 5-6 (Integrated postLandDrift check into Step 1 of loop-mechanics.md across all mirrored skill locations) was done; the real commit (b2706954) touched only 7 files, none of them loop-mechanics.md anywhere. Driver (me) caught this only by independently running git show --stat <commit> rather than trusting the worker's own narrative -- coding-worker-contract.md's your own say-so is never trusted on its own already anticipates re-verification is needed, but there is no cheap, mechanical way for a driver to check narrative-vs-diff agreement short of manually re-reading the full stat output against every claimed deliverable line by line. Root cause direction (not locked): either the model's own summary-writing pass drifts from what it actually executed (a known LLM failure mode, not fixable in this repo's own code), or the prompt/contract could ask the worker to end its summary with a machine-checkable manifest (one line per file it believes it touched, that dispatch.mjs execute or the driver can then directly diff against the real git show --stat file list and flag any claimed-but-absent path automatically) instead of free prose the driver must manually cross-check every time. Related: tsk-4oq (missing-token detection, does not catch this since the token was present), coding-worker-contract.md's Layer 1 rule 4 (fixed-token report, silent on narrative accuracy).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5bq
old status: todo
kind: feature
deps: none
refs: none
