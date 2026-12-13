---
id: p-bl6epmd5hx
title: "A claimed item's live `status: doing` can silently vanish from the shared main checkout's…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

A claimed item's live `status: doing` can silently vanish from the shared main checkout's `.fgos/events.jsonl`, leaving only the item's original `work.add` event -- confirmed live 2026-08-21 on tsk-4dk-2: ran `fgos pick tsk-4dk-2` (real pick event recorded, confirmed via the command's own JSON response, seq 22851), did real work and committed it on `fgw/tsk-4dk-2`, then called `fgos return tsk-4dk-2` roughly 30 minutes later and got 'work "tsk-4dk-2" is "todo", not "doing" -- nothing to return.' Re-reading `fgos list --id tsk-4dk-2 --json` showed only the single original `work.add` event in the live event log -- the pick event was gone entirely, not just stale-cached. This is the same root-cause class as tsk-1vc (silent loss of a real work item's event history from the shared main-checkout .fgos/events.jsonl, confirmed the same day on tsk-3hks -- there the WHOLE item vanished, here only the claim event vanished, so this is a partial-loss variant of the same underlying failure mode, not a fresh discovery of a new one). Real cost: any session's claim tracking on the shared main checkout can be silently dropped by unrelated concurrent activity, with no error at the time it happens -- only discovered later when a downstream verb (here, `return`) refuses because the state doesn't match what the session expects. Recovery in this case was cheap (re-run `fgos pick`, the branch/commits were safe since git-committed independently of events.jsonl), but a session that trusted the claim state without re-verifying could silently proceed against wrong assumptions.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4te
old status: blocked
kind: bug
deps: tsk-1vc
refs: none
