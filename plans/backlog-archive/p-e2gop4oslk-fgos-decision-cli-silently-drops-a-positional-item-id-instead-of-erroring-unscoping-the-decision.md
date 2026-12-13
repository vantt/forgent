---
id: p-e2gop4oslk
title: fgos decision CLI silently drops a positional item-id instead of erroring, unscoping the decision
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos decision CLI silently drops a positional item-id instead of erroring, unscoping the decision.
Unlike every sibling verb (discover/handoff/report all accept positional[0] ?? flags.id), decision requires --id explicitly (bin/fgos.mjs case 'decision': const id = optionalField(flags.id, ...) -- never reads positional[0]), and there is no generic unexpected-positional-argument validation anywhere in fgos.mjs. A caller who passes the item id positionally (a natural mistake given every other id-taking verb accepts it) gets a silent success with the decision recorded UNSCOPED (global, not attached to the item) instead of an error. Live-hit this session (2026-08-20, tsk-24e's own exploring pass): 3 fgos decision calls used positional id, all landed unscoped; only caught later via a context-render row-count mismatch (expected 5 decisions, got 3). Re-logged correctly with --id, but the 3 orphaned unscoped entries are permanent (append-only log) -- minor audit-trail pollution, no functional damage. Fix direction: either add a positional[0] ?? flags.id fallback to decision (matching the sibling verbs), or add a generic unexpected-positional-argument validation across fgos.mjs so a mistake like this fails loud instead of silently succeeding wrong. Either closes the gap; a repo maintainer should pick which convention wins.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5op
old status: todo
kind: bug
deps: none
refs: none
