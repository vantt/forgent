---
id: p-ce5tbjt7xg
title: src/state/store.mjs and src/state/replay.mjs each independently JSON.stringify the same…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

src/state/store.mjs and src/state/replay.mjs each independently JSON.stringify the same view/persisted object on every fgOS state mutation, doubling the serialization cost per write. Specifically: replay.mjs's viewRevision(view) stringifies view to compute a hash/revision, then store.mjs's writeView(viewPath, view, snapshot) separately builds persisted = {...view, revision, snapshot} and stringifies that (JSON.stringify(persisted, null, 2)) again for the actual file write -- two full JSON.stringify passes over largely-overlapping content on every single mutation. This is the residual, narrower half of what tsk-5nj originally reported (tsk-5nj also claimed refreshView ran outside the lock and state.json was write-only/never read -- both of those are now fixed/false per tsk-1q5/tsk-4mx/tsk-49e, so tsk-5nj was closed wontfix as stale; this item is just the one remaining real claim, re-scoped narrowly). Suggested fix direction: compute the revision hash from the already-serialized persisted JSON string (or otherwise avoid a second full-object stringify), so each mutation does one JSON.stringify pass instead of two. Needs fresh measurement against the current codebase before sizing -- the old ~86ms figure (viewRevision 25.2ms + stringify 17.7ms + write 11.8ms) is from an old report (plans/reports/project-instability-scan-260809-1608-ship-faster-stability-report.md) and may no longer be accurate given how much has changed in src/state/ since (tsk-1q5, tsk-4mx, tsk-49e all landed on this same code).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-37d
old status: blocked
kind: bug
deps: tsk-5nj
refs: none
