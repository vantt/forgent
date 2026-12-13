---
id: p-sn6fvohjcz
title: fgos return and fgos approve both re-run an item's own full verify command (typically npm test && ..
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos return and fgos approve both re-run an item's own full verify command (typically npm test && ... per docs/how-to/write-verify-for-a-skill-prose-change.md's own prescribed shape) as part of their engine call, routinely taking several minutes (confirmed live: 224-386 second npm test runs, tsk-vuj 2026-08-20) -- well past the Bash tool's own 120-second default foreground timeout. Neither .agents/skills/fgos-coding-implement/references/return-mechanics.md (the fgos return mechanics doc) nor plugins/fgOS/skills/approve/SKILL.md (the fgos approve/sync-root wrapper) tells a calling session to start these commands backgrounded proactively -- a caller today only discovers this by hitting the Bash tool's own auto-background-on-timeout fallback, the same undocumented-timeout shape that plugins/fgOS/skills/fgos-fanout/references/wave-dispatch-mechanics.md just got fixed for (tsk-vuj, landed 2026-08-20) after the identical problem caused a real exit-143 failure there. Fix: add the same background-execution guidance (run_in_background: true from the start, wait for the harness's own completion notification rather than polling) to both return-mechanics.md's fgos return <id> bash block and fgOS:approve's SKILL.md step 6 fgos approve/sync-root bash block, consistent with the fanout-batch fix.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1uf
old status: blocked
kind: bug
deps: none
refs: none
