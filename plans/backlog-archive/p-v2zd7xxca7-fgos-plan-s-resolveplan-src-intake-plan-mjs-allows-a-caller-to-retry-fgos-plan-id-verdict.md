---
id: p-v2zd7xxca7
title: fgos plan's resolvePlan (src/intake/plan.mjs) allows a caller to retry `fgos plan <id> --verdict…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos plan's resolvePlan (src/intake/plan.mjs) allows a caller to retry `fgos plan <id> --verdict pass-through` (no --force) while the item is still parked status:awaiting-human from a PRIOR need-human (risksGate) outcome -- the call succeeds and advances stage to executing without refusing and without clearing the stale status/parkReason, leaving the item in an inconsistent state (stage: executing, status: awaiting-human) until an explicit `fgos answer` call is made. The existing "already awaiting-human, run fgos answer first" guard (plan.mjs:618-621, 861-864) only covers the --force verify-dispute retry path and the disputed-children path, not a plain caller-verdict retry after a risksGate need-human park. Reproduced live on tsk-3ofc: fixed the item's stale tier/risk after a risk-heavy hard gate hit need-human, then retried `fgos plan --verdict pass-through` (no --force) -- it succeeded and moved stage to executing while status stayed awaiting-human, self-corrected only by manually running `fgos answer` afterward. Fix direction: either refuse the retry the same way the --force path does (name fgos answer as the required step), or have a successful pass-through/decompose outcome also clear a stale awaiting-human status/parkReason left over from an earlier need-human call on the same item.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5m4
old status: todo
kind: bug
deps: none
refs: none
