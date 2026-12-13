---
id: p-qv5cashkoa
title: Dispatch policy (dispatch.mjs decide, capabilities.fgos-coding-implement.prefer='agy' in…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Dispatch policy (dispatch.mjs decide, capabilities.fgos-coding-implement.prefer='agy' in .fgos/config.json) resolves out-of-process unconditionally for every Implement-step dispatch regardless of scope, including a small, narrowly-specified corrective follow-up on an item the driving session already fully understands -- worth discussing whether that's the right default for that specific shape of work, not asserting it's wrong. Confirmed live 2026-08-20 driving tsk-1el: after an out-of-process worker round left one piece of a 7-step plan undone, the follow-up dispatch (a precisely-scoped insert this exact paragraph into these exact 4 files task, effectively a mechanical patch) still went out-of-process per policy, took roughly 10 minutes end-to-end (agy/gemini-3.6-flash-medium, including its own npm test run), and the result STILL needed a driver-side correction afterward (the citation-baseline-masking issue, tsk-5yc) -- versus the driver applying the same 4-file text substitution directly, which took under a minute once actually done by hand. This is the second concrete data point (after tsk-6al's redundant-verify finding, and tsk-2yog's mode-gate skip-load finding) suggesting the current one-size-fits-all config always wins over live Task access rule (fgos-coding-implement/SKILL.md's own hard rule: config wins, not I already have full context so I will do it myself) may be costing more wall-clock and more correction overhead than it saves for the narrow case of a small, well-specified, same-item follow-up dispatch -- as distinct from the general reasons out-of-process dispatch exists (a live session's own context/tool budget, provider diversity proof-testing, etc.), which this item does not dispute. Not proposing to change the locked policy here -- flagging the tension with real numbers for a person to weigh, per this repo's own review-audit-self-decision norm of presenting a concern against a standing decision rather than silently working around it. Possible discussion angles (not locked): should a driver be allowed to self-declare in-process for a follow-up dispatch on an item it already drove through Implement once in the same session, or should dispatch.mjs decide's own out-of-process resolution stay unconditional regardless of that context. Related: tsk-6al, tsk-2yog (both already-tracked dispatch feels cumbersome findings from the same live session), tsk-5bq/tsk-5yc (the two correction-needing outcomes from this specific follow-up round).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-9tu
old status: todo
kind: feature
deps: none
refs: none
