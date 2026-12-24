---
id: p-7ixrgeamjh
title: "A ledger write does not go through git each time: review fgOS's ledgers, their use of git and their cleanup, and batch git behind them"
status: proposed
area: event-store
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

Owner, 2026-12-24, in the ds-tavwapf4xk chat: the ledgers are needed, but a ledger write cannot run through git every time; evaluate and improve how git is used, the cleanup cycle and the ledgers in use, which look like too many for how little code comes out. Each ledger is written, locked, synced and cleaned on its own rule, so the cost grows with time and not with the work.

# Done when

A write to a ledger returns after the local durable append and holds no lock while git runs; git gets the changes in batches behind it, and nothing acknowledged is lost. One table lists every place fgOS records state, with its owner, readers, growth per day, use of git and cleanup rule, and a verdict the owner approved: keep, merge, make rebuildable, or drop. No ledger is left without a cleanup that runs by itself. The commits, refs and files fgOS's bookkeeping makes per day have a baseline and a target.

# Notes

Already true by the spec: an event append is a local fsync and the git seal runs in a detached child after the command answers (docs/platform/event-store/spec.md section 16). What still ties a write to git: a CLI command that writes a sealOnWrite event starts one seal, and the backlog checkpoint holds the record lock while it lands on main (its own row, lock-busy). This needs a discussion with the owner, not a direct plan: which ledgers to drop is a direction. First counts on fg-server2, 2026-12-24, main checkout. Files: .fgos/assignments 217,055 files, 18 GB (run directories, runRetentionDays 14); .fgos/observe 77,625 files, 312 MB (one file per process); .fgos/runtime/head-tickets 9,414 files, 840 MB. Git: 454 commits on origin/main in 24 h; the supervision queue noted one hour of that day with 24 commits, 1 of them code or config; 910 event seal commits in 24 h from this machine, 21,407 in total; 3,309 local refs, 2,870 of them refs/fgos/git-operations; 416,166 packed objects in 46 packs. Tracked tree: 8,453 of 16,574 files are under plans/; 1.14 million Markdown lines against about 484,000 lines of Rust outside tests/ directories. Places seen so far, not a full inventory: Event Store (nine consumers), mailbox snapshot, observe records, assignments, head-tickets, workflow-runs, session-rotation, scheduler run records, keeper and pending files, claim refs, presence refs, git-operations refs, the Markdown under plans/, and the state root under ~/.local/state/fgos. Build caches (.fgos/runtime/release 38 GB, seat 30 GB) are not ledgers; their cleanup is p-4rx4bdlmka and p-td4njdavyc. Whether each has a cleanup that really runs was not checked. The locked law L3 (truth in JSONL, the database is a view) binds the answer. Related: p-n6navlplnv goes first and its per-step profile is input here; p-visehu5hoy covers a fast front for shared state.
