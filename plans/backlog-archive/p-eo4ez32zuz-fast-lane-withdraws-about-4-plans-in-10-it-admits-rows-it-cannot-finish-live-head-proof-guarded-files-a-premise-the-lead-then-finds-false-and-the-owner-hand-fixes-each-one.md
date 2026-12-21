---
id: p-eo4ez32zuz
title: "Fast lane withdraws about 4 plans in 10: it admits rows it cannot finish (live-head proof, guarded files, a premise the lead then finds false) and the owner hand-fixes each one"
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Of the 20 newest fast-lane plans, 8 are withdrawn, 10 done, 2 running (2026-12-21). Three withdrawn today: p-y73mdm6bb5 (the row's premise was false, the lead found --dir already works), p-wmuvcynyyx (the proof needs two confined heads, which a lead may not start), and earlier p-k3mcmjeobn-type rows whose done-when needs a guarded path. Each cost a head start, a pane and an owner or secretary hand-over. The command also took longer than 120 s to return twice, and refused two rows for a bad area only after the call. p-k3mcmjeobn covers the guarded-path half; this row covers the rest.

# Done when

fgos supervisor fast-lane refuses, with a named code and before any lead starts, a row whose done-when needs a live head, an activated release or a guarded path, or whose area is not a model row, and it returns within 30 s; the share of withdrawn fast-lane plans over the next 20 is reported and is under 15 percent.

# Notes

Evidence from plans/*fast-p-* statuses on main and this run's fast-lane calls. Intake should answer before a lead starts: does the done-when need live heads, a release or another machine; is the row's claim still true on main; is every file unguarded and the area a model row. A refusal at admission is cheaper than a withdrawn lead.
