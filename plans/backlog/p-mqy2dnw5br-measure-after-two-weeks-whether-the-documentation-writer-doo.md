---
id: p-mqy2dnw5br
title: Measure after two weeks whether the documentation writer door changes where agents write, and keep, change or remove it
status: proposed
area: doc-writer-door
workType: task
discoveredFrom: p-ixrbglli5o
notBefore: 2027-01-17T02:00:00Z
waitingOn: owner:secretary
created: 2027-01-02
createdBy: lead:fgos-ukqt@fg-server
---

# Why

Criterion 23 of plan 261127-1003-h2-step2-core-write-door, [core][live-proof: secretary]. The door is on since 2026-12-29, but until the hook fix that lands with the close of that plan the pre-commit hook did not mark its records, so real commits were recorded as `manual` and cannot be told from manual runs. The two weeks therefore start at the land of that fix (2027-01-02), not at the release.

# Done when

From the fgos.doc.write-check records with moment `commit` that were let through, since the hook fix landed: how many new files and sections had a ticket; how often the target differs from the place meant before the search (attribute retargeted = yes; no-first-idea never counts as a change); how often a return was wrong, each read by hand; refused commits reported apart. Keep the door if at least 1 use in 5 changed the place. Below that, ask the owner whether to change it or remove it.

# Notes

Query: fgos metrics query --kind fgos.doc.write-check --since 2027-01-02 --where fgos.doc.write-check.moment=commit --where fgos.doc.write-check.let_through=true --by fgos.doc.write-check.change,fgos.doc.write-check.ticket,fgos.doc.write-check.retargeted --agg count. The store is per machine: read each machine that runs heads. Before the date, a quick look that `commit` records arrive at all is worth one command. p-qe625r5p53 (the record keeps no returned paths) makes judging a return slow until it is done. First reading, by hand: reports/phase-06-report.md section 7 of the plan.
