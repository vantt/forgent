---
id: p-qzfomblmjj
title: Let a session append detail to a backlog row after it is created (work-item door)
status: proposed
area: work-item
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

After `fgos backlog add` nothing writes a row's prose (why, doneWhen, notes). `backlog set` changes facts only. The only route is editing the rendered file and running `backlog import`, but the file exists only after `backlog checkpoint`, which only the secretary and supervisor run and which is blocked whenever a landed discussion or plan cites a row without a file (p-xq3shspjlt). A session that keeps researching after it opened a row cannot add the detail; on 2026-12-24 three rows (p-dwkqrwng6e, p-juwcwjf7gz, p-anc7nt2uxd) could carry only a short why and a pointer to a research report.

# Done when

After reading packages/work-item/contracts/backlog-door.v1.json, take ONE route and remove no door: either a section-append option on `backlog set` (append to notes or one named section only, stdin, the same 8 KiB cap, one event, never replacing title, doneWhen or status), or `backlog import` accepting stdin before the file is rendered. One owning proof in packages/work-item; contract, backlog-door spec and a changelog.d entry updated.

# Notes

Split from the 2026-12-24 owner choice A. The other half (checkpoint refusing the whole batch) is p-xq3shspjlt, open since 2026-12-20, not repeated here; a second occurrence was recorded 2026-12-24 (ds-dewrrfsb7k cites p-feeimsknln, ds-zbaxjxckhe cites p-p2fgejsyoe, friction rnd:49d1f8fa6db688e641f0da1e6ae80794). L10: no second write path. Unverified: whether two machines can both hold a pending file for one row.
