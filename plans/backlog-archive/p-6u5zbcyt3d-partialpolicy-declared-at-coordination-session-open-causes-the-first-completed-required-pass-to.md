---
id: p-6u5zbcyt3d
title: partialPolicy declared at coordination session open causes the FIRST completed required pass to…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

partialPolicy declared at coordination session open causes the FIRST completed required pass to auto-close the session to a terminal status, permanently blocking any later fix-round authorization on that session. Kernel bug in session-engine.mjs's auto-close-after-every-call path and schema.mjs's validatePartialPolicy. HIGH risk: hit independently twice in the architecture-advisory-panel track (P00.1, P01.1) and affects any declared-protocol session using partialPolicy for a legitimate partial-completion escape hatch while also needing a fix round -- shared by fgos-code-panel and fgos-group-thinking's own protocol pack members, not unique to one track. Fix must refuse to auto-close to a terminal status while a fix round is still authorizable under the protocol's own graph, while still permitting the escape hatch partialPolicy exists for when no fix round is coming. Found and documented in docs/architect/agent-coordination/verification/architecture-advisory-panel/P02.1.md Table 4 BL1.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5qj
old status: todo
kind: bug
deps: none
refs: none
